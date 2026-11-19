//! Accounts, sessions, roles, privacy, blocking, reports, verified accounts and admin.
//!
//! Plan tasks: T-01, T-02, T-03, T-04. See `CLAUDE.md` in this crate for the rules.

mod domain;
mod http;
pub mod mail;
mod relationships;
mod service;
mod store;

pub use http::{ApiDoc, router};
pub use relationships::RelationshipLookup;
pub use service::IdentityService;
