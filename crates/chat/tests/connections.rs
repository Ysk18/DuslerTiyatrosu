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

/// Makes every commit that removes a member take a second: a deferred trigger runs inside the
/// `COMMIT`, so a request can be dropped while Postgres is applying it.
async fn slow_member_commits(db: &PgPool) {
    sqlx::raw_sql(
        "CREATE FUNCTION slow_commit() RETURNS trigger LANGUAGE plpgsql AS
           $$ BEGIN PERFORM pg_sleep(1); RETURN NULL; END $$;
         CREATE CONSTRAINT TRIGGER slow_commit AFTER DELETE ON chat.members
           DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION slow_commit();",
    )
    .execute(db)
    .await
    .unwrap();
}

/// Waits until `user` is no longer a member of `room`: the dropped request's commit went through.
async fn wait_until_gone(db: &PgPool, room: kernel::RoomId, user: kernel::UserId) {
    for _ in 0..50 {
        let member: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM chat.members WHERE room_id = $1 AND user_id = $2)",
        )
        .bind(room.0)
        .bind(user.0)
        .fetch_one(db)
        .await
        .unwrap();
        if !member {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("the member was never removed");
}

/// Waits until `wanted` is published: the rest of a leave runs right after the commit, without
/// the request, and its event comes last (after the frame and the unsubscribe).
async fn wait_for_event(h: &mut Harness, wanted: impl Fn(&kernel::DomainEvent) -> bool) {
    for _ in 0..100 {
        if h.published().iter().any(&wanted) {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("the event was never published");
}

/// Runs `request` until Postgres is applying its `COMMIT` (the trigger of
/// [`slow_member_commits`] is sleeping), then drops it, as a client that goes away would.
async fn drop_during_commit<T>(db: &PgPool, request: impl std::future::Future<Output = T>) {
    let commit_running = async {
        loop {
            let running: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM pg_stat_activity
                                 WHERE datname = current_database() AND wait_event = 'PgSleep')",
            )
            .fetch_one(db)
            .await
            .unwrap();
            if running {
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    };
    tokio::select! {
        _ = request => panic!("the request ended before its commit was applied"),
        () = commit_running => {}
    }
}

/// SR-47: a leave whose request is dropped while the commit is applied still unsubscribes the
/// user's sockets and tells the room.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_leave_dropped_during_its_commit_still_stops_the_room(db: PgPool) {
    let mut h = harness(&db);
    let (ada, bob) = (user(&db).await, user(&db).await);
    let film_club = private_room(&h.chat, &bob, &[&ada]).await;
    let phone = h.connect(&ada);
    h.chat.subscribe_rooms(&ada, phone.id()).await.unwrap();
    h.published();
    slow_member_commits(&db).await;

    drop_during_commit(&db, h.chat.leave_room(&ada, film_club)).await;
    wait_until_gone(&db, film_club, ada.id).await;
    wait_for_event(&mut h, |event| matches!(
        event,
        kernel::DomainEvent::RoomMemberLeft { room, user } if *room == film_club && *user == ada.id
    ))
    .await;

    assert_eq!(h.hub.publish(Topic::Room(film_club), frame()), 0);
}

/// SR-47: the same for a removal by a room moderator.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removal_dropped_during_its_commit_still_stops_the_room(db: PgPool) {
    let mut h = harness(&db);
    let (ada, bob) = (user(&db).await, user(&db).await);
    let film_club = private_room(&h.chat, &bob, &[&ada]).await;
    let phone = h.connect(&ada);
    h.chat.subscribe_rooms(&ada, phone.id()).await.unwrap();
    h.published();
    slow_member_commits(&db).await;

    drop_during_commit(&db, h.chat.remove_member(&bob, film_club, ada.id)).await;
    wait_until_gone(&db, film_club, ada.id).await;
    wait_for_event(&mut h, |event| matches!(
        event,
        kernel::DomainEvent::RoomMemberRemoved { room, user } if *room == film_club && *user == ada.id
    ))
    .await;

    assert_eq!(h.hub.publish(Topic::Room(film_club), frame()), 0);
}
