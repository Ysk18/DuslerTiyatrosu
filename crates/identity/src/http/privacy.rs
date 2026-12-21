//! `/api/users/me/privacy`: the caller's privacy settings (FR-02.3, FR-02.12, UC-02.1).

use axum::{
    Json, Router,
    extract::{Query, State, rejection::QueryRejection},
    routing::get,
};
use kernel::{Actor, AppError, JsonBody};
use serde::Deserialize;
use utoipa::IntoParams;

use crate::{IdentityService, PreviewViewer, PrivacyChange, PrivacyPreview, PrivacySettings};

pub(crate) fn router() -> Router<IdentityService> {
    Router::new()
        .route("/users/me/privacy", get(privacy).patch(change_privacy))
        .route("/users/me/privacy/preview", get(privacy_preview))
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub(crate) struct PreviewQuery {
    /// `visitor`, `logged_in` or `match`.
    #[param(inline)]
    viewer: PreviewViewer,
}

/// Which parts of the caller's cinema a kind of viewer would see now (W-PRIVACY-01,
/// M-PRIVACY-02; BG-ID-06). The same rule as every visiting read.
#[utoipa::path(
    get,
    path = "/api/users/me/privacy/preview",
    tag = "users",
    security(("bearer" = [])),
    params(PreviewQuery),
    responses(
        (status = 200, description = "What that viewer would see", body = PrivacyPreview),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`account_suspended`"),
        (status = 422, description = "`validation`: missing or unknown `viewer`"),
    )
)]
pub(crate) async fn privacy_preview(
    State(service): State<IdentityService>,
    actor: Actor,
    query: Result<Query<PreviewQuery>, QueryRejection>,
) -> Result<Json<PrivacyPreview>, AppError> {
    let Query(query) = query.map_err(|_| {
        AppError::Validation("`viewer` must be visitor, logged_in or match".to_owned())
    })?;
    Ok(Json(service.privacy_preview(&actor, query.viewer).await?))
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
