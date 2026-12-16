//! Content moderation: spam and profanity filter, link checks, moderator queue, removal and
//! suspension decisions.
//!
//! Plan task: T-15. See `CLAUDE.md` in this crate for the rules.

// The queue rows' links (BG-STAFF-06) read their contexts with `futures::stream`; until that
// lands this keeps the contract stage's dependency counted as used.
use futures as _;

mod counts;
mod domain;
mod http;
pub mod jobs;
mod service;
mod store;

pub use counts::ModerationCounts;
pub use domain::{
    BlockedDomain, BlockedDomainList, ENTRY_MAX_CHARS, ENTRY_MAX_WORDS, LIST_MAX_ENTRIES,
    ModerationSettings, NewBlockedDomain, NewWord, SettingsChange, WordChange, WordEntry, WordList,
    WordListPage, WordListQuery,
};
pub use domain::{
    ContentKind, ContentRef, DECISION_DETAILS_MAX, Decision, DecisionAction, DecisionEntry,
    DecisionInput, DecisionPage, Filter, HISTORY_PAGE, HistoryQuery, ItemHistory, MyReport,
    MyReportPage, NewReport, QUEUE_PAGE, QUEUE_SUSPENSION_MAX_DAYS, QueueFlag, QueueItem,
    QueueItemDetail, QueuePage, QueueQuery, QueueReport, QueueSource, QueueSpoilerMark,
    REPORT_COMMENT_MAX, REPORTS_PER_HOUR, Reason, ReportReason, ReportStatus, SPOILER_ITEM_TEXT,
    SpoilerMark, Verdict, WordAction,
};
pub use domain::{
    ContextMessage, ContextRoomKind, ContextRoomView, ItemContext, ModeratedUser, ReviewContext,
};
pub use http::{ApiDoc, router};
pub use service::{
    ContentContext, ContentSnapshot, ContentSource, ContextItem, ContextReview, ContextRoom,
    ModerationService,
};
