//! A film that users rated, put on their watchlist or logged cannot be deleted from the
//! catalogue (issue #49): an accidental delete fails loudly instead of wiping user data.
//! Catalog deletes only films without user data (the Coming Soon clean-up, T-06), so this blocks
//! nothing in normal use.

mod common;

use common::new_user;
use kernel::{EventBus, FilmId};
use profile::{LogFilm, ProfileService};
use sqlx::PgPool;

const DUNE: FilmId = FilmId(438_631);

async fn setup(db: &PgPool) -> ProfileService {
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title) VALUES ($1, 'Dune', 'Dune')",
    )
    .bind(DUNE)
    .execute(db)
    .await
    .unwrap();
    ProfileService::new(db.clone(), EventBus::default())
}

/// Tries to delete the film the way a faulty job or a manual delete would.
async fn delete_film(db: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM catalog.films WHERE id = $1")
        .bind(DUNE)
        .execute(db)
        .await
        .map(|_| ())
}

fn is_foreign_key_violation(result: &Result<(), sqlx::Error>) -> bool {
    matches!(result, Err(sqlx::Error::Database(error)) if error.is_foreign_key_violation())
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_rated_film_cannot_be_deleted(db: PgPool) {
    let profile = setup(&db).await;
    let deniz = new_user(&db).await;
    profile.rate(deniz, DUNE, 4.0).await.unwrap();

    let result = delete_film(&db).await;

    assert!(is_foreign_key_violation(&result), "got {result:?}");
    assert_eq!(profile.rating_of(deniz, DUNE).await.unwrap(), Some(4.0));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_on_a_watchlist_cannot_be_deleted(db: PgPool) {
    let profile = setup(&db).await;
    let deniz = new_user(&db).await;
    profile.add_to_watchlist(deniz, DUNE).await.unwrap();

    let result = delete_film(&db).await;

    assert!(is_foreign_key_violation(&result), "got {result:?}");
    assert_eq!(profile.watchlist(deniz).await.unwrap(), vec![DUNE]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_logged_film_cannot_be_deleted(db: PgPool) {
    let profile = setup(&db).await;
    let deniz = new_user(&db).await;
    let log = LogFilm {
        film: DUNE,
        watched_on: "2026-11-01".to_owned(),
        rating: None,
        rewatch: false,
    };
    profile.log_film(deniz, log).await.unwrap();

    let result = delete_film(&db).await;

    assert!(is_foreign_key_violation(&result), "got {result:?}");
    assert_eq!(profile.diary(deniz, None, None).await.unwrap().len(), 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_without_user_data_can_still_be_deleted(db: PgPool) {
    setup(&db).await;

    delete_film(&db).await.unwrap();
}
