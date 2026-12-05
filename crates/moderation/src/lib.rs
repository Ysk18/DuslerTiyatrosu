//! Content moderation: spam and profanity filter, link checks, moderator queue, removal and
//! suspension decisions.
//!
//! Plan task: T-15. See `CLAUDE.md` in this crate for the rules.

mod counts;
mod domain;
mod http;
pub mod jobs;
mod service;
mod store;

pub use counts::ModerationCounts;
pub use domain::{
    ContentKind, ContentRef, Filter, NewReport, QUEUE_PAGE, QueueFlag, QueueItem, QueueItemDetail,
    QueuePage, QueueQuery, QueueReport, REPORT_COMMENT_MAX, REPORTS_PER_HOUR, Reason, ReportReason,
    Verdict, WordAction,
};
pub use http::{ApiDoc, router};
pub use service::{ContentSnapshot, ContentSource, ModerationService};
