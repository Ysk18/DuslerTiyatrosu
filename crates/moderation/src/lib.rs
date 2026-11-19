//! Content moderation: spam and profanity filter, link checks, moderator queue, removal and
//! suspension decisions.
//!
//! Plan task: T-15. See `CLAUDE.md` in this crate for the rules.

mod domain;
mod http;
mod service;
mod store;

pub use domain::{
    ContentKind, ContentRef, Filter, NewReport, REPORT_COMMENT_MAX, Reason, ReportReason, Verdict,
    WordAction,
};
pub use http::{ApiDoc, router};
pub use service::{ContentSnapshot, ContentSource, ModerationService};
