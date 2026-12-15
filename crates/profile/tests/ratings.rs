//! Ratings (FR-08.2): one current rating per user and film, 0.5 to 5 stars in half-star steps.
//! Each test gets a fresh database with every migration applied.

mod common;

use common::new_user;
use std::collections::HashMap;

use kernel::{AppError, DomainEvent, EventBus, FilmId};
use profile::ProfileService;
use sqlx::PgPool;
use tokio::sync::broadcast::error::TryRecvError;

const DUNE: FilmId = FilmId(438_631);
const ARRIVAL: FilmId = FilmId(329_865);
const UNKNOWN_FILM: FilmId = FilmId(999_999_999);

/// Two films in the catalogue and a profile service with its own event bus.
async fn setup(db: &PgPool) -> (ProfileService, EventBus) {
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title)
         VALUES ($1, 'Dune', 'Dune'), ($2, 'Arrival', 'Arrival')",
    )
    .bind(DUNE)
    .bind(ARRIVAL)
    .execute(db)
    .await
    .unwrap();
    let events = EventBus::default();
    (common::profile_service(db, events.clone()), events)
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_rating_is_saved_and_read_back(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let ada = new_user(&db).await;

    profile.rate(ada, DUNE, 4.5).await.unwrap();

    assert_eq!(profile.rating_of(ada, DUNE).await.unwrap(), Some(4.5));
    assert_eq!(profile.rating_of(ada, ARRIVAL).await.unwrap(), None);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn every_half_star_value_is_accepted(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let ada = new_user(&db).await;

    for half_stars in 1..=10u8 {
        let stars = f32::from(half_stars) / 2.0;
        profile.rate(ada, DUNE, stars).await.unwrap();
        assert_eq!(profile.rating_of(ada, DUNE).await.unwrap(), Some(stars));
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_new_rating_replaces_the_older_one(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let ada = new_user(&db).await;

    profile.rate(ada, DUNE, 3.0).await.unwrap();
    profile.rate(ada, DUNE, 4.5).await.unwrap();

    assert_eq!(profile.rating_of(ada, DUNE).await.unwrap(), Some(4.5));
    let all = profile.all_ratings().await.unwrap();
    assert_eq!(all[&ada].len(), 1, "one current rating per user and film");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_rating_outside_the_range_or_between_half_stars_is_refused(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let ada = new_user(&db).await;

    for stars in [0.0, 0.25, 3.3, 5.5, -1.0, f32::NAN, f32::INFINITY] {
        let result = profile.rate(ada, DUNE, stars).await;
        assert!(
            matches!(result, Err(AppError::Validation(_))),
            "{stars} must be refused, got {result:?}"
        );
    }
    assert_eq!(profile.rating_of(ada, DUNE).await.unwrap(), None);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_refused_rating_keeps_the_older_one(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let ada = new_user(&db).await;

    profile.rate(ada, DUNE, 4.0).await.unwrap();
    assert!(profile.rate(ada, DUNE, 7.0).await.is_err());

    assert_eq!(profile.rating_of(ada, DUNE).await.unwrap(), Some(4.0));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn rating_a_film_that_is_not_in_the_catalogue_is_not_found(db: PgPool) {
    let (profile, _) = setup(&db).await;

    let result = profile.rate(new_user(&db).await, UNKNOWN_FILM, 4.0).await;

    assert!(matches!(result, Err(AppError::NotFound)), "got {result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removed_rating_is_gone_and_removing_again_is_harmless(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let ada = new_user(&db).await;
    profile.rate(ada, DUNE, 2.5).await.unwrap();

    profile.remove_rating(ada, DUNE).await.unwrap();
    profile.remove_rating(ada, DUNE).await.unwrap();

    assert_eq!(profile.rating_of(ada, DUNE).await.unwrap(), None);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn removing_a_rating_does_not_touch_other_users_or_films(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let (ada, deniz) = (new_user(&db).await, new_user(&db).await);
    profile.rate(ada, DUNE, 2.5).await.unwrap();
    profile.rate(ada, ARRIVAL, 5.0).await.unwrap();
    profile.rate(deniz, DUNE, 4.0).await.unwrap();

    profile.remove_rating(ada, DUNE).await.unwrap();

    assert_eq!(profile.rating_of(ada, ARRIVAL).await.unwrap(), Some(5.0));
    assert_eq!(profile.rating_of(deniz, DUNE).await.unwrap(), Some(4.0));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn all_ratings_are_grouped_by_user(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let (ada, deniz, cem) = (
        new_user(&db).await,
        new_user(&db).await,
        new_user(&db).await,
    );
    profile.rate(ada, DUNE, 4.5).await.unwrap();
    profile.rate(ada, ARRIVAL, 3.0).await.unwrap();
    profile.rate(deniz, ARRIVAL, 5.0).await.unwrap();

    let all = profile.all_ratings().await.unwrap();

    let expected = HashMap::from([
        (ada, HashMap::from([(DUNE, 4.5), (ARRIVAL, 3.0)])),
        (deniz, HashMap::from([(ARRIVAL, 5.0)])),
    ]);
    assert_eq!(all, expected);
    assert!(
        !all.contains_key(&cem),
        "a user without ratings is left out"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn ratings_of_returns_only_the_asked_users(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let (ada, deniz, cem, ece) = (
        new_user(&db).await,
        new_user(&db).await,
        new_user(&db).await,
        new_user(&db).await,
    );
    profile.rate(ada, DUNE, 4.5).await.unwrap();
    profile.rate(ada, ARRIVAL, 3.0).await.unwrap();
    profile.rate(deniz, ARRIVAL, 5.0).await.unwrap();
    profile.rate(ece, DUNE, 1.0).await.unwrap();

    let some = profile.ratings_of(&[ada, deniz, cem]).await.unwrap();

    let expected = HashMap::from([
        (ada, HashMap::from([(DUNE, 4.5), (ARRIVAL, 3.0)])),
        (deniz, HashMap::from([(ARRIVAL, 5.0)])),
    ]);
    assert_eq!(
        some, expected,
        "a user without ratings (cem) and a user not asked for (ece) are left out"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn ratings_of_no_users_is_empty(db: PgPool) {
    let (profile, _) = setup(&db).await;
    profile.rate(new_user(&db).await, DUNE, 4.0).await.unwrap();

    assert!(profile.ratings_of(&[]).await.unwrap().is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn setting_and_removing_a_rating_publishes_rating_logged(db: PgPool) {
    let (profile, events) = setup(&db).await;
    let mut received = events.subscribe();
    let ada = new_user(&db).await;
    let logged = DomainEvent::RatingLogged {
        user: ada,
        film: DUNE,
    };

    profile.rate(ada, DUNE, 4.0).await.unwrap();
    assert_eq!(received.try_recv().unwrap(), logged);

    profile.remove_rating(ada, DUNE).await.unwrap();
    assert_eq!(received.try_recv().unwrap(), logged);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn nothing_is_published_when_nothing_changed(db: PgPool) {
    let (profile, events) = setup(&db).await;
    let mut received = events.subscribe();
    let ada = new_user(&db).await;

    assert!(profile.rate(ada, DUNE, 9.0).await.is_err());
    assert!(profile.rate(ada, UNKNOWN_FILM, 4.0).await.is_err());
    profile.remove_rating(ada, ARRIVAL).await.unwrap();

    assert!(matches!(received.try_recv(), Err(TryRecvError::Empty)));
}

/// Nobody has seen a film before its first release, in Turkey or anywhere (FR-08.1, FR-08.2).
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_that_is_not_released_yet_is_refused(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let ada = new_user(&db).await;
    sqlx::query("UPDATE catalog.films SET release_date = current_date + 30 WHERE id = $1")
        .bind(DUNE)
        .execute(&db)
        .await
        .unwrap();

    let refused = profile.rate(ada, DUNE, 4.0).await;
    assert!(
        matches!(refused, Err(AppError::Validation(_))),
        "{refused:?}"
    );
    assert_eq!(profile.rating_of(ada, DUNE).await.unwrap(), None);

    sqlx::query("UPDATE catalog.films SET release_date = current_date - 30 WHERE id = $1")
        .bind(DUNE)
        .execute(&db)
        .await
        .unwrap();
    profile.rate(ada, DUNE, 4.0).await.unwrap();
}
