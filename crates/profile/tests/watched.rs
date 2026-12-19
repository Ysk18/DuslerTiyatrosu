//! The films a user watched, for recommendations (recommender design D10): every film they rated
//! or logged in the diary, once, per user.

mod common;

use std::collections::HashSet;

use common::new_user;
use kernel::{EventBus, FilmId};
use profile::LogFilm;
use sqlx::PgPool;

const DUNE: FilmId = FilmId(438_631);
const ARRIVAL: FilmId = FilmId(329_865);
const STALKER: FilmId = FilmId(1398);

#[sqlx::test(migrations = "../../db/migrations")]
async fn watched_films_are_the_rated_and_the_logged_ones(db: PgPool) {
    for film in [DUNE, ARRIVAL, STALKER] {
        sqlx::query("INSERT INTO catalog.films (id, title, original_title) VALUES ($1, 'F', 'F')")
            .bind(film)
            .execute(&db)
            .await
            .unwrap();
    }
    let service = common::profile_service(&db, EventBus::default());
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    let nobody = new_user(&db).await;
    // Ada rated Dune, logged Arrival without a rating, and logged Dune again with one.
    service.rate(ada, DUNE, 4.0).await.unwrap();
    for (film, rating) in [(ARRIVAL, None), (DUNE, Some(5.0))] {
        service
            .log_film(
                ada,
                LogFilm {
                    film,
                    watched_on: "2026-11-01".to_owned(),
                    rating,
                    rewatch: false,
                },
            )
            .await
            .unwrap();
    }
    service.rate(bob, STALKER, 3.0).await.unwrap();

    let watched = service.watched_films(&[ada, bob, nobody]).await.unwrap();

    assert_eq!(watched[&ada], HashSet::from([DUNE, ARRIVAL]));
    assert_eq!(watched[&bob], HashSet::from([STALKER]));
    assert!(!watched.contains_key(&nobody));
    assert!(service.watched_films(&[]).await.unwrap().is_empty());
    // Only the users asked for are read.
    assert!(
        !service
            .watched_films(&[bob])
            .await
            .unwrap()
            .contains_key(&ada)
    );
}

/// The marks on a person's filmography: the caller's own watched films among the ones asked for.
#[sqlx::test(migrations = "../../db/migrations")]
async fn watched_among_keeps_the_films_asked_for_that_the_user_watched(db: PgPool) {
    for film in [DUNE, ARRIVAL, STALKER] {
        sqlx::query("INSERT INTO catalog.films (id, title, original_title) VALUES ($1, 'F', 'F')")
            .bind(film)
            .execute(&db)
            .await
            .unwrap();
    }
    let service = common::profile_service(&db, EventBus::default());
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    for film in [DUNE, STALKER] {
        service.rate(ada, film, 4.0).await.unwrap();
    }
    service.rate(bob, ARRIVAL, 4.0).await.unwrap();

    assert_eq!(
        service.watched_among(ada, &[DUNE, ARRIVAL]).await.unwrap(),
        vec![DUNE]
    );
    assert!(service.watched_among(ada, &[]).await.unwrap().is_empty());
    let too_many = vec![DUNE; 601];
    assert!(matches!(
        service.watched_among(ada, &too_many).await,
        Err(kernel::AppError::Validation(_))
    ));
}
