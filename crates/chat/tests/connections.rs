//! A new `/ws` connection gets the open rooms of its user (FR-11.5, FR-11.13; SEC-CHAT-06).

mod common;

use chat::testing;
use common::*;
use realtime::{Envelope, Topic};
use sqlx::PgPool;

fn frame() -> Envelope {
    Envelope {
        kind: "test".into(),
        data: serde_json::json!({}),
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_new_connection_gets_the_open_rooms_and_conversations_of_its_user(db: PgPool) {
    let h = harness(&db);
    let (ada, bob, cem) = (user(&db).await, user(&db).await, user(&db).await);
    let film_club = private_room(&h.chat, &ada, &[&bob]).await;
    let public = public_room(&h.chat, &bob, &[&ada]).await;
    let direct = testing::conversation(&h.chat, ada.id, bob.id).await;
    let closed = private_room(&h.chat, &ada, &[]).await;
    testing::close(&h.chat, closed).await;
    let removed = private_room(&h.chat, &bob, &[&ada]).await;
    testing::remove(&h.chat, removed, ada.id).await;
    let not_hers = private_room(&h.chat, &cem, &[]).await;
    let mut phone = h.connect(&ada);

    h.chat.subscribe_rooms(&ada, phone.id()).await.unwrap();

    for room in [film_club, public, direct] {
        assert_eq!(h.hub.publish(Topic::Room(room), frame()), 1, "{room:?}");
    }
    for room in [closed, removed, not_hers] {
        assert_eq!(h.hub.publish(Topic::Room(room), frame()), 0, "{room:?}");
    }
    assert_eq!(frames(&mut phone).len(), 3);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_left_after_subscribing_stops_at_once(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (user(&db).await, user(&db).await);
    let film_club = private_room(&h.chat, &bob, &[&ada]).await;
    let phone = h.connect(&ada);
    h.chat.subscribe_rooms(&ada, phone.id()).await.unwrap();

    h.chat.leave_room(&ada, film_club).await.unwrap();

    assert_eq!(h.hub.publish(Topic::Room(film_club), frame()), 0);
}
