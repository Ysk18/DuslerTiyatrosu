//! What happens to nights and events when chat's rooms change (screenings design A3, A4;
//! FR-13.3, FR-11.5, FR-11.7). `services/api` forwards the events; these tests hand them to the
//! service directly. Every handler is idempotent.

mod common;

use chat::testing as rooms;
use common::*;
use kernel::{Actor, DomainEvent, FilmEventId, MovieNightId, RoomId};
use screenings::{MovieNight, NewFilmEvent, NewMovieNight, NightCancelReason, NightState};
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};

const STARTS_AT: OffsetDateTime = NOW.saturating_add(Duration::days(2));
const DEADLINE: OffsetDateTime = NOW.saturating_add(Duration::days(1));

/// Ada's private room with Bob and Cem. Bob plans a night that Cem joins, and an event that Cem
/// goes to with a ticket.
struct Room {
    world: World,
    room: RoomId,
    ada: Actor,
    bob: Actor,
    cem: Actor,
    night: MovieNightId,
    event: FilmEventId,
}

impl Room {
    async fn new(db: PgPool) -> Self {
        let world = World::new(db).await;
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
                    starts_at: STARTS_AT,
                    voting_deadline: DEADLINE,
                },
            )
            .await
            .unwrap();
        screenings.join_night(&cem, night.id).await.unwrap();
        let event = screenings
            .create_event(
                &bob,
                NewFilmEvent {
                    room,
                    film: MATRIX,
                    starts_at: NOW + Duration::days(3),
                    venue_name: "Atlas 1948".into(),
                    venue_address: "İstiklal Cd. 131, Beyoğlu".into(),
                    festival_url: None,
                    ticket_url: None,
                    note: None,
                },
            )
            .await
            .unwrap();
        screenings.join_event(&cem, event.id).await.unwrap();
        screenings.set_ticket(&cem, event.id, true).await.unwrap();
        Self {
            world,
            room,
            ada,
            bob,
            cem,
            night: night.id,
            event: event.id,
        }
    }

    /// `who` leaves the room as chat does it, then chat's event arrives.
    async fn leaves(&self, who: &Actor) {
        rooms::remove(&self.world.chat, self.room, who.id).await;
        self.handle(DomainEvent::RoomMemberLeft {
            room: self.room,
            user: who.id,
        })
        .await;
    }

    async fn handle(&self, event: DomainEvent) {
        self.world.screenings.handle_event(&event).await.unwrap();
    }

    async fn night(&self) -> MovieNight {
        self.world
            .screenings
            .movie_night(&self.ada, self.night)
            .await
            .unwrap()
    }
}

// A3: leaving or being removed

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_member_who_leaves_the_room_leaves_its_open_nights_and_upcoming_events(db: PgPool) {
    let r = Room::new(db).await;

    r.leaves(&r.cem).await;

    let night = r.night().await;
    assert_eq!(ids(&night.participants), vec![r.bob.id]);
    assert_eq!(night.participant_count, 1);
    assert_eq!(
        r.world.films.last_group(),
        vec![r.bob.id],
        "C3: suggestions refreshed"
    );
    let event = r
        .world
        .screenings
        .film_event(&r.ada, r.event)
        .await
        .unwrap();
    assert_eq!(ids(&event.going), vec![r.bob.id]);
    assert_eq!(event.going_count, 1);
    assert!(
        r.world.screenings.tickets(&r.cem).await.unwrap().is_empty(),
        "the ticket mark goes with the place"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_night_that_fails_does_not_keep_the_member_in_the_others(db: PgPool) {
    // #92 review: one night that cannot be changed is logged and skipped, as in `run_due`.
    let r = Room::new(db).await;
    let broken = r
        .world
        .screenings
        .create_night(
            &r.bob,
            NewMovieNight {
                room: r.room,
                title: Some("Broken".into()),
                starts_at: STARTS_AT,
                voting_deadline: DEADLINE,
            },
        )
        .await
        .unwrap();
    r.world
        .screenings
        .join_night(&r.cem, broken.id)
        .await
        .unwrap();
    // Any leave from `broken` fails in the database.
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "CREATE FUNCTION screenings.fail_leave() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
           IF OLD.night_id = '{}' THEN RAISE EXCEPTION 'injected failure'; END IF;
           RETURN OLD;
         END $$;
         CREATE TRIGGER fail_leave BEFORE DELETE ON screenings.night_participants
           FOR EACH ROW EXECUTE FUNCTION screenings.fail_leave();",
        broken.id.0
    )))
    .execute(&r.world.db)
    .await
    .unwrap();

    r.leaves(&r.cem).await;

    assert_eq!(ids(&r.night().await.participants), vec![r.bob.id]);
    let event = r
        .world
        .screenings
        .film_event(&r.ada, r.event)
        .await
        .unwrap();
    assert_eq!(ids(&event.going), vec![r.bob.id]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removed_member_leaves_them_too(db: PgPool) {
    let r = Room::new(db).await;
    rooms::remove(&r.world.chat, r.room, r.cem.id).await;

    r.handle(DomainEvent::RoomMemberRemoved {
        room: r.room,
        user: r.cem.id,
    })
    .await;

    assert_eq!(ids(&r.night().await.participants), vec![r.bob.id]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_last_participant_leaving_the_room_cancels_the_night(db: PgPool) {
    let r = Room::new(db).await;
    r.leaves(&r.cem).await;

    r.leaves(&r.bob).await;

    let night = r.night().await;
    assert_eq!(night.state, NightState::Cancelled);
    assert_eq!(night.cancelled, Some(NightCancelReason::NoParticipants));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_night_left_empty_by_a_deleted_account_is_cancelled(db: PgPool) {
    // Account deletion cascades the participant rows before chat's event arrives (A4, #86).
    let r = Room::new(db).await;
    r.leaves(&r.cem).await;
    sqlx::query("DELETE FROM screenings.night_participants WHERE user_id = $1")
        .bind(r.bob.id.0)
        .execute(&r.world.db)
        .await
        .unwrap();

    r.leaves(&r.bob).await;

    assert_eq!(
        r.night().await.cancelled,
        Some(NightCancelReason::NoParticipants)
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn after_the_deadline_only_the_participant_list_changes(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    screenings
        .add_candidate(&r.bob, r.night, MATRIX)
        .await
        .unwrap();
    screenings
        .vote(&r.bob, r.night, MATRIX, true)
        .await
        .unwrap();
    r.world.advance(DEADLINE - NOW);
    screenings.run_due(DEADLINE).await.unwrap();

    r.leaves(&r.bob).await;
    r.leaves(&r.cem).await;

    let night = r.night().await;
    assert_eq!(night.state, NightState::Scheduled, "the result stays");
    assert_eq!(night.winner.map(|film| film.id), Some(MATRIX));
    assert!(night.participants.is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_live_night_and_a_past_event_keep_their_people(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    screenings
        .add_candidate(&r.bob, r.night, MATRIX)
        .await
        .unwrap();
    screenings
        .vote(&r.cem, r.night, MATRIX, true)
        .await
        .unwrap();
    r.world.advance(Duration::days(3) + Duration::hours(1));
    screenings
        .run_due(STARTS_AT + Duration::minutes(1))
        .await
        .unwrap();
    assert_eq!(r.night().await.state, NightState::Live);

    r.leaves(&r.cem).await;

    assert_eq!(ids(&r.night().await.participants), vec![r.bob.id, r.cem.id]);
    let event = screenings.film_event(&r.ada, r.event).await.unwrap();
    assert_eq!(event.going_count, 2, "the event has started");
}

// A3: the room closes

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_closed_room_cancels_its_open_nights_and_upcoming_events(db: PgPool) {
    let r = Room::new(db).await;

    r.handle(DomainEvent::RoomClosed { room: r.room }).await;
    r.handle(DomainEvent::RoomClosed { room: r.room }).await;

    // The room is closed for chat too, so only the database can tell.
    let night: (String, Option<String>) =
        sqlx::query_as("SELECT state, cancel_reason FROM screenings.movie_nights WHERE id = $1")
            .bind(r.night.0)
            .fetch_one(&r.world.db)
            .await
            .unwrap();
    assert_eq!(night, ("cancelled".into(), Some("room_closed".into())));
    let event: Option<String> =
        sqlx::query_scalar("SELECT cancel_reason FROM screenings.film_events WHERE id = $1")
            .bind(r.event.0)
            .fetch_one(&r.world.db)
            .await
            .unwrap();
    assert_eq!(event.as_deref(), Some("room_closed"));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn other_events_and_other_rooms_change_nothing(db: PgPool) {
    let r = Room::new(db).await;
    let elsewhere = r.world.room(&r.ada, &[]).await;

    r.handle(DomainEvent::RoomClosed { room: elsewhere }).await;
    r.handle(DomainEvent::RoomMemberLeft {
        room: elsewhere,
        user: r.cem.id,
    })
    .await;
    r.handle(DomainEvent::UserSuspended { user: r.cem.id })
        .await;

    let night = r.night().await;
    assert_eq!(night.state, NightState::Voting);
    assert_eq!(night.participant_count, 2);
}
