//! Passing a room on, on a pool of one connection (#442 review). The heir of a public room
//! needs the blue tick, read while the room row is locked: with the tick read through the pool,
//! every owner leaving at once holds a connection and waits for a second one, until the acquire
//! timeout (the rule of `docs/dev-log/2026-11-28-sqlx-test-pool-starvation.md`, #174).

mod common;

use std::time::Duration;

use chat::{RoomKind, RoomRole, testing};
use common::*;
use sqlx::PgPool;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

/// A pool of one connection: a second connection taken while one is held waits until the
/// acquire timeout and the step fails.
async fn one_connection(options: PgPoolOptions, connect: PgConnectOptions) -> PgPool {
    options
        .max_connections(1)
        .acquire_timeout(Duration::from_secs(3))
        .connect_with(connect)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_public_room_passes_on_without_a_second_connection(
    options: PgPoolOptions,
    connect: PgConnectOptions,
) {
    let db = one_connection(options, connect).await;
    let h = harness(&db);
    let (owner, heir) = (user(&db).await, user(&db).await);
    verify(&db, &heir).await;
    let room = testing::room(&h.chat, RoomKind::Public, owner.id, &[]).await;
    h.chat.join_public_room(&heir, room).await.unwrap();

    h.chat.leave_room(&owner, room).await.unwrap();

    assert_eq!(
        h.chat.room(&heir, room).await.unwrap().role,
        RoomRole::Owner
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_deleted_owners_public_room_passes_on_without_a_second_connection(
    options: PgPoolOptions,
    connect: PgConnectOptions,
) {
    let db = one_connection(options, connect).await;
    let h = harness(&db);
    let (owner, heir) = (user(&db).await, user(&db).await);
    verify(&db, &heir).await;
    let room = testing::room(&h.chat, RoomKind::Public, owner.id, &[]).await;
    h.chat.join_public_room(&heir, room).await.unwrap();

    delete_account(&db, &h, &owner).await;

    assert_eq!(
        h.chat.room(&heir, room).await.unwrap().role,
        RoomRole::Owner
    );
}
