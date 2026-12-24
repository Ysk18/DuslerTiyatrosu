//! Film Event use cases (design section 8; FR-14.1–FR-14.4, FR-14.6, FR-14.7).

use std::collections::{HashMap, HashSet};

use chat::{RoomCard, RoomKind};
use kernel::{Actor, AppError, FilmEventId, FilmId, RoomId, UserId};
use moderation::{ContentKind, ContentRef};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::films::{FilmCards, ScreeningFilm};
use super::notices::kind;
use super::people::ScreeningUser;
use super::{CancelView, ScreeningsService, UPCOMING_EVENTS_PER_ROOM, acts_as_creator, may_manage};
use crate::domain::{self, EventTexts, ROOM_LIST_PAGE};
use crate::store::{self, events::EventFields, events::EventRow, events::NewEventRow};

/// A new Film Event (E1, FR-14.1). Times carry their UTC offset (NFR-34).
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct NewFilmEvent {
    #[schema(value_type = Uuid)]
    pub room: RoomId,
    #[schema(value_type = i64)]
    pub film: FilmId,
    #[serde(with = "time::serde::rfc3339")]
    pub starts_at: OffsetDateTime,
    pub venue_name: String,
    pub venue_address: String,
    pub festival_url: Option<String>,
    pub ticket_url: Option<String>,
    pub note: Option<String>,
}

/// The edit form of a Film Event (E4, FR-14.6): every editable field, sent whole.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct FilmEventChange {
    #[serde(with = "time::serde::rfc3339")]
    pub starts_at: OffsetDateTime,
    pub venue_name: String,
    pub venue_address: String,
    pub festival_url: Option<String>,
    pub ticket_url: Option<String>,
    pub note: Option<String>,
}

/// Why a Film Event was cancelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EventCancelReason {
    Creator,
    RoomModerator,
    RoomClosed,
    Moderation,
}

impl EventCancelReason {
    const ALL: [Self; 4] = [
        Self::Creator,
        Self::RoomModerator,
        Self::RoomClosed,
        Self::Moderation,
    ];

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Creator => "creator",
            Self::RoomModerator => "room_moderator",
            Self::RoomClosed => "room_closed",
            Self::Moderation => "moderation",
        }
    }

    fn parse(value: &str) -> Result<Self, AppError> {
        Self::ALL
            .into_iter()
            .find(|reason| reason.as_str() == value)
            .ok_or_else(|| AppError::internal(format!("unknown cancel reason {value:?}")))
    }
}

/// The caller's own part in an event, and what they may do with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
pub struct MyAttendance {
    pub going: bool,
    pub has_ticket: bool,
    /// May change or cancel (E4): the creator or a room moderator, before the start of an
    /// event that is not cancelled.
    pub can_manage: bool,
    /// May change its venue, address, links and note (SR-24, #440): only its creator, while
    /// `can_manage`. A room moderator moves or cancels it, and the apps show them those fields
    /// read-only.
    pub can_edit_texts: bool,
    /// May report it (FR-15.5): anyone but its creator, also once it started or was
    /// cancelled, since moderation refuses one's own content (FR-02.11); nobody once the
    /// creator deleted their account.
    pub can_report: bool,
}

/// One page of a room's Film Events, latest date first (FR-14.2).
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct FilmEventPage {
    pub items: Vec<FilmEvent>,
    pub page: u32,
    /// Whether the next page has events.
    pub has_more: bool,
}

/// A Film Event as its card shows it (FR-14.2). Upcoming, today, started and past come from
/// `starts_at` (E6). Film title and poster come from the catalogue.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct FilmEvent {
    #[schema(value_type = Uuid)]
    pub id: FilmEventId,
    #[schema(value_type = Uuid)]
    pub room: RoomId,
    pub film: ScreeningFilm,
    /// `None` after the creator deleted their account; `created_by_name` stays (ADR 0020).
    pub created_by: Option<ScreeningUser>,
    pub created_by_name: String,
    #[serde(with = "time::serde::rfc3339")]
    pub starts_at: OffsetDateTime,
    pub venue_name: String,
    pub venue_address: String,
    pub festival_url: Option<String>,
    pub ticket_url: Option<String>,
    pub note: Option<String>,
    /// Shown as "changed" on the card and the ticket card (FR-14.6).
    pub changed: bool,
    /// The start before the latest change that moved it ("Was 19:30"); `None` if the start
    /// never moved.
    #[serde(with = "time::serde::rfc3339::option")]
    pub previous_starts_at: Option<OffsetDateTime>,
    pub cancelled: Option<EventCancelReason>,
    /// Who cancelled it, for `creator` and `room_moderator`; `None` for the other reasons, a
    /// deleted account (then `cancelled_by_name` stays) or a user hidden from the caller (A2,
    /// then the name and the note are `None` too).
    pub cancelled_by: Option<ScreeningUser>,
    pub cancelled_by_name: Option<String>,
    /// The canceller's note; `None` without one or when the canceller is hidden from the caller.
    pub cancel_note: Option<String>,
    /// Everyone going, the same number for every viewer (A2).
    pub going_count: i64,
    /// Who is going, in the order they joined, without users blocked with the caller or
    /// suspended (FR-14.7).
    pub going: Vec<ScreeningUser>,
    pub me: MyAttendance,
}

impl ScreeningsService {
    /// E1: a room member creates a Film Event in a public or private room. The creator is the
    /// first one going, and the card goes into the room timeline (FR-11.15).
    pub async fn create_event(
        &self,
        actor: &Actor,
        input: NewFilmEvent,
    ) -> Result<FilmEvent, AppError> {
        self.count_write(actor)?;
        self.counting_create(actor, self.try_create_event(actor, input))
            .await
    }

    async fn try_create_event(
        &self,
        actor: &Actor,
        input: NewFilmEvent,
    ) -> Result<FilmEvent, AppError> {
        let membership = self.member(actor, input.room).await?;
        if membership.kind == RoomKind::Direct {
            return Err(AppError::Validation(
                "A Film Event cannot be created in a private conversation.".into(),
            ));
        }
        let id = FilmEventId(Uuid::now_v7());
        let fields = self.checked_fields(&input.as_change())?;
        let fields = fields.screen(self, actor, id).await?;
        let name = self.username(actor).await?;

        let mut tx = self.db.begin().await?;
        // SR-25: one create at a time per room, so the count below holds until the commit.
        store::lock_room_creates(&mut tx, input.room.0).await?;
        let upcoming = store::events::upcoming_in_room(&mut tx, input.room.0, self.now()).await?;
        if upcoming >= UPCOMING_EVENTS_PER_ROOM {
            return Err(AppError::Conflict(format!(
                "This room already has {UPCOMING_EVENTS_PER_ROOM} upcoming Film Events. Wait for one to take place, or cancel one."
            )));
        }
        let row = NewEventRow {
            id: id.0,
            room_id: input.room.0,
            created_by: actor.id.0,
            created_by_name: &name,
            film_id: input.film.0,
            fields: fields.as_fields(),
        };
        store::events::insert(&mut tx, &row)
            .await
            .map_err(|error| {
                if store::violates(&error, store::events::FILM_KEY) {
                    AppError::Validation("This film is not in the catalogue.".into())
                } else {
                    error.into()
                }
            })?;
        store::events::join(&mut tx, id.0, actor.id.0).await?;
        tx.commit().await?;

        // After the commit (room contract): a failed card does not undo the event.
        if let Err(error) = self
            .chat
            .post_card(actor.id, input.room, RoomCard::FilmEvent(id))
            .await
        {
            tracing::error!(%error, event = %id, "the Film Event card could not be posted");
        }
        self.event_updated(input.room, id);
        self.film_event(actor, id).await
    }

    /// One Film Event, for members of its room (A1, FR-14.7).
    pub async fn film_event(&self, actor: &Actor, id: FilmEventId) -> Result<FilmEvent, AppError> {
        let row = self.visible_event(actor, id).await?.0;
        Ok(self.views(actor, vec![row]).await?.remove(0))
    }

    /// One page of the Film Events `actor` is going to, across the rooms they can open now:
    /// not cancelled or removed, starting later or at most 36 hours ago (the ticket card
    /// window), soonest first (BG-SCR-02). [`ROOM_LIST_PAGE`] a page; `Validation` for a page
    /// outside 1 to 1000, before anything else. The rooms come from chat (A1).
    pub async fn my_events(&self, actor: &Actor, page: u32) -> Result<FilmEventPage, AppError> {
        let offset = domain::page_offset(page)?;
        let rooms = self.my_rooms(actor).await?;
        let since = self.now() - domain::TICKET_CARD_AFTER_START;
        let mut rows = store::events::mine(
            &self.db,
            actor.id.0,
            &rooms,
            since,
            offset,
            super::page_rows()?,
        )
        .await?;
        let has_more = rows.len() > ROOM_LIST_PAGE;
        rows.truncate(ROOM_LIST_PAGE);
        Ok(FilmEventPage {
            items: self.views(actor, rows).await?,
            page,
            has_more,
        })
    }

    /// One page of the room's Film Events, latest date first (FR-14.2), [`ROOM_LIST_PAGE`] a
    /// page (SEC-SCR-05). `Validation` for a page outside 1 to 1000, before the membership check.
    pub async fn room_events(
        &self,
        actor: &Actor,
        room: RoomId,
        page: u32,
    ) -> Result<FilmEventPage, AppError> {
        let offset = domain::page_offset(page)?;
        self.member(actor, room).await?;
        let mut rows =
            store::events::of_room(&self.db, room.0, offset, super::page_rows()?).await?;
        let has_more = rows.len() > ROOM_LIST_PAGE;
        rows.truncate(ROOM_LIST_PAGE);
        Ok(FilmEventPage {
            items: self.views(actor, rows).await?,
            page,
            has_more,
        })
    }

    /// E4: the creator or a room moderator changes the event before it starts. Texts and links
    /// are checked as on creation.
    pub async fn change_event(
        &self,
        actor: &Actor,
        id: FilmEventId,
        change: FilmEventChange,
    ) -> Result<FilmEvent, AppError> {
        self.count_write(actor)?;
        let (row, membership) = self.visible_event(actor, id).await?;
        if !may_manage(actor, row.created_by, &membership) {
            return Err(AppError::Forbidden);
        }
        // A started or cancelled event says so before its fields are checked.
        self.ensure_open(&row)?;
        let fields = self.checked_fields(&change)?;
        // SR-24: the texts and links are moderated as the creator's (reports, removal, a
        // suspension), so only the creator changes them; a room moderator moves the event.
        let fields = if acts_as_creator(actor, row.created_by) {
            fields.screen(self, actor, id).await?
        } else if fields.same_texts_as(&row) {
            fields
        } else {
            return Err(AppError::Validation(
                "Only the creator can change the venue, the links and the note. You can change the time or cancel the event."
                    .into(),
            ));
        };

        let mut tx = self.db.begin().await?;
        self.lock_open(&mut tx, id).await?;
        store::events::update(&mut tx, id.0, &fields.as_fields(), self.now()).await?;
        tx.commit().await?;
        self.event_updated(RoomId(row.room_id), id);
        self.notify_event(kind::EVENT_CHANGED, RoomId(row.room_id), id, Some(actor))
            .await;
        self.film_event(actor, id).await
    }

    /// E4: the creator or a room moderator cancels the event before it starts.
    /// `note` is shown with the cancelled event (BG-SCR-06).
    pub async fn cancel_event(
        &self,
        actor: &Actor,
        id: FilmEventId,
        note: Option<&str>,
    ) -> Result<FilmEvent, AppError> {
        self.count_write(actor)?;
        let (row, membership) = self.visible_event(actor, id).await?;
        if !may_manage(actor, row.created_by, &membership) {
            return Err(AppError::Forbidden);
        }
        let by_creator = acts_as_creator(actor, row.created_by);
        let reason = if by_creator {
            EventCancelReason::Creator
        } else {
            EventCancelReason::RoomModerator
        };
        let note = self
            // A Film Event is never in a private conversation (E1).
            .cancel_note(actor, by_creator, false, ContentKind::FilmEvent, id.0, note)
            .await?;
        let name = self.username(actor).await?;

        let mut tx = self.db.begin().await?;
        self.lock_open(&mut tx, id).await?;
        let by = store::events::Canceller {
            user: actor.id.0,
            name: &name,
            note: note.as_deref(),
        };
        store::events::cancel(&mut tx, id.0, reason.as_str(), self.now(), Some(&by)).await?;
        tx.commit().await?;
        self.event_updated(RoomId(row.room_id), id);
        self.notify_event(kind::EVENT_CANCELLED, RoomId(row.room_id), id, Some(actor))
            .await;
        self.film_event(actor, id).await
    }

    /// E2: a room member says "Going" until the start. Joining twice changes nothing.
    pub async fn join_event(&self, actor: &Actor, id: FilmEventId) -> Result<(), AppError> {
        self.count_write(actor)?;
        let room = RoomId(self.visible_event(actor, id).await?.0.room_id);
        let mut tx = self.db.begin().await?;
        self.lock_open(&mut tx, id).await?;
        store::events::join(&mut tx, id.0, actor.id.0).await?;
        tx.commit().await?;
        self.event_updated(room, id);
        Ok(())
    }

    /// E2: leaving until the start also drops the ticket mark. Leaving twice changes nothing.
    pub async fn leave_event(&self, actor: &Actor, id: FilmEventId) -> Result<(), AppError> {
        self.count_write(actor)?;
        let room = RoomId(self.visible_event(actor, id).await?.0.room_id);
        let mut tx = self.db.begin().await?;
        self.lock_open(&mut tx, id).await?;
        store::events::leave(&mut tx, id.0, actor.id.0).await?;
        tx.commit().await?;
        self.event_updated(room, id);
        Ok(())
    }

    /// E3: someone going marks or unmarks "I have a ticket". `Forbidden` when not going.
    pub async fn set_ticket(
        &self,
        actor: &Actor,
        id: FilmEventId,
        has_ticket: bool,
    ) -> Result<(), AppError> {
        self.count_write(actor)?;
        self.visible_event(actor, id).await?;
        if store::events::set_ticket(&self.db, id.0, actor.id.0, has_ticket).await? {
            Ok(())
        } else {
            Err(AppError::Forbidden)
        }
    }

    /// E3: the caller's ticket cards, the 20 soonest: events that are not cancelled and started
    /// at most 36 hours ago. The client hides a card after the end of the event's day in the
    /// user's own time zone (FR-14.4). Only events of rooms the caller can see now (A1): a
    /// private conversation hidden by a block sends no room event, so its participation stays
    /// and the room is asked here, once per room.
    pub async fn tickets(&self, actor: &Actor) -> Result<Vec<FilmEvent>, AppError> {
        let since = self.now() - domain::TICKET_CARD_AFTER_START;
        let rows =
            store::events::with_ticket(&self.db, actor.id.0, since, domain::TICKET_CARDS as i64)
                .await?;
        let mut seen = HashMap::new();
        let mut visible = Vec::with_capacity(rows.len());
        for row in rows {
            let shown = match seen.get(&row.room_id) {
                Some(shown) => *shown,
                None => {
                    let shown = match self.member(actor, RoomId(row.room_id)).await {
                        Ok(_) => true,
                        Err(AppError::NotFound) => false,
                        Err(error) => return Err(error),
                    };
                    seen.insert(row.room_id, shown);
                    shown
                }
            };
            if shown {
                visible.push(row);
            }
        }
        self.views(actor, visible).await
    }

    /// The event and the actor's membership of its room. `NotFound` for an unknown or removed
    /// event, a non-member and a closed room alike (A1).
    async fn visible_event(
        &self,
        actor: &Actor,
        id: FilmEventId,
    ) -> Result<(EventRow, chat::Membership), AppError> {
        let row = store::events::find(&self.db, id.0)
            .await?
            .ok_or(AppError::NotFound)?;
        let membership = self.member(actor, RoomId(row.room_id)).await?;
        Ok((row, membership))
    }

    /// Locks the event for a change; `Conflict` once it started or was cancelled (E2, E4).
    async fn lock_open(
        &self,
        conn: &mut sqlx::PgConnection,
        id: FilmEventId,
    ) -> Result<EventRow, AppError> {
        let row = store::events::lock(conn, id.0)
            .await?
            .ok_or(AppError::NotFound)?;
        self.ensure_open(&row)?;
        Ok(row)
    }

    /// `Conflict` once the event started or was cancelled (E2, E4).
    fn ensure_open(&self, row: &EventRow) -> Result<(), AppError> {
        if row.cancelled_at.is_some() {
            return Err(AppError::Conflict("This event was cancelled.".into()));
        }
        if !domain::is_event_open(self.now(), row.starts_at, false) {
            return Err(AppError::Conflict("This event has already started.".into()));
        }
        Ok(())
    }

    /// E1, E4: the start, the texts and the links, before moderation screens the texts.
    fn checked_fields(&self, input: &FilmEventChange) -> Result<CheckedFields, AppError> {
        domain::check_event_start(self.now(), input.starts_at)?;
        let texts = domain::clean_event_texts(
            &input.venue_name,
            &input.venue_address,
            input.note.as_deref(),
        )?;
        let festival_url = self.checked_link(input.festival_url.as_deref())?;
        let ticket_url = self.checked_link(input.ticket_url.as_deref())?;
        Ok(CheckedFields {
            starts_at: input.starts_at,
            texts,
            festival_url,
            ticket_url,
        })
    }

    /// An optional link: trimmed, then HTTPS only and no blocked domain (FR-15.3).
    fn checked_link(&self, url: Option<&str>) -> Result<Option<String>, AppError> {
        let Some(url) = url.map(str::trim).filter(|url| !url.is_empty()) else {
            return Ok(None);
        };
        self.moderation.check_link(url)?;
        Ok(Some(url.to_owned()))
    }

    /// The cards of `rows`, with their going lists filtered for the actor (A2).
    async fn views(&self, actor: &Actor, rows: Vec<EventRow>) -> Result<Vec<FilmEvent>, AppError> {
        let ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
        let mut going: HashMap<Uuid, Vec<store::events::Going>> = HashMap::new();
        for entry in store::events::going(&self.db, &ids).await? {
            going.entry(entry.event_id).or_default().push(entry);
        }
        let country = self.identity.me(actor).await?.country;
        let cards = FilmCards::of(
            &self.catalog,
            rows.iter().map(|row| FilmId(row.film_id)),
            &country,
        )
        .await?;
        let named: Vec<UserId> = going
            .values()
            .flatten()
            .map(|entry| UserId(entry.user_id))
            .chain(rows.iter().filter_map(|row| row.cancelled_by.map(UserId)))
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        let visible: HashSet<UserId> = self.visible(actor.id, named).await?.into_iter().collect();
        let people = self
            .people(
                actor,
                visible
                    .iter()
                    .copied()
                    .chain(rows.iter().filter_map(|row| row.created_by.map(UserId))),
            )
            .await?;
        let rooms: Vec<RoomId> = rows.iter().map(|row| RoomId(row.room_id)).collect();
        let memberships = self.memberships(actor, rooms).await?;
        let now = self.now();
        let mut views = Vec::with_capacity(rows.len());
        for row in rows {
            let entries = going.remove(&row.id).unwrap_or_default();
            let mine = entries.iter().find(|entry| entry.user_id == actor.id.0);
            let open = domain::is_event_open(now, row.starts_at, row.cancelled_at.is_some());
            let can_manage = open
                && memberships
                    .get(&RoomId(row.room_id))
                    .and_then(Option::as_ref)
                    .is_some_and(|m| may_manage(actor, row.created_by, m));
            let me = MyAttendance {
                going: mine.is_some(),
                has_ticket: mine.is_some_and(|entry| entry.has_ticket),
                can_manage,
                can_edit_texts: can_manage && acts_as_creator(actor, row.created_by),
                // A deleted creator's event stays reportable (SR-22).
                can_report: row.created_by != Some(actor.id.0),
            };
            let going_count = i64::try_from(entries.len()).unwrap_or(i64::MAX);
            let shown = entries
                .iter()
                .map(|entry| UserId(entry.user_id))
                .filter(|user| visible.contains(user))
                .filter_map(|user| people.get(user))
                .collect();
            let cancel = CancelView::of(
                row.cancel_reason.as_deref() == Some(EventCancelReason::Creator.as_str()),
                row.cancelled_by,
                row.cancelled_by_name.clone(),
                row.cancel_note.clone(),
                &visible,
                &people,
            );
            views.push(FilmEvent {
                id: FilmEventId(row.id),
                room: RoomId(row.room_id),
                film: cards.get(FilmId(row.film_id))?,
                created_by: row.created_by.and_then(|user| people.get(UserId(user))),
                created_by_name: row.created_by_name,
                starts_at: row.starts_at,
                venue_name: row.venue_name,
                venue_address: row.venue_address,
                festival_url: row.festival_url,
                ticket_url: row.ticket_url,
                note: row.note,
                changed: row.changed_at.is_some(),
                // The start before the latest move (BG-SCR-05).
                previous_starts_at: row.previous_starts_at,
                cancelled_by: cancel.by,
                cancelled_by_name: cancel.name,
                cancel_note: cancel.note,
                cancelled: row
                    .cancel_reason
                    .as_deref()
                    .map(EventCancelReason::parse)
                    .transpose()?,
                going_count,
                going: shown,
                me,
            });
        }
        Ok(views)
    }
}

impl NewFilmEvent {
    fn as_change(&self) -> FilmEventChange {
        FilmEventChange {
            starts_at: self.starts_at,
            venue_name: self.venue_name.clone(),
            venue_address: self.venue_address.clone(),
            festival_url: self.festival_url.clone(),
            ticket_url: self.ticket_url.clone(),
            note: self.note.clone(),
        }
    }
}

/// Fields that passed the rules of E1; [`CheckedFields::screen`] runs the content filter.
struct CheckedFields {
    starts_at: OffsetDateTime,
    texts: EventTexts,
    festival_url: Option<String>,
    ticket_url: Option<String>,
}

impl CheckedFields {
    /// M1: the venue, the note and the links go through the content filter as one text of the
    /// event, the same text moderation's snapshot shows. The links were checked on their own
    /// already; here moderation also indexes them, so a domain blocked later finds the event
    /// (FR-15.4).
    async fn screen(
        self,
        service: &ScreeningsService,
        actor: &Actor,
        id: FilmEventId,
    ) -> Result<Self, AppError> {
        let mut text = format!("{}\n{}", self.texts.venue_name, self.texts.venue_address);
        let extra = [
            self.texts.note.as_deref(),
            self.festival_url.as_deref(),
            self.ticket_url.as_deref(),
        ];
        for line in extra.into_iter().flatten() {
            text.push('\n');
            text.push_str(line);
        }
        let target = ContentRef {
            kind: ContentKind::FilmEvent,
            id: id.0,
        };
        service.moderation.screen(actor.id, target, &text).await?;
        Ok(self)
    }

    /// Whether the venue, the address, the note and the links are the stored ones (SR-24).
    fn same_texts_as(&self, row: &EventRow) -> bool {
        let wanted = self.as_fields();
        wanted.venue_name == row.venue_name
            && wanted.venue_address == row.venue_address
            && wanted.note == row.note.as_deref()
            && wanted.festival_url == row.festival_url.as_deref()
            && wanted.ticket_url == row.ticket_url.as_deref()
    }

    fn as_fields(&self) -> EventFields<'_> {
        EventFields {
            starts_at: self.starts_at,
            venue_name: &self.texts.venue_name,
            venue_address: &self.texts.venue_address,
            festival_url: self.festival_url.as_deref(),
            ticket_url: self.ticket_url.as_deref(),
            note: self.texts.note.as_deref(),
        }
    }
}
