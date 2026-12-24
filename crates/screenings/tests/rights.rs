//! What the viewer may do with a night or an event, sent with it so the apps show only the
//! actions that will work: `can_manage` (change and cancel, design N6, N7, E4), `can_pick` (the
//! pick, V5; FR-13.7 as amended on #87) and `can_report` (anyone but the creator, FR-02.11). The
//! service still checks every action.

mod common;

use chat::testing as rooms;
use common::*;
use kernel::{Actor, RoomId};
use screenings::{MovieNight, NewFilmEvent, NewMovieNight};
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};

const STARTS_AT: OffsetDateTime = NOW.saturating_add(Duration::days(2));
const DEADLINE: OffsetDateTime = NOW.saturating_add(Duration::days(1));

/// Ada owns the room (so she moderates it); Bob creates; Cem is a member.
struct Room {
    world: World,
    room: RoomId,
    ada: Actor,
    bob: Actor,
    cem: Actor,
}

impl Room {
    async fn new(db: PgPool) -> Self {
        let world = World::new(db).await;
        let ada = world.user("ada").await;
        let bob = world.user("bob").await;
        let cem = world.user("cem").await;
        let room = world.room(&ada, &[&bob, &cem]).await;
        Self {
            world,
            room,
            ada,
            bob,
            cem,
        }
    }

    async fn night(&self) -> MovieNight {
        self.world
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
            .unwrap()
    }

    /// Bob's night after the deadline with candidates but no "yes".
    async fn unpicked(&self) -> MovieNight {
        let night = self.night().await;
        let screenings = &self.world.screenings;
        screenings
            .add_candidate(&self.bob, night.id, MATRIX)
            .await
            .unwrap();
        self.world.advance(DEADLINE - NOW);
        screenings.run_due(DEADLINE).await.unwrap();
        night
    }

    async fn seen_by(&self, who: &Actor, night: &MovieNight) -> MovieNight {
        self.world
            .screenings
            .movie_night(who, night.id)
            .await
            .unwrap()
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_creator_and_room_moderators_may_manage_a_night_and_members_may_not(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;

    assert!(night.me.can_manage, "the creator, in the answer to create");
    assert!(r.seen_by(&r.ada, &night).await.me.can_manage, "the owner");
    assert!(!r.seen_by(&r.cem, &night).await.me.can_manage);
    let listed = r
        .world
        .screenings
        .room_nights(&r.cem, r.room, 1)
        .await
        .unwrap()
        .items;
    assert!(!listed[0].me.can_manage, "the room list says the same");
    assert!(!night.me.can_pick, "nothing to pick while voting is open");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_the_creator_may_pick_while_they_are_in_the_room(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.unpicked().await;

    assert!(r.seen_by(&r.bob, &night).await.me.can_pick);
    assert!(
        !r.seen_by(&r.ada, &night).await.me.can_pick,
        "the owner waits for the creator"
    );
    assert!(!r.seen_by(&r.cem, &night).await.me.can_pick);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_moderator_may_pick_once_the_creator_has_left(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.unpicked().await;

    rooms::remove(&r.world.chat, r.room, r.bob.id).await;

    assert!(r.seen_by(&r.ada, &night).await.me.can_pick);
    assert!(!r.seen_by(&r.cem, &night).await.me.can_pick);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_moderator_may_pick_once_the_creator_deleted_their_account(db: PgPool) {
    // #120 review: with `created_by` NULL (A4) the night has no creator to wait for, as in
    // `pick_film`.
    let r = Room::new(db).await;
    let night = r.unpicked().await;

    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(r.bob.id)
        .execute(&r.world.db)
        .await
        .unwrap();

    let seen = r.seen_by(&r.ada, &night).await;
    assert_eq!(seen.created_by, None);
    assert!(seen.me.can_pick, "the owner picks");
    let listed = r
        .world
        .screenings
        .room_nights(&r.ada, r.room, 1)
        .await
        .unwrap()
        .items;
    assert!(listed[0].me.can_pick, "the room list says the same");
    assert!(!r.seen_by(&r.cem, &night).await.me.can_pick);
    // SR-22 (#275): the night stays moderated after its creator is gone (was #211's "nobody").
    assert!(seen.me.can_report, "a member still reports it");
    assert!(listed[0].me.can_report);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn members_still_report_an_event_whose_creator_deleted_their_account(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let event = screenings
        .create_event(
            &r.bob,
            NewFilmEvent {
                room: r.room,
                film: MATRIX,
                starts_at: NOW + Duration::days(3),
                venue_name: "Atlas 1948".into(),
                venue_address: "İstiklal Cd. 131".into(),
                festival_url: None,
                ticket_url: None,
                note: None,
            },
        )
        .await
        .unwrap();

    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(r.bob.id)
        .execute(&r.world.db)
        .await
        .unwrap();

    let seen = screenings.film_event(&r.cem, event.id).await.unwrap();
    assert_eq!(seen.created_by, None);
    // SR-22 (#275): its texts and links stay moderated (was #211's "nobody").
    assert!(seen.me.can_report, "a member still reports it");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn nobody_may_manage_a_live_night(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;
    let screenings = &r.world.screenings;
    screenings
        .add_candidate(&r.bob, night.id, MATRIX)
        .await
        .unwrap();
    screenings
        .vote(&r.bob, night.id, MATRIX, true)
        .await
        .unwrap();
    r.world.advance(Duration::days(2) + Duration::minutes(1));
    screenings
        .run_due(STARTS_AT + Duration::minutes(1))
        .await
        .unwrap();

    let seen = r.seen_by(&r.bob, &night).await;
    assert!(!seen.me.can_manage);
    assert!(!seen.me.can_pick);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_creator_and_room_moderators_may_manage_an_event_and_members_may_not(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let event = screenings
        .create_event(
            &r.bob,
            NewFilmEvent {
                room: r.room,
                film: MATRIX,
                starts_at: NOW + Duration::days(3),
                venue_name: "Atlas 1948".into(),
                venue_address: "İstiklal Cd. 131".into(),
                festival_url: None,
                ticket_url: None,
                note: None,
            },
        )
        .await
        .unwrap();
    screenings.join_event(&r.cem, event.id).await.unwrap();
    screenings.set_ticket(&r.cem, event.id, true).await.unwrap();

    assert!(event.me.can_manage);
    let seen = async |who: &Actor| screenings.film_event(who, event.id).await.unwrap();
    assert!(seen(&r.ada).await.me.can_manage);
    assert!(!seen(&r.cem).await.me.can_manage);
    assert!(!screenings.tickets(&r.cem).await.unwrap()[0].me.can_manage);

    r.world.advance(Duration::days(3) + Duration::minutes(1));
    assert!(
        !seen(&r.bob).await.me.can_manage,
        "a started event can no longer be changed"
    );
}

/// #440 (SR-24): only the creator changes an event's venue, address, links and note, so the edit
/// form of a room moderator shows them read-only. `can_edit_texts` says which one the apps show.
#[sqlx::test(migrations = "../../db/migrations")]
async fn only_the_creator_may_edit_an_events_texts(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let event = screenings
        .create_event(
            &r.bob,
            NewFilmEvent {
                room: r.room,
                film: MATRIX,
                starts_at: NOW + Duration::days(3),
                venue_name: "Atlas 1948".into(),
                venue_address: "İstiklal Cd. 131".into(),
                festival_url: None,
                ticket_url: None,
                note: None,
            },
        )
        .await
        .unwrap();
    screenings.join_event(&r.cem, event.id).await.unwrap();
    screenings.set_ticket(&r.cem, event.id, true).await.unwrap();

    assert!(
        event.me.can_edit_texts,
        "the creator, in the answer to create"
    );
    let seen = async |who: &Actor| screenings.film_event(who, event.id).await.unwrap();
    let owner = seen(&r.ada).await;
    assert!(owner.me.can_manage, "the owner moves or cancels it");
    assert!(!owner.me.can_edit_texts, "but does not change its texts");
    assert!(!seen(&r.cem).await.me.can_edit_texts);
    assert!(
        !screenings.tickets(&r.cem).await.unwrap()[0]
            .me
            .can_edit_texts
    );

    r.world.advance(Duration::days(3) + Duration::minutes(1));
    assert!(
        !seen(&r.bob).await.me.can_edit_texts,
        "a started event can no longer be changed"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn everyone_but_the_creator_may_report_a_night_even_once_it_is_live(db: PgPool) {
    // #211 review: `can_manage` turns false when a night goes live, so it cannot tell the apps
    // whether the viewer may report it; moderation refuses one's own content (FR-02.11).
    let r = Room::new(db).await;
    let night = r.night().await;
    let screenings = &r.world.screenings;

    assert!(!night.me.can_report, "the creator, in the answer to create");
    assert!(r.seen_by(&r.ada, &night).await.me.can_report, "the owner");
    assert!(r.seen_by(&r.cem, &night).await.me.can_report);

    screenings
        .add_candidate(&r.bob, night.id, MATRIX)
        .await
        .unwrap();
    screenings
        .vote(&r.bob, night.id, MATRIX, true)
        .await
        .unwrap();
    r.world.advance(Duration::days(2) + Duration::minutes(1));
    screenings
        .run_due(STARTS_AT + Duration::minutes(1))
        .await
        .unwrap();

    let live = r.seen_by(&r.bob, &night).await;
    assert!(!live.me.can_manage);
    assert!(!live.me.can_report, "still the creator's own night");
    assert!(r.seen_by(&r.cem, &night).await.me.can_report);
    let listed = r
        .world
        .screenings
        .room_nights(&r.bob, r.room, 1)
        .await
        .unwrap()
        .items;
    assert!(!listed[0].me.can_report, "the room list says the same");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn everyone_but_the_creator_may_report_an_event_even_once_it_started(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let event = screenings
        .create_event(
            &r.bob,
            NewFilmEvent {
                room: r.room,
                film: MATRIX,
                starts_at: NOW + Duration::days(3),
                venue_name: "Atlas 1948".into(),
                venue_address: "İstiklal Cd. 131".into(),
                festival_url: None,
                ticket_url: None,
                note: None,
            },
        )
        .await
        .unwrap();
    screenings.join_event(&r.cem, event.id).await.unwrap();
    screenings.set_ticket(&r.cem, event.id, true).await.unwrap();
    let seen = async |who: &Actor| screenings.film_event(who, event.id).await.unwrap();

    assert!(!event.me.can_report, "the creator, in the answer to create");
    assert!(seen(&r.ada).await.me.can_report);
    assert!(seen(&r.cem).await.me.can_report);

    r.world.advance(Duration::days(3) + Duration::minutes(1));
    let started = seen(&r.bob).await;
    assert!(!started.me.can_manage);
    assert!(!started.me.can_report, "still the creator's own event");
    assert!(seen(&r.cem).await.me.can_report);
    let cards = screenings.tickets(&r.cem).await.unwrap();
    assert!(cards[0].me.can_report, "the ticket cards say the same");
}
