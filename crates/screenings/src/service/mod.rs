//! Use cases of the screenings area. Other crates reach screenings data only through
//! [`ScreeningsService`].

use std::sync::Arc;

use chat::{ChatService, Membership};
use identity::IdentityService;
use identity::config::{Clock, SystemClock};
use kernel::{Actor, AppError, RoomId, UserId};
use moderation::ModerationService;
use sqlx::PgPool;
use time::OffsetDateTime;

pub mod events;
pub mod films;
pub mod nights;

use films::GroupFilms;

/// Use cases of the screenings area. Other crates reach screenings data only through this type.
#[derive(Clone)]
pub struct ScreeningsService {
    pub(crate) db: PgPool,
    pub(crate) identity: IdentityService,
    pub(crate) chat: ChatService,
    pub(crate) moderation: ModerationService,
    pub(crate) films: Arc<dyn GroupFilms>,
    clock: Arc<dyn Clock>,
}

impl ScreeningsService {
    pub fn new(
        db: PgPool,
        identity: IdentityService,
        chat: ChatService,
        moderation: ModerationService,
        films: Arc<dyn GroupFilms>,
    ) -> Self {
        Self {
            db,
            identity,
            chat,
            moderation,
            films,
            clock: Arc::new(SystemClock),
        }
    }

    /// Replaces the clock (tests pass `identity::testing::FixedClock`).
    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.clock = clock;
        self
    }

    pub(crate) fn now(&self) -> OffsetDateTime {
        self.clock.now()
    }

    /// A1: the actor's membership of `room`; `NotFound` for a non-member or a closed room.
    pub(crate) async fn member(&self, actor: &Actor, room: RoomId) -> Result<Membership, AppError> {
        self.chat.ensure_member(actor.id, room).await
    }

    /// The actor's username, kept next to what they create (ADR 0020).
    pub(crate) async fn username(&self, actor: &Actor) -> Result<String, AppError> {
        Ok(self.identity.me(actor).await?.username)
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

/// N6, N7, E4: the creator or the room's owner and moderators may change and cancel.
pub(crate) fn may_manage(
    actor: &Actor,
    created_by: Option<uuid::Uuid>,
    membership: &Membership,
) -> bool {
    created_by == Some(actor.id.0) || membership.role.can_moderate()
}

/// Whether the actor acts as the creator or as a room moderator, for the cancel reason.
pub(crate) fn acts_as_creator(actor: &Actor, created_by: Option<uuid::Uuid>) -> bool {
    created_by == Some(actor.id.0)
}
