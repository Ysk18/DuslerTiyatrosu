//! The newest message of each room in the room list (BG-CHAT-10, UI-036): what the history would
//! show the reader, so a hidden author's message neither shows nor moves the room up.

mod common;

use chat::{ItemContent, MessageSource, MyRoom, RoomCard, TimelineItem, testing};
use common::*;
use kernel::{Actor, MessageId, MovieNightId, RoomId};
use moderation::ContentSource;
use sqlx::PgPool;
use uuid::Uuid;

async fn list(h: &Harness, actor: &Actor) -> Vec<MyRoom> {
    h.chat.my_rooms(actor).await.unwrap()
}

/// The newest item of `room` in `actor`'s list.
async fn last(h: &Harness, actor: &Actor, room: RoomId) -> Option<TimelineItem> {
    let rooms = list(h, actor).await;
    let row = rooms.into_iter().find(|row| row.id == room);
    row.expect("the room is listed").last
}

async fn say(h: &Harness, who: &Actor, room: RoomId, body: &str) -> MessageId {
    h.chat.send(who, room, text(body)).await.unwrap().id
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_list_shows_each_rooms_newest_message(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let club = private_room(&h.chat, &ada, &[&deniz]).await;
    let quiet = private_room(&h.chat, &ada, &[]).await;
    let conversation = testing::conversation(&h.chat, ada.id, deniz.id).await;
    say(&h, &ada, club, "first").await;
    let newest = h.chat.send(&deniz, club, text("second")).await.unwrap();
    let hello = say(&h, &ada, conversation, "hello").await;

    let rooms: Vec<_> = list(&h, &ada)
        .await
        .into_iter()
        .map(|row| (row.id, row.last.map(|item| item.id)))
        .collect();

    assert_eq!(
        rooms,
        [
            (conversation, Some(hello)),
            (club, Some(newest.id)),
            (quiet, None),
        ]
    );
    assert_eq!(
        last(&h, &ada, club).await,
        Some(newest),
        "as in the history"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_blocked_users_message_is_not_the_last_message(db: PgPool) {
    let h = harness(&db);
    let (ada, bob, cem) = (user(&db).await, user(&db).await, user(&db).await);
    let shared = private_room(&h.chat, &ada, &[&bob, &cem]).await;
    let other = private_room(&h.chat, &ada, &[&cem]).await;
    let seen = say(&h, &cem, shared, "from cem").await;
    let newer = say(&h, &cem, other, "elsewhere").await;
    identity::testing::block(&db, ada.id, bob.id).await;

    let hidden = say(&h, &bob, shared, "from bob").await;

    let rows: Vec<_> = list(&h, &ada)
        .await
        .into_iter()
        .map(|row| (row.id, row.last.map(|item| item.id)))
        .collect();
    assert_eq!(
        rows,
        [(other, Some(newer)), (shared, Some(seen))],
        "the hidden message neither shows nor moves its room up"
    );
    let cems = last(&h, &cem, shared).await.map(|item| item.id);
    assert_eq!(cems, Some(hidden), "everyone else sees it");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspended_users_message_is_not_the_last_message_for_members(db: PgPool) {
    let h = harness(&db);
    let (ada, troll, moderator) = (user(&db).await, user(&db).await, staff(&db).await);
    let room = private_room(&h.chat, &ada, &[&troll, &moderator]).await;
    let seen = say(&h, &ada, room, "hello").await;
    let hidden = say(&h, &troll, room, "from the troll").await;

    identity::testing::suspend(&db, troll.id).await;

    let adas = last(&h, &ada, room).await.map(|item| item.id);
    assert_eq!(adas, Some(seen));
    let staffs = last(&h, &moderator, room).await.map(|item| item.id);
    assert_eq!(staffs, Some(hidden), "staff see it, as in the history");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removed_message_is_never_the_last_message(db: PgPool) {
    let h = harness(&db);
    let (ada, moderator) = (user(&db).await, staff(&db).await);
    let room = private_room(&h.chat, &ada, &[&moderator]).await;
    let seen = say(&h, &ada, room, "hello").await;
    let removed = say(&h, &ada, room, "against the rules").await;

    let source = MessageSource::new(&h.chat);
    source.remove(removed.0).await.unwrap();

    for reader in [&ada, &moderator] {
        let newest = last(&h, reader, room).await.map(|item| item.id);
        assert_eq!(newest, Some(seen), "also for staff");
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_deleted_message_shows_as_deleted(db: PgPool) {
    let h = harness(&db);
    let ada = user(&db).await;
    let room = private_room(&h.chat, &ada, &[]).await;
    let message = say(&h, &ada, room, "oops").await;
    h.chat.delete_message(&ada, room, message).await.unwrap();

    let item = last(&h, &ada, room).await.expect("a last item");

    assert_eq!((item.id, item.content), (message, ItemContent::Deleted));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_card_is_a_last_message(db: PgPool) {
    let h = harness(&db);
    let ada = user(&db).await;
    let room = private_room(&h.chat, &ada, &[]).await;
    say(&h, &ada, room, "hello").await;
    let card = RoomCard::MovieNight(MovieNightId(Uuid::now_v7()));
    let posted = h.chat.post_card(ada.id, room, card).await.unwrap();

    let item = last(&h, &ada, room).await.expect("a last item");

    assert_eq!(
        (item.id, item.content),
        (posted, ItemContent::Card { card })
    );
}
