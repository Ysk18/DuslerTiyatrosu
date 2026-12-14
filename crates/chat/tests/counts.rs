//! Chat's part of the admin statistics (FR-04.7, ADR 0026): rooms are public and private
//! rooms that are still open (not closed by their last member or by moderation); private
//! conversations are not rooms.

use chat::ChatCounts;
use identity::{PlatformCount, StatsSource};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Clone, Copy)]
enum State {
    Open,
    /// Its last member left (FR-11.7).
    Closed,
    /// Moderation removed it, which also closes it (`remove_room`).
    Removed,
}

async fn room(db: &PgPool, kind: &str, state: State) {
    let (closed, removed) = match state {
        State::Open => (false, false),
        State::Closed => (true, false),
        State::Removed => (true, true),
    };
    sqlx::query(
        "INSERT INTO chat.rooms (id, kind, name, closed_at, removed_at)
         VALUES ($1, $2, CASE WHEN $2 = 'direct' THEN NULL ELSE 'Slow Cinema Club' END,
                 CASE WHEN $3 THEN now() END, CASE WHEN $4 THEN now() END)",
    )
    .bind(Uuid::now_v7())
    .bind(kind)
    .bind(closed)
    .bind(removed)
    .execute(db)
    .await
    .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn counts_its_own_records(db: PgPool) {
    let source = ChatCounts::new(db.clone());
    assert_eq!(source.counts().await.unwrap(), [(PlatformCount::Rooms, 0)]);

    room(&db, "public", State::Open).await;
    room(&db, "private", State::Open).await;
    room(&db, "private", State::Open).await;
    room(&db, "direct", State::Open).await;
    room(&db, "public", State::Removed).await;
    room(&db, "private", State::Closed).await;

    assert_eq!(source.counts().await.unwrap(), [(PlatformCount::Rooms, 3)]);
}
