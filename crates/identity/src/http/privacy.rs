//! `/api/users/me/privacy`: the caller's privacy settings (FR-02.3, FR-02.12, UC-02.1).

use axum::{Json, Router, extract::State, routing::get};
use kernel::{Actor, AppError, JsonBody};

use crate::{IdentityService, PrivacyChange, PrivacySettings};

pub(crate) fn router() -> Router<IdentityService> {
    Router::new().route("/users/me/privacy", get(privacy).patch(change_privacy))
}

/// The caller's privacy levels and "Use my ratings for film twins"; a new account has every
/// level `public` and the switch on.
#[utoipa::path(
    get,
    path = "/api/users/me/privacy",
    tag = "users",
    security(("bearer" = [])),
    responses(
        (status = 200, description = "The current settings", body = PrivacySettings),
        (status = 401, description = "`unauthorized`"),
    )
)]
pub(crate) async fn privacy(
    State(service): State<IdentityService>,
    actor: Actor,
) -> Result<Json<PrivacySettings>, AppError> {
    Ok(Json(service.privacy(&actor).await?))
}

/// Changes the fields given and answers all settings. The stricter of a section's level and the
/// profile's level applies everywhere from the next request.
#[utoipa::path(
    patch,
    path = "/api/users/me/privacy",
    tag = "users",
    security(("bearer" = [])),
    request_body = PrivacyChange,
    responses(
        (status = 200, description = "Changed", body = PrivacySettings),
        (status = 401, description = "`unauthorized`"),
        (status = 422, description = "`validation`: an unknown level or field"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn change_privacy(
    State(service): State<IdentityService>,
    actor: Actor,
    JsonBody(change): JsonBody<PrivacyChange>,
) -> Result<Json<PrivacySettings>, AppError> {
    Ok(Json(service.change_privacy(&actor, change).await?))
}
