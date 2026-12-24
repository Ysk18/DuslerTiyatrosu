//! HTTP routes of the identity area (identity auth spec §9). `services/api` mounts them under
//! `/api`. Handlers only translate HTTP to use cases; every rule lives in the service.

use axum::Router;

pub use admin::admin_router;

use crate::IdentityService;

pub(crate) mod admin;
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
        auth::check_verify_link,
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
        auth::check_reset_link,
        auth::password_strength,
        auth::suspension_notice,
        google::google_sign_in,
        google::link_google,
        google::unlink_google,
        users::me,
        users::change_password,
        users::change_username,
        users::change_country,
        users::delete_account,
        users::username_available,
        users::countries,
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
        privacy::privacy_preview,
        admin::statistics,
        admin::users,
        admin::user,
        admin::history,
        admin::change_role,
        admin::suspend,
        admin::lift_suspension,
    ),
    components(schemas(
        auth::RegisterRequest,
        auth::VerifyEmailRequest,
        auth::VerifyCheckRequest,
        auth::VerifyCheckResponse,
        auth::ResendRequest,
        auth::LoginRequest,
        auth::RedeemHandoffRequest,
        auth::ForgotPasswordRequest,
        auth::ResetPasswordRequest,
        auth::ResetCheckRequest,
        auth::PasswordStrengthRequest,
        auth::SuspensionProofRequest,
        crate::PasswordStrength,
        crate::SuspensionNotice,
        crate::UsernameAvailability,
        crate::UsernameProblem,
        crate::Country,
        crate::PreviewViewer,
        crate::PrivacyPreview,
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
        verification::RevokeRequest,
        crate::BlockedPage,
        crate::BlockedUser,
        crate::PrivacySettings,
        crate::PrivacyChange,
        crate::PrivacyLevel,
        admin::ChangeRoleRequest,
        admin::SuspendRequest,
        admin::LiftSuspensionRequest,
        crate::UserPage,
        crate::AdminUser,
        crate::AdminUserDetail,
        crate::UserVerification,
        crate::ActiveSuspension,
        crate::SuspensionSummary,
        crate::SuspensionOrigin,
        crate::Decider,
        crate::UserStatus,
        crate::RegisteredSort,
        crate::HistoryPage,
        crate::HistoryEntry,
        crate::HistoryKind,
        crate::PlatformStatistics,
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
