//! Use cases of the notification area (WBS-12.1). Design:
//! `docs/superpowers/specs/2026-11-28-notification-backend-design.md`.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use identity::{AccountType, IdentityService, VerificationService};
use kernel::{
    Actor, AppError, DomainEvent, FilmEventId, FilmId, MessageId, MovieNightId, RoomId, UserId,
    VerificationDecision,
};
use realtime::{Envelope, Hub, Topic};
use sqlx::PgPool;
use time::{Date, Duration, OffsetDateTime, UtcOffset};
use uuid::Uuid;

use crate::domain::{
    self, CONTENT_KINDS, KEEP_DAYS, NotificationDeletedFrame, NotificationFrame, NotificationKind,
    NotificationPage, NotificationReadFrame, NotificationUser, NotificationView, PAGE, POSTER_MAX,
    UnreadCount,
};
use crate::photos::NotificationPhotos;
use crate::release::{self, ReleaseWatchers};
use crate::store::{self, NewRow, Row};
use crate::subjects::{NoticeSubjects, SubjectOf};

/// The answer to a page outside 1 to [`domain::MAX_PAGE`].
pub(crate) const PAGE_RULE: &str = "`page` is a whole number from 1 to 1000.";

/// Use cases of the notification area. Other crates reach notification data only through this
/// type; notifications are created only from domain events (`handle_event`).
#[derive(Clone)]
pub struct NotificationService {
    db: PgPool,
    identity: IdentityService,
    verification: VerificationService,
    hub: Hub,
    /// Who waits for a film released today (FR-06.7); set by `services/api`.
    release_watchers: Option<Arc<dyn ReleaseWatchers>>,
    /// What a notice's room, night, event, review or list is called (BG-SOC-07); set by
    /// `services/api`. Without it notices use the generic texts.
    subjects: Option<Arc<dyn NoticeSubjects>>,
    /// The profile photos of the users notices are about (#485); set by `services/api`. Without
    /// it notices show initials.
    photos: Option<Arc<dyn NotificationPhotos>>,
}

/// A notification for one recipient, before the checks.
struct Notice {
    recipient: UserId,
    kind: NotificationKind,
    actor: Option<UserId>,
    target_kind: &'static str,
    target_id: Uuid,
    room: Option<Uuid>,
    detail: Option<String>,
    about: About,
    event_key: String,
    /// The event's own id when it has one; otherwise the key.
    source: Option<String>,
}

/// What a notice keeps of its subject (BG-SOC-07, BG-SOC-08).
#[derive(Debug, Clone, Default)]
struct About {
    /// The stored name (`domain::subject`).
    phrase: Option<String>,
    film: Option<FilmId>,
    poster_path: Option<String>,
}

impl About {
    fn of_film(film: FilmId, poster_path: Option<String>) -> Self {
        Self {
            phrase: None,
            film: Some(film),
            poster_path: poster_path.filter(|path| path.chars().count() <= POSTER_MAX),
        }
    }
}

impl Notice {
    fn new(
        recipient: UserId,
        kind: NotificationKind,
        target_kind: &'static str,
        target_id: Uuid,
    ) -> Self {
        Self {
            recipient,
            kind,
            actor: None,
            target_kind,
            target_id,
            room: None,
            detail: None,
            about: About::default(),
            event_key: format!("{}:{target_id}", kind.as_str()),
            source: None,
        }
    }
}

impl NotificationService {
    pub fn new(
        db: PgPool,
        identity: IdentityService,
        verification: VerificationService,
        hub: Hub,
    ) -> Self {
        Self {
            db,
            identity,
            verification,
            hub,
            release_watchers: None,
            subjects: None,
            photos: None,
        }
    }

    /// Lets `ReleaseUpcoming` remind the film's watchers (FR-06.7). Without it the event is
    /// logged and dropped.
    pub fn with_release_watchers(mut self, watchers: Arc<dyn ReleaseWatchers>) -> Self {
        self.release_watchers = Some(watchers);
        self
    }

    /// Sets where the names of a notice's subject come from (BG-SOC-07; `NoticeSubjectsAdapter`
    /// in `services/api`). Without it, or when a lookup fails, the notice uses the generic text.
    pub fn with_subjects(mut self, subjects: Arc<dyn NoticeSubjects>) -> Self {
        self.subjects = Some(subjects);
        self
    }

    /// Sets where the photos of the users notices are about come from (#485;
    /// `ProfileNotificationPhotos` in `services/api`). Without it, or when the lookup fails,
    /// notices show initials.
    pub fn with_photos(mut self, photos: Arc<dyn NotificationPhotos>) -> Self {
        self.photos = Some(photos);
        self
    }

    /// Turns a domain event into the notifications it causes, or hides the ones it makes
    /// invisible (FR-12.1, FR-12.5). `services/api` calls it for every event; other events are
    /// ignored. Handling the same event twice is harmless (FR-12.6).
    pub async fn handle_event(&self, event: &DomainEvent) -> Result<(), AppError> {
        match event {
            DomainEvent::MatchRequested { requester, target } => {
                let mut notice = Notice::new(
                    *target,
                    NotificationKind::MatchRequested,
                    "user",
                    requester.0,
                );
                notice.actor = Some(*requester);
                self.notify(notice).await
            }
            // A pending request was withdrawn (#136): its unread notice goes, so the target is
            // not sent to a request that no longer exists, and their open lists and bells drop
            // it at once (FR-12.9). A read one stays in the history.
            DomainEvent::MatchRequestWithdrawn { requester, target } => {
                let deleted =
                    store::delete_unread_match_request(&self.db, target.0, requester.0).await?;
                self.announce_deleted(deleted).await;
                Ok(())
            }
            // `a` asked first; `b` accepted, or asked back (recommender `announce_match`), so
            // `b`'s notice of the request is answered (BG-SOC-05).
            DomainEvent::MatchApproved { a, b } => {
                let mut notice = Notice::new(*a, NotificationKind::MatchApproved, "user", b.0);
                notice.actor = Some(*b);
                let notified = self.notify(notice).await;
                // A failed read must not hide a failed notice: it is logged, and the notice's
                // result is what the caller sees.
                if let Err(error) = self.read_match_request(*b, *a).await {
                    tracing::error!(%error, "an answered match request stayed unread");
                }
                notified
            }
            // Only the target's own notice: the requester never learns of a decline (FR-09.4).
            DomainEvent::MatchRequestDeclined { requester, target } => {
                self.read_match_request(*target, *requester).await
            }
            DomainEvent::DirectMessageSent {
                room,
                message,
                author,
                recipient,
            } => {
                let mut notice = Notice::new(
                    *recipient,
                    NotificationKind::DirectMessage,
                    "conversation",
                    room.0,
                );
                notice.actor = Some(*author);
                notice.room = Some(room.0);
                notice.source = Some(message.0.to_string());
                self.notify(notice).await
            }
            DomainEvent::RoomModeratorAppointed { room, user } => {
                let mut notice =
                    Notice::new(*user, NotificationKind::RoomModerator, "room", room.0);
                notice.room = Some(room.0);
                notice.about = self.about(notice.kind, "room", room.0).await;
                self.notify(notice).await
            }
            // The previous owner left or deleted their account (FR-11.7, BG-CHAT-13).
            DomainEvent::RoomOwnerChanged { room, owner } => {
                let mut notice = Notice::new(*owner, NotificationKind::RoomOwner, "room", room.0);
                notice.room = Some(room.0);
                notice.about = self.about(notice.kind, "room", room.0).await;
                self.notify(notice).await
            }
            // FR-11.17: the author learns that their message was marked; the marker is not
            // named. A removed mark takes its unread notice with it, like a withdrawn request.
            DomainEvent::SpoilerMarked {
                room,
                message,
                author,
            } => {
                let mut notice =
                    Notice::new(*author, NotificationKind::SpoilerMarked, "room", room.0);
                notice.room = Some(room.0);
                notice.about = self.about(notice.kind, "room", room.0).await;
                notice.event_key = spoiler_key(*message);
                self.notify(notice).await
            }
            DomainEvent::SpoilerMarkRemoved {
                message, author, ..
            } => {
                let deleted =
                    store::delete_unread_with_key(&self.db, author.0, &spoiler_key(*message))
                        .await?;
                self.announce_deleted(deleted).await;
                Ok(())
            }
            DomainEvent::RoomMemberRemoved { room, user } => {
                let deleted = store::delete_of_member(&self.db, user.0, room.0).await?;
                self.announce_deleted(deleted).await;
                // No `room`: the notice stays after the room's other notices went.
                let mut notice =
                    Notice::new(*user, NotificationKind::RemovedFromRoom, "room", room.0);
                notice.about = self.about(notice.kind, "room", room.0).await;
                self.notify(notice).await
            }
            DomainEvent::RoomMemberLeft { room, user } => {
                let deleted = store::delete_of_member(&self.db, user.0, room.0).await?;
                self.announce_deleted(deleted).await;
                Ok(())
            }
            DomainEvent::RoomClosed { room } => {
                let deleted = store::delete_of_room(&self.db, room.0).await?;
                self.announce_deleted(deleted).await;
                Ok(())
            }
            DomainEvent::ContentRemoved {
                author,
                kind,
                id,
                reason,
            } => {
                let Some(target_kind) = CONTENT_KINDS.into_iter().find(|k| k == kind) else {
                    tracing::warn!(
                        kind,
                        "a removal of an unknown content kind; no notification"
                    );
                    return Ok(());
                };
                let mut deleted = store::delete_of_target(&self.db, target_kind, *id).await?;
                if target_kind == "room" {
                    deleted.extend(store::delete_of_room(&self.db, *id).await?);
                }
                self.announce_deleted(deleted).await;
                let mut notice =
                    Notice::new(*author, NotificationKind::ContentRemoved, target_kind, *id);
                notice.event_key = format!("content_removed:{target_kind}:{id}");
                notice.detail = Some(domain::detail(reason));
                notice.about = self.about(notice.kind, target_kind, *id).await;
                self.notify(notice).await
            }
            DomainEvent::ScreeningNotice {
                kind,
                room,
                target,
                recipients,
            } => {
                let Some((kind, target_kind)) = NotificationKind::of_screening(kind) else {
                    tracing::warn!(kind, "an unknown screening notice; no notification");
                    return Ok(());
                };
                if recipients.is_empty() {
                    return Ok(());
                }
                let about = self.about(kind, target_kind, *target).await;
                for recipient in recipients {
                    let mut notice = Notice::new(*recipient, kind, target_kind, *target);
                    notice.room = Some(room.0);
                    notice.about = about.clone();
                    self.notify(notice).await?;
                }
                Ok(())
            }
            // From the platform, not a user: no actor (the deciding Admin is not shown), so no
            // block or suspension check applies. The reason is what the applicant already reads
            // on their status card (plan stage 3; FR-03.2, FR-04.6).
            DomainEvent::VerificationDecided {
                user,
                application,
                decision,
                reason,
            } => {
                let (kind, name) = match decision {
                    VerificationDecision::Approved => {
                        (NotificationKind::VerificationApproved, "approved")
                    }
                    VerificationDecision::Rejected => {
                        (NotificationKind::VerificationRejected, "rejected")
                    }
                    VerificationDecision::Revoked => {
                        (NotificationKind::VerificationRevoked, "revoked")
                    }
                };
                let mut notice = Notice::new(*user, kind, "verification", *application);
                notice.event_key = format!("verification:{application}:{name}");
                notice.detail = reason
                    .as_deref()
                    .map(domain::detail)
                    .filter(|reason| !reason.is_empty());
                self.notify(notice).await
            }
            DomainEvent::ReleaseUpcoming { film } => self.remind_release(*film).await,
            // FR-15.8 (moderation decisions design, section 5): each reporter learns only that
            // the item was reviewed. The target is the queue item, never the reported content,
            // so the notice tells nothing about the decision (D7) and a removal leaves it alone.
            DomainEvent::ReportsReviewed { item, reporters } => {
                let reporters: HashSet<UserId> = reporters.iter().copied().collect();
                for reporter in reporters {
                    let mut notice =
                        Notice::new(reporter, NotificationKind::ReportReviewed, "report", *item);
                    notice.event_key = format!("report_reviewed:{item}");
                    // One reporter's failure does not hold up the others.
                    if let Err(error) = self.notify(notice).await {
                        tracing::error!(%error, %item, "a report reviewed notice failed");
                    }
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// FR-06.7: everyone with `film` on their watchlist hears on its release day, with a link
    /// to the film. The key holds the day in Istanbul, so the same event again (a retry, a
    /// second run of the hourly job) changes nothing, even after the notice was read.
    async fn remind_release(&self, film: FilmId) -> Result<(), AppError> {
        let Some(source) = &self.release_watchers else {
            tracing::warn!(
                film = film.0,
                "no watchlist source; release reminder dropped"
            );
            return Ok(());
        };
        let Some(released) = source.released(film).await? else {
            tracing::warn!(
                film = film.0,
                "a released film is not in the catalogue; no reminder"
            );
            return Ok(());
        };
        let key = format!(
            "release:{}:{}",
            film.0,
            release_day(OffsetDateTime::now_utc())
        );
        let watchers: Vec<Uuid> = released
            .watchers
            .iter()
            .map(|user| user.0)
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        let told = store::recipients_with_key(&self.db, &watchers, &key).await?;
        let title = domain::detail(&released.title);
        for user in watchers.into_iter().filter(|user| !told.contains(user)) {
            let mut notice = Notice::new(
                UserId(user),
                NotificationKind::ReleaseReminder,
                "film",
                release::film_target(film),
            );
            notice.event_key = key.clone();
            notice.detail = Some(title.clone()).filter(|title| !title.is_empty());
            notice.about = About::of_film(film, released.poster_path.clone());
            // One watcher's failure does not hold up the others.
            if let Err(error) = self.notify(notice).await {
                tracing::error!(%error, film = film.0, "a release reminder failed");
            }
        }
        Ok(())
    }

    /// Page `page` (from 1) of `actor`'s notifications, newest first, with the unread counter
    /// (FR-12.4). Notifications caused by a user blocked with `actor` are left out (FR-12.5).
    pub async fn list(&self, actor: &Actor, page: u32) -> Result<NotificationPage, AppError> {
        self.page(actor, page, false).await
    }

    /// Like `list`, with only the unread notifications: the "Unread" tab (W-NOTIF-02).
    pub async fn list_unread(
        &self,
        actor: &Actor,
        page: u32,
    ) -> Result<NotificationPage, AppError> {
        self.page(actor, page, true).await
    }

    async fn page(
        &self,
        actor: &Actor,
        page: u32,
        unread_only: bool,
    ) -> Result<NotificationPage, AppError> {
        if !domain::valid_page(page) {
            return Err(AppError::Validation(PAGE_RULE.into()));
        }
        let hidden = self.hidden(actor.id).await?;
        let offset = i64::from(page - 1) * PAGE;
        // One more than a page tells whether another page follows.
        let mut rows =
            store::page(&self.db, actor.id.0, &hidden, unread_only, PAGE + 1, offset).await?;
        let has_more = rows.len() > PAGE as usize;
        rows.truncate(PAGE as usize);
        let unread = store::unread(&self.db, actor.id.0, &hidden).await?;
        Ok(NotificationPage {
            items: self.views(actor.id, rows).await?,
            page,
            has_more,
            unread,
        })
    }

    /// The bell's counter (FR-12.9).
    pub async fn unread(&self, actor: &Actor) -> Result<UnreadCount, AppError> {
        let hidden = self.hidden(actor.id).await?;
        Ok(UnreadCount {
            unread: store::unread(&self.db, actor.id.0, &hidden).await?,
        })
    }

    /// `actor` opened notification `id` (FR-12.4). Someone else's, an unknown or a hidden one
    /// is `NotFound`. The user's other connections get `notification.read`.
    pub async fn mark_read(&self, actor: &Actor, id: Uuid) -> Result<(), AppError> {
        let hidden = self.hidden(actor.id).await?;
        if !store::mark_read(&self.db, id, actor.id.0, &hidden).await? {
            return Err(AppError::NotFound);
        }
        let unread = store::unread(&self.db, actor.id.0, &hidden).await?;
        self.push(
            actor.id,
            "notification.read",
            &NotificationReadFrame {
                id: Some(id),
                unread,
            },
        );
        Ok(())
    }

    /// Called by chat when `actor` reads private conversation `room` (BG-CHAT-14): their unread
    /// `direct_message` notice of it is marked read, and their other connections get
    /// `notification.read` with its id and the new counter. Nothing to mark is `Ok`.
    /// A hidden notice (blocked or suspended author) stays unread, as with `mark_read`.
    /// The caller has checked the membership.
    pub async fn mark_conversation_read(
        &self,
        actor: &Actor,
        room: kernel::RoomId,
    ) -> Result<(), AppError> {
        let hidden = self.hidden(actor.id).await?;
        let read = store::mark_read_of_room(&self.db, actor.id.0, room.0, &hidden).await?;
        if read.is_empty() {
            return Ok(());
        }
        let unread = store::unread(&self.db, actor.id.0, &hidden).await?;
        for id in read {
            self.push(
                actor.id,
                "notification.read",
                &NotificationReadFrame {
                    id: Some(id),
                    unread,
                },
            );
        }
        Ok(())
    }

    /// "Mark all as read" (FR-12.4).
    pub async fn mark_all_read(&self, actor: &Actor) -> Result<(), AppError> {
        store::mark_all_read(&self.db, actor.id.0).await?;
        self.push(
            actor.id,
            "notification.read",
            &NotificationReadFrame {
                id: None,
                unread: 0,
            },
        );
        Ok(())
    }

    /// Deletes the notifications not updated for 90 days before `now` (FR-12.8); returns how
    /// many. The hourly job in `services/api` calls it.
    pub async fn delete_older_than(&self, now: OffsetDateTime) -> Result<u64, AppError> {
        Ok(store::delete_updated_before(&self.db, now - Duration::days(KEEP_DAYS)).await?)
    }

    /// The name and film a notice of `kind` about `id` keeps (BG-SOC-07, BG-SOC-08), asked once
    /// per event, never per recipient or per read. Empty, and so the generic text, without the
    /// port, for a target without a name and when the lookup fails: a missing name never holds
    /// back the notice.
    async fn about(&self, kind: NotificationKind, target_kind: &str, id: Uuid) -> About {
        let Some(subjects) = &self.subjects else {
            return About::default();
        };
        let of = match target_kind {
            "room" => SubjectOf::Room(RoomId(id)),
            "movie_night" => SubjectOf::MovieNight(MovieNightId(id)),
            "film_event" => SubjectOf::FilmEvent(FilmEventId(id)),
            "review" => SubjectOf::Review(id),
            "list" => SubjectOf::List(id),
            _ => return About::default(),
        };
        match subjects.subject(of).await {
            Ok(subject) => About {
                phrase: domain::subject(kind, target_kind, &subject),
                ..subject.film.map_or_else(About::default, |film| {
                    About::of_film(film.id, film.poster_path)
                })
            },
            Err(error) => {
                tracing::warn!(%error, ?of, "could not read what a notice is about");
                About::default()
            }
        }
    }

    /// Checks who caused `notice`, stores it, then delivers it live (UC-12.1).
    async fn notify(&self, notice: Notice) -> Result<(), AppError> {
        if let Some(actor) = notice.actor {
            if actor == notice.recipient {
                return Ok(());
            }
            let policy = self.identity.policy();
            // FR-12.5: nothing from a suspended user, or across a block.
            if policy.is_suspended(actor).await?
                || policy.is_blocked(actor, notice.recipient).await?
            {
                return Ok(());
            }
        }
        let source = notice.source.as_deref().unwrap_or(&notice.event_key);
        let new = NewRow {
            recipient: notice.recipient.0,
            kind: notice.kind.as_str(),
            actor: notice.actor.map(|a| a.0),
            target_kind: notice.target_kind,
            target_id: notice.target_id,
            room: notice.room,
            detail: notice.detail.as_deref(),
            subject: notice.about.phrase.as_deref(),
            film: notice.about.film.map(|film| film.0),
            poster_path: notice.about.poster_path.as_deref(),
            event_key: &notice.event_key,
            source,
            combine: notice.kind == NotificationKind::DirectMessage,
            refresh: notice.kind == NotificationKind::ContentRemoved,
        };
        let row = match store::insert(&self.db, &new).await {
            Ok(Some(row)) => row,
            // The same event again (FR-12.6).
            Ok(None) => return Ok(()),
            // The recipient or the actor is gone (account deleted in between). A missing film is
            // a defect instead, so it goes on as an error.
            Err(sqlx::Error::Database(error))
                if error.is_foreign_key_violation()
                    && error.constraint() != Some(store::FILM_KEY) =>
            {
                return Ok(());
            }
            Err(error) => return Err(error.into()),
        };
        let created = row.created;
        let hidden = self.hidden(notice.recipient).await?;
        let unread = store::unread(&self.db, notice.recipient.0, &hidden).await?;
        let view = self.views(notice.recipient, vec![row]).await?.remove(0);
        let kind = if created {
            "notification.created"
        } else {
            "notification.updated"
        };
        self.push(
            notice.recipient,
            kind,
            &NotificationFrame {
                notification: view,
                unread,
            },
        );
        Ok(())
    }

    /// `recipient` answered `requester`'s match request: their unread notice of it is marked
    /// read, and their open clients get `notification.read` with the new counter (BG-SOC-05).
    /// Nothing to mark is `Ok`.
    async fn read_match_request(
        &self,
        recipient: UserId,
        requester: UserId,
    ) -> Result<(), AppError> {
        let read = store::mark_read_match_request(&self.db, recipient.0, requester.0).await?;
        if read.is_empty() {
            return Ok(());
        }
        let hidden = self.hidden(recipient).await?;
        let unread = store::unread(&self.db, recipient.0, &hidden).await?;
        for id in read {
            self.push(
                recipient,
                "notification.read",
                &NotificationReadFrame {
                    id: Some(id),
                    unread,
                },
            );
        }
        Ok(())
    }

    /// Tells the open clients of each recipient in `deleted` which of their notifications went,
    /// with their new counter (`notification.deleted`). The rows are gone already: a recipient
    /// whose counter cannot be read is logged and skipped, and their clients catch up on reload.
    async fn announce_deleted(&self, deleted: Vec<store::Deleted>) {
        let mut by_recipient: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
        for row in deleted {
            by_recipient
                .entry(row.recipient_id)
                .or_default()
                .push(row.id);
        }
        for (recipient, ids) in by_recipient {
            let recipient = UserId(recipient);
            let unread = match self.hidden(recipient).await {
                Ok(hidden) => store::unread(&self.db, recipient.0, &hidden).await,
                Err(error) => {
                    tracing::error!(?error, "could not read the hidden users of a recipient");
                    continue;
                }
            };
            match unread {
                Ok(unread) => self.push(
                    recipient,
                    "notification.deleted",
                    &NotificationDeletedFrame { ids, unread },
                ),
                Err(error) => {
                    tracing::error!(?error, "could not count a recipient's notifications")
                }
            }
        }
    }

    /// The users whose notifications `user` does not see: blocked in either direction (FR-12.5)
    /// or suspended now.
    async fn hidden(&self, user: UserId) -> Result<Vec<Uuid>, AppError> {
        let policy = self.identity.policy();
        let mut hidden = policy.blocked_with(user).await?;
        // Suspended users leave the list while the suspension lasts, as their reviews leave the
        // film pages (SEC-03); the rows stay and come back when it ends.
        hidden.extend(policy.suspended_now().await?);
        Ok(hidden.into_iter().map(|u| u.0).collect())
    }

    /// The views of `rows`, `reader`'s notifications, with the actors' names, blue ticks (with
    /// their account types) and the photos `reader` may see read once.
    async fn views(
        &self,
        reader: UserId,
        rows: Vec<Row>,
    ) -> Result<Vec<NotificationView>, AppError> {
        let actors: Vec<UserId> = rows
            .iter()
            .filter_map(|row| row.actor_id.map(UserId))
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        // One page holds at most 20 rows, so both lookups stay small (BG-SOC-09).
        let (names, account_types): (HashMap<UserId, String>, HashMap<UserId, AccountType>) =
            if actors.is_empty() {
                Default::default()
            } else {
                (
                    self.identity.usernames(&actors).await?,
                    self.verification.account_types(&actors).await?,
                )
            };
        let photos = self.photos_of(reader, &actors).await;
        rows.into_iter()
            .map(|row| {
                let kind = NotificationKind::parse(&row.kind).ok_or_else(|| {
                    AppError::Internal(format!("unknown notification kind {}", row.kind).into())
                })?;
                let actor = row.actor_id.map(UserId).and_then(|id| {
                    names.get(&id).map(|username| {
                        let account_type = account_types.get(&id).copied();
                        NotificationUser {
                            id,
                            username: username.clone(),
                            verified: account_type.is_some(),
                            account_type,
                            photo_version: photos.get(&id).cloned(),
                        }
                    })
                });
                let parts = domain::parts(
                    kind,
                    actor.as_ref().map(|a| a.username.as_str()),
                    row.count,
                    &row.target_kind,
                    row.detail.as_deref(),
                    row.subject.as_deref(),
                );
                Ok(NotificationView {
                    id: row.id,
                    kind,
                    text: domain::joined(&parts),
                    parts,
                    actor,
                    // Reminders from before the column have their film in the target only.
                    film: row.film_id.or_else(|| {
                        (row.target_kind == "film").then(|| release::film_of(row.target_id))
                    }),
                    poster_path: row.poster_path,
                    target_kind: row.target_kind,
                    target_id: row.target_id,
                    room: row.room_id,
                    count: row.count,
                    read: row.read,
                    time: row.updated_at,
                })
            })
            .collect()
    }

    /// The photo versions `reader` may see of `users`. A photo is decoration: when they cannot be
    /// read, the notices go out with initials instead of failing.
    async fn photos_of(&self, reader: UserId, users: &[UserId]) -> HashMap<UserId, String> {
        let Some(photos) = self.photos.as_ref().filter(|_| !users.is_empty()) else {
            return HashMap::new();
        };
        photos
            .photo_versions(reader, users)
            .await
            .unwrap_or_else(|error| {
                tracing::warn!(%error, "could not read the profile photos of notifications");
                HashMap::new()
            })
    }

    fn push(&self, user: UserId, kind: &str, data: &impl serde::Serialize) {
        match serde_json::to_value(data) {
            Ok(data) => {
                self.hub.publish(
                    Topic::User(user),
                    Envelope {
                        kind: kind.into(),
                        data,
                    },
                );
            }
            Err(error) => tracing::error!(%error, kind, "could not serialize a notification frame"),
        }
    }
}

/// The key of the notice about the spoiler mark on `message`: one per message (FR-12.6).
fn spoiler_key(message: MessageId) -> String {
    format!("spoiler_marked:{}", message.0)
}

/// The release day in Istanbul, as catalog's job counts it (`catalog::today_in_istanbul`;
/// Turkey keeps UTC+3 all year).
fn release_day(now: OffsetDateTime) -> Date {
    now.to_offset(UtcOffset::from_hms(3, 0, 0).unwrap_or(UtcOffset::UTC))
        .date()
}
