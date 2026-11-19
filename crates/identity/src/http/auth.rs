//! `/api/auth/*`: accounts and sessions.

use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use kernel::AppError;
use serde::Deserialize;
use utoipa::ToSchema;

use crate::{ClientIp, IdentityService, RegisterInput};

pub(crate) fn router() -> Router<IdentityService> {
    Router::new()
        .route("/auth/register", post(register))
        .route("/auth/verify-email", post(verify_email))
        .route("/auth/verify-email/resend", post(resend_verification))
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct RegisterRequest {
    email: String,
    username: String,
    password: String,
}

/// Creates an unverified account and e-mails a verification link. Answers `202` whether or not
/// the e-mail already has an account.
#[utoipa::path(
    post,
    path = "/api/auth/register",
    tag = "auth",
    request_body = RegisterRequest,
    responses(
        (status = 202, description = "Accepted; check the inbox"),
        (status = 409, description = "`conflict`: the username is taken"),
        (status = 422, description = "`validation`: malformed e-mail or username, weak password"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn register(
    State(service): State<IdentityService>,
    ClientIp(ip): ClientIp,
    Json(body): Json<RegisterRequest>,
) -> Result<StatusCode, AppError> {
    service
        .register(RegisterInput {
            email: body.email,
            username: body.username,
            password: body.password,
            ip,
        })
        .await?;
    Ok(StatusCode::ACCEPTED)
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct VerifyEmailRequest {
    /// The token from the link's fragment (`#token=…`).
    token: String,
}

/// Verifies the e-mail address with the token from the link.
#[utoipa::path(
    post,
    path = "/api/auth/verify-email",
    tag = "auth",
    request_body = VerifyEmailRequest,
    responses(
        (status = 204, description = "Verified; the user can log in"),
        (status = 422, description = "`validation`: invalid, used or expired link"),
    )
)]
pub(crate) async fn verify_email(
    State(service): State<IdentityService>,
    Json(body): Json<VerifyEmailRequest>,
) -> Result<StatusCode, AppError> {
    service.verify_email(&body.token).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct ResendRequest {
    email: String,
}

/// Sends a new verification link if the account exists and is not verified. Always `202`.
#[utoipa::path(
    post,
    path = "/api/auth/verify-email/resend",
    tag = "auth",
    request_body = ResendRequest,
    responses(
        (status = 202, description = "Accepted"),
        (status = 422, description = "`validation`: malformed e-mail"),
    )
)]
pub(crate) async fn resend_verification(
    State(service): State<IdentityService>,
    ClientIp(ip): ClientIp,
    Json(body): Json<ResendRequest>,
) -> Result<StatusCode, AppError> {
    service.resend_verification(&body.email, ip).await?;
    Ok(StatusCode::ACCEPTED)
}
