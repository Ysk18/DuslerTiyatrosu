//! `/api/auth/me`, `/api/auth/password/change`, `/api/users/me/*`: the caller's own account.

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, patch, post},
};
use kernel::{Actor, AppError};
use serde::Deserialize;
use utoipa::ToSchema;

use crate::{IdentityService, Me};

pub(crate) fn router() -> Router<IdentityService> {
    Router::new()
        .route("/auth/me", get(me))
        .route("/auth/password/change", post(change_password))
        .route("/users/me/username", patch(change_username))
}

/// The logged-in user's account (same shape as `TokenResponse.user`).
#[utoipa::path(
    get,
    path = "/api/auth/me",
    tag = "auth",
    security(("bearer" = [])),
    responses(
        (status = 200, description = "The current user", body = Me),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`account_suspended`"),
    )
)]
pub(crate) async fn me(
    State(service): State<IdentityService>,
    actor: Actor,
) -> Result<Json<Me>, AppError> {
    Ok(Json(service.me(&actor).await?))
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct ChangePasswordRequest {
    current_password: String,
    new_password: String,
}

/// Changes the password; every other session ends, this one stays.
#[utoipa::path(
    post,
    path = "/api/auth/password/change",
    tag = "auth",
    security(("bearer" = [])),
    request_body = ChangePasswordRequest,
    responses(
        (status = 204, description = "Changed"),
        (status = 401, description = "`unauthorized`: wrong current password or no token"),
        (status = 422, description = "`validation`: weak new password"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn change_password(
    State(service): State<IdentityService>,
    actor: Actor,
    Json(body): Json<ChangePasswordRequest>,
) -> Result<StatusCode, AppError> {
    service
        .change_password(&actor, body.current_password, body.new_password)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct ChangeUsernameRequest {
    username: String,
}

/// Changes the public username; the old one is free at once.
#[utoipa::path(
    patch,
    path = "/api/users/me/username",
    tag = "users",
    security(("bearer" = [])),
    request_body = ChangeUsernameRequest,
    responses(
        (status = 200, description = "Changed", body = Me),
        (status = 401, description = "`unauthorized`"),
        (status = 409, description = "`conflict`: the username is taken"),
        (status = 422, description = "`validation`"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn change_username(
    State(service): State<IdentityService>,
    actor: Actor,
    Json(body): Json<ChangeUsernameRequest>,
) -> Result<Json<Me>, AppError> {
    Ok(Json(service.change_username(&actor, &body.username).await?))
}
