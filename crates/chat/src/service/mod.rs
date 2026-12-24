//! Use cases of the chat area. Design: `docs/superpowers/specs/2026-11-16-chat-backend-design.md`
//! (and the room contract design for `ensure_member`, `members` and `post_card`).

mod conversations;
mod deletion;
mod frames;
mod limits;
mod members;
mod messages;
mod people;
mod rooms;
mod sources;
mod spoiler_marks;

pub use deletion::AccountDeletion;
pub(crate) use frames::{
    ItemKind, MemberLeftFrame, MessageGoneFrame, MessageView, ReplyState, ReplyView,
    RoomChangedFrame, RoomClosedFrame, SpoilerMarkFrame,
};
pub(crate) use people::People;
pub use sources::{MessageSource, RoomSource};

use std::sync::Arc;

use identity::{IdentityService, VerificationService};
use kernel::{Actor, AppError, DomainEvent, EventBus, MessageId, Role, RoomId, UserId};
use moderation::ModerationService;
use realtime::{Envelope, Hub, Topic};
use recommender::RecommenderService;
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::{
    ItemContent, Membership, Reply, RoomCard, RoomKind, RoomRole, Spoiler, TimelineItem,
};
use crate::photos::ChatPhotos;
use crate::store;
use limits::Limits;

/// Use cases of the chat area. Other crates reach chat data only through this type.
#[derive(Clone)]
pub struct ChatService {
    pub(crate) db: PgPool,
    pub(crate) events: EventBus,
    moderation: ModerationService,
    hub: Hub,
    /// Usernames for the answers of the routes (FR-03.4) and the writer of a room's texts.
    pub(crate) identity: IdentityService,
    /// The blue tick: public rooms (FR-03.6) and names (FR-03.4).
    verification: VerificationService,
    /// Matches: a private conversation opens only between matched users (FR-11.12).
    recommender: RecommenderService,
    limits: Limits,
    /// Profile photos on user names (BG-CHAT-01); `None` until [`Self::with_photos`], then every
    /// `photo_version` is `null`.
    photos: Option<Arc<dyn ChatPhotos>>,
    /// Message notices to mark read when a conversation is read (BG-CHAT-14); `None` until
    /// [`Self::with_notifications`], then chat does not touch notifications.
    notifications: Option<notification::NotificationService>,
}

impl ChatService {
    /// `events`, `moderation`, `hub`, `identity`, `verification` and `recommender` are the
    /// shared ones of `services/api` (design D10).
    pub fn new(
        db: PgPool,
        events: EventBus,
        moderation: ModerationService,
        hub: Hub,
        identity: IdentityService,
        verification: VerificationService,
        recommender: RecommenderService,
    ) -> Self {
        Self {
            db,
            events,
            moderation,
            hub,
            identity,
            verification,
            recommender,
            limits: Limits::new(),
            photos: None,
            notifications: None,
        }
    }

    /// Sets where the profile photos of user names come from (`ProfileChatPhotos` in
    /// `services/api`, BG-CHAT-01). Without it every `photo_version` is `null`.
    pub fn with_photos(mut self, photos: Arc<dyn ChatPhotos>) -> Self {
        self.photos = Some(photos);
        self
    }

    /// Sets the notification service whose message notices reading a conversation marks read
    /// (BG-CHAT-14). Notification holds no chat, so no reference cycle.
    pub fn with_notifications(mut self, notifications: notification::NotificationService) -> Self {
        self.notifications = Some(notifications);
        self
    }

    /// The open rooms and private conversations `user` is a member of and can open now: a
    /// conversation hidden by a block is left out (the same answer `ensure_member` gives room by
    /// room). At most [`crate::ROOMS_PER_USER`] rooms and [`crate::CONVERSATIONS_PER_USER`]
    /// conversations, in no particular order (BG-CHAT-15).
    pub async fn rooms_of(&self, user: UserId) -> Result<Vec<RoomId>, AppError> {
        let rooms = store::open_room_ids(&self.db, user.0).await?;
        let blocked = self.identity.policy().blocked_with(user).await?;
        Ok(rooms
            .into_iter()
            .filter(|(_, other)| other.is_none_or(|other| !blocked.contains(&UserId(other))))
            .map(|(room, _)| RoomId(room))
            .take((crate::ROOMS_PER_USER + crate::CONVERSATIONS_PER_USER) as usize)
            .collect())
    }

    /// Forgets rate-limit keys with no recent attempt. The API's hourly job calls it.
    pub fn retain_recent_limits(&self) {
        self.limits.retain_recent();
    }

    // The room contract for `screenings` (docs/superpowers/specs/2026-11-16-chat-room-contract-design.md).

    /// The membership of `user` in `room`. `NotFound` when the room does not exist, is closed,
    /// or `user` is not a member: for a non-member a room does not exist (FR-02.5, FR-13.11,
    /// FR-14.7). A private conversation is also `NotFound` while a block exists between its
    /// two members, in either direction (FR-11.12): it is hidden from both and comes back after
    /// the unblock. Checked against the database on every call, never cached (FR-11.5).
    pub async fn ensure_member(&self, user: UserId, room: RoomId) -> Result<Membership, AppError> {
        let membership = ensure_member(&self.db, user, room).await?;
        if membership.kind == RoomKind::Direct {
            self.other_in_conversation(user, room).await?;
        }
        Ok(membership)
    }

    /// The other member of the private conversation `room`; `None` once their account is being
    /// deleted. `NotFound` while a block exists between the two, in either direction (FR-11.12).
    async fn other_in_conversation(
        &self,
        user: UserId,
        room: RoomId,
    ) -> Result<Option<UserId>, AppError> {
        let members = store::members(&self.db, room.0).await?;
        let Some(other) = members.into_iter().map(UserId).find(|m| *m != user) else {
            return Ok(None);
        };
        if self.identity.policy().is_blocked(user, other).await? {
            return Err(AppError::NotFound);
        }
        Ok(Some(other))
    }

    /// What `actor` sees of the messages of a room they are a member of (SR-16). The owner and
    /// the room moderators see every member: the ones they blocked collapsed, the ones who
    /// blocked them unmarked, so nothing tells them they were blocked (SEC-WEB-05). Everyone else
    /// does not see users blocked with them; suspended users stay hidden as in
    /// [`Self::hidden_authors`].
    pub(crate) async fn visibility(
        &self,
        actor: &Actor,
        membership: &Membership,
    ) -> Result<Visibility, AppError> {
        let policy = self.identity.policy();
        let blocked: Vec<Uuid> = policy
            .blocked_with(actor.id)
            .await?
            .into_iter()
            .map(|user| user.0)
            .collect();
        let mut hidden: Vec<Uuid> = if actor.role < Role::Moderator {
            let suspended = policy.suspended_now().await?;
            suspended.into_iter().map(|user| user.0).collect()
        } else {
            Vec::new()
        };
        if runs_room(membership) {
            let collapsed = policy.blocks_of(actor.id).await?;
            Ok(Visibility {
                hidden,
                collapsed: collapsed.into_iter().map(|user| user.0).collect(),
            })
        } else {
            hidden.extend(blocked);
            Ok(Visibility {
                hidden,
                collapsed: Vec::new(),
            })
        }
    }

    /// The users whose messages `actor` does not see: blocked with them in either direction
    /// (FR-02.6, FR-11.9) and, unless `actor` is a Moderator or Admin, suspended now
    /// (FR-02.10). Nothing is deleted; their messages come back when the block or the
    /// suspension ends.
    pub(crate) async fn hidden_authors(&self, actor: &Actor) -> Result<Vec<Uuid>, AppError> {
        let policy = self.identity.policy();
        let mut hidden = policy.blocked_with(actor.id).await?;
        if actor.role < Role::Moderator {
            hidden.extend(policy.suspended_now().await?);
        }
        Ok(hidden.into_iter().map(|user| user.0).collect())
    }

    /// The current members of `room`, longest-standing first. `NotFound` for an unknown or
    /// closed room. Not filtered by blocks: callers apply identity's rules where a list is shown.
    pub async fn members(&self, room: RoomId) -> Result<Vec<UserId>, AppError> {
        if !store::room_is_open(&self.db, room.0).await? {
            return Err(AppError::NotFound);
        }
        let members = store::members(&self.db, room.0).await?;
        Ok(members.into_iter().map(UserId).collect())
    }

    /// Adds the card of a new Movie Night or Film Event to the timeline of `room` (FR-11.15)
    /// and returns its timeline item. `author` must be a member (`NotFound` otherwise). Posting
    /// the same card again returns the first item and adds nothing; posting it to another room
    /// is a `Conflict`. Call it after the night or event is committed.
    pub async fn post_card(
        &self,
        author: UserId,
        room: RoomId,
        card: RoomCard,
    ) -> Result<MessageId, AppError> {
        self.ensure_member(author, room).await?;
        let (item, in_room, added) =
            store::insert_card(&self.db, Uuid::now_v7(), room.0, author.0, card.key()).await?;
        if in_room != room.0 {
            return Err(AppError::Conflict(
                "this card is already in another room".into(),
            ));
        }
        if added {
            let item = self.item(item).await?;
            self.push_item(item).await;
        }
        Ok(MessageId(item))
    }

    /// Sends a live update of another area to the members of `room` who are online, for example
    /// `screenings.night_updated` (screenings design J3). `kind` names the area that sends it;
    /// `chat.*` frames are chat's own and are refused. Nothing is checked or stored: send only
    /// data every member may see, such as an id the clients reload.
    pub fn broadcast(&self, room: RoomId, kind: &str, data: &impl Serialize) {
        broadcast(&self.hub, room, kind, data);
    }

    /// Sends a frame to every connection subscribed to `room` (design D6). Delivery is best
    /// effort: the data is already stored.
    fn push(&self, room: RoomId, kind: &str, data: &impl Serialize) {
        push(&self.hub, room, kind, data);
    }

    /// Reacts to other areas' events; `services/api` hands it every event, the others are
    /// ignored. A new block (`UserBlocked`) sends `chat.room_changed` to both sides' own
    /// connections for every room they share, so a room either has open reads again and drops
    /// what the block hides (SEC-CHAT-16, SEC-CHAT-08). The frame is the one a join or a rename
    /// sends, so it does not tell the blocked side about the block, and nobody else gets it.
    /// Sending it twice only reads the room twice.
    pub async fn handle_event(&self, event: &DomainEvent) -> Result<(), AppError> {
        let DomainEvent::UserBlocked { blocker, blocked } = *event else {
            return Ok(());
        };
        // Both share at most every room one of them may join and their conversation.
        let rooms = store::shared_rooms(
            &self.db,
            blocker.0,
            blocked.0,
            crate::domain::ROOMS_PER_USER + 1,
        )
        .await
        .map_err(AppError::internal)?;
        for room in rooms {
            let frame = RoomChangedFrame { room: RoomId(room) };
            let data = serde_json::to_value(&frame).map_err(AppError::internal)?;
            for user in [blocked, blocker] {
                self.hub.publish(
                    Topic::User(user),
                    Envelope {
                        kind: "chat.room_changed".to_owned(),
                        data: data.clone(),
                    },
                );
            }
        }
        Ok(())
    }

    /// SR-16: the owner and the room moderators among `skipped` who are blocked with the author
    /// of `item` get it on their own topic, with quotes as they may see them: collapsed
    /// (`from_blocked`) if they blocked the author, unmarked if the author blocked them. A card
    /// is not skipped for anyone, and a private conversation has no staff.
    async fn push_to_room_staff(
        &self,
        item: TimelineItem,
        skipped: &[UserId],
    ) -> Result<(), AppError> {
        let author = match item.content {
            ItemContent::Card { .. } => None,
            ItemContent::Text { .. } | ItemContent::Deleted => item.author,
        };
        let Some(author) = author else {
            return Ok(());
        };
        if skipped.is_empty() {
            return Ok(());
        }
        let policy = self.identity.policy();
        let blocked = policy.blocked_with(author).await?;
        let staff: Vec<UserId> = store::members_with_roles(&self.db, item.room.0)
            .await?
            .into_iter()
            .filter(|(_, role)| role != RoomRole::Member.as_str())
            .map(|(user, _)| UserId(user))
            .filter(|user| skipped.contains(user) && blocked.contains(user))
            .collect();
        if staff.is_empty() {
            return Ok(());
        }
        if let Some((kind, _)) = store::room_kind_and_name(&self.db, item.room.0).await?
            && parse_kind(&kind)? == RoomKind::Direct
        {
            return Ok(());
        }
        let suspended = policy.suspended_now().await?;
        let people = self.people(None, item.people()).await?;
        for user in staff {
            let hidden: Vec<Uuid> = policy
                .blocked_with(user)
                .await?
                .into_iter()
                .chain(suspended.iter().copied())
                .map(|user| user.0)
                .collect();
            let from_blocked = policy.blocks_of(user).await?.contains(&author);
            let view = MessageView::new(
                TimelineItem {
                    from_blocked,
                    ..item.clone()
                },
                &people,
                &hidden,
            );
            match serde_json::to_value(&view) {
                Ok(data) => {
                    self.hub.publish(
                        Topic::User(user),
                        Envelope {
                            kind: "chat.message".to_owned(),
                            data,
                        },
                    );
                }
                Err(error) => tracing::error!(%error, "could not serialize a chat frame"),
            }
        }
        Ok(())
    }

    /// Sends a new timeline item as `chat.message`, with its author named like the history
    /// (design D17). The item is stored already: if the names or the blocks cannot be read,
    /// nothing is sent and the clients see it when they reload.
    ///
    /// One frame goes to everyone, so it shows what any member may see: photos of public profiles
    /// and no quote of a suspended user. Members blocked with the author of a message, or with the
    /// author it quotes, get no frame (FR-11.13, SEC-CHAT-11).
    async fn push_item(&self, item: TimelineItem) {
        let room = item.room;
        match self.live_view(item.clone()).await {
            Ok((view, skip)) => {
                push_except(&self.hub, room, "chat.message", &view, &skip);
                if let Err(error) = self.push_to_room_staff(item, &skip).await {
                    tracing::error!(?error, "could not send a live message to the room staff");
                }
            }
            Err(error) => tracing::error!(?error, "could not build a live message"),
        }
    }

    /// The `chat.message` frame of `item` and the users who must not get it.
    async fn live_view(&self, item: TimelineItem) -> Result<(MessageView, Vec<UserId>), AppError> {
        let policy = self.identity.policy();
        let quoted = item.reply.as_ref().and_then(|reply| reply.author);
        // A card is shown to everyone, also to those blocked with who posted it (FR-11.15).
        let author = match item.content {
            ItemContent::Card { .. } => None,
            ItemContent::Text { .. } | ItemContent::Deleted => item.author,
        };
        let mut skip = Vec::new();
        for user in author.into_iter().chain(quoted) {
            skip.extend(policy.blocked_with(user).await?);
        }
        let suspended: Vec<Uuid> = match quoted {
            Some(_) => policy
                .suspended_now()
                .await?
                .into_iter()
                .map(|user| user.0)
                .collect(),
            None => Vec::new(),
        };
        let people = self.people(None, item.people()).await?;
        Ok((MessageView::new(item, &people, &suspended), skip))
    }

    /// The stored timeline item `id`.
    async fn item(&self, id: Uuid) -> Result<TimelineItem, AppError> {
        let row = store::item(&self.db, id).await?.ok_or_else(|| {
            AppError::internal(format!("timeline item {id} vanished after it was stored"))
        })?;
        timeline_item(row)
    }
}

pub(crate) fn parse_kind(value: &str) -> Result<RoomKind, AppError> {
    RoomKind::parse(value).ok_or_else(|| unknown("room kind", value))
}

pub(crate) fn parse_role(value: &str) -> Result<RoomRole, AppError> {
    RoomRole::parse(value).ok_or_else(|| unknown("room role", value))
}

/// A stored item as the timeline shows it: deleted messages lose their text (FR-11.10).
pub(crate) fn timeline_item(row: store::ItemRow) -> Result<TimelineItem, AppError> {
    let content = match (row.card_kind.as_deref(), row.card_id, row.body) {
        (Some(kind), Some(id), _) => ItemContent::Card {
            card: RoomCard::from_key(kind, id).ok_or_else(|| unknown("card kind", kind))?,
        },
        _ if row.deleted => ItemContent::Deleted,
        (None, None, Some(body)) => ItemContent::Text {
            body,
            spoiler: row.spoiler.then_some(Spoiler {
                film: row.spoiler_film_id.map(kernel::FilmId),
            }),
            marked: row.marked,
        },
        _ => return Err(unknown("timeline item", &row.id.to_string())),
    };
    Ok(TimelineItem {
        id: MessageId(row.id),
        room: RoomId(row.room_id),
        author: row.author_id.map(UserId),
        created_at: row.created_at,
        content,
        reply: row.quoted_id.map(|id| Reply {
            id: MessageId(id),
            author: row.quoted_author.map(UserId),
            body: row.quoted_body,
            spoiler: row.quoted_spoiler,
            deleted: row.quoted_deleted,
            removed: row.quoted_removed,
        }),
        removed: row.removed,
        from_blocked: false,
    })
}

/// A stored value outside the CHECK constraints: the schema and the code disagree.
fn unknown(what: &str, value: &str) -> AppError {
    AppError::internal(format!("unknown {what} {value:?} in the chat schema"))
}

/// Room membership without a `ChatService`, for other areas' moderation sources (screenings'
/// `MovieNightSource`): a source registered with moderation must not hold a `ChatService`,
/// which holds moderation (a reference cycle, dev log 2026-11-22). It holds only the pool.
#[derive(Clone)]
pub struct RoomAccess {
    db: PgPool,
    /// The hub holds no service, so a source holding it makes no reference cycle.
    hub: Hub,
}

impl RoomAccess {
    pub fn new(chat: &ChatService) -> Self {
        Self {
            db: chat.db.clone(),
            hub: chat.hub.clone(),
        }
    }

    /// The same as [`ChatService::broadcast`]: another area's live update to the members of
    /// `room` who are online; `chat.*` kinds are refused. Send ids only.
    pub fn broadcast(&self, room: RoomId, kind: &str, data: &impl Serialize) {
        broadcast(&self.hub, room, kind, data);
    }

    /// The same answer as [`ChatService::ensure_member`], except the block check of a private
    /// conversation: it holds no identity service, so a conversation hidden by a block still
    /// answers with its membership here (SEC-SCR-07, planned).
    pub async fn ensure_member(&self, user: UserId, room: RoomId) -> Result<Membership, AppError> {
        ensure_member(&self.db, user, room).await
    }

    /// Whether `room` is a private conversation, in any state; `false` for an unknown room
    /// (SR-02: moderation's scan leaves such content alone). Server-side only.
    pub async fn is_private_conversation(&self, room: RoomId) -> Result<bool, AppError> {
        sources::room_is_direct(&self.db, room.0).await
    }

    /// The room as moderation's queue panel names it: its kind and, unless it is a private
    /// conversation, its name; also when it is closed or removed. `None` for an unknown room
    /// (#468: screenings' nights and events). Only for moderation's sources, never a route.
    pub async fn context_room(
        &self,
        room: RoomId,
    ) -> Result<Option<moderation::ContextRoom>, AppError> {
        sources::context_room(&self.db, room.0).await
    }
}

/// `ChatService::ensure_member` without its block check, shared with the moderation sources
/// (which hold no `ChatService`, see `sources.rs`) and [`RoomAccess`].
async fn ensure_member(db: &PgPool, user: UserId, room: RoomId) -> Result<Membership, AppError> {
    let (kind, role) = store::membership(db, user.0, room.0)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Membership {
        room,
        kind: parse_kind(&kind)?,
        role: parse_role(&role)?,
    })
}

/// [`ChatService::broadcast`] and [`RoomAccess::broadcast`]: another area's frame, never a
/// `chat.*` one.
fn broadcast(hub: &Hub, room: RoomId, kind: &str, data: &impl Serialize) {
    if kind.starts_with("chat.") {
        tracing::error!(kind, "another area tried to send a chat frame");
        return;
    }
    push(hub, room, kind, data);
}

/// Commits `tx`, which removes `user` from `room`, then runs `announce`: the frames, the hub
/// change and the events that tell everyone (SEC-CHAT-01). Both run in a task of their own, so a
/// request dropped while Postgres applies the commit (the client went away, or the 30 s timeout)
/// cannot keep the change and skip the announcement, which would leave the user's sockets
/// receiving the room (SR-47). When the commit fails, the user's sockets still leave the room:
/// the commit may have been applied before its answer was lost, and a member who stops receiving
/// a room only misses live updates until the next connection.
async fn commit_leave(
    tx: sqlx::Transaction<'static, sqlx::Postgres>,
    hub: Hub,
    user: UserId,
    room: RoomId,
    announce: impl FnOnce() + Send + 'static,
) -> Result<(), AppError> {
    let task = tokio::spawn(async move {
        match tx.commit().await {
            Ok(()) => {
                announce();
                Ok(())
            }
            Err(error) => {
                hub.leave_room(user, room);
                Err(AppError::from(error))
            }
        }
    });
    task.await
        .map_err(|error| AppError::internal(format!("the commit of a leave stopped: {error}")))?
}

/// `ChatService::push`, shared with the moderation sources.
fn push(hub: &Hub, room: RoomId, kind: &str, data: &impl Serialize) {
    push_except(hub, room, kind, data, &[]);
}

/// [`push`], but no connection of the users in `skip` gets the frame (a message skips the
/// members blocked with its author, FR-11.13).
fn push_except(hub: &Hub, room: RoomId, kind: &str, data: &impl Serialize, skip: &[UserId]) {
    match serde_json::to_value(data) {
        Ok(data) => {
            hub.publish_except(
                Topic::Room(room),
                Envelope {
                    kind: kind.to_owned(),
                    data,
                },
                skip,
            );
        }
        Err(error) => tracing::error!(%error, kind, "could not serialize a chat frame"),
    }
}

/// What a reader sees of a room's messages ([`ChatService::visibility`], SR-16).
pub(crate) struct Visibility {
    /// Authors whose messages are left out.
    pub(crate) hidden: Vec<Uuid>,
    /// Authors whose messages are shown collapsed (`from_blocked`): blocked with a reader who
    /// runs the room.
    pub(crate) collapsed: Vec<Uuid>,
}

impl Visibility {
    /// Whether `item` is shown collapsed. A card is shown to everyone (FR-11.15), so never.
    pub(crate) fn collapses(&self, item: &TimelineItem) -> bool {
        !matches!(item.content, ItemContent::Card { .. })
            && item
                .author
                .is_some_and(|author| self.collapsed.contains(&author.0))
    }
}

/// The owner or a room moderator of a group room: they act on its messages (FR-11.10,
/// FR-11.17), so a block does not hide them (SR-16). A private conversation has nobody who runs
/// it.
pub(crate) fn runs_room(membership: &Membership) -> bool {
    membership.kind != RoomKind::Direct && membership.role.can_moderate()
}
