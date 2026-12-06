//! The group suggestions on a pool of one connection (#100 report: the `nights` tests waited
//! about 30 s now and then and lost their suggestions). Refreshing must not hold the night's
//! row lock and a connection while identity or the recommender takes another: on a busy pool
//! every holder waits for a connection that never comes, until the acquire timeout.

mod common;

use std::time::Duration;

use common::*;
use screenings::NewMovieNight;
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
