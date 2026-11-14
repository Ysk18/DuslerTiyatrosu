use std::{
    collections::HashMap,
    sync::{Arc, PoisonError, RwLock},
};

use async_trait::async_trait;
use kernel::{Actor, AppError, UserId};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::{
    ContentKind, ContentRef, Filter, NewReport, REPORT_COMMENT_MAX, Reason, Verdict,
};

/// The author and text of a content item, as its owner area returns it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentSnapshot {
    pub author: UserId,
    pub text: String,
}

/// Implemented by each area that owns reportable content, for its kinds (K5 of the moderation
/// contract). `moderation` cannot read other schemas, so it asks the owner through this trait.
/// `services/api` registers each implementation with [`ModerationService::set_source`].
#[async_trait]
pub trait ContentSource: Send + Sync {
    /// The author and the current text of the item, as `viewer` may see it.
    /// `NotFound` if it does not exist or `viewer` may not see it (blocked, private, removed).
    async fn snapshot(&self, viewer: &Actor, id: Uuid) -> Result<ContentSnapshot, AppError>;

    /// Hides the item from everyone except Moderators and Admins (FR-15.6). A Movie Night or Film
    /// Event is cancelled, which notifies its participants as a normal cancellation does.
    /// Calling it twice, or for an id that no longer exists, is `Ok`.
    async fn remove(&self, id: Uuid) -> Result<(), AppError>;
}

type Sources = HashMap<ContentKind, Arc<dyn ContentSource>>;

/// Use cases of the moderation area. Other crates reach moderation data only through this type.
#[derive(Clone)]
pub struct ModerationService {
    #[expect(dead_code, reason = "read by the moderation backend (WBS-15.1)")]
    db: PgPool,
    /// Word lists, blocked domains and mode, kept in memory (NFR-31).
    filter: Arc<RwLock<Filter>>,
    /// Bound after the owner areas are built, in `services/api/src/state.rs`.
    sources: Arc<RwLock<Sources>>,
}

impl ModerationService {
    pub fn new(db: PgPool) -> Self {
        Self {
            db,
            filter: Arc::default(),
            sources: Arc::default(),
        }
    }

    /// Checks `text` written by `author` for `target` before the caller stores it.
    ///
    /// - allow: `Ok(())`.
    /// - flag: `Ok(())`. The text is stored by the caller and added to the moderator queue.
    /// - block: `Err(AppError::Validation(reason))`. The caller stores nothing.
    ///
    /// Create the content's id before calling, so that a flag can point at it. For an edit, pass
    /// the existing id. Words, spam patterns and links are all checked here.
    pub async fn screen(
        &self,
        author: UserId,
        target: ContentRef,
        text: &str,
    ) -> Result<(), AppError> {
        let verdict = self.with_filter(|filter| filter.check(text));
        match verdict {
            Verdict::Allow => Ok(()),
            Verdict::Flag(reasons) => {
                // Contract stage: the moderation backend stores the flag and a copy of the text.
                tracing::info!(%author, ?target, ?reasons, "content flagged");
                Ok(())
            }
            Verdict::Block(reason) => Err(blocked(reason)),
        }
    }

    /// The link rule alone, for URL fields such as a Film Event's festival and ticket links
    /// (FR-14.1, FR-15.3): only `https://`, and the domain is not on the blocked list.
    pub fn check_link(&self, url: &str) -> Result<(), AppError> {
        self.with_filter(|filter| filter.check_link(url))
            .map_err(blocked)
    }

    /// `reporter` reports `input.target` (FR-02.8). The report joins the target's queue item.
    ///
    /// - `NotFound`: the target does not exist or `reporter` cannot see it.
    /// - `Validation`: reporting one's own content, a comment over 500 characters, or a comment
    ///   with a link that breaks the link rule (FR-15.3). Words in a comment are not filtered,
    ///   because a report often has to quote them; staff see the comment as plain text.
    /// - Reporting the same target twice is `Ok` and counts once.
    pub async fn report(&self, reporter: &Actor, input: NewReport) -> Result<(), AppError> {
        let comment_len = input.comment.as_deref().map_or(0, |c| c.chars().count());
        if comment_len > REPORT_COMMENT_MAX {
            return Err(AppError::Validation(format!(
                "The comment can be at most {REPORT_COMMENT_MAX} characters."
            )));
        }
        if let Some(comment) = input.comment.as_deref() {
            self.with_filter(|filter| filter.check_links(comment))
                .map_err(blocked)?;
        }

        let snapshot = self
            .source(input.target.kind)?
            .snapshot(reporter, input.target.id)
            .await?;
        if snapshot.author == reporter.id {
            return Err(AppError::Validation(
                "You cannot report your own content.".into(),
            ));
        }

        // Contract stage: the moderation backend stores the report and the snapshot.
        tracing::info!(target = ?input.target, reason = ?input.reason, "content reported");
        Ok(())
    }

    /// Registers the area that owns `kind`. Called once per kind in `services/api`.
    pub fn set_source(&self, kind: ContentKind, source: Arc<dyn ContentSource>) {
        self.sources
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(kind, source);
    }

    /// Kinds that have no registered source yet; empty once `services/api` wired every area.
    pub fn missing_sources(&self) -> Vec<ContentKind> {
        let sources = self.sources.read().unwrap_or_else(PoisonError::into_inner);
        ContentKind::ALL
            .into_iter()
            .filter(|kind| !sources.contains_key(kind))
            .collect()
    }

    fn source(&self, kind: ContentKind) -> Result<Arc<dyn ContentSource>, AppError> {
        self.sources
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&kind)
            .cloned()
            .ok_or_else(|| AppError::internal(format!("no content source for {}", kind.as_str())))
    }

    /// Runs `check` under the read lock; the lock is released before any `.await`.
    fn with_filter<T>(&self, check: impl FnOnce(&Filter) -> T) -> T {
        check(&self.filter.read().unwrap_or_else(PoisonError::into_inner))
    }
}

fn blocked(reason: Reason) -> AppError {
    AppError::Validation(reason.message().to_owned())
}
