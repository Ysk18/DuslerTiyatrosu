use std::{
    collections::HashMap,
    sync::{Arc, PoisonError, RwLock},
};

use async_trait::async_trait;
use futures::{StreamExt, TryStreamExt};
use identity::{IdentityService, KeyedLimit, Quota};
use kernel::{Actor, AppError, DomainEvent, EventBus, Role, SessionId, UserId};
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    domain::{
        BlockedDomain, BlockedDomainList, LIST_MAX_ENTRIES, ModerationSettings, NewBlockedDomain,
        NewWord, WordAction, WordEntry, WordList, WordListPage, link_hosts, parse_domain,
        too_common_entry, too_common_refusal, word_key,
    },
    domain::{
        ContentKind, ContentRef, ContextMessage, ContextRoomView, Decision, DecisionAction,
        DecisionEntry, DecisionInput, DecisionPage, Filter, FlagMatch, HISTORY_PAGE, ItemContext,
        ItemHistory, MatchHow, ModeratedUser, MyReport, MyReportPage, NewReport, PANEL_AROUND,
        QUEUE_PAGE, QueueFlag, QueueItem, QueueItemDetail, QueuePage, QueueQuery, QueueReport,
        QueueSource, QueueSpoilerMark, REPORT_COMMENT_MAX, REPORTS_PER_HOUR, Reason, ReportReason,
        ReportStatus, ReviewContext, SPOILER_ITEM_TEXT, ScreeningContext, SpoilerMark, Verdict,
        check_decision, distinct_in_order, removal_notice,
    },
    store::{
        self, DecisionRow, DomainRow, ItemRow, ListChange, NewDecision, NewReportRow,
        NewSpoilerMark, Signal, WordRow,
    },
};

/// The author and text of a content item, as its owner area returns it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentSnapshot {
    /// `None`: the author deleted their account and the content stayed (a Movie Night or a Film
    /// Event). It is still reported, scanned and removed; only a suspension and the author's
    /// notice have nobody to go to (SR-22).
    pub author: Option<UserId>,
    /// The name shown for an author whose account is gone (the owner's snapshot, ADR 0020);
    /// unused while `author` is set.
    pub author_name: Option<String>,
    pub text: String,
}

impl ContentSnapshot {
    /// Content of a user who still has an account.
    pub fn by(author: UserId, text: String) -> Self {
        Self {
            author: Some(author),
            author_name: None,
            text,
        }
    }

    /// Content whose author deleted their account, shown under `name` (SR-22).
    pub fn of_deleted_account(name: String, text: String) -> Self {
        Self {
            author: None,
            author_name: Some(name),
            text,
        }
    }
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

    /// Shows a removed item again (SR-19; an Admin's [`ModerationService::restore`]). A night or
    /// an event stays cancelled. Calling it for an item that is not removed is `Ok`.
    async fn restore(&self, id: Uuid) -> Result<(), AppError> {
        let _ = id;
        Err(AppError::Conflict(
            "This kind of content cannot be restored.".into(),
        ))
    }

    /// What a Moderator sees around the item in the queue (W-MOD-01; BG-STAFF-05). Only called by
    /// moderation's staff use cases (role ≥ Moderator checked there); never behind another area's
    /// route. `around`: how many items before and after to include, at most 10. `Ok(None)`: this
    /// kind has no context, or the item is unknown.
    async fn context(&self, id: Uuid, around: u8) -> Result<Option<ContentContext>, AppError> {
        let _ = (id, around);
        Ok(None)
    }

    /// Whether the item lives in a private conversation (SR-02): the blocked-domain scan then
    /// leaves it alone, so staff get its text only from a member's report. The default is no
    /// (rooms, reviews, lists, profiles, events have no private conversation).
    async fn in_private_conversation(&self, id: Uuid) -> Result<bool, AppError> {
        let _ = id;
        Ok(false)
    }
}

/// Who has met whom, for reporting a user (SR-20): a private conversation or a shared room
/// (chat), a match or a match request (recommender). `moderation` cannot ask those areas, so
/// `services/api` adapts them and registers the result with
/// [`ModerationService::set_encounters`].
#[async_trait]
pub trait Encounters: Send + Sync {
    async fn have_met(&self, a: UserId, b: UserId) -> Result<bool, AppError>;
}

/// What surrounds a content item, as its owner area returns it (BG-STAFF-05). Not serialised:
/// moderation maps it to [`crate::ItemContext`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentContext {
    /// Set for messages and rooms (chat).
    pub room: Option<ContextRoom>,
    /// Oldest first; the item itself is in it with `target: true`. Empty for rooms and reviews.
    pub around: Vec<ContextItem>,
    /// Set for reviews (profile). Chat leaves it `None`.
    pub review: Option<ContextReview>,
    /// Set for Movie Nights and Film Events (screenings, #468), except in a private
    /// conversation, which shows no more than the report does.
    pub screening: Option<ContextScreening>,
}

/// When a reported Movie Night or Film Event takes place, and how many take part (#468).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextScreening {
    pub starts_at: OffsetDateTime,
    /// A night's participants, an event's people going.
    pub people: i64,
}

/// The room of a message or room item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextRoom {
    pub id: Uuid,
    pub kind: crate::domain::ContextRoomKind,
    /// `None` for a private conversation.
    pub name: Option<String>,
}

/// One timeline item around a reported message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextItem {
    pub id: Uuid,
    /// `None`: a card whose creator deleted their account.
    pub author: Option<UserId>,
    pub created_at: OffsetDateTime,
    /// `None` for a card or a deleted message.
    pub text: Option<String>,
    pub deleted: bool,
    pub removed: bool,
    pub target: bool,
}

/// The facts of a reported review.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextReview {
    pub entry: Uuid,
    pub film: kernel::FilmId,
    pub film_title: String,
    pub film_year: Option<i32>,
    /// 1–10 half stars of that log; `None`: not rated.
    pub half_stars: Option<i16>,
    pub spoiler: bool,
    pub watched_on: time::Date,
}

type Sources = HashMap<ContentKind, Arc<dyn ContentSource>>;

/// The most link hosts the index keeps for one text (linked content design L1).
const LINKED_HOSTS_MAX: usize = 50;
/// Blocked domains one scan run looks at, and indexed contents per domain (L2).
const SCAN_DOMAINS: i64 = 10;
const SCAN_MATCHES: i64 = 200;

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
    /// SR-20: who has met whom (chat and recommender, adapted in `services/api`); registered
    /// after construction, like the sources.
    encounters: Arc<RwLock<Option<Arc<dyn Encounters>>>>,
    /// SEC-MOD-01; idle keys are forgotten by `jobs::hourly`.
    pub(crate) report_limit: KeyedLimit,
    /// SR-19: decisions per staff member; idle keys are forgotten by `jobs::hourly`.
    pub(crate) decision_limit: KeyedLimit,
    /// Notices after a decision (D8); `services/api` passes the shared bus.
    events: EventBus,
    /// One list change and its reload at a time, so an older reload never replaces a newer one.
    lists: Arc<tokio::sync::Mutex<()>>,
    /// Blocked domains one linked content scan looks at, and contents per domain (L2).
    scan_domains: i64,
    scan_matches: i64,
    /// Display names and photos on author cards (BG-STAFF-04); `None` until
    /// [`Self::with_profile_cards`], then both are `null`.
    profile_cards: Option<Arc<dyn identity::ProfileCards>>,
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
            encounters: Arc::default(),
            report_limit: KeyedLimit::new(
                "moderation_report_per_user",
                Quota::per_hour(REPORTS_PER_HOUR),
            ),
            decision_limit: KeyedLimit::new(
                "moderation_decide_per_staff",
                Quota::per_hour(crate::domain::DECISIONS_PER_HOUR),
            ),
            events: EventBus::default(),
            lists: Arc::default(),
            scan_domains: SCAN_DOMAINS,
            scan_matches: SCAN_MATCHES,
            profile_cards: None,
        }
    }

    /// Other bounds for one linked content scan than 10 domains and 200 contents each, so a
    /// test can show a scan that goes on in the next run.
    #[must_use]
    pub fn with_scan_limits(mut self, domains: i64, matches: i64) -> Self {
        self.scan_domains = domains;
        self.scan_matches = matches;
        self
    }

    /// Publishes the decisions' notices on `events` (D8) instead of an unread bus.
    #[must_use]
    pub fn with_events(mut self, events: EventBus) -> Self {
        self.events = events;
        self
    }

    /// Sets where the display names and photos of author cards come from (`profile`'s
    /// `ProfileCardLookup` in `services/api`, BG-STAFF-04). Apply it before the service is
    /// cloned into other areas.
    #[must_use]
    pub fn with_profile_cards(mut self, cards: Arc<dyn identity::ProfileCards>) -> Self {
        self.profile_cards = Some(cards);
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
        // The matched entries come from the same filter as the verdict (#467).
        let (verdict, matches) = self.with_filter(|filter| {
            let verdict = filter.check(text);
            let matches = match verdict {
                Verdict::Flag(_) => filter.matches(text),
                Verdict::Allow | Verdict::Block(_) => Vec::new(),
            };
            (verdict, matches)
        });
        match verdict {
            Verdict::Allow => {}
            Verdict::Flag(reasons) => {
                self.store_flag(Some(author), None, target, text, &reasons, &matches)
                    .await?
            }
            Verdict::Block(reason) => return Err(blocked(reason)),
        }
        self.record_links(Some(author), target, text).await
    }

    /// [`Self::screen`] for a private conversation's message (SR-02, #255): a blocked text is
    /// refused the same way, but a flag stores nothing and the links are not indexed, so no
    /// word-list entry or blocked domain copies private text into the queue. Staff get such a
    /// message only through a member's report.
    pub async fn screen_private(
        &self,
        author: UserId,
        target: ContentRef,
        text: &str,
    ) -> Result<(), AppError> {
        let _ = (author, target);
        match self.with_filter(|filter| filter.check(text)) {
            Verdict::Block(reason) => Err(blocked(reason)),
            Verdict::Allow | Verdict::Flag(_) => Ok(()),
        }
    }

    /// FR-15.4 (linked content design L1): the link hosts of a text that is being stored, so a
    /// domain blocked later finds it. A text without a link costs no query.
    async fn record_links(
        &self,
        author: Option<UserId>,
        target: ContentRef,
        text: &str,
    ) -> Result<(), AppError> {
        if !text.contains("://") && !text.to_lowercase().contains("www.") {
            return Ok(());
        }
        let mut hosts = link_hosts(text);
        if hosts.is_empty() {
            return Ok(());
        }
        hosts.truncate(LINKED_HOSTS_MAX);
        store::record_links(
            &mut *self.db.acquire().await?,
            target.kind.as_str(),
            target.id,
            author.map(|author| author.0),
            &hosts,
        )
        .await?;
        Ok(())
    }

    /// The five-minute scan (FR-15.4, linked content design L2, L3): for the newest blocked
    /// domains whose scan has not finished, the indexed content that links to them is read again
    /// from its owner area and queued with `blocked_domain` if it still links there. Content
    /// that is gone leaves the index. Each content is handled once per domain, also when a run
    /// is cut short. Returns how many items were queued.
    pub async fn scan_linked_content(&self) -> Result<u32, AppError> {
        // Reads content as staff, only to check its current text and author; nothing it reads
        // is shown to anyone.
        let system = Actor {
            id: UserId(Uuid::nil()),
            role: Role::Admin,
            session: SessionId(Uuid::nil()),
        };
        let mut queued = 0;
        let domains =
            store::domains_to_scan(&mut *self.db.acquire().await?, self.scan_domains).await?;
        for domain in domains {
            let matches =
                store::linked_matches(&mut *self.db.acquire().await?, &domain, self.scan_matches)
                    .await?;
            let mut finished = i64::try_from(matches.len()).unwrap_or(i64::MAX) < self.scan_matches;
            for (kind_name, id) in matches {
                let mut conn = self.db.acquire().await?;
                if !store::claim_scan(&mut conn, &domain, &kind_name, id).await? {
                    continue;
                }
                drop(conn);
                match self.scan_one(&system, &kind_name, id).await {
                    Ok(true) => {
                        store::count_scan_queued(&mut *self.db.acquire().await?, &domain).await?;
                        queued += 1;
                    }
                    Ok(false) => {}
                    Err(error) => {
                        tracing::warn!(%error, domain, "linked content not checked; tried again later");
                        store::release_scan(
                            &mut *self.db.acquire().await?,
                            &domain,
                            &kind_name,
                            id,
                        )
                        .await?;
                        finished = false;
                    }
                }
            }
            if finished {
                store::finish_scan(&mut *self.db.acquire().await?, &domain).await?;
            }
        }
        Ok(queued)
    }

    /// L3 for one indexed content: true when it was queued.
    async fn scan_one(&self, system: &Actor, kind_name: &str, id: Uuid) -> Result<bool, AppError> {
        let Some(kind) = ContentKind::parse(kind_name) else {
            store::forget_links(&mut *self.db.acquire().await?, kind_name, id).await?;
            return Ok(false);
        };
        let source = self.source(kind)?;
        // SR-02: content of a private conversation (a message, a Movie Night) is never copied
        // into the queue by a scan; its link may be in the index from before `screen_private`.
        if source.in_private_conversation(id).await? {
            store::forget_links(&mut *self.db.acquire().await?, kind_name, id).await?;
            return Ok(false);
        }
        let snapshot = match source.snapshot(system, id).await {
            Ok(snapshot) => snapshot,
            Err(AppError::NotFound) => {
                store::forget_links(&mut *self.db.acquire().await?, kind_name, id).await?;
                return Ok(false);
            }
            Err(error) => return Err(error),
        };
        let still_blocked = self.with_filter(|filter| filter.check_links(&snapshot.text))
            == Err(Reason::BlockedDomain);
        if !still_blocked {
            return Ok(false);
        }
        self.store_flag(
            snapshot.author,
            snapshot.author_name.as_deref(),
            ContentRef { kind, id },
            &snapshot.text,
            &[Reason::BlockedDomain],
            &[],
        )
        .await?;
        Ok(true)
    }

    /// The word filter alone, for texts nobody here wrote: catalog's upcoming films from TMDB
    /// (SEC-CAT-06). It holds only the shared lists, not the service, so a holder makes no
    /// reference cycle, and list changes reach it.
    pub fn text_check(&self) -> TextCheck {
        TextCheck {
            filter: self.filter.clone(),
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

        // SR-19: a report is a user's act, so a staff reporter sees the target as they would
        // browsing (privacy, blocks, room membership), not with the tools' view.
        let browsing = Actor {
            role: Role::User,
            ..*reporter
        };
        let snapshot = match self
            .source(input.target.kind)?
            .snapshot(&browsing, input.target.id)
            .await
        {
            Ok(snapshot) => snapshot,
            // SR-20: whether a user can be reported is not theirs to decide. Someone who met them
            // reports them after a block or while their profile is private.
            Err(AppError::NotFound) if input.target.kind == ContentKind::User => {
                self.met_user(reporter, UserId(input.target.id)).await?
            }
            Err(error) => return Err(error),
        };
        if snapshot.author == Some(reporter.id) {
            return Err(AppError::Validation(
                "You cannot report your own content.".into(),
            ));
        }

        let mut ids = vec![reporter.id];
        ids.extend(snapshot.author);
        let names = self.names(&ids).await?;
        let author_name = author_name(&snapshot, &names);
        let mut tx = self.db.begin().await?;
        let item_id = store::join_item(
            &mut tx,
            &Signal {
                kind: input.target.kind.as_str(),
                target_id: input.target.id,
                author_id: snapshot.author.map(|author| author.0),
                author_name: &author_name,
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

    /// Open queue items, oldest first, in pages of 50 (FR-15.5), with the total of all pages.
    /// Filtered by kind, signal source and report or filter reason, all together
    /// (BG-STAFF-03). Moderators and Admins only (FR-15.10).
    pub async fn queue(&self, actor: &Actor, query: QueueQuery) -> Result<QueuePage, AppError> {
        actor.require(Role::Moderator)?;
        let page = i64::try_from(QUEUE_PAGE).map_err(AppError::internal)?;
        let filter = store::QueueFilter {
            viewer: actor.id.0,
            kind: query.kind.map(ContentKind::as_str),
            source: query.source.map(|source| match source {
                QueueSource::Reports => "reports",
                QueueSource::Filter => "filter",
                QueueSource::SpoilerMarks => "spoiler_marks",
            }),
            report_reason: query.report_reason.map(ReportReason::as_str),
            filter_reason: query.filter_reason.map(Reason::as_str),
        };
        let mut conn = self.db.acquire().await?;
        let total = store::count_open_items(&mut conn, filter).await?;
        let mut rows = store::open_items(&mut conn, filter, query.after, page + 1).await?;
        drop(conn);
        let more = rows.len() > QUEUE_PAGE;
        rows.truncate(QUEUE_PAGE);
        let mut items = rows
            .into_iter()
            .map(queue_item)
            .collect::<Result<Vec<_>, _>>()?;
        self.link(items.iter_mut().collect()).await?;
        let next = if more {
            items.last().map(|item| item.id)
        } else {
            None
        };
        Ok(QueuePage {
            items,
            next,
            total: u64::try_from(total).map_err(AppError::internal)?,
        })
    }

    /// One item with its reports, reporters and flags. Moderators and Admins only (FR-15.10).
    pub async fn queue_item(&self, actor: &Actor, id: Uuid) -> Result<QueueItemDetail, AppError> {
        actor.require(Role::Moderator)?;
        let mut conn = self.db.acquire().await?;
        let item = store::find_item(&mut conn, id)
            .await?
            // SR-18: an item about the caller's own content shows nobody's report to them.
            .filter(|item| item.author_id != Some(actor.id.0))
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
                    matches: flag_matches(
                        row.match_lists,
                        row.match_entries,
                        row.match_hows,
                        row.match_actions,
                    )?,
                    text: row.text,
                    created_at: row.created_at,
                })
            })
            .collect::<Result<Vec<_>, AppError>>()?;
        let spoiler_marks = store::spoiler_marks_of(&mut conn, id)
            .await?
            .into_iter()
            .map(|row| QueueSpoilerMark {
                message_id: row.message_id,
                room_id: row.room_id,
                room_name: row.room_name,
                text: row.text,
                marked_by: row.marked_by,
                marked_by_name: row.marked_by_name,
                marked_at: row.marked_at,
            })
            .collect();
        // No other area is asked while a connection is held (#174).
        drop(conn);
        let context = if item.closed_at.is_none() {
            self.item_context(&item).await?
        } else {
            None
        };
        let author = match item.author_id {
            Some(author) => {
                self.moderated_user(actor, UserId(author), Some(item.id))
                    .await?
            }
            None => None,
        };
        let mut row = queue_item(item)?;
        self.link(vec![&mut row]).await?;
        Ok(QueueItemDetail {
            item: row,
            reports,
            flags,
            spoiler_marks,
            author,
            context,
        })
    }

    /// BG-STAFF-04, BG-STAFF-07: `user` as the tools show them to `actor`. Identity's staff
    /// card (role, join date, suspensions; `None` for a deleted or unverified account), the
    /// profile card as `actor` may see it (no staff bypass, decision 7; both `null` when hidden
    /// or unbound) and the removal decisions about their content, leaving out `except_item`.
    /// The other areas are asked before the connection is taken (#174).
    async fn moderated_user(
        &self,
        actor: &Actor,
        user: UserId,
        except_item: Option<Uuid>,
    ) -> Result<Option<ModeratedUser>, AppError> {
        let Some(card) = self
            .identity
            .staff_user_cards(actor, &[user])
            .await?
            .remove(&user)
        else {
            return Ok(None);
        };
        let profile = match &self.profile_cards {
            Some(cards) => cards.cards(actor, &[user]).await?.remove(&user),
            None => None,
        };
        let removals =
            store::removals_about(&mut *self.db.acquire().await?, user.0, except_item).await?;
        Ok(Some(ModeratedUser {
            id: user.0,
            username: card.username,
            display_name: profile.as_ref().and_then(|p| p.display_name.clone()),
            photo_version: profile.and_then(|p| p.photo_version),
            role: card.role,
            joined_at: card.joined_at,
            removals,
            suspensions: card.suspensions,
            suspended_now: card.suspended_now,
        }))
    }

    /// BG-STAFF-06: the links of queue rows. Each row gets its author's current username (one
    /// lookup for all); message and room rows their room, review rows their diary entry, from
    /// the owner area's context with no messages around (`around = 0`), each target asked once,
    /// at most 8 at a time, with no connection held. `Ok(None)` from a source means the content
    /// is gone: no link. A failing source fails the request.
    async fn link(&self, mut items: Vec<&mut QueueItem>) -> Result<(), AppError> {
        let mut authors: Vec<UserId> = items
            .iter()
            .filter_map(|item| item.author_id.map(UserId))
            .collect();
        authors.sort_by_key(|user| user.0);
        authors.dedup();
        let names = self.identity.usernames(&authors).await?;
        let mut targets: Vec<ContentRef> = items
            .iter()
            .map(|item| item.target)
            .filter(|target| {
                matches!(
                    target.kind,
                    ContentKind::Message | ContentKind::Room | ContentKind::Review
                )
            })
            .collect();
        targets.sort_by_key(|target| (target.kind.as_str(), target.id));
        targets.dedup();
        let asked: Vec<_> = {
            let sources = self.sources.read().unwrap_or_else(PoisonError::into_inner);
            targets
                .into_iter()
                .filter_map(|target| sources.get(&target.kind).cloned().map(|s| (target, s)))
                .collect()
        };
        let contexts: HashMap<ContentRef, Option<ContentContext>> =
            futures::stream::iter(asked.into_iter().map(row_context).collect::<Vec<_>>())
                .buffer_unordered(8)
                .try_collect()
                .await?;
        for item in &mut items {
            item.author_username = item
                .author_id
                .and_then(|author| names.get(&UserId(author)).cloned());
            if let Some(Some(context)) = contexts.get(&item.target) {
                item.room = context.room.clone().map(room_view);
                item.diary_entry_id = context.review.as_ref().map(|review| review.entry);
            }
        }
        Ok(())
    }

    /// BG-STAFF-05: what the owner area shows around an open item, [`PANEL_AROUND`] messages
    /// before and after, with the authors' current names. `None` for a kind without a source or
    /// without context, and for an unknown item. A failing source fails the request.
    async fn item_context(&self, item: &ItemRow) -> Result<Option<ItemContext>, AppError> {
        let source = ContentKind::parse(&item.kind).and_then(|kind| {
            self.sources
                .read()
                .unwrap_or_else(PoisonError::into_inner)
                .get(&kind)
                .cloned()
        });
        let Some(source) = source else {
            return Ok(None);
        };
        let Some(context) = source.context(item.target_id, PANEL_AROUND).await? else {
            return Ok(None);
        };
        let authors: Vec<UserId> = context.around.iter().filter_map(|m| m.author).collect();
        let names = self.identity.usernames(&authors).await?;
        Ok(Some(ItemContext {
            room: context.room.map(room_view),
            around: context
                .around
                .into_iter()
                .map(|message| ContextMessage {
                    id: message.id,
                    author_id: message.author.map(|user| user.0),
                    author_name: message.author.and_then(|user| names.get(&user).cloned()),
                    sent_at: message.created_at,
                    text: message.text,
                    deleted: message.deleted,
                    removed: message.removed,
                    target: message.target,
                })
                .collect(),
            review: context.review.map(|review| ReviewContext {
                diary_entry_id: review.entry,
                film_id: review.film.0,
                film_title: review.film_title,
                release_year: review.film_year,
                rating: review.half_stars.map(|half| f32::from(half) / 2.0),
                spoiler: review.spoiler,
                watched_on: review.watched_on.to_string(),
            }),
            screening: context.screening.map(|screening| ScreeningContext {
                starts_at: screening.starts_at,
                participants: screening.people,
            }),
        }))
    }

    /// `author`'s counted spoiler marks (FR-15.12, contract K6). `chat` calls it after a mark is
    /// added or removed, with the whole current set: the counted marks made after
    /// [`Self::spoiler_marks_closed_at`]. `reached` says whether they reach chat's threshold;
    /// moderation does not count again.
    ///
    /// - `reached`: opens the author's `user` item (id = the author), or joins the open one, as a
    ///   report does (FR-15.5).
    /// - Not `reached`: only an open item of the author is updated; none is opened.
    /// - A mark not in `marks` is dropped from the open item, so a repeated call is harmless and
    ///   a failed call is repaired by the next one. An empty set leaves the item open: the
    ///   Moderator dismisses it.
    /// - `text` and the author are stored as given, without asking chat's `MessageSource`, so
    ///   deleting a marked message does not erase the evidence.
    pub async fn spoiler_marks(
        &self,
        author: UserId,
        marks: Vec<SpoilerMark>,
        reached: bool,
    ) -> Result<(), AppError> {
        let mut people: Vec<UserId> = marks.iter().filter_map(|mark| mark.marked_by).collect();
        people.push(author);
        // Unlike `names`, a missing marker is fine: the account went after chat read the mark.
        let names = self.identity.usernames(&people).await?;
        let author_name = names
            .get(&author)
            .ok_or_else(|| AppError::internal(format!("no account for user {author}")))?;

        let mut tx = self.db.begin().await?;
        let item = if reached && !marks.is_empty() {
            Some(store::open_user_item(&mut tx, author.0, author_name, SPOILER_ITEM_TEXT).await?)
        } else {
            store::lock_open_user_item(&mut tx, author.0).await?
        };
        let Some(item) = item else {
            tx.rollback().await?;
            return Ok(());
        };
        let mut added = false;
        for mark in &marks {
            let new = store::put_spoiler_mark(
                &mut tx,
                item,
                &NewSpoilerMark {
                    message_id: mark.message,
                    room_id: mark.room.0,
                    room_name: &mark.room_name,
                    text: &mark.text,
                    marked_by: mark.marked_by.map(|user| user.0),
                    marked_by_name: mark
                        .marked_by
                        .and_then(|user| names.get(&user))
                        .map(String::as_str),
                    marked_at: mark.marked_at,
                },
            )
            .await?;
            added |= new;
        }
        let keep: Vec<_> = marks.iter().map(|mark| mark.message).collect();
        store::drop_spoiler_marks_except(&mut tx, item, &keep).await?;
        if added {
            store::touch_item(&mut tx, item).await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// When `author`'s last `user` item with spoiler marks was closed (dismissed or decided), or
    /// `None` (contract K6). Marks made before it no longer count (FR-15.12). An item closed
    /// with reports alone does not reset the count.
    pub async fn spoiler_marks_closed_at(
        &self,
        author: UserId,
    ) -> Result<Option<OffsetDateTime>, AppError> {
        let mut conn = self.db.acquire().await?;
        Ok(store::spoiler_marks_closed_at(&mut conn, author.0).await?)
    }

    async fn store_flag(
        &self,
        author: Option<UserId>,
        deleted_author_name: Option<&str>,
        target: ContentRef,
        text: &str,
        reasons: &[Reason],
        matches: &[FlagMatch],
    ) -> Result<(), AppError> {
        let author_name = match author {
            Some(author) => self
                .names(&[author])
                .await?
                .remove(&author)
                .unwrap_or_default(),
            None => deleted_author_name.unwrap_or_default().to_owned(),
        };
        let reasons: Vec<&str> = reasons.iter().map(|reason| reason.as_str()).collect();
        let mut tx = self.db.begin().await?;
        let item_id = store::join_item(
            &mut tx,
            &Signal {
                kind: target.kind.as_str(),
                target_id: target.id,
                author_id: author.map(|author| author.0),
                author_name: &author_name,
                text,
            },
        )
        .await?;
        store::insert_flag(&mut tx, item_id, &reasons, text, matches).await?;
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
        // SR-19: decisions have their own limit; a refused or failed one gives its attempt back.
        let key = actor.id.to_string();
        self.decision_limit.check(&key)?;
        let decided = self.try_decide(actor, item, input).await;
        if decided.is_err() {
            self.decision_limit.refund(&key);
        }
        decided
    }

    async fn try_decide(
        &self,
        actor: &Actor,
        item: Uuid,
        input: DecisionInput,
    ) -> Result<Decision, AppError> {
        let details = check_decision(&input)?;
        let mut conn = self.db.acquire().await?;
        let row = store::find_item(&mut conn, item)
            .await?
            .ok_or(AppError::NotFound)?;
        // D9: an item about the moderator's own content or profile is left to the other staff,
        // and so is an item the moderator reported (SR-19: the reporter is not the judge).
        if row.author_id == Some(actor.id.0)
            || store::reported_by(&mut conn, item, actor.id.0).await?
        {
            return Err(AppError::Forbidden);
        }
        drop(conn);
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
            // Removed content is not queued again by a later domain scan (FR-15.4, L3).
            store::forget_links(&mut tx, kind.as_str(), row.target_id).await?;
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

    /// Undoes a removal (SR-19, FR-15.6): the owner area shows the content again
    /// ([`ContentSource::restore`]) and the decision records who restored it. Admins only.
    ///
    /// - `NotFound`: no such decision. `Conflict`: a dismissal, a removal restored already, or
    ///   one with a newer removal of the same content still in place.
    pub async fn restore(&self, actor: &Actor, decision_id: Uuid) -> Result<Decision, AppError> {
        actor.require(Role::Admin)?;
        let name = self.name_of(actor.id).await?;
        let mut tx = self.db.begin().await?;
        let row = store::lock_decision(&mut tx, decision_id)
            .await?
            .ok_or(AppError::NotFound)?;
        if row.action != DecisionAction::Remove.as_str() {
            return Err(AppError::Conflict(
                "This decision removed nothing, so there is nothing to restore.".into(),
            ));
        }
        if row.restored_at.is_some() {
            return Err(AppError::Conflict(
                "This content was restored already.".into(),
            ));
        }
        // A profile can be removed, set again and removed again: restoring the older removal
        // would bring back what the newer one took away (#425 review).
        if row.newer_removal {
            return Err(AppError::Conflict(
                "A newer removal of this content is still in place. Restore that one first.".into(),
            ));
        }
        let kind = ContentKind::parse(&row.kind)
            .ok_or_else(|| AppError::internal(format!("unknown content kind {:?}", row.kind)))?;
        // The decision is marked restored while its row is locked, so of two Admins only one
        // restores; the other gets the `Conflict` above. The owner area is called after the
        // commit, with no connection held: chat's sources take their own from the pool, and a
        // restore holding two would starve a busy pool (#444, dev log 2026-11-28).
        let source = self.source(kind)?;
        let restored = store::mark_restored(&mut tx, decision_id, actor.id.0, &name).await?;
        // The commit, the owner area's call and its undo run in a task of their own, as chat's
        // `commit_leave` (SR-47): a request dropped after the commit (the client went away, or
        // the 30 s timeout) would otherwise leave the decision restored and the content removed,
        // and every retry would get the `Conflict` above (#463 review).
        let this = self.clone();
        let admin = actor.id.0;
        let task = tokio::spawn(async move {
            tx.commit().await?;
            this.restore_committed(source, kind, row.target_id, decision_id, admin)
                .await
        });
        task.await
            .map_err(|error| AppError::internal(format!("a restore stopped: {error}")))??;
        decision(restored)
    }

    /// The part of [`Self::restore`] after the decision is committed as restored: the owner area
    /// shows the content again, or the mark is taken back so an Admin can try again; then the
    /// content's links go back into the index.
    async fn restore_committed(
        &self,
        source: Arc<dyn ContentSource>,
        kind: ContentKind,
        target_id: Uuid,
        decision_id: Uuid,
        admin: Uuid,
    ) -> Result<(), AppError> {
        if let Err(error) = source.restore(target_id).await {
            // The content is still removed: take the mark back, so an Admin can try again.
            let unmarked = match self.db.acquire().await {
                Ok(mut conn) => store::unmark_restored(&mut conn, decision_id).await,
                Err(error) => Err(error),
            };
            if let Err(unmark) = unmarked {
                tracing::error!(error = %unmark, decision = %decision_id,
                    "a failed restore is still marked restored");
            }
            return Err(error);
        }
        tracing::info!(actor = %admin, decision = %decision_id, "removal restored");
        // The removal took the content's links out of the index (L3); put them back, so a
        // domain blocked later finds it again (#425 review). A failure here is only logged:
        // the restore itself is done.
        let system = Actor {
            id: UserId(Uuid::nil()),
            role: Role::Admin,
            session: SessionId(Uuid::nil()),
        };
        let target = ContentRef {
            kind,
            id: target_id,
        };
        match source.snapshot(&system, target_id).await {
            Ok(snapshot) => {
                if let Err(error) = self
                    .record_links(snapshot.author, target, &snapshot.text)
                    .await
                {
                    tracing::warn!(%error, decision = %decision_id, "restored links not indexed");
                }
            }
            Err(error) => {
                tracing::warn!(%error, decision = %decision_id, "restored content not read");
            }
        }
        Ok(())
    }

    /// The decisions about `user`'s content, newest first, 50 a page (FR-15.8, W-MOD-04).
    /// Moderators and Admins only.
    ///
    /// - `NotFound`: no such verified account (BG-STAFF-07: an unverified one has no content).
    /// - `user`: the header card ([`ModeratedUser`]), `removals` counting every removal.
    pub async fn user_history(
        &self,
        actor: &Actor,
        user: UserId,
        before: Option<Uuid>,
    ) -> Result<DecisionPage, AppError> {
        actor.require(Role::Moderator)?;
        // SR-18: the decisions about one's own content are left to the other staff.
        if user == actor.id {
            return Err(AppError::NotFound);
        }
        // BG-STAFF-07: the header's card; no verified account is `NotFound`, as before.
        let card = self
            .moderated_user(actor, user, None)
            .await?
            .ok_or(AppError::NotFound)?;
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
        Ok(DecisionPage {
            decisions,
            next,
            user: card,
        })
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
        // SR-18: the history of the caller's own content is left to the other staff.
        if rows
            .iter()
            .any(|row| row.item.author_id == Some(actor.id.0))
        {
            return Err(AppError::NotFound);
        }
        let ids: Vec<Uuid> = rows.iter().map(|row| row.item.id).collect();
        let mut decisions: HashMap<Uuid, DecisionRow> = store::decisions_of(&mut conn, &ids)
            .await?
            .into_iter()
            .map(|row| (row.item_id, row))
            .collect();
        drop(conn);
        let mut history = rows
            .into_iter()
            .map(|row| {
                Ok(ItemHistory {
                    decision: decisions.remove(&row.item.id).map(decision).transpose()?,
                    closed_at: row.closed_at,
                    item: queue_item(row.item)?,
                })
            })
            .collect::<Result<Vec<_>, AppError>>()?;
        // Every row has the same target: its source is asked once.
        self.link(history.iter_mut().map(|entry| &mut entry.item).collect())
            .await?;
        Ok(history)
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

    // Word lists, blocked domains and the mode (word lists design, FR-15.9).

    /// Reads the word lists, the blocked domains and the mode from the database and replaces
    /// the filter. `services/api` calls it at startup; every change below calls it again, so
    /// new content meets the change at once.
    pub async fn load_filter(&self) -> Result<(), AppError> {
        let mut conn = self.db.acquire().await?;
        let words = store::all_words(&mut conn).await?;
        let domains = store::blocked_domains(&mut conn).await?;
        let settings = store::settings(&mut conn).await?;
        drop(conn);
        let words = words
            .into_iter()
            .map(|(list, word, action)| {
                let list = WordList::parse(&list)
                    .ok_or_else(|| AppError::internal(format!("unknown word list {list:?}")))?;
                Ok((list, word, parse_word_action(&action)?))
            })
            .collect::<Result<Vec<_>, AppError>>()?;
        let domains = domains.into_iter().map(|row| row.domain);
        self.set_filter(Filter::from_lists(words, domains).flag_only(settings.flag_only));
        Ok(())
    }

    /// One word list, newest first (W-MOD-06). Staff only.
    pub async fn word_list(&self, actor: &Actor, list: WordList) -> Result<WordListPage, AppError> {
        actor.require(Role::Moderator)?;
        let rows = store::word_list(&mut *self.db.acquire().await?, list.as_str()).await?;
        Ok(WordListPage {
            list,
            entries: rows.into_iter().map(word_entry).collect::<Result<_, _>>()?,
        })
    }

    /// Adds a word or phrase (W1, W4). Staff only. The same key on the list is a `Conflict`
    /// that names the entry already there.
    pub async fn add_word(&self, actor: &Actor, input: NewWord) -> Result<WordEntry, AppError> {
        actor.require(Role::Moderator)?;
        let key = word_key(input.list, &input.word)?;
        let name = self.name_of(actor.id).await?;
        let list = input.list.as_str();
        let _changing = self.lists.lock().await;
        let mut tx = self.db.begin().await?;
        if store::count_words(&mut tx, list).await? >= LIST_MAX_ENTRIES {
            return Err(AppError::Conflict(format!(
                "The {} list is full: it holds at most {LIST_MAX_ENTRIES} entries. Remove one first.",
                input.list.name()
            )));
        }
        let typed = input.word.trim();
        let row = store::NewWordRow {
            list,
            word: typed,
            key: &key,
            action: input.action.as_str(),
            added_by: actor.id.0,
            added_by_name: &name,
        };
        let Some(added) = store::insert_word(&mut tx, &row).await? else {
            let existing = store::word_by_key(&mut tx, list, &key)
                .await?
                .ok_or_else(|| AppError::internal("a word list conflict without an entry"))?;
            return Err(already_listed(input.list, &existing, typed));
        };
        let mut change = ListChange::new(actor.id.0, &name, "word_added");
        change.list = Some(list);
        change.word = Some(&added.word);
        change.action = Some(&added.action);
        store::record_list_change(&mut tx, &change).await?;
        tx.commit().await?;
        tracing::info!(actor = %actor.id.0, entry = %added.id, "word list entry added");
        self.load_filter().await?;
        word_entry(added)
    }

    /// Changes what an entry does. Staff only; an unknown entry is `NotFound`.
    pub async fn change_word(
        &self,
        actor: &Actor,
        id: Uuid,
        action: WordAction,
    ) -> Result<WordEntry, AppError> {
        actor.require(Role::Moderator)?;
        let name = self.name_of(actor.id).await?;
        let _changing = self.lists.lock().await;
        let mut tx = self.db.begin().await?;
        // An entry from before the common-word guard is not changed, only removed (#422 review).
        if let Some(entry) = store::word_by_id(&mut tx, id).await?
            && let Some(list) = WordList::parse(&entry.list)
            && too_common_entry(list, &entry.word)
        {
            return Err(too_common_refusal());
        }
        let (before, changed) = store::set_word_action(&mut tx, id, action.as_str())
            .await?
            .ok_or(AppError::NotFound)?;
        let mut change = ListChange::new(actor.id.0, &name, "word_changed");
        change.list = Some(&changed.list);
        change.word = Some(&changed.word);
        change.from_action = Some(&before);
        change.action = Some(&changed.action);
        store::record_list_change(&mut tx, &change).await?;
        tx.commit().await?;
        tracing::info!(actor = %actor.id.0, entry = %id, %before, after = %changed.action,
            "word list entry changed");
        self.load_filter().await?;
        word_entry(changed)
    }

    /// Removes an entry; items already in the queue stay. Staff only; removing twice is `Ok`.
    pub async fn remove_word(&self, actor: &Actor, id: Uuid) -> Result<(), AppError> {
        actor.require(Role::Moderator)?;
        let name = self.name_of(actor.id).await?;
        let _changing = self.lists.lock().await;
        let mut tx = self.db.begin().await?;
        let Some(removed) = store::delete_word(&mut tx, id).await? else {
            return Ok(());
        };
        let mut change = ListChange::new(actor.id.0, &name, "word_removed");
        change.list = Some(&removed.list);
        change.word = Some(&removed.word);
        change.from_action = Some(&removed.action);
        store::record_list_change(&mut tx, &change).await?;
        tx.commit().await?;
        tracing::info!(actor = %actor.id.0, entry = %id, "word list entry removed");
        self.load_filter().await
    }

    /// Every blocked domain, newest first (W-MOD-07). Staff only.
    pub async fn blocked_domains(&self, actor: &Actor) -> Result<BlockedDomainList, AppError> {
        actor.require(Role::Moderator)?;
        let rows = store::blocked_domains(&mut *self.db.acquire().await?).await?;
        Ok(BlockedDomainList {
            entries: rows.into_iter().map(blocked_domain).collect(),
        })
    }

    /// Blocks a domain and its subdomains in new content (W3, W4). Staff only.
    pub async fn block_domain(
        &self,
        actor: &Actor,
        input: NewBlockedDomain,
    ) -> Result<BlockedDomain, AppError> {
        actor.require(Role::Moderator)?;
        let domain = parse_domain(&input.domain)?;
        let name = self.name_of(actor.id).await?;
        let _changing = self.lists.lock().await;
        let mut tx = self.db.begin().await?;
        if store::count_domains(&mut tx).await? >= LIST_MAX_ENTRIES {
            return Err(AppError::Conflict(format!(
                "The blocked domains list is full: it holds at most {LIST_MAX_ENTRIES} domains. Remove one first."
            )));
        }
        let added = store::insert_domain(&mut tx, &domain, actor.id.0, &name)
            .await?
            .ok_or_else(|| AppError::Conflict(format!("{domain} is already blocked.")))?;
        let mut change = ListChange::new(actor.id.0, &name, "domain_blocked");
        change.domain = Some(&domain);
        store::record_list_change(&mut tx, &change).await?;
        tx.commit().await?;
        tracing::info!(actor = %actor.id.0, %domain, "domain blocked");
        self.load_filter().await?;
        Ok(blocked_domain(added))
    }

    /// Allows a domain again in new content; removed content stays removed. Staff only;
    /// unblocking one that is not blocked is `Ok`.
    pub async fn unblock_domain(&self, actor: &Actor, domain: &str) -> Result<(), AppError> {
        actor.require(Role::Moderator)?;
        let Ok(domain) = parse_domain(domain) else {
            return Ok(());
        };
        let name = self.name_of(actor.id).await?;
        let _changing = self.lists.lock().await;
        let mut tx = self.db.begin().await?;
        if !store::delete_domain(&mut tx, &domain).await? {
            return Ok(());
        }
        let mut change = ListChange::new(actor.id.0, &name, "domain_unblocked");
        change.domain = Some(&domain);
        store::record_list_change(&mut tx, &change).await?;
        tx.commit().await?;
        tracing::info!(actor = %actor.id.0, %domain, "domain unblocked");
        self.load_filter().await
    }

    /// Flag-only mode and who changed it last (W-MOD-08). Staff read it.
    pub async fn settings(&self, actor: &Actor) -> Result<ModerationSettings, AppError> {
        actor.require(Role::Moderator)?;
        let row = store::settings(&mut *self.db.acquire().await?).await?;
        Ok(moderation_settings(row))
    }

    /// Turns flag-only mode on or off (FR-15.2). Admin only: a Moderator sees it read-only.
    pub async fn set_flag_only(
        &self,
        actor: &Actor,
        on: bool,
    ) -> Result<ModerationSettings, AppError> {
        actor.require(Role::Admin)?;
        let name = self.name_of(actor.id).await?;
        let _changing = self.lists.lock().await;
        let mut tx = self.db.begin().await?;
        let row = store::set_flag_only(&mut tx, on, actor.id.0, &name).await?;
        let mut change = ListChange::new(actor.id.0, &name, "flag_only_changed");
        change.flag_only = Some(on);
        store::record_list_change(&mut tx, &change).await?;
        tx.commit().await?;
        tracing::info!(actor = %actor.id.0, flag_only = on, "flag-only mode changed");
        self.load_filter().await?;
        Ok(moderation_settings(row))
    }

    /// The username of a logged-in user, for the snapshot next to their id (ADR 0020).
    async fn name_of(&self, user: UserId) -> Result<String, AppError> {
        Ok(self.names(&[user]).await?.remove(&user).unwrap_or_default())
    }

    /// Registers the area that owns `kind`. Called once per kind in `services/api`.
    /// Registers who has met whom (SR-20). Called once in `services/api`; without it, a user
    /// hidden from the reporter is `NotFound` as before.
    pub fn set_encounters(&self, encounters: Arc<dyn Encounters>) {
        *self
            .encounters
            .write()
            .unwrap_or_else(PoisonError::into_inner) = Some(encounters);
    }

    /// SR-20: the snapshot of a user the reporter cannot see now but has met. It holds the
    /// username only, so neither the reporter (`my_reports`) nor staff read a hidden profile
    /// through it. `NotFound` for a user the reporter never met or an unknown account, so ids
    /// cannot be probed.
    async fn met_user(
        &self,
        reporter: &Actor,
        target: UserId,
    ) -> Result<ContentSnapshot, AppError> {
        let encounters = self
            .encounters
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let Some(encounters) = encounters else {
            return Err(AppError::NotFound);
        };
        if target == reporter.id || !encounters.have_met(reporter.id, target).await? {
            return Err(AppError::NotFound);
        }
        let name = self
            .identity
            .usernames(&[target])
            .await?
            .remove(&target)
            .ok_or(AppError::NotFound)?;
        Ok(ContentSnapshot::by(
            target,
            format!("@{name} (the profile is hidden from the reporter)"),
        ))
    }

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

/// The shared word filter without the service ([`ModerationService::text_check`]).
#[derive(Clone)]
pub struct TextCheck {
    filter: Arc<RwLock<Filter>>,
}

impl TextCheck {
    /// Whether a text nobody here wrote may be shown, such as a film's title from TMDB: `false`
    /// when the filter blocks it. A flagged text is allowed and not queued: there is no author
    /// and no content to decide about.
    pub fn allows(&self, text: &str) -> bool {
        !matches!(
            self.filter
                .read()
                .unwrap_or_else(PoisonError::into_inner)
                .check(text),
            Verdict::Block(_)
        )
    }
}

/// The name stored with a queue item: the author's current username, or the owner's
/// snapshot of a deleted account's name (SR-22).
fn author_name(snapshot: &ContentSnapshot, names: &HashMap<UserId, String>) -> String {
    match snapshot.author {
        Some(author) => names.get(&author).cloned().unwrap_or_default(),
        None => snapshot.author_name.clone().unwrap_or_default(),
    }
}

fn parse_word_action(value: &str) -> Result<WordAction, AppError> {
    WordAction::parse(value)
        .ok_or_else(|| AppError::internal(format!("unknown word action {value}")))
}

fn word_entry(row: WordRow) -> Result<WordEntry, AppError> {
    Ok(WordEntry {
        id: row.id,
        list: WordList::parse(&row.list)
            .ok_or_else(|| AppError::internal(format!("unknown word list {}", row.list)))?,
        word: row.word,
        action: parse_word_action(&row.action)?,
        added_by: row.added_by,
        added_by_name: row.added_by_name,
        added_at: row.created_at,
    })
}

/// W-MOD-06.duplicate-entry: names the entry already there; the second sentence only when the
/// typed word differs from it.
fn already_listed(list: WordList, existing: &WordRow, typed: &str) -> AppError {
    let action = WordAction::parse(&existing.action).map_or("", WordAction::label);
    let mut message = format!(
        "\"{}\" is already on the {} list ({action}).",
        existing.word,
        list.name()
    );
    if typed != existing.word {
        message.push_str(&format!(
            " Matching ignores case, so \"{typed}\" is the same word."
        ));
    }
    AppError::Conflict(message)
}

fn blocked_domain(row: DomainRow) -> BlockedDomain {
    BlockedDomain {
        domain: row.domain,
        added_by: row.added_by,
        added_by_name: row.added_by_name,
        added_at: row.created_at,
        scanning: row.scanned_at.is_none(),
        scan_queued: i64::from(row.scan_queued),
    }
}

fn moderation_settings(row: store::SettingsRow) -> ModerationSettings {
    ModerationSettings {
        flag_only: row.flag_only,
        changed_by_name: row.changed_by_name,
        changed_at: row.changed_at,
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
        spoiler_mark_count: row.spoiler_mark_count,
        opened_at: row.opened_at,
        updated_at: row.updated_at,
        // Filled in by `ModerationService::link` (BG-STAFF-06).
        author_username: None,
        room: None,
        diary_entry_id: None,
    })
}

/// One queue row's context, with no messages around (BG-STAFF-06).
async fn row_context(
    (target, source): (ContentRef, Arc<dyn ContentSource>),
) -> Result<(ContentRef, Option<ContentContext>), AppError> {
    Ok((target, source.context(target.id, 0).await?))
}

fn room_view(room: ContextRoom) -> ContextRoomView {
    ContextRoomView {
        id: room.id,
        kind: room.kind,
        name: room.name,
    }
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
        restored_at: row.restored_at,
        restored_by_name: row.restored_by_name,
    })
}

/// A flag's stored matches (#467), from the four arrays `store::flags_of` reads.
fn flag_matches(
    lists: Vec<Option<String>>,
    entries: Vec<String>,
    hows: Vec<String>,
    actions: Vec<String>,
) -> Result<Vec<FlagMatch>, AppError> {
    let unknown = |what: &str, value: &str| AppError::internal(format!("unknown {what} {value:?}"));
    lists
        .into_iter()
        .zip(entries)
        .zip(hows.into_iter().zip(actions))
        .map(|((list, entry), (how, action))| {
            Ok(FlagMatch {
                list: match list {
                    Some(list) => {
                        Some(WordList::parse(&list).ok_or_else(|| unknown("word list", &list))?)
                    }
                    None => None,
                },
                entry,
                how: MatchHow::parse(&how).ok_or_else(|| unknown("match", &how))?,
                action: parse_word_action(&action)?,
            })
        })
        .collect()
}
