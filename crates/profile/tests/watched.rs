//! The films a user watched, for recommendations (recommender design D10): every film they rated
//! or logged in the diary, once, per user.

mod common;

use std::collections::HashSet;

use common::new_user;
use kernel::{EventBus, FilmId};
use profile::{FilmStateItem, LogFilm};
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

async fn films(db: &PgPool) {
    for film in [DUNE, ARRIVAL, STALKER] {
        sqlx::query("INSERT INTO catalog.films (id, title, original_title) VALUES ($1, 'F', 'F')")
            .bind(film)
            .execute(db)
            .await
            .unwrap();
    }
}

fn log(film: FilmId, rating: Option<f32>) -> LogFilm {
    LogFilm {
        film,
        watched_on: "2026-11-01".to_owned(),
        rating,
        rewatch: false,
    }
}

/// BG-PROF-09: one item per distinct requested film, in the request's order, with the caller's
/// rating, watchlist mark and viewings.
#[sqlx::test(migrations = "../../db/migrations")]
async fn film_states_answer_each_requested_film_once_in_order(db: PgPool) {
    films(&db).await;
    let service = common::profile_service(&db, EventBus::default());
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    service.log_film(ada, log(DUNE, Some(4.5))).await.unwrap();
    service.log_film(ada, log(DUNE, None)).await.unwrap();
    service.add_to_watchlist(ada, STALKER).await.unwrap();
    // Bob's data is not Ada's.
    service.rate(bob, ARRIVAL, 2.0).await.unwrap();

    let states = service
        .film_states(ada, &[STALKER, DUNE, ARRIVAL, DUNE])
        .await
        .unwrap();

    assert_eq!(
        states,
        vec![
            FilmStateItem {
                film: STALKER,
                rating: None,
                on_watchlist: true,
                viewings: 0,
                watched: false,
            },
            FilmStateItem {
                film: DUNE,
                rating: Some(4.5),
                on_watchlist: false,
                viewings: 2,
                watched: true,
            },
            FilmStateItem {
                film: ARRIVAL,
                rating: None,
                on_watchlist: false,
                viewings: 0,
                watched: false,
            },
        ]
    );
}

/// BG-PROF-09: "watched" means rated or logged (recommender D10), as everywhere.
#[sqlx::test(migrations = "../../db/migrations")]
async fn watched_means_rated_or_logged(db: PgPool) {
    films(&db).await;
    let service = common::profile_service(&db, EventBus::default());
    let ada = new_user(&db).await;
    service.rate(ada, DUNE, 3.0).await.unwrap();
    service.log_film(ada, log(ARRIVAL, None)).await.unwrap();

    let states = service
        .film_states(ada, &[DUNE, ARRIVAL, STALKER])
        .await
        .unwrap();

    let watched: Vec<(FilmId, bool, u32)> = states
        .iter()
        .map(|state| (state.film, state.watched, state.viewings))
        .collect();
    assert_eq!(
        watched,
        vec![(DUNE, true, 0), (ARRIVAL, true, 1), (STALKER, false, 0)]
    );
}

/// BG-PROF-09: ids that are not films answer empty states, so nothing tells them apart.
#[sqlx::test(migrations = "../../db/migrations")]
async fn unknown_films_answer_empty_states(db: PgPool) {
    films(&db).await;
    let service = common::profile_service(&db, EventBus::default());
    let ada = new_user(&db).await;
    service.rate(ada, DUNE, 3.0).await.unwrap();

    let states = service
        .film_states(ada, &[FilmId(999_999_999), DUNE])
        .await
        .unwrap();

    assert_eq!(
        states[0],
        FilmStateItem {
            film: FilmId(999_999_999),
            rating: None,
            on_watchlist: false,
            viewings: 0,
            watched: false,
        }
    );
    assert_eq!(states[1].rating, Some(3.0));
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
