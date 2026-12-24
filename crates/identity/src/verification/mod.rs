//! Verified accounts (T-03, WBS-3.1): applications for the blue tick, the admin's decision and
//! revocation, and `is_verified` for the other areas. Owner: @Ysk18.
//!
//! Design: `docs/superpowers/specs/2026-11-16-identity-verified-accounts-design.md`. A user is
//! verified while they have an approved application that is not revoked (V1), so this module
//! owns only `identity.verification_requests`. Routes: `crate::http::verification`.

mod domain;
mod service;
mod store;

pub use domain::{AccountType, ApplicationForm, VerificationStatus};
pub use service::{Application, ApplicationId, LinkCheck, PENDING_PAGE_SIZE, VerificationService};

use kernel::UserId;
use sqlx::PgPool;

/// Whether `user` holds the blue tick now, for identity's own rules: a verified account keeps
/// its username (SR-34, #287).
pub(crate) async fn is_verified(db: &PgPool, user: UserId) -> sqlx::Result<bool> {
    Ok(!store::verified_among(db, &[user]).await?.is_empty())
}
