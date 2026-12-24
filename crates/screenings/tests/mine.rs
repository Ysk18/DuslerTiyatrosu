//! "My" Movie Nights and Film Events across every room the caller can open (BG-SCR-01,
//! BG-SCR-02; W-HOME-01, M-HOME-01, W-NIGHT-01, W-EVENT-03; UI-010, UI-083). The rooms come
//! from chat's `rooms_of` (A1); each item is the same view as everywhere (A2). Each test gets a
//! fresh database with every migration applied.

mod common;

use chat::testing as rooms;
use common::*;
use kernel::{Actor, FilmEventId, FilmId, MovieNightId, RoomId};
use screenings::{FilmEvent, MovieNight, NewFilmEvent, NewMovieNight, NightState, ROOM_LIST_PAGE};
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};

/// Ada's private room with Bob and Cem, and a second room of Cem's with Ada.
struct Rooms {
    world: World,
    ada: Actor,
    bob: Actor,
    cem: Actor,
    room: RoomId,
    other: RoomId,
}

impl Rooms {
    async fn new(db: PgPool) -> Self {
        let world = World::new(db).await;
        let ada = world.user("ada").await;
        let bob = world.user("bob").await;
        let cem = world.user("cem").await;
        let room = world.room(&ada, &[&bob, &cem]).await;
        let other = world.room(&cem, &[&ada]).await;
        Self {
            world,
            ada,
            bob,
            cem,
            room,
            other,
        }
    }

    /// A night `who` plans in `room`, voting until `deadline`, starting at `starts_at`.
    async fn night(
        &self,
        who: &Actor,
        room: RoomId,
        deadline: OffsetDateTime,
        starts_at: OffsetDateTime,
    ) -> MovieNightId {
        self.world
            .screenings
            .create_night(
                who,
                NewMovieNight {
                    room,
                    title: None,
                    starts_at,
                    voting_deadline: deadline,
                },
            )
            .await
            .unwrap()
            .id
    }

    /// A night with its creator's yes vote on `film`: it gets a winner at the deadline.
    async fn voted_night(
        &self,
        who: &Actor,
        deadline: OffsetDateTime,
        starts_at: OffsetDateTime,
        film: FilmId,
    ) -> MovieNightId {
        let id = self.night(who, self.room, deadline, starts_at).await;
        let screenings = &self.world.screenings;
        screenings.add_candidate(who, id, film).await.unwrap();
        screenings.vote(who, id, film, true).await.unwrap();
        id
    }

    async fn run(&self, now: OffsetDateTime) {
        self.world.screenings.run_due(now).await.unwrap();
    }

    async fn my_nights(&self, who: &Actor) -> Vec<MovieNightId> {
        let page = self.world.screenings.my_nights(who, 1).await.unwrap();
        page.items.iter().map(|night| night.id).collect()
    }

    async fn state(&self, id: MovieNightId) -> NightState {
        self.world
            .screenings
            .movie_night(&self.bob, id)
            .await
            .unwrap()
            .state
    }

    /// An event `who` creates in `room`, starting at `starts_at`.
    async fn event(&self, who: &Actor, room: RoomId, starts_at: OffsetDateTime) -> FilmEventId {
        self.world
            .screenings
            .create_event(
                who,
                NewFilmEvent {
                    room,
                    film: MATRIX,
                    starts_at,
                    venue_name: "Atlas 1948".into(),
                    venue_address: "İstiklal Cd. 131, Beyoğlu".into(),
                    festival_url: None,
                    ticket_url: None,
                    note: None,
                },
            )
            .await
            .unwrap()
            .id
    }

    async fn my_events(&self, who: &Actor) -> Vec<FilmEventId> {
        let page = self.world.screenings.my_events(who, 1).await.unwrap();
        page.items
            .iter()
            .map(|event: &FilmEvent| event.id)
            .collect()
    }
}

fn hours(n: i64) -> OffsetDateTime {
    NOW + Duration::hours(n)
}

// BG-SCR-01: my Movie Nights

#[sqlx::test(migrations = "../../db/migrations")]
async fn my_nights_are_the_open_ones_i_take_part_in(db: PgPool) {
    let r = Rooms::new(db).await;
    let here = r.night(&r.bob, r.room, hours(24), hours(48)).await;
    let there = r.night(&r.cem, r.other, hours(30), hours(50)).await;
    let screenings = &r.world.screenings;
    screenings.join_night(&r.ada, here).await.unwrap();
    screenings.join_night(&r.ada, there).await.unwrap();

    let page = screenings.my_nights(&r.ada, 1).await.unwrap();

    let ids: Vec<MovieNightId> = page.items.iter().map(|night| night.id).collect();
    assert_eq!(
        ids,
        vec![here, there],
        "across both rooms, soonest deadline first"
    );
    assert_eq!((page.page, page.has_more), (1, false));
    let first: &MovieNight = &page.items[0];
    assert_eq!(first.room, r.room);
    assert!(
        first.me.participant,
        "the same view as everywhere, with `me`"
    );
    assert_eq!(first.participant_count, 2);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn my_nights_put_live_first_then_the_next_deadline_or_start(db: PgPool) {
    let r = Rooms::new(db).await;
    // Goes live at +2 h (and ends at +4 h, after the last run below).
    let live = r.voted_night(&r.bob, hours(1), hours(2), MATRIX).await;
    // Decided at +3 h: scheduled, ordered by its start at +10 h.
    let scheduled = r.voted_night(&r.bob, hours(3), hours(10), INCEPTION).await;
    // Candidates but no votes at +3 h 30: waits for a pick, ordered by its start at +8 h.
    let waiting = r
        .night(&r.bob, r.room, hours(3) + Duration::minutes(30), hours(8))
        .await;
    let screenings = &r.world.screenings;
    screenings
        .add_candidate(&r.bob, waiting, ALIEN)
        .await
        .unwrap();
    // Still voting: ordered by the deadline, +12 h and +5 h, not by the start.
    let later_vote = r.night(&r.bob, r.room, hours(12), hours(13)).await;
    let sooner_vote = r.night(&r.bob, r.room, hours(5), hours(20)).await;

    r.run(hours(1)).await;
    r.run(hours(2)).await;
    r.run(hours(3) + Duration::minutes(30)).await;
    assert_eq!(r.state(live).await, NightState::Live);
    assert_eq!(r.state(scheduled).await, NightState::Scheduled);
    assert_eq!(r.state(waiting).await, NightState::AwaitingPick);

    assert_eq!(
        r.my_nights(&r.bob).await,
        vec![live, sooner_vote, waiting, scheduled, later_vote]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn nights_i_did_not_join_are_not_mine(db: PgPool) {
    let r = Rooms::new(db).await;
    let night = r.night(&r.bob, r.room, hours(24), hours(48)).await;

    assert!(
        r.my_nights(&r.ada).await.is_empty(),
        "a member, not a participant"
    );
    assert_eq!(r.my_nights(&r.bob).await, vec![night], "positive control");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn ended_cancelled_and_removed_nights_are_not_mine(db: PgPool) {
    let r = Rooms::new(db).await;
    let screenings = &r.world.screenings;
    let ended = r.voted_night(&r.bob, hours(1), hours(2), MATRIX).await;
    let removed_live = r.voted_night(&r.bob, hours(1), hours(3), INCEPTION).await;
    let cancelled = r.night(&r.bob, r.room, hours(24), hours(48)).await;
    let open = r.night(&r.bob, r.room, hours(25), hours(48)).await;
    screenings
        .cancel_night(&r.bob, cancelled, None)
        .await
        .unwrap();
    r.run(hours(1)).await;
    r.run(hours(3)).await;
    r.run(hours(4) + Duration::minutes(1)).await;
    assert_eq!(r.state(ended).await, NightState::Ended);
    assert_eq!(r.state(removed_live).await, NightState::Live);
    // Moderation removes the live night: it stays live but is hidden (D2).
    sqlx::query("UPDATE screenings.movie_nights SET removed_at = now() WHERE id = $1")
        .bind(removed_live.0)
        .execute(&r.world.db)
        .await
        .unwrap();

    assert_eq!(r.my_nights(&r.bob).await, vec![open]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_night_in_a_room_i_left_is_not_mine(db: PgPool) {
    let r = Rooms::new(db).await;
    let mine = r.night(&r.cem, r.other, hours(24), hours(48)).await;
    let left = r.night(&r.bob, r.room, hours(25), hours(48)).await;
    r.world.screenings.join_night(&r.cem, left).await.unwrap();

    // Cem is removed from Ada's room; without the room event their participation row stays.
    rooms::remove(&r.world.chat, r.room, r.cem.id).await;

    assert_eq!(r.my_nights(&r.cem).await, vec![mine]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_night_in_a_blocked_conversation_is_not_mine(db: PgPool) {
    // A1: a block hides the private conversation; it sends no room event.
    let r = Rooms::new(db).await;
    let conversation = rooms::conversation(&r.world.chat, r.ada.id, r.bob.id).await;
    let hidden = r.night(&r.ada, conversation, hours(24), hours(48)).await;
    let shown = r.night(&r.ada, r.room, hours(25), hours(48)).await;
    assert_eq!(r.my_nights(&r.bob).await, vec![hidden], "positive control");

    identity::testing::block(&r.world.db, r.ada.id, r.bob.id).await;

    assert_eq!(r.my_nights(&r.ada).await, vec![shown]);
    assert!(r.my_nights(&r.bob).await.is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn my_nights_page_by_20(db: PgPool) {
    let r = Rooms::new(db).await;
    let screenings = &r.world.screenings;
    // A room holds 5 open nights and a user creates 10 an hour (SR-25): five rooms, three
    // creators taking turns, and Bob joins the nights he did not create.
    let mut rooms = vec![r.room];
    for _ in 0..4 {
        rooms.push(r.world.room(&r.ada, &[&r.bob, &r.cem]).await);
    }
    let creators = [&r.ada, &r.bob, &r.cem];
    let mut soonest_first = Vec::new();
    for n in 0..=ROOM_LIST_PAGE {
        let creator = creators[n % 3];
        let night = r.night(creator, rooms[n % 5], hours(24), hours(48)).await;
        if creator.id != r.bob.id {
            screenings.join_night(&r.bob, night).await.unwrap();
        }
        soonest_first.push(night);
    }

    let first = screenings.my_nights(&r.bob, 1).await.unwrap();
    let second = screenings.my_nights(&r.bob, 2).await.unwrap();
    let past_the_end = screenings.my_nights(&r.bob, 3).await.unwrap();

    let ids = |nights: &[MovieNight]| nights.iter().map(|n| n.id).collect::<Vec<_>>();
    assert_eq!((first.page, first.has_more), (1, true));
    assert_eq!(ids(&first.items), soonest_first[..ROOM_LIST_PAGE]);
    assert_eq!((second.page, second.has_more), (2, false));
    assert_eq!(ids(&second.items), soonest_first[ROOM_LIST_PAGE..]);
    assert!(past_the_end.items.is_empty() && !past_the_end.has_more);
    for page in [0, screenings::MAX_PAGE + 1] {
        validation(screenings.my_nights(&r.bob, page).await);
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_blocked_participant_is_left_out_of_the_list_but_counted(db: PgPool) {
    let r = Rooms::new(db).await;
    let night = r.night(&r.bob, r.room, hours(24), hours(48)).await;
    r.world.screenings.join_night(&r.ada, night).await.unwrap();

    // Ada blocks Bob (FR-02.6); the room stays, so the night stays Ada's.
    identity::testing::block(&r.world.db, r.ada.id, r.bob.id).await;

    let page = r.world.screenings.my_nights(&r.ada, 1).await.unwrap();
    assert_eq!(page.items.len(), 1);
    let seen = &page.items[0];
    assert_eq!(ids(&seen.participants), vec![r.ada.id]);
    assert_eq!(seen.participant_count, 2);
}

// BG-SCR-02: my Film Events

#[sqlx::test(migrations = "../../db/migrations")]
async fn my_events_are_the_ones_i_go_to_soonest_first(db: PgPool) {
    let r = Rooms::new(db).await;
    let later = r.event(&r.bob, r.room, hours(72)).await;
    let sooner = r.event(&r.cem, r.other, hours(30)).await;
    let not_going = r.event(&r.bob, r.room, hours(40)).await;
    let screenings = &r.world.screenings;
    screenings.join_event(&r.ada, later).await.unwrap();
    screenings.join_event(&r.ada, sooner).await.unwrap();

    let page = screenings.my_events(&r.ada, 1).await.unwrap();

    let ids: Vec<FilmEventId> = page.items.iter().map(|event| event.id).collect();
    assert_eq!(ids, vec![sooner, later]);
    assert!(!ids.contains(&not_going));
    assert_eq!((page.page, page.has_more), (1, false));
    assert!(
        page.items[0].me.going,
        "the same view as everywhere, with `me`"
    );
    for page in [0, screenings::MAX_PAGE + 1] {
        validation(screenings.my_events(&r.ada, page).await);
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn cancelled_removed_and_long_past_events_are_not_mine(db: PgPool) {
    let r = Rooms::new(db).await;
    let screenings = &r.world.screenings;
    let long_past = r.event(&r.bob, r.room, hours(1)).await;
    let just_past = r.event(&r.bob, r.room, hours(3)).await;
    let cancelled = r.event(&r.bob, r.room, hours(50)).await;
    let removed = r.event(&r.bob, r.room, hours(60)).await;
    let coming = r.event(&r.bob, r.room, hours(70)).await;
    screenings
        .cancel_event(&r.bob, cancelled, None)
        .await
        .unwrap();
    sqlx::query("UPDATE screenings.film_events SET removed_at = now() WHERE id = $1")
        .bind(removed.0)
        .execute(&r.world.db)
        .await
        .unwrap();

    // 38 hours on: the first started 37 hours ago, the second 35 (the ticket card window).
    r.world.advance(Duration::hours(38));

    assert_eq!(r.my_events(&r.bob).await, vec![just_past, coming]);
    assert!(!r.my_events(&r.bob).await.contains(&long_past));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_event_in_a_room_i_left_is_not_mine(db: PgPool) {
    let r = Rooms::new(db).await;
    let mine = r.event(&r.cem, r.other, hours(30)).await;
    let left = r.event(&r.bob, r.room, hours(40)).await;
    r.world.screenings.join_event(&r.cem, left).await.unwrap();

    rooms::remove(&r.world.chat, r.room, r.cem.id).await;

    assert_eq!(r.my_events(&r.cem).await, vec![mine]);
}
