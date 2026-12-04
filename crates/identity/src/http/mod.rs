//! HTTP routes of the identity area (identity auth spec §9). `services/api` mounts them under
//! `/api`. Handlers only translate HTTP to use cases; every rule lives in the service.

use axum::Router;

use crate::IdentityService;

pub(crate) mod auth;
pub(crate) mod blocks;
pub(crate) mod google;
pub(crate) mod privacy;
pub(crate) mod transport;
pub(crate) mod users;
pub(crate) mod verification;

/// OpenAPI description of the identity routes. List every handler under `paths(...)` and every
/// request/response type under `components(schemas(...))`; `services/api` merges it.
#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        auth::register,
        auth::verify_email,
        auth::resend_verification,
        auth::login,
        auth::refresh,
        auth::logout,
        auth::logout_all,
        auth::ws_ticket,
        auth::web_handoff,
        auth::redeem_web_handoff,
        auth::forgot_password,
        auth::reset_password,
        google::google_sign_in,
        google::link_google,
        google::unlink_google,
        users::me,
        users::change_password,
        users::change_username,
        users::change_country,
        users::delete_account,
        verification::apply,
        verification::my_status,
        verification::pending,
        verification::application,
        verification::approve,
        verification::reject,
        verification::revoke,
        blocks::blocked_users,
        blocks::block,
        blocks::unblock,
        privacy::privacy,
        privacy::change_privacy,
    ),
    components(schemas(
        auth::RegisterRequest,
        auth::VerifyEmailRequest,
        auth::ResendRequest,
        auth::LoginRequest,
        auth::RedeemHandoffRequest,
        auth::ForgotPasswordRequest,
        auth::ResetPasswordRequest,
        crate::WsTicket,
        crate::WebHandoff,
        transport::RefreshRequest,
        transport::TokenResponse,
        transport::GoogleTokenResponse,
        google::GoogleSignInRequest,
        google::GoogleLinkRequest,
        users::ChangePasswordRequest,
        users::ChangeUsernameRequest,
        users::ChangeCountryRequest,
        users::DeleteAccountRequest,
        crate::Me,
        crate::UserRole,
        crate::ApplicationForm,
        crate::AccountType,
        crate::VerificationStatus,
        crate::ApplicationId,
        crate::Application,
        verification::MyApplication,
        verification::MyVerification,
        verification::PendingApplications,
        verification::RejectRequest,
        crate::BlockedPage,
        crate::BlockedUser,
        crate::PrivacySettings,
        crate::PrivacyChange,
        crate::PrivacyLevel,
    ))
)]
pub struct ApiDoc;

/// Routes of the identity area. `services/api` mounts them under `/api`.
pub fn router(service: IdentityService) -> Router {
    Router::new()
        .merge(auth::router())
        .merge(google::router())
        .merge(users::router())
        .merge(blocks::router())
        .merge(privacy::router())
        .with_state(service)
}
