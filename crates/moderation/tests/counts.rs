//! Moderation's part of the admin statistics (FR-04.7, ADR 0026): reports are users' reports,
//! open and reviewed; the filter's flags are not reports.

use identity::{PlatformCount, StatsSource};
use moderation::ModerationCounts;
use sqlx::PgPool;
use uuid::Uuid;

#[sqlx::test(migrations = "../../db/migrations")]
async fn counts_its_own_records(db: PgPool) {
    let source = ModerationCounts::new(db.clone());
    assert_eq!(
        source.counts().await.unwrap(),
        [(PlatformCount::Reports, 0)]
    );

    let item = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO moderation.queue_items (id, kind, target_id, author_name, text)
         VALUES ($1, 'message', $2, 'spammer', 'Win big at bet.example')",
    )
    .bind(item)
    .bind(Uuid::now_v7())
    .execute(&db)
    .await
    .unwrap();
    for reporter in ["ada", "bob", "cem"] {
        sqlx::query(
            "INSERT INTO moderation.reports (id, item_id, reporter_name, reason, text)
             VALUES ($1, $2, $3, 'spam', 'Win big at bet.example')",
        )
        .bind(Uuid::now_v7())
        .bind(item)
        .bind(reporter)
        .execute(&db)
        .await
        .unwrap();
    }

    assert_eq!(
        source.counts().await.unwrap(),
        [(PlatformCount::Reports, 3)]
    );
}
