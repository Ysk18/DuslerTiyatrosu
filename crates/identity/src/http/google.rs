//! `/api/auth/google*`: Google sign-in, link and unlink (identity auth spec §8.3, §9.2).

use axum::{
    Router,
    extract::State,
    http::{HeaderMap, header},
    response::Response,
    routing::post,
};
use kernel::{AppError, JsonBody};
use serde::Deserialize;
use utoipa::ToSchema;

use super::transport::{GoogleTokenResponse, Transport, google_token_response};
use crate::{ClientIp, GoogleSignInInput, IdentityService};

pub(crate) fn router() -> Router<IdentityService> {
    Router::new().route("/auth/google", post(google_sign_in))
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct GoogleSignInRequest {
    /// The ID token from Google Identity Services (web) or `google_sign_in` (app).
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
        (status = 409, description = "`conflict`: the account with this e-mail is linked to another Google account"),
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
