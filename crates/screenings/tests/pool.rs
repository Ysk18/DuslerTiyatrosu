//! The group suggestions on a pool of one connection (#100 report: the `nights` tests waited
//! about 30 s now and then and lost their suggestions). Refreshing must not hold the night's
//! row lock and a connection while identity or the recommender takes another: on a busy pool
//! every holder waits for a connection that never comes, until the acquire timeout.

mod common;

use std::time::Duration;

use common::*;
use kernel::{Actor, FilmId, MovieNightId};
use screenings::{NewMovieNight, NightState};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_group_suggestions_need_no_second_connection(
    options: PgPoolOptions,
    connect: PgConnectOptions,
) {
    let db = options
        .max_connections(1)
        .acquire_timeout(Duration::from_secs(3))
        .connect_with(connect)
        .await
        .unwrap();
    let world = World::new(db).await;
    let ada = world.user("ada").await;
    let bob = world.user("bob").await;
    let room = world.room(&ada, &[&bob]).await;
    world.films.answer(&[INCEPTION, ALIEN]);

    let night = world
        .screenings
        .create_night(
            &bob,
            NewMovieNight {
                room,
                title: None,
                starts_at: NOW + time::Duration::days(2),
                voting_deadline: NOW + time::Duration::days(1),
            },
        )
        .await
        .unwrap();
    world.screenings.join_night(&ada, night.id).await.unwrap();

    let seen = world.screenings.movie_night(&ada, night.id).await.unwrap();
    let films: Vec<_> = seen.candidates.iter().map(|c| c.film.id).collect();
    assert_eq!(films, vec![INCEPTION, ALIEN]);
    assert_eq!(world.films.last_group(), vec![bob.id, ada.id]);
}

/// A world on a pool of one connection, so any second connection taken while the night's row
/// lock is held waits until the acquire timeout and the step fails.
async fn one_connection_world(options: PgPoolOptions, connect: PgConnectOptions) -> World {
    let db = options
        .max_connections(1)
        .acquire_timeout(Duration::from_secs(3))
        .connect_with(connect)
        .await
        .unwrap();
    World::new(db).await
}

/// Bob's night in Ada's room with Cem, MATRIX and INCEPTION as candidates; Bob votes `bob`,
/// Cem votes `cem`.
async fn night_with_votes(
    world: &World,
    bob_votes: FilmId,
    cem_votes: Option<FilmId>,
) -> (MovieNightId, Actor) {
    let ada = world.user("ada").await;
    let bob = world.user("bob").await;
    let cem = world.user("cem").await;
    let room = world.room(&ada, &[&bob, &cem]).await;
    let screenings = &world.screenings;
    let night = screenings
        .create_night(
            &bob,
            NewMovieNight {
                room,
                title: None,
                starts_at: NOW + time::Duration::days(2),
                voting_deadline: NOW + time::Duration::days(1),
            },
        )
        .await
        .unwrap();
    screenings.join_night(&cem, night.id).await.unwrap();
    screenings
        .add_candidate(&bob, night.id, MATRIX)
        .await
        .unwrap();
    screenings
        .add_candidate(&cem, night.id, INCEPTION)
        .await
        .unwrap();
    screenings
        .vote(&bob, night.id, bob_votes, true)
        .await
        .unwrap();
    if let Some(film) = cem_votes {
        screenings.vote(&cem, night.id, film, true).await.unwrap();
    }
    (night.id, bob)
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_minute_job_breaks_a_tie_on_one_connection(
    options: PgPoolOptions,
    connect: PgConnectOptions,
) {
    let world = one_connection_world(options, connect).await;
    let (night, bob) = night_with_votes(&world, MATRIX, Some(INCEPTION)).await;
    world.films.score(&[(MATRIX, 3.1), (INCEPTION, 4.2)]);

    let report = world
        .screenings
        .run_due(NOW + time::Duration::days(1))
        .await
        .unwrap();

    assert_eq!(report.decided, 1);
    let seen = world.screenings.movie_night(&bob, night).await.unwrap();
    assert_eq!(seen.state, NightState::Scheduled);
    assert_eq!(seen.winner.map(|film| film.id), Some(INCEPTION));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_minute_job_stores_a_winner_on_one_connection(
    options: PgPoolOptions,
    connect: PgConnectOptions,
) {
    let world = one_connection_world(options, connect).await;
    let (night, bob) = night_with_votes(&world, MATRIX, Some(MATRIX)).await;

    let report = world
        .screenings
        .run_due(NOW + time::Duration::days(1))
        .await
        .unwrap();

    assert_eq!(report.decided, 1);
    let seen = world.screenings.movie_night(&bob, night).await.unwrap();
    assert_eq!(seen.winner.map(|film| film.id), Some(MATRIX));
    assert_eq!(
        seen.ends_at,
        Some(NOW + time::Duration::days(2) + time::Duration::minutes(120))
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_pick_needs_no_second_connection(options: PgPoolOptions, connect: PgConnectOptions) {
    let world = one_connection_world(options, connect).await;
    let ada = world.user("ada").await;
    let bob = world.user("bob").await;
    let room = world.room(&ada, &[&bob]).await;
    let screenings = &world.screenings;
    let night = screenings
        .create_night(
            &bob,
            NewMovieNight {
                room,
                title: None,
                starts_at: NOW + time::Duration::days(2),
                voting_deadline: NOW + time::Duration::days(1),
            },
        )
        .await
        .unwrap();
    screenings
        .add_candidate(&bob, night.id, MATRIX)
        .await
        .unwrap();
    world.advance(time::Duration::days(1));
    screenings
        .run_due(NOW + time::Duration::days(1))
        .await
        .unwrap();

    screenings.pick_film(&bob, night.id, MATRIX).await.unwrap();

    let seen = screenings.movie_night(&bob, night.id).await.unwrap();
    assert_eq!(seen.state, NightState::Scheduled);
    assert_eq!(seen.winner.map(|film| film.id), Some(MATRIX));
}
