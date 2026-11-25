//! Verified accounts (T-03, WBS-3.1): applications for the blue tick, the admin's decision and
//! revocation, and `is_verified` for the other areas. Owner: @Ysk18.
//!
//! Design: `docs/superpowers/specs/2026-11-16-identity-verified-accounts-design.md`. A user is
//! verified while they have an approved application that is not revoked (V1), so this module
//! owns only `identity.verification_requests`. HTTP routes follow when auth-core provides the
//! `Actor` extractor.

mod domain;
mod service;
mod store;

pub use domain::{AccountType, ApplicationForm, VerificationStatus};
pub use service::{Application, ApplicationId, PENDING_PAGE_SIZE, VerificationService};
