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
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::transport::{
    REFRESH_COOKIE, RefreshRequest, TokenResponse, Transport, access_only_response,
    clear_refresh_cookies, cookie, refresh_token_from, require_site_origin, token_response,
};
use crate::{
    ClientIp, HandoffRedeemed, IdentityService, LoginInput, PasswordStrength,
    PasswordStrengthInput, RegisterInput, SuspensionNotice, SuspensionProof, VerifyEmailInput,
    WebHandoff, WsTicket,
};

pub(crate) fn router() -> Router<IdentityService> {
    Router::new()
        .route("/auth/register", post(register))
        .route("/auth/verify-email", post(verify_email))
        .route("/auth/verify-email/check", post(check_verify_link))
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
        .route("/auth/password/reset/check", post(check_reset_link))
        .route("/auth/password-strength", post(password_strength))
        .route("/auth/suspension", post(suspension_notice))
}

fn user_agent(headers: &HeaderMap) -> Option<String> {
    headers
        .get(header::USER_AGENT)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

fn no_content_clearing_cookie() -> Response {
    let mut response = StatusCode::NO_CONTENT.into_response();
    clear_refresh_cookies(&mut response);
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
    /// The account's password, as set at registration (ADR 0037).
    password: String,
}

/// Verifies the e-mail address with the token from the link and the account's password, so
/// whoever verifies holds both the mailbox and the credential (ADR 0037). Opening the link does
/// nothing by itself: the page asks for the password first.
#[utoipa::path(
    post,
    path = "/api/auth/verify-email",
    tag = "auth",
    request_body = VerifyEmailRequest,
    responses(
        (status = 204, description = "Verified; the user can log in"),
        (status = 401, description = "`unauthorized`: wrong password; the link stays usable"),
        (status = 422, description = "`validation`: invalid, used or expired link, or no password"),
        (status = 429, description = "`rate_limited`, with `Retry-After` (login's limits: 30 failures a minute per IP, 5 wrong passwords per e-mail and address in 15 minutes, 50 an hour per e-mail)"),
    )
)]
pub(crate) async fn verify_email(
    State(service): State<IdentityService>,
    ClientIp(ip): ClientIp,
    JsonBody(body): JsonBody<VerifyEmailRequest>,
) -> Result<StatusCode, AppError> {
    service
        .verify_email(VerifyEmailInput {
            token: body.token,
            password: body.password,
            ip,
        })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct VerifyCheckRequest {
    /// The token from the link's fragment (`#token=…`).
    token: String,
}

/// The account a verification link is for (W-AUTH-07 shows it before asking for the password).
#[derive(Serialize, ToSchema)]
pub(crate) struct VerifyCheckResponse {
    username: String,
    /// When the account was created (RFC 3339).
    #[serde(with = "time::serde::rfc3339")]
    #[schema(value_type = String, format = DateTime)]
    created_at: time::OffsetDateTime,
}

/// Whose account a verification link verifies: the username and when it was created, nothing
/// else. The token travels in the body, never in the URL; the link is not used up and nothing is
/// verified (ADR 0037).
#[utoipa::path(
    post,
    path = "/api/auth/verify-email/check",
    tag = "auth",
    request_body = VerifyCheckRequest,
    responses(
        (status = 200, description = "The link is valid now", body = VerifyCheckResponse),
        (status = 422, description = "`validation`: invalid, used or expired link"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn check_verify_link(
    State(service): State<IdentityService>,
    ClientIp(ip): ClientIp,
    JsonBody(body): JsonBody<VerifyCheckRequest>,
) -> Result<Json<VerifyCheckResponse>, AppError> {
    let link = service.check_verify_link(&body.token, ip).await?;
    Ok(Json(VerifyCheckResponse {
        username: link.username,
        created_at: link.created_at,
    }))
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct ResendRequest {
    email: String,
}

/// Sends a new verification link if the account exists and is not verified. `202`, also over
/// the e-mail's limit (nothing is sent then); `429` over the address's limit.
#[utoipa::path(
    post,
    path = "/api/auth/verify-email/resend",
    tag = "auth",
    request_body = ResendRequest,
    responses(
        (status = 202, description = "Accepted"),
        (status = 422, description = "`validation`: malformed e-mail"),
        (status = 429, description = "`rate_limited`: over the address's budget, with `Retry-After`; the e-mail's budget is silent (`202`)"),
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
/// `Origin` to be this site. A browser that is logged in sends its bearer: a code of another user
/// is then `401` and the browser keeps its session; a code of the same user starts no second
/// session and answers a new access token for the bearer's own session, without a cookie (SR-09).
#[utoipa::path(
    post,
    path = "/api/auth/web-handoff/redeem",
    tag = "auth",
    request_body = RedeemHandoffRequest,
    responses(
        (status = 200, description = "Logged in on the web (cookie); with the bearer of the code's user, that session stays and only a new access token comes back (no cookie)", body = TokenResponse),
        (status = 401, description = "`unauthorized`: unknown, used or expired code, a code of another user than the bearer's, an invalid bearer, or foreign `Origin`"),
        (status = 403, description = "`account_suspended`"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn redeem_web_handoff(
    State(service): State<IdentityService>,
    ClientIp(ip): ClientIp,
    caller: Option<Actor>,
    headers: HeaderMap,
    JsonBody(body): JsonBody<RedeemHandoffRequest>,
) -> Result<Response, AppError> {
    require_site_origin(&service, &headers)?;
    match service
        .redeem_web_handoff_as(
            caller.as_ref(),
            &body.code,
            user_agent(&headers).as_deref(),
            ip,
        )
        .await?
    {
        HandoffRedeemed::Started(tokens) => Ok(token_response(*tokens, Transport::Web)),
        HandoffRedeemed::Kept {
            access_token,
            expires_in,
            user,
        } => Ok(access_only_response(access_token, expires_in, *user)),
    }
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct ForgotPasswordRequest {
    email: String,
}

/// E-mails a 30-minute reset link if the account exists (also to a Google-only account, to set
/// its first password). `202`, also over the e-mail's limit (nothing is sent then); `429` over
/// the address's limit.
#[utoipa::path(
    post,
    path = "/api/auth/password/forgot",
    tag = "auth",
    request_body = ForgotPasswordRequest,
    responses(
        (status = 202, description = "Accepted; check the inbox"),
        (status = 422, description = "`validation`: malformed e-mail"),
        (status = 429, description = "`rate_limited`: over the address's budget, with `Retry-After`; the e-mail's budget is silent (`202`)"),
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

#[derive(Deserialize, ToSchema)]
pub(crate) struct ResetCheckRequest {
    /// The token from the link's fragment (`#token=…`).
    token: String,
}

/// Whether a reset link can still be used, before the form is filled (W-AUTH-08; BG-ID-03). The
/// token travels in the body, never in the URL; it is not used up or extended.
#[utoipa::path(
    post,
    path = "/api/auth/password/reset/check",
    tag = "auth",
    request_body = ResetCheckRequest,
    responses(
        (status = 204, description = "The link is valid now"),
        (status = 422, description = "`validation`: invalid, used or expired link"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn check_reset_link(
    State(service): State<IdentityService>,
    ClientIp(ip): ClientIp,
    JsonBody(body): JsonBody<ResetCheckRequest>,
) -> Result<StatusCode, AppError> {
    service.check_reset_link(&body.token, ip).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct PasswordStrengthRequest {
    password: String,
    /// The e-mail being registered (or the account's own); used only as a zxcvbn hint.
    email: Option<String>,
    /// The username being registered (or the account's own); a zxcvbn hint only.
    username: Option<String>,
}

/// How strong a password is, judged exactly as register, reset and change judge it (W-AUTH-03,
/// W-AUTH-08, W-ACCOUNT-01; BG-ID-02). Nothing is stored; the body is never logged.
#[utoipa::path(
    post,
    path = "/api/auth/password-strength",
    tag = "auth",
    request_body = PasswordStrengthRequest,
    responses(
        (status = 200, description = "The score and whether it would be accepted", body = PasswordStrength),
        (status = 422, description = "`validation`: e-mail over 254 or username over 30 characters"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn password_strength(
    State(service): State<IdentityService>,
    ClientIp(ip): ClientIp,
    JsonBody(body): JsonBody<PasswordStrengthRequest>,
) -> Result<Json<PasswordStrength>, AppError> {
    Ok(Json(
        service
            .password_strength(
                PasswordStrengthInput {
                    password: body.password,
                    email: body.email,
                    username: body.username,
                },
                ip,
            )
            .await?,
    ))
}

/// Exactly one proof. The web sends no body: its refresh cookie is the proof (with `Origin`).
#[derive(Deserialize, ToSchema)]
pub(crate) struct SuspensionProofRequest {
    /// The app's refresh token (`X-Client: mobile` sessions).
    refresh_token: Option<String>,
    /// After a login answered `account_suspended`: the same e-mail and password.
    email: Option<String>,
    password: Option<String>,
    /// After a Google sign-in answered `account_suspended`: the same ID token.
    google_id_token: Option<String>,
}

impl SuspensionProofRequest {
    /// The one proof of the body; `Validation` for none or more than one kind.
    fn into_proof(self) -> Result<SuspensionProof, AppError> {
        let one_proof = || AppError::Validation("send exactly one proof of who you are".to_owned());
        match (
            self.refresh_token,
            self.email,
            self.password,
            self.google_id_token,
        ) {
            (Some(token), None, None, None) => Ok(SuspensionProof::RefreshToken(token)),
            (None, Some(email), Some(password), None) => {
                Ok(SuspensionProof::Password { email, password })
            }
            (None, None, None, Some(token)) => Ok(SuspensionProof::Google(token)),
            _ => Err(one_proof()),
        }
    }
}

/// The reason and the end of the caller's suspension, after any `account_suspended` answer
/// (W-AUTH-09, M-AUTH-08; BG-ID-04). No bearer: the web's refresh cookie (with `Origin`), the
/// app's refresh token, or the e-mail and password or Google ID token just used to sign in is the
/// proof. Never issues tokens or touches a session; the body is never logged.
#[utoipa::path(
    post,
    path = "/api/auth/suspension",
    tag = "auth",
    request_body(content = Option<SuspensionProofRequest>, description = "None from the web (the cookie is the proof); exactly one proof otherwise"),
    responses(
        (status = 200, description = "The active suspension", body = SuspensionNotice),
        (status = 401, description = "`unauthorized`: the proof fails (also a cookie with a foreign `Origin`)"),
        (status = 404, description = "`not_found`: the account is not suspended now"),
        (status = 422, description = "`validation`: no proof, or more than one kind"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn suspension_notice(
    State(service): State<IdentityService>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<SuspensionNotice>, AppError> {
    let proof = if let Some(token) = cookie(&headers, REFRESH_COOKIE) {
        require_site_origin(&service, &headers)?;
        SuspensionProof::RefreshToken(token)
    } else {
        let request: SuspensionProofRequest = serde_json::from_slice(&body).map_err(|_| {
            AppError::Validation("send exactly one proof of who you are".to_owned())
        })?;
        request.into_proof()?
    };
    Ok(Json(service.suspension_notice(proof, ip).await?))
}
