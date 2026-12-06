//! Private, repository-scoped npm packages. SQLite keeps metadata and payload
//! atomic and includes both in the existing database backup.
use std::collections::BTreeMap;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use gitadel_db::entity::repository;
use gitadel_identity::{
    IdentityError, IdentityService, SCOPE_NPM_PUBLISH, SCOPE_NPM_READ,
    permissions::{RepositoryPermission, authorize_repository, repository_condition},
    principal::{CredentialSource, Principal},
};
use sea_orm::{
    ColumnTrait, ConnectionTrait, DatabaseConnection, DbBackend, EntityTrait, QueryFilter,
    Statement, TransactionTrait,
};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha512};
use url::Url;

const MAX_TARBALL: usize = 16 * 1024 * 1024;
const MAX_METADATA: usize = 64 * 1024;
pub const MAX_PUBLISH_BODY: usize = MAX_TARBALL.div_ceil(3) * 4 + 128 * 1024;

pub struct Registry<'a> {
    database: &'a DatabaseConnection,
    public_url: &'a Url,
}

pub struct Access {
    repository: repository::Model,
    publisher: Option<Principal>,
}

#[derive(Deserialize)]
pub struct Publish {
    name: String,
    #[serde(rename = "dist-tags")]
    tags: BTreeMap<String, String>,
    versions: BTreeMap<String, Map<String, Value>>,
    #[serde(rename = "_attachments")]
    attachments: BTreeMap<String, Attachment>,
    access: Option<String>,
}

#[derive(Deserialize)]
struct Attachment {
    data: String,
    length: usize,
}

pub fn package_name(scope: &str, name: &str) -> Result<String, IdentityError> {
    let valid = |component: &str| {
        !component.is_empty()
            && component.as_bytes()[0].is_ascii_alphanumeric()
            && component.bytes().all(|b| {
                b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_' | b'.')
            })
    };
    if scope.len().saturating_add(name.len()) > 212
        || !scope.strip_prefix('@').is_some_and(valid)
        || !valid(name)
    {
        return Err(IdentityError::bad_request(
            "Expected a scoped npm package name.",
        ));
    }
    Ok(format!("{scope}/{name}"))
}

fn canonical_version(version: &str) -> bool {
    version.len() <= 128
        && semver::Version::parse(version).is_ok_and(|parsed| parsed.to_string() == version)
}

impl<'a> Registry<'a> {
    pub fn new(database: &'a DatabaseConnection, public_url: &'a Url) -> Self {
        Self {
            database,
            public_url,
        }
    }

    pub async fn authorize(
        &self,
        token: &str,
        namespace: &str,
        name: &str,
        publish: bool,
    ) -> Result<Access, IdentityError> {
        let scope = if publish {
            SCOPE_NPM_PUBLISH
        } else {
            SCOPE_NPM_READ
        };
        let principal = IdentityService::new(self.database)
            .authenticate_token_principal(token, scope)
            .await?;
        if principal.source() != CredentialSource::PersonalToken {
            return Err(IdentityError::unauthorized());
        }
        let actor = principal.user.id;
        let repository = repository::Entity::find()
            .filter(repository::Column::Namespace.eq(namespace))
            .filter(repository::Column::Name.eq(name))
            .filter(repository_condition(
                Some(actor),
                RepositoryPermission::Read,
            ))
            .one(self.database)
            .await?
            .ok_or_else(IdentityError::not_found)?;
        if publish {
            authorize_repository(
                self.database,
                repository.id,
                Some(actor),
                RepositoryPermission::Write,
            )
            .await?;
        }
        Ok(Access {
            repository,
            publisher: publish.then_some(principal),
        })
    }

    pub async fn publish(
        &self,
        access: Access,
        package: &str,
        body: Publish,
    ) -> Result<(), IdentityError> {
        let principal = access
            .publisher
            .ok_or_else(|| IdentityError::forbidden("An npm publish token is required."))?;
        let malformed = || {
            IdentityError::bad_request(
                "Publish exactly one scoped version with the latest tag and one tarball.",
            )
        };
        if body.name != package
            || body.versions.len() != 1
            || body.attachments.len() != 1
            || body.tags.len() != 1
            || body.access.as_deref() == Some("public")
        {
            return Err(malformed());
        }
        let (version, mut manifest) = body.versions.into_iter().next().ok_or_else(malformed)?;
        if !canonical_version(&version)
            || body.tags.get("latest") != Some(&version)
            || manifest.get("name").and_then(Value::as_str) != Some(package)
            || manifest.get("version").and_then(Value::as_str) != Some(version.as_str())
        {
            return Err(malformed());
        }
        let attachment = body
            .attachments
            .into_values()
            .next()
            .ok_or_else(malformed)?;
        if attachment.length == 0
            || attachment.length > MAX_TARBALL
            || attachment.data.len() > MAX_TARBALL.div_ceil(3) * 4
        {
            return Err(IdentityError::bad_request(
                "The compressed tarball is limited to 16 MiB.",
            ));
        }
        let bytes = STANDARD.decode(attachment.data).map_err(|_| malformed())?;
        if bytes.len() != attachment.length || !bytes.starts_with(&[0x1f, 0x8b]) {
            return Err(malformed());
        }
        // The server supplies dist metadata and never stores client-supplied URLs,
        // authentication metadata or registry bookkeeping as part of dist.
        manifest.remove("dist");
        manifest.retain(|key, _| !key.starts_with('_') && key != "publishConfig");
        let manifest = serde_json::to_string(&manifest).map_err(IdentityError::internal)?;
        if manifest.len() > MAX_METADATA {
            return Err(IdentityError::bad_request(
                "Package version metadata is limited to 64 KiB.",
            ));
        }
        let integrity = format!("sha512-{}", STANDARD.encode(Sha512::digest(&bytes)));
        let actor = principal
            .authorize(self.database, SCOPE_NPM_PUBLISH)
            .await?;
        let tx = self.database.begin().await?;
        authorize_repository(
            &tx,
            access.repository.id,
            Some(actor.user.id),
            RepositoryPermission::Write,
        )
        .await?;
        let inserted = tx.execute_raw(Statement::from_sql_and_values(
            DbBackend::Sqlite,
            "INSERT INTO npm_versions(repository_id, package, version, manifest, integrity, tarball)
             VALUES (?, ?, ?, ?, ?, ?) ON CONFLICT(repository_id, package, version) DO NOTHING",
            [access.repository.id.into(), package.into(), version.into(), manifest.into(), integrity.into(), bytes.into()],
        )).await?;
        if inserted.rows_affected() != 1 {
            return Err(IdentityError::conflict(
                "That package version is already published and cannot be replaced.",
            ));
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn metadata(
        &self,
        access: Access,
        package: &str,
        version: Option<&str>,
    ) -> Result<Value, IdentityError> {
        let (sql, values) = if let Some(version) = version {
            (
                "SELECT version, manifest, integrity FROM npm_versions WHERE repository_id = ? AND package = ? AND version = ?",
                vec![access.repository.id.into(), package.into(), version.into()],
            )
        } else {
            (
                "SELECT version, manifest, integrity FROM npm_versions WHERE repository_id = ? AND package = ? ORDER BY id DESC",
                vec![access.repository.id.into(), package.into()],
            )
        };
        let rows = self
            .database
            .query_all_raw(Statement::from_sql_and_values(
                DbBackend::Sqlite,
                sql,
                values,
            ))
            .await?;
        let mut versions = Map::new();
        let mut latest = None;
        for row in rows {
            let version: String = row.try_get("", "version")?;
            let raw: String = row.try_get("", "manifest")?;
            let integrity: String = row.try_get("", "integrity")?;
            let mut manifest: Map<String, Value> =
                serde_json::from_str(&raw).map_err(IdentityError::internal)?;
            manifest.insert(
                "dist".to_owned(),
                json!({
                    "integrity": integrity,
                    "tarball": self.tarball_url(&access.repository, package, &version)?,
                }),
            );
            if latest.is_none() {
                latest = Some(version.clone());
            }
            versions.insert(version, Value::Object(manifest));
        }
        let latest = latest.ok_or_else(IdentityError::not_found)?;
        if version.is_some() {
            return versions
                .remove(&latest)
                .ok_or_else(IdentityError::not_found);
        }
        Ok(json!({ "name": package, "dist-tags": {"latest": latest}, "versions": versions }))
    }

    pub async fn download(
        &self,
        access: Access,
        package: &str,
        version: &str,
    ) -> Result<Vec<u8>, IdentityError> {
        if !canonical_version(version) {
            return Err(IdentityError::not_found());
        }
        let row = self.database.query_one_raw(Statement::from_sql_and_values(
            DbBackend::Sqlite,
            "SELECT tarball FROM npm_versions WHERE repository_id = ? AND package = ? AND version = ?",
            [access.repository.id.into(), package.into(), version.into()],
        )).await?.ok_or_else(IdentityError::not_found)?;
        Ok(row.try_get("", "tarball")?)
    }

    fn tarball_url(
        &self,
        repository: &repository::Model,
        package: &str,
        version: &str,
    ) -> Result<Url, IdentityError> {
        let mut url = self.public_url.clone();
        url.set_query(None);
        url.set_fragment(None);
        url.set_username("")
            .map_err(|()| IdentityError::internal("Invalid registry origin"))?;
        url.set_password(None)
            .map_err(|()| IdentityError::internal("Invalid registry origin"))?;
        url.path_segments_mut()
            .map_err(|()| IdentityError::internal("Invalid registry origin"))?
            .pop_if_empty()
            .extend(["npm", &repository.namespace, &repository.name])
            .extend(package.split('/'))
            .extend(["-", &format!("{version}.tgz")]);
        Ok(url)
    }
}
