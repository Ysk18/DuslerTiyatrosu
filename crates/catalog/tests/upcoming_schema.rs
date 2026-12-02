//! Tables of "Coming Soon" (WBS-6.1, design `docs/superpowers/specs/2026-11-25-catalog-upcoming-releases-design.md` §4.2):
//! the list and tracking table and the one-reminder-per-film table.

use sqlx::PgPool;

async fn insert_film(db: &PgPool, id: i64) {
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title, release_date)
         VALUES ($1, 'Film', 'Film', '2026-12-10')",
    )
    .bind(id)
    .execute(db)
    .await
    .unwrap();
}

async fn track(db: &PgPool, id: i64) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO catalog.upcoming_films (film_id, listed, added_by_sync, last_listed_on)
         VALUES ($1, true, true, '2026-11-25')",
    )
    .bind(id)
    .execute(db)
    .await
    .map(|_| ())
}

async fn remind(db: &PgPool, id: i64) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO catalog.release_reminders (film_id, release_date) VALUES ($1, '2026-12-10')",
    )
    .bind(id)
    .execute(db)
    .await
    .map(|_| ())
}

fn code(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(|e| e.code())
        .map(|c| c.into_owned())
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn deleting_a_film_removes_its_upcoming_and_reminder_rows(db: PgPool) {
    insert_film(&db, 1).await;
    track(&db, 1).await.unwrap();
    remind(&db, 1).await.unwrap();

    sqlx::query("DELETE FROM catalog.films WHERE id = 1")
        .execute(&db)
        .await
        .unwrap();

    let left: i64 = sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM catalog.upcoming_films)
              + (SELECT count(*) FROM catalog.release_reminders)",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(left, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn upcoming_and_reminder_rows_need_a_catalog_film(db: PgPool) {
    assert_eq!(
        code(&track(&db, 404).await.unwrap_err()).as_deref(),
        Some("23503")
    );
    assert_eq!(
        code(&remind(&db, 404).await.unwrap_err()).as_deref(),
        Some("23503")
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_gets_at_most_one_reminder(db: PgPool) {
    // FR-06.8: one release reminder per film, even when its date moves later.
    insert_film(&db, 1).await;
    remind(&db, 1).await.unwrap();

    assert_eq!(
        code(&remind(&db, 1).await.unwrap_err()).as_deref(),
        Some("23505")
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_is_tracked_once(db: PgPool) {
    insert_film(&db, 1).await;
    track(&db, 1).await.unwrap();

    assert_eq!(
        code(&track(&db, 1).await.unwrap_err()).as_deref(),
        Some("23505")
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_listed_films_have_an_index(db: PgPool) {
    // "Coming Soon" reads only the listed rows (§7).
    let indexed: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM pg_indexes
              WHERE schemaname = 'catalog' AND tablename = 'upcoming_films'
                AND indexdef LIKE '%WHERE listed%')",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert!(indexed);
}
