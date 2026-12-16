//! Live updates (screenings design J3): after a change, the members who have the room open get
//! `screenings.night_updated` or `screenings.event_updated` with the id only, and reload. No
//! per-user data goes to the whole room.

mod common;

use common::*;
use kernel::{Actor, DomainEvent, RoomId};
use realtime::Connection;
use screenings::{FilmEventChange, NewFilmEvent, NewMovieNight, NightTimeChange};
use serde_json::json;
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};

const STARTS_AT: OffsetDateTime = NOW.saturating_add(Duration::days(2));
const DEADLINE: OffsetDateTime = NOW.saturating_add(Duration::days(1));

struct Room {
    world: World,
    room: RoomId,
    bob: Actor,
    cem: Actor,
    /// Ada has the room open.
    screen: Connection,
}

impl Room {
    async fn new(db: PgPool) -> Self {
        let world = World::new(db).await;
        let ada = world.user("ada").await;
        let bob = world.user("bob").await;
        let cem = world.user("cem").await;
        let room = world.room(&ada, &[&bob, &cem]).await;
        let screen = world.watch(&ada, room);
        Self {
            world,
            room,
            bob,
            cem,
            screen,
        }
    }

    fn new_night(&self) -> NewMovieNight {
        NewMovieNight {
            room: self.room,
            title: None,
            starts_at: STARTS_AT,
            voting_deadline: DEADLINE,
        }
    }

    fn new_event(&self) -> NewFilmEvent {
        NewFilmEvent {
            room: self.room,
            film: MATRIX,
            starts_at: NOW + Duration::days(3),
            venue_name: "Atlas 1948".into(),
            venue_address: "İstiklal Cd. 131".into(),
            festival_url: None,
            ticket_url: None,
            note: None,
        }
    }

    /// The updates Ada's screen got since the last call.
    fn updates(&mut self) -> Vec<(String, serde_json::Value)> {
        frames(&mut self.screen)
            .into_iter()
            .filter(|(kind, _)| kind.starts_with("screenings."))
            .collect()
    }
}

fn night_updated(id: kernel::MovieNightId) -> (String, serde_json::Value) {
    ("screenings.night_updated".into(), json!({ "id": id.0 }))
}

fn event_updated(id: kernel::FilmEventId) -> (String, serde_json::Value) {
    ("screenings.event_updated".into(), json!({ "id": id.0 }))
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn every_change_to_a_night_reaches_the_open_room_with_its_id_only(db: PgPool) {
    let mut r = Room::new(db).await;
    let screenings = r.world.screenings.clone();
    let night = screenings
        .create_night(&r.bob, r.new_night())
        .await
        .unwrap();
    assert_eq!(r.updates(), vec![night_updated(night.id)], "created");

    screenings.join_night(&r.cem, night.id).await.unwrap();
    assert_eq!(r.updates(), vec![night_updated(night.id)], "joined");
    screenings
        .add_candidate(&r.cem, night.id, MATRIX)
        .await
        .unwrap();
    assert_eq!(r.updates(), vec![night_updated(night.id)], "candidate");
    screenings
        .vote(&r.cem, night.id, MATRIX, true)
        .await
        .unwrap();
    assert_eq!(r.updates(), vec![night_updated(night.id)], "vote count");
    screenings.leave_night(&r.cem, night.id).await.unwrap();
    assert_eq!(r.updates(), vec![night_updated(night.id)], "left");
    screenings
        .change_night_time(
            &r.bob,
            night.id,
            NightTimeChange {
                starts_at: STARTS_AT + Duration::hours(1),
                voting_deadline: None,
            },
        )
        .await
        .unwrap();
    assert_eq!(r.updates(), vec![night_updated(night.id)], "time changed");
    screenings
        .cancel_night(&r.bob, night.id, None)
        .await
        .unwrap();
    assert_eq!(r.updates(), vec![night_updated(night.id)], "cancelled");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_minute_job_and_the_pick_announce_the_new_state(db: PgPool) {
    let mut r = Room::new(db).await;
    let screenings = r.world.screenings.clone();
    let night = screenings
        .create_night(&r.bob, r.new_night())
        .await
        .unwrap();
    screenings
        .add_candidate(&r.bob, night.id, MATRIX)
        .await
        .unwrap();
    r.updates();

    screenings.run_due(DEADLINE).await.unwrap();
    assert_eq!(
        r.updates(),
        vec![night_updated(night.id)],
        "awaiting the pick"
    );
    r.world.advance(DEADLINE - NOW);
    screenings
        .pick_film(&r.bob, night.id, MATRIX)
        .await
        .unwrap();
    assert_eq!(r.updates(), vec![night_updated(night.id)], "picked");
    screenings.run_due(STARTS_AT).await.unwrap();
    assert_eq!(r.updates(), vec![night_updated(night.id)], "live");
    screenings.run_due(STARTS_AT).await.unwrap();
    assert_eq!(r.updates(), vec![], "nothing due, nothing sent");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn every_change_to_an_event_reaches_the_open_room(db: PgPool) {
    let mut r = Room::new(db).await;
    let screenings = r.world.screenings.clone();
    let event = screenings
        .create_event(&r.bob, r.new_event())
        .await
        .unwrap();
    assert_eq!(r.updates(), vec![event_updated(event.id)], "created");

    screenings.join_event(&r.cem, event.id).await.unwrap();
    assert_eq!(r.updates(), vec![event_updated(event.id)], "joined");
    screenings.leave_event(&r.cem, event.id).await.unwrap();
    assert_eq!(r.updates(), vec![event_updated(event.id)], "left");
    let input = r.new_event();
    screenings
        .change_event(
            &r.bob,
            event.id,
            FilmEventChange {
                starts_at: input.starts_at + Duration::hours(1),
                venue_name: input.venue_name,
                venue_address: input.venue_address,
                festival_url: None,
                ticket_url: None,
                note: None,
            },
        )
        .await
        .unwrap();
    assert_eq!(r.updates(), vec![event_updated(event.id)], "changed");
    screenings
        .cancel_event(&r.bob, event.id, None)
        .await
        .unwrap();
    assert_eq!(r.updates(), vec![event_updated(event.id)], "cancelled");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_member_leaving_the_room_updates_its_nights(db: PgPool) {
    let mut r = Room::new(db).await;
    let screenings = r.world.screenings.clone();
    let night = screenings
        .create_night(&r.bob, r.new_night())
        .await
        .unwrap();
    screenings.join_night(&r.cem, night.id).await.unwrap();
    r.updates();
    chat::testing::remove(&r.world.chat, r.room, r.cem.id).await;

    screenings
        .handle_event(&DomainEvent::RoomMemberLeft {
            room: r.room,
            user: r.cem.id,
        })
        .await
        .unwrap();

    assert_eq!(r.updates(), vec![night_updated(night.id)]);
}
