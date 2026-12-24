//! Rooms and conversations for tests of other crates (feature `test-util`), written straight
//! to the database. They do no moderation, verification, match or block
//! check. Never compiled into the API binary. Each helper panics on failure, as a test should.
//! Every user must be a row in `identity.users` (the chat keys of ADR 0020): create them with
//! `identity::testing::user(db)`.

use kernel::{EventBus, RoomId, UserId};
use moderation::ModerationService;
use realtime::Hub;
use sqlx::PgPool;
use uuid::Uuid;

use crate::ChatService;
use crate::domain::{RoomKind, RoomRole, conversation_pair};
use crate::store;

/// A chat service on `db` with its own event bus, an empty content filter and a new hub.
/// Build the service with [`ChatService::new`] instead to watch its events or frames.
pub fn service(db: PgPool) -> ChatService {
    let identity = identity::testing::test_service(db.clone()).0;
    ChatService::new(
        db.clone(),
        EventBus::default(),
        ModerationService::new(db.clone(), identity.clone()),
        Hub::new(),
        identity,
        identity::VerificationService::new(db.clone()),
        // Without ratings: other crates' tests need its matches, not its twins.
        recommender::RecommenderService::new(
            db,
            EventBus::default(),
            std::sync::Arc::new(std::collections::HashMap::<
                kernel::UserId,
                recommender::Ratings,
            >::new()),
        ),
    )
}

/// A public or private room owned by `owner`, with `members` joined after the owner in this
/// order. Use [`conversation`] for a direct room.
pub async fn room(chat: &ChatService, kind: RoomKind, owner: UserId, members: &[UserId]) -> RoomId {
    assert_ne!(kind, RoomKind::Direct, "use chat::testing::conversation");
    let id = Uuid::now_v7();
    // The owner wrote the name, as when a room is created in the app (SEC-CHAT-15).
    let writer = chat
        .identity
        .usernames(&[owner])
        .await
        .expect("read the owner's username")
        .remove(&owner);
    let texts = store::TextBy {
        user: owner.0,
        name: writer.as_deref(),
    };
    let mut tx = chat.db.begin().await.expect("begin");
    store::insert_room(
        &mut *tx,
        id,
        kind.as_str(),
        Some("Test room"),
        None,
        Some(texts),
    )
    .await
    .expect("insert room");
    store::insert_member(&mut *tx, id, owner.0, RoomRole::Owner.as_str())
        .await
        .expect("insert owner");
    for member in members {
        store::insert_member(&mut *tx, id, member.0, RoomRole::Member.as_str())
            .await
            .expect("insert member");
    }
    tx.commit().await.expect("commit");
    RoomId(id)
}

/// The direct room of `a` and `b`, created on first use. The same pair always gets the same
/// room, in either order.
pub async fn conversation(chat: &ChatService, a: UserId, b: UserId) -> RoomId {
    assert_ne!(a, b, "a conversation needs two users");
    let (low, high) = conversation_pair(a.0, b.0);
    let mut tx = chat.db.begin().await.expect("begin");
    if let Some((room, _)) = store::conversation(&mut *tx, low, high)
        .await
        .expect("find")
    {
        return RoomId(room);
    }
    let id = Uuid::now_v7();
    store::insert_room(&mut *tx, id, RoomKind::Direct.as_str(), None, None, None)
        .await
        .expect("insert room");
    for user in [low, high] {
        store::insert_member(&mut *tx, id, user, RoomRole::Member.as_str())
            .await
            .expect("insert member");
    }
    assert!(
        store::insert_conversation(&mut *tx, low, high, id)
            .await
            .expect("insert conversation"),
        "conversation created concurrently"
    );
    tx.commit().await.expect("commit");
    RoomId(id)
}

/// Gives `user`, already a member, the role `role` in `room`.
pub async fn set_role(chat: &ChatService, room: RoomId, user: UserId, role: RoomRole) {
    let changed = store::set_role(&chat.db, room.0, user.0, role.as_str())
        .await
        .expect("set role");
    assert_eq!(changed, 1, "{user} is not a member of {room}");
}

/// `user` leaves `room` or is removed from it (FR-11.5).
pub async fn remove(chat: &ChatService, room: RoomId, user: UserId) {
    let removed = store::delete_member(&chat.db, room.0, user.0)
        .await
        .expect("remove member");
    assert_eq!(removed, 1, "{user} is not a member of {room}");
}

/// Closes `room`, as when its last member leaves (FR-11.7).
pub async fn close(chat: &ChatService, room: RoomId) {
    let closed = store::close_room(&chat.db, room.0)
        .await
        .expect("close room");
    assert_eq!(closed, 1, "{room} is unknown or already closed");
}
