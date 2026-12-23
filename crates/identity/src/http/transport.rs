//! Where tokens travel (identity auth spec §7.3): the web gets the refresh token in an
//! `HttpOnly` cookie and never sees it; the mobile app (`X-Client: mobile`) gets it in the body.

use axum::{
    Json,
    http::{HeaderMap, HeaderValue, header},
    response::{IntoResponse, Response},
};
use kernel::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{
    IdentityService, IssuedTokens, Me, SessionClient, service::sessions::REFRESH_LIFETIME,
};

/// The web's refresh cookie. `__Host-` makes the browser refuse it from any other host and
/// with a `Domain`, so a sibling host under a shared parent domain (staging's free
/// `*.cloudapp.azure.com` name, which is not on the Public Suffix List) cannot plant or shadow it
/// (SR-51, ADR 0034). The prefix needs `Path=/`; only the refresh, logout and suspension-notice
/// routes read it.
pub(crate) const REFRESH_COOKIE: &str = "__Host-solaris_refresh";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Transport {
    Web,
    Mobile,
}

impl Transport {
    pub(crate) fn of(headers: &HeaderMap) -> Self {
        let mobile = headers
            .get("x-client")
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.trim().eq_ignore_ascii_case("mobile"));
        if mobile { Self::Mobile } else { Self::Web }
    }
}

impl From<Transport> for SessionClient {
    fn from(transport: Transport) -> Self {
        match transport {
            Transport::Web => Self::Web,
            Transport::Mobile => Self::Mobile,
        }
    }
}

/// A login or refresh answer (spec §9.1).
#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct TokenResponse {
    access_token: String,
    /// Always `Bearer`.
    token_type: String,
    /// Seconds until the access token expires (900).
    expires_in: i64,
    /// Only for `X-Client: mobile`; the web gets an `HttpOnly` cookie instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    refresh_token: Option<String>,
    user: Me,
}

/// A Google sign-in answer (spec §8.3): a [`TokenResponse`] plus `created`.
#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct GoogleTokenResponse {
    access_token: String,
    /// Always `Bearer`.
    token_type: String,
    /// Seconds until the access token expires (900).
    expires_in: i64,
    /// Only for `X-Client: mobile`; the web gets an `HttpOnly` cookie instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    refresh_token: Option<String>,
    user: Me,
    /// `true` when this sign-in created the account (with a generated username the client
    /// offers to change).
    created: bool,
}

pub(crate) fn token_response(tokens: IssuedTokens, transport: Transport) -> Response {
    let (body, cookie) = split(tokens, transport);
    with_cookie(Json(body).into_response(), cookie)
}

pub(crate) fn google_token_response(
    tokens: IssuedTokens,
    created: bool,
    transport: Transport,
) -> Response {
    let (body, cookie) = split(tokens, transport);
    let body = GoogleTokenResponse {
        access_token: body.access_token,
        token_type: body.token_type,
        expires_in: body.expires_in,
        refresh_token: body.refresh_token,
        user: body.user,
        created,
    };
    with_cookie(Json(body).into_response(), cookie)
}

/// A [`TokenResponse`] with a new access token for a session that keeps its refresh token (no
/// cookie, no `refresh_token`): a hand-off code redeemed by its own user's browser (SR-09).
pub(crate) fn access_only_response(access_token: String, expires_in: i64, user: Me) -> Response {
    Json(TokenResponse {
        access_token,
        token_type: "Bearer".to_owned(),
        expires_in,
        refresh_token: None,
        user,
    })
    .into_response()
}

/// The JSON part and, for the web, the refresh cookie.
fn split(tokens: IssuedTokens, transport: Transport) -> (TokenResponse, Option<HeaderValue>) {
    let (refresh_token, cookie) = match transport {
        Transport::Mobile => (Some(tokens.refresh_token), None),
        Transport::Web => (None, Some(set_refresh_cookie(&tokens.refresh_token))),
    };
    let body = TokenResponse {
        access_token: tokens.access_token,
        token_type: "Bearer".to_owned(),
        expires_in: tokens.expires_in,
        refresh_token,
        user: tokens.user,
    };
    (body, cookie)
}

fn with_cookie(mut response: Response, cookie: Option<HeaderValue>) -> Response {
    if let Some(cookie) = cookie {
        response.headers_mut().append(header::SET_COOKIE, cookie);
    }
    response
}

/// `HttpOnly; Secure; SameSite=Strict; Path=/; Max-Age=2592000` (30 days).
pub(crate) fn set_refresh_cookie(token: &str) -> HeaderValue {
    let max_age = REFRESH_LIFETIME.whole_seconds();
    HeaderValue::from_str(&format!(
        "{REFRESH_COOKIE}={token}; HttpOnly; Secure; SameSite=Strict; Path=/; Max-Age={max_age}"
    ))
    .expect("base64url tokens are valid header values")
}

/// Expires the refresh cookie, and the cookie of its old name (`solaris_refresh`,
/// `Path=/api/auth`, before ADR 0034), which may still hold a working token.
pub(crate) fn clear_refresh_cookies(response: &mut Response) {
    let headers = response.headers_mut();
    headers.append(
        header::SET_COOKIE,
        HeaderValue::from_static(
            "__Host-solaris_refresh=; HttpOnly; Secure; SameSite=Strict; Path=/; Max-Age=0",
        ),
    );
    headers.append(
        header::SET_COOKIE,
        HeaderValue::from_static(
            "solaris_refresh=; HttpOnly; Secure; SameSite=Strict; Path=/api/auth; Max-Age=0",
        ),
    );
}

/// Body of `refresh` and `logout` for the mobile app.
#[derive(Debug, Deserialize, ToSchema)]
pub(crate) struct RefreshRequest {
    refresh_token: String,
}

/// The refresh token of a `refresh` / `logout` request and the transport to answer with.
///
/// The cookie wins when present; it then requires `Origin` to equal `PUBLIC_BASE_URL`
/// (defence in depth on top of `SameSite=Strict`, SEC-100), else `Unauthorized`. Without the
/// cookie, the token comes from the JSON body (mobile). `Ok(None)`: no token at all.
/// `Origin` must be the site itself (SEC-100): cookie refresh/logout and hand-off redeem.
pub(crate) fn require_site_origin(
    service: &IdentityService,
    headers: &HeaderMap,
) -> Result<(), AppError> {
    let origin = headers
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok());
    if origin == Some(service.config().public_base_url.origin()) {
        Ok(())
    } else {
        Err(AppError::Unauthorized)
    }
}

pub(crate) fn refresh_token_from(
    service: &IdentityService,
    headers: &HeaderMap,
    body: &[u8],
) -> Result<Option<(String, Transport)>, AppError> {
    if let Some(token) = cookie(headers, REFRESH_COOKIE) {
        require_site_origin(service, headers)?;
        return Ok(Some((token, Transport::Web)));
    }
    if body.iter().all(u8::is_ascii_whitespace) {
        return Ok(None);
    }
    let request: RefreshRequest = serde_json::from_slice(body)
        .map_err(|_| AppError::Validation("expected {\"refresh_token\": \"…\"}".to_owned()))?;
    Ok(Some((request.refresh_token, Transport::Mobile)))
}

pub(crate) fn cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(key, value)| *key == name && !value.is_empty())
        .map(|(_, value)| value.to_owned())
}
