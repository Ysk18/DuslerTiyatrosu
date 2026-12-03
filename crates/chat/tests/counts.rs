//! Chat's part of the admin statistics (FR-04.7, ADR 0026): rooms are public and private
//! rooms that moderation has not removed; private conversations are not rooms.

use chat::ChatCounts;
use identity::{PlatformCount, StatsSource};
use sqlx::PgPool;
use uuid::Uuid;

async fn room(db: &PgPool, kind: &str, removed: bool) {
    sqlx::query(
        "INSERT INTO chat.rooms (id, kind, name, removed_at)
         VALUES ($1, $2, CASE WHEN $2 = 'direct' THEN NULL ELSE 'Slow Cinema Club' END,
                 CASE WHEN $3 THEN now() END)",
    )
    .bind(Uuid::now_v7())
    .bind(kind)
    .bind(removed)
    .execute(db)
    .await
    .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn counts_its_own_records(db: PgPool) {
    let source = ChatCounts::new(db.clone());
    assert_eq!(source.counts().await.unwrap(), [(PlatformCount::Rooms, 0)]);

    room(&db, "public", false).await;
    room(&db, "private", false).await;
    room(&db, "private", false).await;
    room(&db, "direct", false).await;
    room(&db, "public", true).await;

    assert_eq!(source.counts().await.unwrap(), [(PlatformCount::Rooms, 3)]);
}
