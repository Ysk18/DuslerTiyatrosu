//! Clean-up of film details nobody opens (SR-11, #264): details fetched when a page was opened
//! (`permanent = false`) are trimmed after 30 days without a view: their texts, cast and providers
//! go, and the people left without credits with them. The runtime and the directors stay, because
//! other areas read them through `summaries` (profile's yearly statistics, the end of a Movie
//! Night). The film is still listed and its page fetches the details again on the next opening.

use catalog::{CatalogService, evict_unviewed_details};
use kernel::{FilmId, PersonId};
use sqlx::PgPool;

/// A film with details last viewed `days` days ago, one provider row in Turkey and a credit for
/// each of `people` (inserted if missing).
async fn film(db: &PgPool, id: i64, permanent: bool, days: i32, people: &[i64]) {
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title) VALUES ($1, 'Film', 'Film')",
    )
    .bind(id)
    .execute(db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO catalog.film_details (film_id, permanent, last_viewed_at)
         VALUES ($1, $2, now() - make_interval(days => $3))",
    )
    .bind(id)
    .bind(permanent)
    .bind(days)
    .execute(db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO catalog.providers (id, name) VALUES (8, 'Netflix') ON CONFLICT DO NOTHING",
    )
    .execute(db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO catalog.film_providers (film_id, country, kind, provider_id)
         VALUES ($1, 'TR', 'stream', 8)",
    )
    .bind(id)
    .execute(db)
    .await
    .unwrap();
    for person in people {
        sqlx::query(
            "INSERT INTO catalog.people (id, name) VALUES ($1, 'Kişi') ON CONFLICT DO NOTHING",
        )
        .bind(person)
        .execute(db)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO catalog.credits (id, film_id, person_id, kind)
             VALUES ($1, $2, $3, 'cast')",
        )
        .bind(format!("{id}-{person}"))
        .bind(id)
        .bind(person)
        .execute(db)
        .await
        .unwrap();
    }
}

async fn count(db: &PgPool, sql: &'static str, id: i64) -> i64 {
    sqlx::query_scalar(sql)
        .bind(id)
        .fetch_one(db)
        .await
        .unwrap()
}

async fn has_details(db: &PgPool, film: i64) -> bool {
    count(
        db,
        "SELECT count(*) FROM catalog.film_details WHERE film_id = $1 AND NOT trimmed",
        film,
    )
    .await
        == 1
}

async fn person_exists(db: &PgPool, person: i64) -> bool {
    count(
        db,
        "SELECT count(*) FROM catalog.people WHERE id = $1",
        person,
    )
    .await
        == 1
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn deletes_details_not_viewed_for_thirty_days(db: PgPool) {
    film(&db, 1, false, 31, &[]).await;
    film(&db, 2, false, 29, &[]).await;
    // Permanent details (top, Turkish and upcoming films) are never deleted.
    film(&db, 3, true, 400, &[]).await;

    let report = evict_unviewed_details(&db).await.unwrap();

    assert_eq!(report.details, 1);
    assert!(!has_details(&db, 1).await);
    assert!(has_details(&db, 2).await && has_details(&db, 3).await);
    let providers = "SELECT count(*) FROM catalog.film_providers WHERE film_id = $1";
    assert_eq!(count(&db, providers, 1).await, 0);
    assert_eq!(count(&db, providers, 2).await, 1);
    // The film stays in the list; its page fetches the details again when opened.
    let films = "SELECT count(*) FROM catalog.films WHERE id = $1";
    assert_eq!(count(&db, films, 1).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn deletes_the_people_left_without_credits(db: PgPool) {
    // 10 acts only in the evicted film; 11 also in a film that stays; 12 in a permanent one.
    film(&db, 1, false, 31, &[10, 11]).await;
    film(&db, 2, false, 5, &[11]).await;
    film(&db, 3, true, 400, &[12]).await;

    let report = evict_unviewed_details(&db).await.unwrap();

    assert_eq!(report.people, 1);
    let credits = "SELECT count(*) FROM catalog.credits WHERE film_id = $1";
    assert_eq!(count(&db, credits, 1).await, 0);
    assert!(!person_exists(&db, 10).await);
    assert!(person_exists(&db, 11).await && person_exists(&db, 12).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn deletes_every_old_row_in_one_run(db: PgPool) {
    // More rows than one batch, so the run keeps going until none is left.
    sqlx::raw_sql(
        "INSERT INTO catalog.films (id, title, original_title)
             SELECT id, 'Film', 'Film' FROM generate_series(1, 1200) AS id;
         INSERT INTO catalog.film_details (film_id, last_viewed_at)
             SELECT id, now() - interval '40 days' FROM generate_series(1, 1200) AS id;",
    )
    .execute(&db)
    .await
    .unwrap();

    let report = evict_unviewed_details(&db).await.unwrap();

    assert_eq!(report.details, 1200);
    let left: i64 =
        sqlx::query_scalar("SELECT count(*) FROM catalog.film_details WHERE NOT trimmed")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(left, 0);
    // Nothing is left to do: trimmed details are not trimmed again.
    assert_eq!(evict_unviewed_details(&db).await.unwrap().details, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_person_credited_meanwhile_is_kept(db: PgPool) {
    film(&db, 1, false, 31, &[10]).await;
    film(&db, 2, false, 0, &[]).await;
    // Another film's details are being saved: person 10 is credited, not committed yet.
    let mut save = db.begin().await.unwrap();
    sqlx::raw_sql(
        "UPDATE catalog.people SET synced_at = now() WHERE id = 10;
         INSERT INTO catalog.credits (id, film_id, person_id, kind) VALUES ('new', 2, 10, 'cast');",
    )
    .execute(&mut *save)
    .await
    .unwrap();

    let clean_up = tokio::spawn({
        let db = db.clone();
        async move { evict_unviewed_details(&db).await }
    });
    // Commit only once the clean-up waits for the person's row.
    loop {
        let waiting: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM pg_stat_activity
                            WHERE datname = current_database() AND wait_event_type = 'Lock')",
        )
        .fetch_one(&db)
        .await
        .unwrap();
        if waiting {
            break;
        }
        assert!(!clean_up.is_finished(), "the clean-up did not wait");
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    save.commit().await.unwrap();

    let report = clean_up.await.unwrap().unwrap();
    assert_eq!((report.details, report.people), (1, 0));
    assert!(person_exists(&db, 10).await);
    let credits = "SELECT count(*) FROM catalog.credits WHERE film_id = $1";
    assert_eq!(count(&db, credits, 2).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn keeps_only_the_most_recently_viewed_details_over_the_cap(db: PgPool) {
    // 10,003 films opened in the last days: film 1 longest ago, film 10,003 last.
    sqlx::raw_sql(
        "INSERT INTO catalog.films (id, title, original_title)
             SELECT id, 'Film', 'Film' FROM generate_series(1, 10010) AS id;
         INSERT INTO catalog.film_details (film_id, last_viewed_at)
             SELECT id, now() - interval '5 days' + make_interval(secs => id)
             FROM generate_series(1, 10003) AS id;
         INSERT INTO catalog.film_details (film_id, permanent, last_viewed_at)
             SELECT id, true, now() - interval '20 days' FROM generate_series(10004, 10010) AS id;",
    )
    .execute(&db)
    .await
    .unwrap();

    let report = evict_unviewed_details(&db).await.unwrap();

    // Permanent details neither count towards the cap nor are deleted.
    assert_eq!(report.details, 3);
    for film in 1..=3 {
        assert!(!has_details(&db, film).await);
    }
    for film in [4, 10_003, 10_004, 10_010] {
        assert!(has_details(&db, film).await, "film {film}");
    }
}

/// Profile's yearly statistics (FR-08.8) and the end of a Movie Night read the runtime and the
/// directors of films whose page nobody may have opened for months.
#[sqlx::test(migrations = "../../db/migrations")]
async fn summaries_keep_the_runtime_and_the_directors(db: PgPool) {
    film(&db, 1, false, 31, &[10]).await;
    sqlx::raw_sql(
        "UPDATE catalog.film_details
             SET runtime_minutes = 95, overview = 'Özet', backdrop_path = '/b.jpg';
         INSERT INTO catalog.people (id, name) VALUES (20, 'Yönetmen'), (21, 'Görüntü yönetmeni');
         INSERT INTO catalog.credits (id, film_id, person_id, kind, department, job) VALUES
             ('director', 1, 20, 'crew', 'Directing', 'Director'),
             ('camera', 1, 21, 'crew', 'Camera', 'Director of Photography');",
    )
    .execute(&db)
    .await
    .unwrap();

    let report = evict_unviewed_details(&db).await.unwrap();

    assert_eq!((report.details, report.people), (1, 2));
    let summaries = CatalogService::new(db.clone())
        .summaries(&[FilmId(1)])
        .await
        .unwrap();
    let summary = &summaries[&FilmId(1)];
    assert_eq!(summary.runtime_minutes, Some(95));
    let directors: Vec<_> = summary.directors.iter().map(|d| d.id).collect();
    assert_eq!(directors, [PersonId(20)]);

    assert!(!person_exists(&db, 10).await && !person_exists(&db, 21).await);
    let (overview, backdrop): (String, Option<String>) = sqlx::query_as(
        "SELECT overview, backdrop_path FROM catalog.film_details WHERE film_id = 1",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!((overview.as_str(), backdrop), ("", None));
}
