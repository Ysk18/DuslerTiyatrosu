//! Use cases of the screenings area. Other crates reach screenings data only through
//! [`ScreeningsService`].

use std::sync::Arc;

use catalog::CatalogService;
use chat::{ChatService, Membership};
use identity::config::{Clock, SystemClock};
use identity::{IdentityService, KeyedLimit, Quota, VerificationService};
use kernel::{Actor, AppError, EventBus, RoomId, UserId};
use moderation::ModerationService;
use sqlx::PgPool;
use time::OffsetDateTime;

pub mod due;
pub mod events;
pub mod films;
pub mod nights;
mod notices;
pub mod people;
mod room_events;
pub mod sources;

use films::GroupFilms;

use crate::photos::ScreeningPhotos;

/// Writes per user and minute on every screenings write route (SEC-SCR-01, FR-02.9): enough
/// for swiping through ten candidates, too few to flood a room.
pub const WRITES_PER_MINUTE: u32 = 60;

/// Movie Nights and Film Events one user creates per hour, together (SR-25, SEC-SCR-01): each
/// one posts a card in the room and a notice to every member. A refused or failed create is
/// not counted.
pub const CREATES_PER_HOUR: u32 = 10;

/// Open Movie Nights a room holds at once (voting, waiting for the pick, scheduled or live), and
/// upcoming Film Events (SR-25). A night that ends or is cancelled makes room for a new one.
pub const OPEN_NIGHTS_PER_ROOM: i64 = 5;
pub const UPCOMING_EVENTS_PER_ROOM: i64 = 10;

/// Use cases of the screenings area. Other crates reach screenings data only through this type.
#[derive(Clone)]
pub struct ScreeningsService {
    pub(crate) db: PgPool,
    pub(crate) identity: IdentityService,
    /// The blue tick next to every name (FR-03.4).
    pub(crate) verification: VerificationService,
    /// Film cards (`summaries`); the film foreign keys keep every referenced film there.
    pub(crate) catalog: CatalogService,
    pub(crate) chat: ChatService,
    pub(crate) moderation: ModerationService,
    pub(crate) films: Arc<dyn GroupFilms>,
    /// SEC-SCR-01: writes per user; idle keys are forgotten by `jobs::hourly`.
    pub(crate) write_limit: KeyedLimit,
    /// SR-25: new nights and events per user; idle keys are forgotten by `jobs::hourly`.
    pub(crate) create_limit: KeyedLimit,
    clock: Arc<dyn Clock>,
    /// Where the notices go (design J2); `None` publishes nothing (tests that do not read them).
    pub(crate) events: Option<EventBus>,
    /// The profile photos next to the names (#483); `None` until [`Self::with_photos`], then
    /// every `photo_version` is `null`.
    photos: Option<Arc<dyn ScreeningPhotos>>,
}

impl ScreeningsService {
    pub fn new(
        db: PgPool,
        identity: IdentityService,
        verification: VerificationService,
        catalog: CatalogService,
        chat: ChatService,
        moderation: ModerationService,
        films: Arc<dyn GroupFilms>,
    ) -> Self {
        Self {
            db,
            identity,
            verification,
            catalog,
            chat,
            moderation,
            films,
            write_limit: KeyedLimit::new(
                "screenings_write_per_user",
                Quota::per_minute(WRITES_PER_MINUTE),
            ),
            create_limit: KeyedLimit::new(
                "screenings_create_per_user",
                Quota::per_hour(CREATES_PER_HOUR),
            ),
            clock: Arc::new(SystemClock),
            events: None,
            photos: None,
        }
    }

    /// Sets where the profile photos of the people come from (`ProfileScreeningPhotos` in
    /// `services/api`, #483).
    pub fn with_photos(mut self, photos: Arc<dyn ScreeningPhotos>) -> Self {
        self.photos = Some(photos);
        self
    }

    /// Publishes the notices (`ScreeningNotice`, design J2) on the shared bus (`services/api`).
    pub fn with_events(mut self, bus: EventBus) -> Self {
        self.events = Some(bus);
        self
    }

    /// Replaces the clock (tests pass `identity::testing::FixedClock`).
    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.clock = clock;
        self
    }

    /// Counts one write of `actor` (SEC-SCR-01); over the limit is `RateLimited` (`429`).
    pub(crate) fn count_write(&self, actor: &Actor) -> Result<(), AppError> {
        self.write_limit.check(&actor.id.to_string())
    }

    /// Runs `create` under the create limit (SR-25): over it is `RateLimited` (`429`); a create
    /// that fails gives its attempt back.
    pub(crate) async fn counting_create<T>(
        &self,
        actor: &Actor,
        create: impl Future<Output = Result<T, AppError>>,
    ) -> Result<T, AppError> {
        let key = actor.id.to_string();
        self.create_limit.check(&key)?;
        let created = create.await;
        if created.is_err() {
            self.create_limit.refund(&key);
        }
        created
    }

    pub(crate) fn now(&self) -> OffsetDateTime {
        self.clock.now()
    }

    /// A1: the actor's membership of `room`; `NotFound` for a non-member or a closed room.
    pub(crate) async fn member(&self, actor: &Actor, room: RoomId) -> Result<Membership, AppError> {
        self.chat.ensure_member(actor.id, room).await
    }

    /// A1 across rooms: the open rooms the actor is a member of and can open now, without the
    /// private conversations a block hides (chat's `rooms_of`, BG-CHAT-15).
    pub(crate) async fn my_rooms(&self, actor: &Actor) -> Result<Vec<uuid::Uuid>, AppError> {
        Ok(self
            .chat
            .rooms_of(actor.id)
            .await?
            .into_iter()
            .map(|room| room.0)
            .collect())
    }

    /// The actor's username, kept next to what they create (ADR 0020).
    pub(crate) async fn username(&self, actor: &Actor) -> Result<String, AppError> {
        Ok(self.identity.me(actor).await?.username)
    }

    /// Usernames, blue ticks and the photos `viewer` may see of `users` (FR-03.4, #483).
    pub(crate) async fn people(
        &self,
        viewer: &Actor,
        users: impl IntoIterator<Item = UserId>,
    ) -> Result<people::People, AppError> {
        people::People::of(
            &self.identity,
            &self.verification,
            self.photos.as_deref(),
            viewer,
            users,
        )
        .await
    }

    /// A2: of `users`, the ones `viewer` may see in a list: not blocked with the viewer, not
    /// suspended. Counts are taken before this filter.
    pub(crate) async fn visible(
        &self,
        viewer: UserId,
        users: Vec<UserId>,
    ) -> Result<Vec<UserId>, AppError> {
        let policy = self.identity.policy();
        let blocked = policy.blocked_with(viewer).await?;
        let mut visible = Vec::with_capacity(users.len());
        for user in users {
            if !blocked.contains(&user) && !policy.is_suspended(user).await? {
                visible.push(user);
            }
        }
        Ok(visible)
    }
}

/// BG-SCR-06: who cancelled a night or an event and the note, as the viewer may see them (A2).
/// A creator who cancelled stays named, like on every card, but their note is hidden from a
/// viewer they are hidden from; a room moderator who cancelled is hidden entirely from such a
/// viewer. A deleted account keeps its name and note.
pub(crate) struct CancelView {
    pub(crate) by: Option<people::ScreeningUser>,
    pub(crate) name: Option<String>,
    pub(crate) note: Option<String>,
}

impl CancelView {
    pub(crate) fn of(
        by_creator: bool,
        by: Option<uuid::Uuid>,
        name: Option<String>,
        note: Option<String>,
        visible: &std::collections::HashSet<UserId>,
        people: &people::People,
    ) -> Self {
        let hidden = by.is_some_and(|user| !visible.contains(&UserId(user)));
        if hidden && !by_creator {
            return Self {
                by: None,
                name: None,
                note: None,
            };
        }
        Self {
            by: by.and_then(|user| people.get(UserId(user))),
            name,
            note: if hidden { None } else { note },
        }
    }
}

/// J3: the data of a live update, the id only, so no per-user data goes to the whole room.
#[derive(serde::Serialize)]
pub(super) struct Updated {
    pub(super) id: uuid::Uuid,
}

impl ScreeningsService {
    /// J3: tells the members who have the room open that the night changed; they reload it.
    pub(crate) fn night_updated(&self, room: RoomId, id: kernel::MovieNightId) {
        self.chat
            .broadcast(room, "screenings.night_updated", &Updated { id: id.0 });
    }

    /// J3: the same for a Film Event.
    pub(crate) fn event_updated(&self, room: RoomId, id: kernel::FilmEventId) {
        self.chat
            .broadcast(room, "screenings.event_updated", &Updated { id: id.0 });
    }
}

impl ScreeningsService {
    /// The actor's membership of each room in `rooms`, `None` where they are no longer a
    /// member: what the views need to say what the actor may do (`can_manage`, `can_pick`).
    pub(crate) async fn memberships(
        &self,
        actor: &Actor,
        rooms: Vec<RoomId>,
    ) -> Result<std::collections::HashMap<RoomId, Option<Membership>>, AppError> {
        let mut found = std::collections::HashMap::new();
        for room in rooms {
            if found.contains_key(&room) {
                continue;
            }
            let membership = match self.chat.ensure_member(actor.id, room).await {
                Ok(membership) => Some(membership),
                Err(AppError::NotFound) => None,
                Err(error) => return Err(error),
            };
            found.insert(room, membership);
        }
        Ok(found)
    }
}

/// N6, N7, E4: the creator or the room's owner and moderators may change and cancel.
pub(crate) fn may_manage(
    actor: &Actor,
    created_by: Option<uuid::Uuid>,
    membership: &Membership,
) -> bool {
    created_by == Some(actor.id.0) || membership.role.can_moderate()
}

/// V5 (FR-13.7 as amended on #87): the creator picks; when the creator is no longer a member
/// of the room (left, removed or deleted), the room's owner and moderators may.
pub(crate) fn may_pick(
    actor: &Actor,
    created_by: Option<uuid::Uuid>,
    creator_is_member: bool,
    membership: &Membership,
) -> bool {
    created_by == Some(actor.id.0) || (!creator_is_member && membership.role.can_moderate())
}

/// Whether the actor acts as the creator or as a room moderator, for the cancel reason.
pub(crate) fn acts_as_creator(actor: &Actor, created_by: Option<uuid::Uuid>) -> bool {
    created_by == Some(actor.id.0)
}

/// Rows a room's list reads: one page and one more, which tells whether another page follows.
fn page_rows() -> Result<i64, AppError> {
    i64::try_from(crate::domain::ROOM_LIST_PAGE + 1).map_err(AppError::internal)
}
