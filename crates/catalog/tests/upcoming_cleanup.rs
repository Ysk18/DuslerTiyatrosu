//! Clean-up of the upcoming films nobody uses (design
//! `docs/superpowers/specs/2026-11-25-catalog-upcoming-releases-design.md` §5, SEC-CAT-04),
//! with a fixed "today".

use catalog::upcoming_cleanup;
use sqlx::PgPool;
use time::{Date, Duration, Month};

fn today() -> Date {
    Date::from_calendar_date(2026, Month::December, 15).unwrap()
}

fn days_ago(days: i64) -> Date {
    today() - Duration::days(days)
}

/// A film the sync added, off tonight's list.
async fn added(db: &PgPool, id: i64, release: Date, last_listed: Date, votes: i32) {
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title, release_date, vote_count)
         VALUES ($1, 'Film', 'Film', $2, $3)",
    )
    .bind(id)
    .bind(release)
    .bind(votes)
    .execute(db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO catalog.upcoming_films (film_id, listed, added_by_sync, last_listed_on)
         VALUES ($1, false, true, $2)",
    )
    .bind(id)
    .bind(last_listed)
    .execute(db)
    .await
    .unwrap();
}

async fn film_exists(db: &PgPool, id: i64) -> bool {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM catalog.films WHERE id = $1)")
        .bind(id)
        .fetch_one(db)
        .await
        .unwrap()
}

async fn tracked(db: &PgPool, id: i64) -> bool {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM catalog.upcoming_films WHERE film_id = $1)")
        .bind(id)
        .fetch_one(db)
        .await
        .unwrap()
}

/// Another area's table pointing at catalog.films, like profile's watchlist (`db/CLAUDE.md`:
/// every key to a film is `ON DELETE RESTRICT`).
async fn create_watchlist(db: &PgPool) {
    sqlx::raw_sql(
        "CREATE SCHEMA area;
         CREATE TABLE area.watchlist (
             film_id bigint NOT NULL REFERENCES catalog.films (id) ON DELETE RESTRICT
         );",
    )
    .execute(db)
    .await
    .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn deletes_an_unreleased_film_after_seven_days_off_the_list(db: PgPool) {
    let next_month = today() + Duration::days(20);
    added(&db, 1, next_month, days_ago(7), 0).await;
    added(&db, 2, next_month, days_ago(6), 0).await;

    let report = upcoming_cleanup(&db, today()).await.unwrap();

    assert_eq!(report.deleted, 1);
    assert!(!film_exists(&db, 1).await);
    assert!(film_exists(&db, 2).await && tracked(&db, 2).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn after_the_release_waits_thirty_days_then_deletes_or_keeps_by_votes(db: PgPool) {
    // Released 31 days ago with too few votes: gone.
    added(&db, 1, days_ago(31), days_ago(32), 5).await;
    // Released 31 days ago with MIN_VOTES (20): a normal catalogue film now.
    added(&db, 2, days_ago(31), days_ago(32), 20).await;
    // Released 30 days ago: people may still rate it.
    added(&db, 3, days_ago(30), days_ago(31), 0).await;

    let report = upcoming_cleanup(&db, today()).await.unwrap();

    assert_eq!(report.deleted, 1);
    assert_eq!(report.kept_as_catalogue, 1);
    assert!(!film_exists(&db, 1).await);
    assert!(film_exists(&db, 2).await && !tracked(&db, 2).await);
    assert!(film_exists(&db, 3).await && tracked(&db, 3).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_someone_uses_is_kept_until_nobody_does(db: PgPool) {
    // SEC-CAT-04: nobody's data is lost.
    create_watchlist(&db).await;
    added(&db, 1, days_ago(40), days_ago(41), 0).await;
    sqlx::query("INSERT INTO area.watchlist (film_id) VALUES (1)")
        .execute(&db)
        .await
        .unwrap();

    let report = upcoming_cleanup(&db, today()).await.unwrap();
    assert_eq!(report.deleted, 0);
    assert_eq!(report.in_use, 1);
    assert!(film_exists(&db, 1).await && tracked(&db, 1).await);

    sqlx::query("DELETE FROM area.watchlist")
        .execute(&db)
        .await
        .unwrap();
    let report = upcoming_cleanup(&db, today()).await.unwrap();
    assert_eq!(report.deleted, 1);
    assert!(!film_exists(&db, 1).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn never_deletes_a_listed_film_or_one_it_did_not_add(db: PgPool) {
    added(&db, 1, days_ago(40), days_ago(41), 0).await;
    sqlx::query("UPDATE catalog.upcoming_films SET listed = true WHERE film_id = 1")
        .execute(&db)
        .await
        .unwrap();
    added(&db, 2, days_ago(40), days_ago(41), 0).await;
    sqlx::query("UPDATE catalog.upcoming_films SET added_by_sync = false WHERE film_id = 2")
        .execute(&db)
        .await
        .unwrap();
    // A normal catalogue film, never tracked.
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title, release_date)
         VALUES (3, 'Old', 'Old', '1999-01-01')",
    )
    .execute(&db)
    .await
    .unwrap();

    let report = upcoming_cleanup(&db, today()).await.unwrap();

    assert_eq!(report.deleted, 0);
    for id in 1..=3 {
        assert!(film_exists(&db, id).await, "film {id}");
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn deletes_its_details_and_the_people_left_without_credits(db: PgPool) {
    added(&db, 1, days_ago(40), days_ago(41), 0).await;
    sqlx::raw_sql(
        "INSERT INTO catalog.films (id, title, original_title) VALUES (2, 'Other', 'Other');
         INSERT INTO catalog.film_details (film_id, permanent) VALUES (1, true), (2, true);
         INSERT INTO catalog.people (id, name) VALUES (10, 'Only in 1'), (11, 'In 1 and 2');
         INSERT INTO catalog.credits (id, film_id, person_id, kind)
         VALUES ('a', 1, 10, 'cast'), ('b', 1, 11, 'cast'), ('c', 2, 11, 'cast');
         INSERT INTO catalog.releases_tr (film_id, release_date, release_type)
         VALUES (1, '2026-11-01', 3);",
    )
    .execute(&db)
    .await
    .unwrap();

    upcoming_cleanup(&db, today()).await.unwrap();

    let people: Vec<i64> = sqlx::query_scalar("SELECT id FROM catalog.people ORDER BY id")
        .fetch_all(&db)
        .await
        .unwrap();
    assert_eq!(people, vec![11]);
    let details: i64 = sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM catalog.film_details WHERE film_id = 1)
              + (SELECT count(*) FROM catalog.releases_tr WHERE film_id = 1)",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(details, 0);
}

// --- person_films (BG-CAT-07, UI-113) ------------------------------------------------------

#[sqlx::test(migrations = "../../db/migrations")]
async fn upcoming_cleanup_still_deletes_a_film_with_person_films(db: PgPool) {
    added(&db, 1, days_ago(40), days_ago(41), 0).await;
    sqlx::raw_sql(
        "INSERT INTO catalog.films (id, title, original_title) VALUES (2, 'Other', 'Other');
         INSERT INTO catalog.people (id, name) VALUES (11, 'Known from TMDB');
         INSERT INTO catalog.person_films (person_id, film_id, role)
         VALUES (11, 1, 'director'), (11, 2, 'director');",
    )
    .execute(&db)
    .await
    .unwrap();

    upcoming_cleanup(&db, today()).await.unwrap();

    assert!(!film_exists(&db, 1).await);
    let rows: Vec<i64> = sqlx::query_scalar(
        "SELECT film_id FROM catalog.person_films WHERE person_id = 11 ORDER BY film_id",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert_eq!(rows, vec![2]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn cleanup_keeps_a_person_who_still_has_person_films(db: PgPool) {
    added(&db, 1, days_ago(40), days_ago(41), 0).await;
    sqlx::raw_sql(
        "INSERT INTO catalog.films (id, title, original_title) VALUES (2, 'Other', 'Other');
         INSERT INTO catalog.film_details (film_id, permanent) VALUES (1, true);
         INSERT INTO catalog.people (id, name) VALUES (10, 'Credited only in 1');
         INSERT INTO catalog.credits (id, film_id, person_id, kind) VALUES ('a', 1, 10, 'cast');
         INSERT INTO catalog.person_films (person_id, film_id, role) VALUES (10, 2, 'cast');",
    )
    .execute(&db)
    .await
    .unwrap();

    upcoming_cleanup(&db, today()).await.unwrap();

    let people: Vec<i64> = sqlx::query_scalar("SELECT id FROM catalog.people")
        .fetch_all(&db)
        .await
        .unwrap();
    assert_eq!(people, vec![10]);
}
