use axum::{
    Json, Router,
    body::{Body, to_bytes},
    extract::{Path, Request, State},
    http::{Method, StatusCode, header},
    response::{IntoResponse, Response},
    routing::any,
};
use gitadel_identity::IdentityError;
use gitadel_registry::npm::{MAX_PUBLISH_BODY, Registry, package_name};
use serde_json::json;

use crate::repository::RepositoryState;

pub(crate) fn router(state: RepositoryState) -> Router {
    Router::new()
        .route("/npm/{namespace}/{repository}/{*path}", any(dispatch))
        .with_state(state)
}

async fn dispatch(
    State(state): State<RepositoryState>,
    Path((namespace, repository, path)): Path<(String, String, String)>,
    request: Request,
) -> Response {
    let mut response = match handle(&state, &namespace, &repository, &path, request).await {
        Ok(response) => response,
        Err(error) => {
            let status = match error {
                IdentityError::Unauthorized | IdentityError::InvalidCredentials => {
                    StatusCode::UNAUTHORIZED
                }
                IdentityError::Forbidden(_) => StatusCode::FORBIDDEN,
                IdentityError::NotFound => StatusCode::NOT_FOUND,
                IdentityError::Conflict(_) => StatusCode::CONFLICT,
                IdentityError::BadRequest(_) => StatusCode::BAD_REQUEST,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            };
            let message = if status == StatusCode::INTERNAL_SERVER_ERROR {
                tracing::error!(%error, "npm registry request failed");
                "The npm registry request could not be completed.".to_owned()
            } else {
                error.to_string()
            };
            let mut response = (status, Json(json!({"error": message}))).into_response();
            if status == StatusCode::UNAUTHORIZED {
                response.headers_mut().insert(
                    header::WWW_AUTHENTICATE,
                    header::HeaderValue::from_static("Bearer"),
                );
            }
            response
        }
    };
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("private, no-store"),
    );
    response
}

async fn handle(
    state: &RepositoryState,
    namespace: &str,
    repository: &str,
    path: &str,
    request: Request,
) -> Result<Response, IdentityError> {
    let publish = request.method() == Method::PUT;
    let registry = Registry::new(state.identity().database(), state.public_url());
    let token = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split_once(' '))
        .filter(|(scheme, token)| scheme.eq_ignore_ascii_case("bearer") && !token.is_empty())
        .map(|(_, token)| token)
        .ok_or_else(IdentityError::unauthorized)?;
    let access = registry
        .authorize(token, namespace, repository, publish)
        .await?;
    let mut segments = path.split('/');
    let scope = segments.next().ok_or_else(IdentityError::not_found)?;
    let name = segments.next().ok_or_else(IdentityError::not_found)?;
    let package = package_name(scope, name)?;
    let selector = segments.next();
    let method = request.method().clone();
    match (method, selector, segments.next(), segments.next()) {
        (Method::PUT, None, None, None) => {
            let bytes = match to_bytes(request.into_body(), MAX_PUBLISH_BODY).await {
                Ok(bytes) => bytes,
                Err(_) => {
                    return Ok((
                        StatusCode::PAYLOAD_TOO_LARGE,
                        Json(json!({"error": "npm publish body exceeds the allowed size."})),
                    )
                        .into_response());
                }
            };
            let body = serde_json::from_slice(&bytes)
                .map_err(|_| IdentityError::bad_request("Invalid npm publish document."))?;
            registry.publish(access, &package, body).await?;
            Ok((StatusCode::CREATED, Json(json!({"ok": true}))).into_response())
        }
        (Method::GET | Method::HEAD, Some("-"), Some(file), None) => {
            let version = file
                .strip_suffix(".tgz")
                .ok_or_else(IdentityError::not_found)?;
            let bytes = registry.download(access, &package, version).await?;
            Ok((
                [(header::CONTENT_TYPE, "application/octet-stream")],
                Body::from(bytes),
            )
                .into_response())
        }
        (Method::GET | Method::HEAD, version, None, None) => {
            Ok(Json(registry.metadata(access, &package, version).await?).into_response())
        }
        _ => Ok((
            StatusCode::METHOD_NOT_ALLOWED,
            Json(json!({"error": "Unsupported npm registry operation."})),
        )
            .into_response()),
    }
}
