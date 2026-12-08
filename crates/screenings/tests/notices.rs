//! The notices screenings publishes for the notification area (screenings design J2; FR-13.9,
//! FR-13.10, FR-13.12, FR-14.5, FR-14.6): one `ScreeningNotice` with its recipients, after the
//! commit. On creation the other room members get it; otherwise the participants, never the
//! user who made the change, and never someone blocked with them (FR-12.5).

mod common;

use common::*;
use kernel::{Actor, FilmEventId, MovieNightId, RoomId};
use screenings::{FilmEventChange, NewFilmEvent, NewMovieNight, NightTimeChange};
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};

const STARTS_AT: OffsetDateTime = NOW.saturating_add(Duration::days(2));
const DEADLINE: OffsetDateTime = NOW.saturating_add(Duration::days(1));

/// Ada's private room with Bob, Cem and Dan.
struct Room {
    world: World,
    ada: Actor,
    bob: Actor,
    cem: Actor,
    dan: Actor,
    room: RoomId,
}

impl Room {
    async fn new(db: PgPool) -> Self {
        let world = World::new(db).await;
        let ada = world.user("ada").await;
        let bob = world.user("bob").await;
        let cem = world.user("cem").await;
        let dan = world.user("dan").await;
        let room = world.room(&ada, &[&bob, &cem, &dan]).await;
        Self {
            world,
            ada,
            bob,
            cem,
            dan,
            room,
        }
    }

    /// Bob plans a night; Cem joins it. Dan stays out.
    async fn night(&self) -> MovieNightId {
        let night = self
            .world
            .screenings
            .create_night(
                &self.bob,
                NewMovieNight {
                    room: self.room,
                    title: None,
                    starts_at: STARTS_AT,
                    voting_deadline: DEADLINE,
                },
            )
            .await
            .unwrap();
        self.world
            .screenings
            .join_night(&self.cem, night.id)
            .await
            .unwrap();
        night.id
    }

    /// Bob plans a Film Event; Cem is going too. Dan is not.
    async fn event(&self) -> FilmEventId {
        let event = self
            .world
            .screenings
            .create_event(&self.bob, new_event(self.room))
            .await
            .unwrap();
        self.world
            .screenings
            .join_event(&self.cem, event.id)
            .await
            .unwrap();
        event.id
    }
}

fn new_event(room: RoomId) -> NewFilmEvent {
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

fn notice(kind: &'static str, target: uuid::Uuid, recipients: &[&Actor]) -> Notice {
    Notice {
        kind,
        target,
        recipients: sorted(recipients),
    }
}

// ---------------------------------------------------------------------------------------------
// Movie Nights: created, changed, cancelled, picked
// ---------------------------------------------------------------------------------------------

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_new_night_tells_the_other_room_members(db: PgPool) {
    let r = Room::new(db).await;
    let mut rx = r.world.listen();

    let night = r
        .world
        .screenings
        .create_night(
            &r.bob,
            NewMovieNight {
                room: r.room,
                title: None,
                starts_at: STARTS_AT,
                voting_deadline: DEADLINE,
            },
        )
        .await
        .unwrap();

    assert_eq!(
        notices(&mut rx),
        vec![notice(
            "night_created",
            night.id.0,
            &[&r.ada, &r.cem, &r.dan]
        )]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_member_blocked_with_the_creator_is_not_told_about_the_new_night(db: PgPool) {
    let r = Room::new(db).await;
    // Dan blocks Bob (FR-02.6): a notice caused by Bob is not for Dan (FR-12.5).
    identity::testing::block(&r.world.db, r.dan.id, r.bob.id).await;
    let mut rx = r.world.listen();

    let night = r
        .world
        .screenings
        .create_night(
            &r.bob,
            NewMovieNight {
                room: r.room,
                title: None,
                starts_at: STARTS_AT,
                voting_deadline: DEADLINE,
            },
        )
        .await
        .unwrap();

    assert_eq!(
        notices(&mut rx),
        vec![notice("night_created", night.id.0, &[&r.ada, &r.cem])]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_changed_time_tells_the_other_participants(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;
    let mut rx = r.world.listen();

    r.world
        .screenings
        .change_night_time(
            &r.bob,
            night,
            NightTimeChange {
                starts_at: STARTS_AT + Duration::hours(2),
                voting_deadline: None,
            },
        )
        .await
        .unwrap();

    assert_eq!(
        notices(&mut rx),
        vec![notice("night_changed", night.0, &[&r.cem])]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_cancelled_night_tells_the_other_participants(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;
    let mut rx = r.world.listen();

    r.world
        .screenings
        .cancel_night(&r.bob, night)
        .await
        .unwrap();

    assert_eq!(
        notices(&mut rx),
        vec![notice("night_cancelled", night.0, &[&r.cem])]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_night_cancelled_by_a_room_moderator_tells_every_participant(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;
    let mut rx = r.world.listen();

    // Ada owns the room and takes no part in the night.
    r.world
        .screenings
        .cancel_night(&r.ada, night)
        .await
        .unwrap();

    assert_eq!(
        notices(&mut rx),
        vec![notice("night_cancelled", night.0, &[&r.bob, &r.cem])]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_failed_change_tells_nobody(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;
    let mut rx = r.world.listen();

    // Cem neither created the night nor moderates the room.
    assert_forbidden(r.world.screenings.cancel_night(&r.cem, night).await);

    assert_eq!(notices(&mut rx), vec![]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn joining_and_voting_tell_nobody(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;
    let mut rx = r.world.listen();

    r.world.screenings.join_night(&r.dan, night).await.unwrap();
    r.world
        .screenings
        .add_candidate(&r.dan, night, MATRIX)
        .await
        .unwrap();

    assert_eq!(notices(&mut rx), vec![]);
}

// ---------------------------------------------------------------------------------------------
// Film Events: changed, cancelled
// ---------------------------------------------------------------------------------------------

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_changed_event_tells_the_others_going(db: PgPool) {
    let r = Room::new(db).await;
    let event = r.event().await;
    let mut rx = r.world.listen();

    let mut change = FilmEventChange {
        starts_at: NOW + Duration::days(4),
        venue_name: "Atlas 1948".into(),
        venue_address: "İstiklal Cd. 131, Beyoğlu".into(),
        festival_url: None,
        ticket_url: None,
        note: None,
    };
    change.venue_name = "Kadıköy Sineması".into();
    r.world
        .screenings
        .change_event(&r.bob, event, change)
        .await
        .unwrap();

    assert_eq!(
        notices(&mut rx),
        vec![notice("event_changed", event.0, &[&r.cem])]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_cancelled_event_tells_the_others_going_but_not_someone_blocked_with_the_canceller(
    db: PgPool,
) {
    let r = Room::new(db).await;
    let event = r.event().await;
    r.world.screenings.join_event(&r.dan, event).await.unwrap();
    identity::testing::block(&r.world.db, r.bob.id, r.dan.id).await;
    let mut rx = r.world.listen();

    r.world
        .screenings
        .cancel_event(&r.bob, event)
        .await
        .unwrap();

    assert_eq!(
        notices(&mut rx),
        vec![notice("event_cancelled", event.0, &[&r.cem])]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_new_event_and_going_tell_nobody(db: PgPool) {
    let r = Room::new(db).await;
    let mut rx = r.world.listen();

    r.event().await;

    // FR-14 has no notice for a new event: its card is in the room (FR-11.15).
    assert_eq!(notices(&mut rx), vec![]);
}
