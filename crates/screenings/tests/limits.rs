//! The write limit of the screenings routes (design section 12, SEC-SCR-01, FR-02.9): at most
//! 60 writes a minute per user, so one account cannot flood a room with nights, events or votes.

mod common;

use common::*;
use kernel::{Actor, AppError, RoomId};
use screenings::{
    CREATES_PER_HOUR, NewFilmEvent, NewMovieNight, OPEN_NIGHTS_PER_ROOM, UPCOMING_EVENTS_PER_ROOM,
};
use sqlx::PgPool;
use time::Duration;

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_61st_write_in_a_minute_is_refused_for_that_user_only(db: PgPool) {
    let world = World::new(db).await;
    let ada = world.user("ada").await;
    let bob = world.user("bob").await;
    let room = world.room(&ada, &[&bob]).await;
    let screenings = &world.screenings;
    let night = screenings
        .create_night(
            &ada,
            NewMovieNight {
                room,
                title: None,
                starts_at: NOW + Duration::days(2),
                voting_deadline: NOW + Duration::days(1),
            },
        )
        .await
        .unwrap();
    screenings
        .add_candidate(&ada, night.id, MATRIX)
        .await
        .unwrap();

    // Two writes so far; the same vote again is a write too (NFR-32 makes it harmless).
    for _ in 0..58 {
        screenings.vote(&ada, night.id, MATRIX, true).await.unwrap();
    }
    let refused = screenings.vote(&ada, night.id, MATRIX, true).await;
    assert!(
        matches!(refused, Err(AppError::RateLimited { .. })),
        "expected RateLimited, got {refused:?}"
    );
    assert!(
        matches!(
            screenings.join_night(&ada, night.id).await,
            Err(AppError::RateLimited { .. })
        ),
        "every write route shares the limit"
    );

    screenings.join_night(&bob, night.id).await.unwrap();
    screenings.movie_night(&ada, night.id).await.unwrap();
}

fn night(room: RoomId) -> NewMovieNight {
    NewMovieNight {
        room,
        title: None,
        starts_at: NOW + Duration::days(2),
        voting_deadline: NOW + Duration::days(1),
    }
}

fn event(room: RoomId) -> NewFilmEvent {
    NewFilmEvent {
        room,
        film: MATRIX,
        starts_at: NOW + Duration::days(3),
        venue_name: "Atlas 1948".into(),
        venue_address: "İstiklal Cd. 131, Beyoğlu".into(),
        festival_url: None,
        ticket_url: None,
        note: None,
    }
}

fn rate_limited<T: std::fmt::Debug>(result: Result<T, AppError>) {
    assert!(
        matches!(result, Err(AppError::RateLimited { .. })),
        "expected RateLimited, got {result:?}"
    );
}

fn full<T: std::fmt::Debug>(result: Result<T, AppError>) -> String {
    match result {
        Err(AppError::Conflict(message)) => message,
        other => panic!("expected Conflict, got {other:?}"),
    }
}

/// SR-25 (#278): every new night or event goes to the whole room (a card, a notice per member,
/// the group suggestions), so creating has its own hourly limit per user, nights and events
/// together.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_user_creates_at_most_ten_nights_and_events_an_hour(db: PgPool) {
    let world = World::new(db).await;
    let ada = world.user("ada").await;
    let bob = world.user("bob").await;
    let mut rooms = Vec::new();
    for _ in 0..4 {
        rooms.push(world.room(&ada, &[&bob]).await);
    }
    let screenings = &world.screenings;
    assert_eq!(CREATES_PER_HOUR, 10);
    for room in &rooms[..2] {
        for _ in 0..3 {
            screenings.create_night(&ada, night(*room)).await.unwrap();
        }
    }
    for _ in 0..4 {
        screenings
            .create_event(&ada, event(rooms[2]))
            .await
            .unwrap();
    }

    rate_limited(screenings.create_night(&ada, night(rooms[3])).await);
    rate_limited(screenings.create_event(&ada, event(rooms[3])).await);
    // Other writes keep their own limit, and so does everyone else.
    let first = screenings
        .room_nights(&ada, rooms[0], 1)
        .await
        .unwrap()
        .items;
    screenings.join_night(&bob, first[0].id).await.unwrap();
    screenings
        .create_night(&bob, night(rooms[3]))
        .await
        .unwrap();
}

/// SR-25: a room holds a bounded number of open Movie Nights, whoever creates them; a night
/// that ends or is cancelled makes room for a new one.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_holds_at_most_five_open_movie_nights(db: PgPool) {
    let world = World::new(db).await;
    let ada = world.user("ada").await;
    let mut members: Vec<Actor> = Vec::new();
    for name in ["bob", "cem", "dan", "eda", "fat", "gul"] {
        members.push(world.user(name).await);
    }
    let refs: Vec<&Actor> = members.iter().collect();
    let room = world.room(&ada, &refs).await;
    let screenings = &world.screenings;
    assert_eq!(OPEN_NIGHTS_PER_ROOM, 5);
    let mut nights = Vec::new();
    for member in &members[..5] {
        nights.push(screenings.create_night(member, night(room)).await.unwrap());
    }

    let message = full(screenings.create_night(&members[5], night(room)).await);
    assert!(message.contains('5'), "{message}");
    // Another room is not affected.
    let other = world.room(&ada, &[&members[5]]).await;
    screenings
        .create_night(&members[5], night(other))
        .await
        .unwrap();

    screenings
        .cancel_night(&members[0], nights[0].id, None)
        .await
        .unwrap();
    screenings
        .create_night(&members[5], night(room))
        .await
        .unwrap();
}

/// SR-25: the same for upcoming Film Events.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_holds_at_most_ten_upcoming_film_events(db: PgPool) {
    let world = World::new(db).await;
    let ada = world.user("ada").await;
    let bob = world.user("bob").await;
    let cem = world.user("cem").await;
    let room = world.room(&ada, &[&bob, &cem]).await;
    let screenings = &world.screenings;
    assert_eq!(UPCOMING_EVENTS_PER_ROOM, 10);
    let mut events = Vec::new();
    for creator in [&ada, &bob] {
        for _ in 0..5 {
            events.push(screenings.create_event(creator, event(room)).await.unwrap());
        }
    }

    let message = full(screenings.create_event(&cem, event(room)).await);
    assert!(message.contains("10"), "{message}");

    screenings
        .cancel_event(&ada, events[0].id, None)
        .await
        .unwrap();
    screenings.create_event(&cem, event(room)).await.unwrap();
}
