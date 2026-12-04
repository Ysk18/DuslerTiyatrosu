//! Accounts, sessions, roles, privacy, blocking, reports, verified accounts and admin.
//!
//! Plan tasks: T-01, T-02, T-03, T-04. See `CLAUDE.md` in this crate for the rules.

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
mod rate_limit;
mod relationships;
mod service;
mod store;
#[cfg(feature = "test-util")]
pub mod testing;
mod tokens;
mod verification;

pub use deletion_steps::{AccountDeletionStep, AfterCommit};
pub use google::{
    GOOGLE_JWKS_URL, GoogleIdentity, GoogleKey, GoogleKeySet, GoogleKeys, GoogleVerifier,
    HttpGoogleKeys,
};
pub use http::{ApiDoc, router, verification::router as verification_router};
pub use operator::{GrantAdmin, Operator};
pub use policy::{AccessPolicy, PrivacyLevel, Scope};
pub use rate_limit::{ClientIp, KeyedLimit, Quota, RateLimiter, Rule, TrustedProxies};
pub use relationships::RelationshipLookup;
pub use service::{
    BLOCKED_PAGE_SIZE, BlockedPage, BlockedUser, DeleteAccountInput, GoogleSignIn,
    GoogleSignInInput, IdentityService, IssuedTokens, LoginInput, Me, PrivacyChange,
    PrivacySettings, RegisterInput, SessionClient, UserRole, WebHandoff, WsTicket,
};
pub use verification::{
    AccountType, Application, ApplicationForm, ApplicationId, LinkCheck, PENDING_PAGE_SIZE,
    VerificationService, VerificationStatus,
};
