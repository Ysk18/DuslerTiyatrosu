//! HTTP routes of the identity area (identity auth spec §9). `services/api` mounts them under
//! `/api`. Handlers only translate HTTP to use cases; every rule lives in the service.

use axum::Router;

use crate::IdentityService;

pub(crate) mod auth;
pub(crate) mod transport;

/// OpenAPI description of the identity routes. List every handler under `paths(...)` and every
/// request/response type under `components(schemas(...))`; `services/api` merges it.
#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        auth::register,
        auth::verify_email,
        auth::resend_verification,
        auth::login,
        auth::refresh,
        auth::logout,
        auth::logout_all,
    ),
    components(schemas(
        auth::RegisterRequest,
        auth::VerifyEmailRequest,
        auth::ResendRequest,
        auth::LoginRequest,
        transport::RefreshRequest,
        transport::TokenResponse,
        crate::Me,
        crate::UserRole,
    ))
)]
pub struct ApiDoc;

/// Routes of the identity area. `services/api` mounts them under `/api`.
pub fn router(service: IdentityService) -> Router {
    Router::new().merge(auth::router()).with_state(service)
}
