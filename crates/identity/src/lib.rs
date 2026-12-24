//! Accounts, sessions, roles, privacy, blocking, reports, verified accounts and admin.
//!
//! Plan tasks: T-01, T-02, T-03, T-04. See `CLAUDE.md` in this crate for the rules.

mod admin;
pub mod config;
mod deletion_steps;
mod domain;
mod google;
mod http;
pub mod jobs;
pub mod mail;
mod operator;
mod password;
mod policy;
mod profile_cards;
mod rate_limit;
mod relationships;
mod service;
mod stats;
mod store;
#[cfg(feature = "test-util")]
pub mod testing;
mod tokens;
mod tombstone;
mod verification;

pub use admin::{
    ActiveSuspension, AdminService, AdminUser, AdminUserDetail, Decider, HISTORY_PAGE_SIZE,
    HistoryEntry, HistoryKind, HistoryPage, PlatformStatistics, RegisteredSort, RoleChange,
    SuspensionOrigin, SuspensionSummary, USERS_PER_PAGE, UserPage, UserQuery, UserStatus,
    UserVerification,
};
pub use deletion_steps::{AccountDeletionStep, AfterCommit};
pub use google::{
    GOOGLE_JWKS_URL, GoogleIdentity, GoogleKey, GoogleKeySet, GoogleKeys, GoogleVerifier,
    HttpGoogleKeys,
};
pub use http::{ApiDoc, admin_router, router, verification::router as verification_router};
pub use operator::{DemoPasswords, GrantAdmin, Operator};
pub use policy::{AccessPolicy, PrivacyLevel, Scope};
pub use profile_cards::{ProfileCard, ProfileCards};
pub use rate_limit::{
    ClientIp, KeyedLimit, Quota, RateLimiter, Rule, TrustedProxies, ip_limit_key,
};
pub use relationships::RelationshipLookup;
pub use service::{
    BLOCKED_PAGE_SIZE, BlockedPage, BlockedUser, Country, DeleteAccountInput, GoogleSignIn,
    GoogleSignInInput, HandoffRedeemed, IdentityService, IssuedTokens, LoginInput, Me,
    PasswordStrength, PasswordStrengthInput, PreviewViewer, PrivacyChange, PrivacyPreview,
    PrivacySettings, RegisterInput, SessionClient, StaffUserCard, SuspensionNotice,
    SuspensionProof, UserRole, UsernameAvailability, UsernameProblem, WebHandoff, WsTicket,
};
pub use service::{Confirmation, VerifyEmailInput, VerifyLink};
pub use stats::{PlatformCount, StatsSource};
pub use verification::{
    AccountType, Application, ApplicationForm, ApplicationId, LinkCheck, PENDING_PAGE_SIZE,
    VerificationService, VerificationStatus,
};
