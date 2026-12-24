//! `/api/auth/me`, `/api/auth/password/change`, `/api/users/me/*`: the caller's own account.

use axum::{
    Json, Router,
    extract::{Query, State, rejection::QueryRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get, patch, post},
};
use kernel::{Actor, AppError, JsonBody};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

use super::transport::clear_refresh_cookies;
use crate::{ClientIp, Country, DeleteAccountInput, IdentityService, Me, UsernameAvailability};

pub(crate) fn router() -> Router<IdentityService> {
    Router::new()
        .route("/auth/me", get(me))
        .route("/auth/password/change", post(change_password))
        .route("/users/me/username", patch(change_username))
        .route("/users/me/country", patch(change_country))
        .route("/auth/account", delete(delete_account))
        .route("/users/username-available", get(username_available))
        .route("/users/countries", get(countries))
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub(crate) struct UsernameQuery {
    /// The username to check, as typed (case does not matter).
    username: String,
}

/// Whether a username can be taken now (W-AUTH-03, W-ACCOUNT-01; BG-ID-01). Login is optional: a
/// logged-in caller's own current name is available. Same format and reserved-name rules as
/// registration; a problem answers `available: false` with the reason.
#[utoipa::path(
    get,
    path = "/api/users/username-available",
    tag = "users",
    params(UsernameQuery),
    responses(
        (status = 200, description = "The answer", body = UsernameAvailability),
        (status = 401, description = "`unauthorized`: an invalid token (no token is fine)"),
        (status = 422, description = "`validation`: the `username` parameter is missing"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn username_available(
    State(service): State<IdentityService>,
    actor: Option<Actor>,
    ClientIp(ip): ClientIp,
    query: Result<Query<UsernameQuery>, QueryRejection>,
) -> Result<Json<UsernameAvailability>, AppError> {
    let Query(query) =
        query.map_err(|_| AppError::Validation("`username` is required".to_owned()))?;
    Ok(Json(
        service
            .username_available(actor.as_ref(), &query.username, ip)
            .await?,
    ))
}

/// Every country of "Where to watch" a user can choose, sorted by name (W-SETTINGS-01,
/// M-SETTINGS-01; BG-ID-07). Anonymous.
#[utoipa::path(
    get,
    path = "/api/users/countries",
    tag = "users",
    responses(
        (status = 200, description = "The countries", body = [Country]),
    )
)]
pub(crate) async fn countries(State(service): State<IdentityService>) -> Json<Vec<Country>> {
    Json(service.countries())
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
    JsonBody(body): JsonBody<ChangePasswordRequest>,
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
        (status = 403, description = "`forbidden`: a verified account keeps its username (SR-34)"),
        (status = 409, description = "`conflict`: the username is taken"),
        (status = 422, description = "`validation`"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn change_username(
    State(service): State<IdentityService>,
    actor: Actor,
    JsonBody(body): JsonBody<ChangeUsernameRequest>,
) -> Result<Json<Me>, AppError> {
    Ok(Json(service.change_username(&actor, &body.username).await?))
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct ChangeCountryRequest {
    /// One of `GET /api/users/countries`; case and surrounding spaces do not matter.
    #[schema(example = "DE")]
    country: String,
}

/// Changes the country of "Where to watch" (FR-05.10). Every account starts with `TR`.
#[utoipa::path(
    patch,
    path = "/api/users/me/country",
    tag = "users",
    security(("bearer" = [])),
    request_body = ChangeCountryRequest,
    responses(
        (status = 200, description = "Changed", body = Me),
        (status = 401, description = "`unauthorized`"),
        (status = 422, description = "`validation`: not one of `GET /api/users/countries`"),
    )
)]
pub(crate) async fn change_country(
    State(service): State<IdentityService>,
    actor: Actor,
    JsonBody(body): JsonBody<ChangeCountryRequest>,
) -> Result<Json<Me>, AppError> {
    Ok(Json(service.change_country(&actor, &body.country).await?))
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct DeleteAccountRequest {
    /// The current password (accounts with a password).
    password: Option<String>,
    /// A Google ID token issued within the last 10 minutes, for accounts without a password
    /// (Google-only): sign in with Google again to confirm.
    google_id_token: Option<String>,
    /// No longer accepted: a Google-only account confirms with `google_id_token`. Ignored; the
    /// clients stop sending it in this PR, then it is removed.
    #[schema(deprecated)]
    #[allow(
        dead_code,
        reason = "accepted and ignored until the clients stop sending it"
    )]
    username: Option<String>,
}

/// Deletes the caller's account and all their data at once; cannot be undone (FR-01.19).
#[utoipa::path(
    delete,
    path = "/api/auth/account",
    tag = "auth",
    security(("bearer" = [])),
    request_body = DeleteAccountRequest,
    responses(
        (status = 204, description = "Deleted; the refresh cookie is cleared"),
        (status = 401, description = "`unauthorized`"),
        (status = 409, description = "`conflict`: an Admin must be demoted by another Admin first"),
        (status = 422, description = "`validation`: wrong password, or no valid and fresh Google confirmation"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn delete_account(
    State(service): State<IdentityService>,
    actor: Actor,
    JsonBody(body): JsonBody<DeleteAccountRequest>,
) -> Result<Response, AppError> {
    service
        .delete_account(
            &actor,
            DeleteAccountInput {
                password: body.password,
                google_id_token: body.google_id_token,
            },
        )
        .await?;
    let mut response = StatusCode::NO_CONTENT.into_response();
    clear_refresh_cookies(&mut response);
    Ok(response)
}
