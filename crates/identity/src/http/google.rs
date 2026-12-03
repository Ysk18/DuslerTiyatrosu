//! `/api/auth/google*`: Google sign-in, link and unlink (identity auth spec §8.3, §9.2).

use axum::{
    Router,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::Response,
    routing::post,
};
use kernel::{Actor, AppError, JsonBody};
use serde::Deserialize;
use utoipa::ToSchema;

use super::transport::{GoogleTokenResponse, Transport, google_token_response};
use crate::{ClientIp, GoogleSignInInput, IdentityService};

pub(crate) fn router() -> Router<IdentityService> {
    Router::new()
        .route("/auth/google", post(google_sign_in))
        .route("/auth/google/link", post(link_google).delete(unlink_google))
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct GoogleSignInRequest {
    /// The ID token from Google Identity Services (web) or `google_sign_in` (app).
    id_token: String,
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct GoogleLinkRequest {
    /// The ID token of the Google account to connect.
    id_token: String,
    /// The account's current password: a session alone cannot add a way to sign in.
    password: String,
}

/// Signs in or signs up with Google. A known Google account logs into its account; the e-mail
/// of a verified account links to it; otherwise a verified account without a password is
/// created (`created: true`, with a generated username). Like login, the web gets the refresh
/// token as a cookie and `X-Client: mobile` gets it in the body.
#[utoipa::path(
    post,
    path = "/api/auth/google",
    tag = "auth",
    request_body = GoogleSignInRequest,
    params(("x-client" = Option<String>, Header, description = "`mobile` for the app")),
    responses(
        (status = 200, description = "Signed in", body = GoogleTokenResponse),
        (status = 401, description = "`unauthorized`: the ID token is invalid or expired"),
        (status = 403, description = "`account_suspended`"),
        (status = 404, description = "`not_found`: Google sign-in is not configured"),
        (status = 409, description = "`conflict`: an account with this e-mail exists and cannot be linked automatically (it has another Google account, or Google does not vouch for the address); log in with the e-mail"),
        (status = 422, description = "`validation`: no ID token"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn google_sign_in(
    State(service): State<IdentityService>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    JsonBody(body): JsonBody<GoogleSignInRequest>,
) -> Result<Response, AppError> {
    let signed_in = service
        .google_sign_in(GoogleSignInInput {
            id_token: body.id_token,
            user_agent: headers
                .get(header::USER_AGENT)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned),
            ip,
        })
        .await?;
    Ok(google_token_response(
        signed_in.tokens,
        signed_in.created,
        Transport::of(&headers),
    ))
}

/// Links a Google account to the caller's account, so it can sign in with Google too. Needs the
/// account's password. Any Google account may be linked; linking the same one again changes
/// nothing.
#[utoipa::path(
    post,
    path = "/api/auth/google/link",
    tag = "auth",
    security(("bearer" = [])),
    request_body = GoogleLinkRequest,
    responses(
        (status = 204, description = "Linked"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: the password is wrong; `account_suspended`"),
        (status = 404, description = "`not_found`: Google sign-in is not configured"),
        (status = 409, description = "`conflict`: the Google account is linked to another account, or this account has a Google account already (always so without a password)"),
        (status = 422, description = "`validation`: the ID token or the password is missing, or the ID token is invalid or expired"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn link_google(
    State(service): State<IdentityService>,
    actor: Actor,
    JsonBody(body): JsonBody<GoogleLinkRequest>,
) -> Result<StatusCode, AppError> {
    service
        .link_google(&actor, &body.id_token, &body.password)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Removes the caller's Google account. Needs a password, so the user can still log in.
#[utoipa::path(
    delete,
    path = "/api/auth/google/link",
    tag = "auth",
    security(("bearer" = [])),
    responses(
        (status = 204, description = "Unlinked (also when nothing was linked)"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`account_suspended`"),
        (status = 409, description = "`conflict`: no password set"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn unlink_google(
    State(service): State<IdentityService>,
    actor: Actor,
) -> Result<StatusCode, AppError> {
    service.unlink_google(&actor).await?;
    Ok(StatusCode::NO_CONTENT)
}
