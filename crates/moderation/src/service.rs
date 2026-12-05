use std::{
    collections::HashMap,
    sync::{Arc, PoisonError, RwLock},
};

use async_trait::async_trait;
use identity::{IdentityService, KeyedLimit, Quota};
use kernel::{Actor, AppError, DomainEvent, EventBus, Role, UserId};
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    domain::{
        ContentKind, ContentRef, Decision, DecisionAction, DecisionEntry, DecisionInput,
        DecisionPage, Filter, HISTORY_PAGE, ItemHistory, MyReport, MyReportPage, NewReport,
        QUEUE_PAGE, QueueFlag, QueueItem, QueueItemDetail, QueuePage, QueueQuery, QueueReport,
        REPORT_COMMENT_MAX, REPORTS_PER_HOUR, Reason, ReportReason, ReportStatus, Verdict,
        check_decision, distinct_in_order, removal_notice,
    },
    store::{self, DecisionRow, ItemRow, NewDecision, NewReportRow, Signal},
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
    db: PgPool,
    /// Usernames for the snapshots next to reporter and author ids (ADR 0020).
    identity: IdentityService,
    /// Word lists, blocked domains and mode, kept in memory (NFR-31).
    filter: Arc<RwLock<Filter>>,
    /// Bound after the owner areas are built, in `services/api/src/state.rs`.
    sources: Arc<RwLock<Sources>>,
    /// SEC-MOD-01; idle keys are forgotten by `jobs::hourly`.
    pub(crate) report_limit: KeyedLimit,
    /// Notices after a decision (D8); `services/api` passes the shared bus.
    events: EventBus,
}

/// Verification links meet the same link rule as Film Event links (identity SEC-VER-02): only
/// `https://`, and the domain is not on the blocked list.
impl identity::LinkCheck for ModerationService {
    fn check_link(&self, url: &str) -> Result<(), AppError> {
        ModerationService::check_link(self, url)
    }
}

impl ModerationService {
    pub fn new(db: PgPool, identity: IdentityService) -> Self {
        Self {
            db,
            identity,
            filter: Arc::default(),
            sources: Arc::default(),
            report_limit: KeyedLimit::new(
                "moderation_report_per_user",
                Quota::per_hour(REPORTS_PER_HOUR),
            ),
            events: EventBus::default(),
        }
    }

    /// Publishes the decisions' notices on `events` (D8) instead of an unread bus.
    #[must_use]
    pub fn with_events(mut self, events: EventBus) -> Self {
        self.events = events;
        self
    }

    /// Replaces the word lists, blocked domains and mode at once. The word-list routes call it
    /// after a change, so new content meets the change immediately (FR-15.9).
    pub fn set_filter(&self, filter: Filter) {
        *self.filter.write().unwrap_or_else(PoisonError::into_inner) = filter;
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
            Verdict::Flag(reasons) => self.store_flag(author, target, text, &reasons).await,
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
    /// - `RateLimited`: more than 20 reports in an hour (SEC-MOD-01); checked first.
    pub async fn report(&self, reporter: &Actor, input: NewReport) -> Result<(), AppError> {
        self.report_limit.check(&reporter.id.to_string())?;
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

        let names = self.names(&[reporter.id, snapshot.author]).await?;
        let mut tx = self.db.begin().await?;
        let item_id = store::join_item(
            &mut tx,
            &Signal {
                kind: input.target.kind.as_str(),
                target_id: input.target.id,
                author_id: snapshot.author.0,
                author_name: &names[&snapshot.author],
                text: &snapshot.text,
            },
        )
        .await?;
        let new = store::insert_report(
            &mut tx,
            &NewReportRow {
                item_id,
                reporter_id: reporter.id.0,
                reporter_name: &names[&reporter.id],
                reason: input.reason.as_str(),
                comment: input.comment.as_deref(),
                text: &snapshot.text,
            },
        )
        .await?;
        if new {
            tx.commit().await?;
        } else {
            // Reported before: leave the item as it was.
            tx.rollback().await?;
        }
        Ok(())
    }

    /// Open queue items, oldest first, in pages of 50 (FR-15.5). Moderators and Admins only
    /// (FR-15.10).
    pub async fn queue(&self, actor: &Actor, query: QueueQuery) -> Result<QueuePage, AppError> {
        actor.require(Role::Moderator)?;
        let page = i64::try_from(QUEUE_PAGE).map_err(AppError::internal)?;
        let mut conn = self.db.acquire().await?;
        let mut rows = store::open_items(
            &mut conn,
            query.kind.map(ContentKind::as_str),
            query.after,
            page + 1,
        )
        .await?;
        let more = rows.len() > QUEUE_PAGE;
        rows.truncate(QUEUE_PAGE);
        let items = rows
            .into_iter()
            .map(queue_item)
            .collect::<Result<Vec<_>, _>>()?;
        let next = if more {
            items.last().map(|item| item.id)
        } else {
            None
        };
        Ok(QueuePage { items, next })
    }

    /// One item with its reports, reporters and flags. Moderators and Admins only (FR-15.10).
    pub async fn queue_item(&self, actor: &Actor, id: Uuid) -> Result<QueueItemDetail, AppError> {
        actor.require(Role::Moderator)?;
        let mut conn = self.db.acquire().await?;
        let item = store::find_item(&mut conn, id)
            .await?
            .ok_or(AppError::NotFound)?;
        let reports = store::reports_of(&mut conn, id)
            .await?
            .into_iter()
            .map(|row| {
                Ok(QueueReport {
                    reporter_id: row.reporter_id,
                    reporter_name: row.reporter_name,
                    reason: parse_report_reason(&row.reason)?,
                    comment: row.comment,
                    text: row.text,
                    created_at: row.created_at,
                })
            })
            .collect::<Result<Vec<_>, AppError>>()?;
        let flags = store::flags_of(&mut conn, id)
            .await?
            .into_iter()
            .map(|row| {
                Ok(QueueFlag {
                    reasons: parse_filter_reasons(&row.reasons)?,
                    text: row.text,
                    created_at: row.created_at,
                })
            })
            .collect::<Result<Vec<_>, AppError>>()?;
        Ok(QueueItemDetail {
            item: queue_item(item)?,
            reports,
            flags,
        })
    }

    async fn store_flag(
        &self,
        author: UserId,
        target: ContentRef,
        text: &str,
        reasons: &[Reason],
    ) -> Result<(), AppError> {
        let names = self.names(&[author]).await?;
        let reasons: Vec<&str> = reasons.iter().map(|reason| reason.as_str()).collect();
        let mut tx = self.db.begin().await?;
        let item_id = store::join_item(
            &mut tx,
            &Signal {
                kind: target.kind.as_str(),
                target_id: target.id,
                author_id: author.0,
                author_name: &names[&author],
                text,
            },
        )
        .await?;
        store::insert_flag(&mut tx, item_id, &reasons, text).await?;
        tx.commit().await?;
        Ok(())
    }

    /// Closes a queue item with a decision (FR-15.6, design D1–D8). Moderators and Admins only.
    ///
    /// - `NotFound`: no such item. `Validation`: the decision's own rules (D3).
    /// - `Conflict`: the item is already closed; the message names that decision (D1).
    /// - The item is locked and closed first; then `suspend_days` asks identity to suspend the
    ///   author (D5, design section 4: a refusal leaves the item open), then a removal asks the
    ///   owner area to hide the content (D4, idempotent). After commit, a removal publishes
    ///   `ContentRemoved` for the author.
    /// - After commit, `ReportsReviewed` tells the item's live reporters (none: no event).
    pub async fn decide(
        &self,
        actor: &Actor,
        item: Uuid,
        input: DecisionInput,
    ) -> Result<Decision, AppError> {
        actor.require(Role::Moderator)?;
        let details = check_decision(&input)?;
        let row = store::find_item(&mut *self.db.acquire().await?, item)
            .await?
            .ok_or(AppError::NotFound)?;
        // D9: an item about the moderator's own content or profile is left to the other staff.
        if row.author_id == Some(actor.id.0) {
            return Err(AppError::Forbidden);
        }
        // D5: the author is suspended until this end, through identity (design section 4).
        let suspension = match input.suspend_days {
            None => None,
            Some(days) => {
                let author = row.author_id.map(UserId).ok_or_else(|| {
                    AppError::Validation(
                        "The author deleted their account. Decide without a suspension.".into(),
                    )
                })?;
                let ends_at = OffsetDateTime::now_utc() + time::Duration::days(i64::from(days));
                Some((author, ends_at))
            }
        };
        if let Some(earlier) = store::decision_of(&mut *self.db.acquire().await?, item).await? {
            return Err(already_decided(&earlier));
        }
        let kind = ContentKind::parse(&row.kind)
            .ok_or_else(|| AppError::internal(format!("unknown content kind {:?}", row.kind)))?;
        let name = self
            .names(&[actor.id])
            .await?
            .remove(&actor.id)
            .unwrap_or_default();

        // The item is locked and closed before anything else happens, so of two moderators
        // deciding at once only one suspends or removes; the other waits here and gets the
        // `Conflict` (SEC-MOD-02, #124 review). The suspension comes first: it is the step
        // most likely to be refused (staff, oneself, already suspended), and a refusal then
        // leaves nothing behind. Removing is idempotent, so a later retry is safe.
        let mut tx = self.db.begin().await?;
        store::lock_item(&mut tx, item)
            .await?
            .ok_or(AppError::NotFound)?;
        if !store::close_item(&mut tx, item).await? {
            tx.rollback().await?;
            let earlier = store::decision_of(&mut *self.db.acquire().await?, item)
                .await?
                .ok_or_else(|| AppError::internal("a closed item without a decision"))?;
            return Err(already_decided(&earlier));
        }
        if let (Some((author, ends_at)), Some(reason)) = (suspension, input.reason) {
            let notice = removal_notice(reason, details.as_deref());
            self.identity
                .suspend(actor, author, &notice, Some(ends_at))
                .await
                .map_err(suspension_refused)?;
        }
        if input.action == DecisionAction::Remove {
            self.source(kind)?.remove(row.target_id).await?;
        }
        let stored = store::insert_decision(
            &mut tx,
            NewDecision {
                id: Uuid::now_v7(),
                item_id: item,
                action: input.action.as_str(),
                reason: input.reason.map(ReportReason::as_str),
                details: details.as_deref(),
                suspended_until: suspension.map(|(_, ends_at)| ends_at),
                decided_by: actor.id.0,
                decided_by_name: &name,
            },
        )
        .await?;
        let reporters = store::live_reporters(&mut tx, item).await?;
        tx.commit().await?;

        // D8, section 5: the reporters learn only that their report was reviewed.
        if !reporters.is_empty() {
            self.events.publish(DomainEvent::ReportsReviewed {
                item,
                reporters: reporters.into_iter().map(UserId).collect(),
            });
        }
        if input.action == DecisionAction::Remove
            && let (Some(author), Some(reason)) = (row.author_id, input.reason)
        {
            self.events.publish(DomainEvent::ContentRemoved {
                author: UserId(author),
                kind: kind.as_str(),
                id: row.target_id,
                reason: removal_notice(reason, details.as_deref()),
            });
        }
        decision(stored)
    }

    /// The decisions about `user`'s content, newest first, 50 a page (FR-15.8, W-MOD-04).
    /// Moderators and Admins only.
    ///
    /// - `NotFound`: no such account.
    pub async fn user_history(
        &self,
        actor: &Actor,
        user: UserId,
        before: Option<Uuid>,
    ) -> Result<DecisionPage, AppError> {
        actor.require(Role::Moderator)?;
        if !self.identity.usernames(&[user]).await?.contains_key(&user) {
            return Err(AppError::NotFound);
        }
        let page = i64::try_from(HISTORY_PAGE).map_err(AppError::internal)?;
        let mut rows =
            store::decisions_about(&mut *self.db.acquire().await?, user.0, before, page + 1)
                .await?;
        let more = rows.len() > HISTORY_PAGE;
        rows.truncate(HISTORY_PAGE);
        let decisions = rows
            .into_iter()
            .map(|row| {
                Ok(DecisionEntry {
                    target: content_ref(&row.kind, row.target_id)?,
                    author_name: row.author_name,
                    text: row.text,
                    decision: decision(row.decision)?,
                })
            })
            .collect::<Result<Vec<_>, AppError>>()?;
        let next = more
            .then(|| decisions.last().map(|entry| entry.decision.id))
            .flatten();
        Ok(DecisionPage { decisions, next })
    }

    /// Every queue item of one content item, newest first, with its decision (W-MOD-05). At
    /// most 50; a target reported more often than that shows its newest items. Moderators and
    /// Admins only.
    pub async fn content_history(
        &self,
        actor: &Actor,
        target: ContentRef,
    ) -> Result<Vec<ItemHistory>, AppError> {
        actor.require(Role::Moderator)?;
        let page = i64::try_from(HISTORY_PAGE).map_err(AppError::internal)?;
        let mut conn = self.db.acquire().await?;
        let rows = store::items_of_target(&mut conn, target.kind.as_str(), target.id, page).await?;
        let ids: Vec<Uuid> = rows.iter().map(|row| row.item.id).collect();
        let mut decisions: HashMap<Uuid, DecisionRow> = store::decisions_of(&mut conn, &ids)
            .await?
            .into_iter()
            .map(|row| (row.item_id, row))
            .collect();
        rows.into_iter()
            .map(|row| {
                Ok(ItemHistory {
                    decision: decisions.remove(&row.item.id).map(decision).transpose()?,
                    closed_at: row.closed_at,
                    item: queue_item(row.item)?,
                })
            })
            .collect()
    }

    /// The caller's own reports, newest first, 50 a page: open or reviewed, never the decision
    /// (FR-15.8, D7). Any logged-in user.
    pub async fn my_reports(
        &self,
        actor: &Actor,
        before: Option<Uuid>,
    ) -> Result<MyReportPage, AppError> {
        let page = i64::try_from(HISTORY_PAGE).map_err(AppError::internal)?;
        let mut rows =
            store::reports_by(&mut *self.db.acquire().await?, actor.id.0, before, page + 1).await?;
        let more = rows.len() > HISTORY_PAGE;
        rows.truncate(HISTORY_PAGE);
        let reports = rows
            .into_iter()
            .map(|row| {
                Ok(MyReport {
                    id: row.id,
                    target: content_ref(&row.kind, row.target_id)?,
                    reason: parse_report_reason(&row.reason)?,
                    text: row.text,
                    created_at: row.created_at,
                    status: if row.reviewed {
                        ReportStatus::Reviewed
                    } else {
                        ReportStatus::Open
                    },
                })
            })
            .collect::<Result<Vec<_>, AppError>>()?;
        let next = more
            .then(|| reports.last().map(|report| report.id))
            .flatten();
        Ok(MyReportPage { reports, next })
    }

    /// Names of logged-in users: a missing account is an internal error.
    async fn names(&self, ids: &[UserId]) -> Result<HashMap<UserId, String>, AppError> {
        let names = self.identity.usernames(ids).await?;
        match ids.iter().find(|id| !names.contains_key(id)) {
            Some(id) => Err(AppError::internal(format!("no account for user {id}"))),
            None => Ok(names),
        }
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

fn queue_item(row: ItemRow) -> Result<QueueItem, AppError> {
    let kind = ContentKind::parse(&row.kind)
        .ok_or_else(|| AppError::internal(format!("unknown content kind {}", row.kind)))?;
    let report_reasons = row
        .report_reasons
        .iter()
        .map(|reason| parse_report_reason(reason))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(QueueItem {
        id: row.id,
        target: ContentRef {
            kind,
            id: row.target_id,
        },
        author_id: row.author_id,
        author_name: row.author_name,
        text: row.text,
        report_reasons: distinct_in_order(report_reasons),
        filter_reasons: distinct_in_order(parse_filter_reasons(&row.filter_reasons)?),
        report_count: row.report_count,
        flag_count: row.flag_count,
        opened_at: row.opened_at,
        updated_at: row.updated_at,
    })
}

fn content_ref(kind: &str, id: Uuid) -> Result<ContentRef, AppError> {
    let kind = ContentKind::parse(kind)
        .ok_or_else(|| AppError::internal(format!("unknown content kind {kind}")))?;
    Ok(ContentRef { kind, id })
}

fn parse_report_reason(name: &str) -> Result<ReportReason, AppError> {
    ReportReason::parse(name)
        .ok_or_else(|| AppError::internal(format!("unknown report reason {name}")))
}

fn parse_filter_reasons(names: &[String]) -> Result<Vec<Reason>, AppError> {
    names
        .iter()
        .map(|name| {
            Reason::parse(name)
                .ok_or_else(|| AppError::internal(format!("unknown filter reason {name}")))
        })
        .collect()
}

fn blocked(reason: Reason) -> AppError {
    AppError::Validation(reason.message().to_owned())
}

/// D5: identity's refusal of a queue suspension, in words the moderator can act on. Nothing was
/// decided: the item is still open.
fn suspension_refused(error: AppError) -> AppError {
    match error {
        AppError::Forbidden => AppError::Validation(
            "Staff and your own account cannot be suspended from the queue. Decide without a \
             suspension."
                .into(),
        ),
        AppError::Conflict(_) => AppError::Conflict(
            "This user is already suspended. Decide without a suspension.".into(),
        ),
        AppError::NotFound => AppError::Validation(
            "The author deleted their account. Decide without a suspension.".into(),
        ),
        other => other,
    }
}

/// D1: the answer when an item already has a decision; it names who decided and how.
fn already_decided(earlier: &DecisionRow) -> AppError {
    AppError::Conflict(format!(
        "Already closed: {} chose \"{}\". Nothing was changed by you.",
        earlier.decided_by_name, earlier.action
    ))
}

fn decision(row: DecisionRow) -> Result<Decision, AppError> {
    Ok(Decision {
        id: row.id,
        item_id: row.item_id,
        action: DecisionAction::parse(&row.action)
            .ok_or_else(|| AppError::internal(format!("unknown action {:?}", row.action)))?,
        reason: row
            .reason
            .as_deref()
            .map(|name| {
                ReportReason::parse(name)
                    .ok_or_else(|| AppError::internal(format!("unknown reason {name:?}")))
            })
            .transpose()?,
        details: row.details,
        suspended_until: row.suspended_until,
        decided_by: row.decided_by,
        decided_by_name: row.decided_by_name,
        decided_at: row.decided_at,
    })
}
