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

/// No password (ADR 0027): a body with any other field, such as `password`, is `422`, so no
/// client sends a password where nothing checks it.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct GoogleLinkRequest {
    /// The ID token of the Google account to connect.
    id_token: String,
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
        (status = 409, description = "`conflict`: Google does not vouch for the address (a Google account may sign in with it only through a link made in Account), or the account with this e-mail has another Google account; log in or sign up with the e-mail"),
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
    let transport = Transport::of(&headers);
    let signed_in = service
        .google_sign_in_from(
            transport.into(),
            GoogleSignInInput {
                id_token: body.id_token,
                user_agent: headers
                    .get(header::USER_AGENT)
                    .and_then(|value| value.to_str().ok())
                    .map(str::to_owned),
                ip,
            },
        )
        .await?;
    Ok(google_token_response(
        signed_in.tokens,
        signed_in.created,
        transport,
    ))
}

/// Links a Google account to the caller's account, so it can sign in with Google too. Asks for
/// no password; a new link sends the notice e-mail "Google was connected to your Solaris
/// account" (E-05) to the account's address. Any Google account may be linked; linking the same
/// one again changes nothing and sends nothing.
#[utoipa::path(
    post,
    path = "/api/auth/google/link",
    tag = "auth",
    security(("bearer" = [])),
    request_body = GoogleLinkRequest,
    responses(
        (status = 204, description = "Linked"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`account_suspended`"),
        (status = 404, description = "`not_found`: Google sign-in is not configured"),
        (status = 409, description = "`conflict`: the Google account is linked to another account, or this account has a Google account already (always so without a password)"),
        (status = 422, description = "`validation`: the ID token is missing, invalid or expired, or the body has another field (such as `password`)"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn link_google(
    State(service): State<IdentityService>,
    actor: Actor,
    JsonBody(body): JsonBody<GoogleLinkRequest>,
) -> Result<StatusCode, AppError> {
    service.link_google(&actor, &body.id_token).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Removes the caller's Google account and ends every other session of the account (this one
/// stays). Needs a password, so the user can still log in.
#[utoipa::path(
    delete,
    path = "/api/auth/google/link",
    tag = "auth",
    security(("bearer" = [])),
    responses(
        (status = 204, description = "Unlinked and every other session ended (also when nothing was linked; then no session ends)"),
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
