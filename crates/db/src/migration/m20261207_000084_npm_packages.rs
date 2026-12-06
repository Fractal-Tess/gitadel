use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "CREATE TABLE npm_versions (
                id INTEGER PRIMARY KEY,
                repository_id TEXT NOT NULL REFERENCES repositories(id) ON DELETE CASCADE,
                package TEXT NOT NULL,
                version TEXT NOT NULL,
                manifest TEXT NOT NULL,
                integrity TEXT NOT NULL,
                tarball BLOB NOT NULL,
                UNIQUE(repository_id, package, version)
            )",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared("DROP TABLE npm_versions")
            .await?;
        Ok(())
    }
}
