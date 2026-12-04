//! `/api/auth/*`: accounts and sessions.

use axum::{
    Json, Router,
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::post,
};
use kernel::{Actor, AppError, JsonBody};
use serde::Deserialize;
use utoipa::ToSchema;

use super::transport::{
    RefreshRequest, TokenResponse, Transport, clear_refresh_cookie, refresh_token_from,
    require_site_origin, token_response,
};
use crate::{ClientIp, IdentityService, LoginInput, RegisterInput, WebHandoff, WsTicket};

pub(crate) fn router() -> Router<IdentityService> {
    Router::new()
        .route("/auth/register", post(register))
        .route("/auth/verify-email", post(verify_email))
        .route("/auth/verify-email/resend", post(resend_verification))
        .route("/auth/login", post(login))
        .route("/auth/refresh", post(refresh))
        .route("/auth/logout", post(logout))
        .route("/auth/logout-all", post(logout_all))
        .route("/auth/ws-ticket", post(ws_ticket))
        .route("/auth/web-handoff", post(web_handoff))
        .route("/auth/web-handoff/redeem", post(redeem_web_handoff))
        .route("/auth/password/forgot", post(forgot_password))
        .route("/auth/password/reset", post(reset_password))
}

fn user_agent(headers: &HeaderMap) -> Option<String> {
    headers
        .get(header::USER_AGENT)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

fn no_content_clearing_cookie() -> Response {
    let mut response = StatusCode::NO_CONTENT.into_response();
    response
        .headers_mut()
        .append(header::SET_COOKIE, clear_refresh_cookie());
    response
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
    JsonBody(body): JsonBody<RegisterRequest>,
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
    JsonBody(body): JsonBody<VerifyEmailRequest>,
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
    JsonBody(body): JsonBody<ResendRequest>,
) -> Result<StatusCode, AppError> {
    service.resend_verification(&body.email, ip).await?;
    Ok(StatusCode::ACCEPTED)
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct LoginRequest {
    email: String,
    password: String,
}

/// Logs in with e-mail and password. The web gets the refresh token as an `HttpOnly` cookie;
/// send `X-Client: mobile` to get it in the body instead.
#[utoipa::path(
    post,
    path = "/api/auth/login",
    tag = "auth",
    request_body = LoginRequest,
    params(("x-client" = Option<String>, Header, description = "`mobile` for the app")),
    responses(
        (status = 200, description = "Logged in", body = TokenResponse),
        (status = 401, description = "`unauthorized`: e-mail or password is incorrect"),
        (status = 403, description = "`email_not_verified` or `account_suspended`"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn login(
    State(service): State<IdentityService>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    JsonBody(body): JsonBody<LoginRequest>,
) -> Result<Response, AppError> {
    let transport = Transport::of(&headers);
    let tokens = service
        .login_from(
            transport.into(),
            LoginInput {
                email: body.email,
                password: body.password,
                user_agent: user_agent(&headers),
                ip,
            },
        )
        .await?;
    Ok(token_response(tokens, transport))
}

/// Rotates the refresh token: the web sends the cookie and no body (with `Origin`), the app
/// sends `{refresh_token}`. A reused token ends the session.
#[utoipa::path(
    post,
    path = "/api/auth/refresh",
    tag = "auth",
    request_body(content = Option<RefreshRequest>, description = "Mobile only; the web sends no body"),
    responses(
        (status = 200, description = "New tokens", body = TokenResponse),
        (status = 401, description = "`unauthorized`: missing, invalid, expired or reused token"),
        (status = 403, description = "`account_suspended`"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn refresh(
    State(service): State<IdentityService>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AppError> {
    let (token, transport) =
        refresh_token_from(&service, &headers, &body)?.ok_or(AppError::Unauthorized)?;
    let tokens = service.refresh(&token, ip).await?;
    Ok(token_response(tokens, transport))
}

/// Ends the current session and clears the cookie. `204` even without a valid token.
#[utoipa::path(
    post,
    path = "/api/auth/logout",
    tag = "auth",
    request_body(content = Option<RefreshRequest>, description = "Mobile only; the web sends no body"),
    responses(
        (status = 204, description = "Logged out"),
        (status = 401, description = "`unauthorized`: the cookie came with a foreign `Origin`"),
    )
)]
pub(crate) async fn logout(
    State(service): State<IdentityService>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AppError> {
    let token = refresh_token_from(&service, &headers, &body)?;
    service
        .logout(token.as_ref().map(|(token, _)| token.as_str()))
        .await?;
    Ok(no_content_clearing_cookie())
}

/// Ends every session of the caller ("log out of all devices").
#[utoipa::path(
    post,
    path = "/api/auth/logout-all",
    tag = "auth",
    security(("bearer" = [])),
    responses(
        (status = 204, description = "All sessions ended"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`account_suspended`"),
    )
)]
pub(crate) async fn logout_all(
    State(service): State<IdentityService>,
    actor: Actor,
) -> Result<Response, AppError> {
    service.logout_all(&actor).await?;
    Ok(no_content_clearing_cookie())
}

/// A single-use, 30-second ticket for `GET /ws?ticket=…` (the access token never goes into a
/// URL).
#[utoipa::path(
    post,
    path = "/api/auth/ws-ticket",
    tag = "auth",
    security(("bearer" = [])),
    responses(
        (status = 200, description = "Ticket", body = WsTicket),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`account_suspended`"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn ws_ticket(
    State(service): State<IdentityService>,
    actor: Actor,
) -> Result<Json<WsTicket>, AppError> {
    Ok(Json(service.issue_ws_ticket(&actor)?))
}

/// A single-use, 60-second code with which the browser opens a web-only page logged in
/// (`/stats#code=…`, FR-01.20).
#[utoipa::path(
    post,
    path = "/api/auth/web-handoff",
    tag = "auth",
    security(("bearer" = [])),
    responses(
        (status = 200, description = "Code", body = WebHandoff),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: only a session the app made (`X-Client: mobile` at login) issues codes"),
        (status = 403, description = "`account_suspended`"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn web_handoff(
    State(service): State<IdentityService>,
    actor: Actor,
) -> Result<Json<WebHandoff>, AppError> {
    Ok(Json(service.issue_web_handoff(&actor).await?))
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct RedeemHandoffRequest {
    /// The code from the page's fragment (`#code=…`).
    code: String,
}

/// The web page exchanges a hand-off code for its own session (refresh cookie). Requires
/// `Origin` to be this site.
#[utoipa::path(
    post,
    path = "/api/auth/web-handoff/redeem",
    tag = "auth",
    request_body = RedeemHandoffRequest,
    responses(
        (status = 200, description = "Logged in on the web", body = TokenResponse),
        (status = 401, description = "`unauthorized`: unknown, used or expired code, or foreign `Origin`"),
        (status = 403, description = "`account_suspended`"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn redeem_web_handoff(
    State(service): State<IdentityService>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    JsonBody(body): JsonBody<RedeemHandoffRequest>,
) -> Result<Response, AppError> {
    require_site_origin(&service, &headers)?;
    let tokens = service
        .redeem_web_handoff(&body.code, user_agent(&headers).as_deref(), ip)
        .await?;
    Ok(token_response(tokens, Transport::Web))
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct ForgotPasswordRequest {
    email: String,
}

/// E-mails a 30-minute reset link if the account exists (also to a Google-only account, to set
/// its first password). Always `202`, also over the limit (nothing is sent then).
#[utoipa::path(
    post,
    path = "/api/auth/password/forgot",
    tag = "auth",
    request_body = ForgotPasswordRequest,
    responses(
        (status = 202, description = "Accepted; check the inbox"),
        (status = 422, description = "`validation`: malformed e-mail"),
    )
)]
pub(crate) async fn forgot_password(
    State(service): State<IdentityService>,
    ClientIp(ip): ClientIp,
    JsonBody(body): JsonBody<ForgotPasswordRequest>,
) -> Result<StatusCode, AppError> {
    service.forgot_password(&body.email, ip).await?;
    Ok(StatusCode::ACCEPTED)
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct ResetPasswordRequest {
    /// The token from the link's fragment (`#token=…`).
    token: String,
    new_password: String,
}

/// Sets a new password with the token from the reset link and ends every session; the user then
/// logs in.
#[utoipa::path(
    post,
    path = "/api/auth/password/reset",
    tag = "auth",
    request_body = ResetPasswordRequest,
    responses(
        (status = 204, description = "Password set; every session ended"),
        (status = 422, description = "`validation`: invalid, used or expired link, or weak password"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn reset_password(
    State(service): State<IdentityService>,
    ClientIp(ip): ClientIp,
    JsonBody(body): JsonBody<ResetPasswordRequest>,
) -> Result<StatusCode, AppError> {
    service
        .reset_password(&body.token, body.new_password, ip)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
