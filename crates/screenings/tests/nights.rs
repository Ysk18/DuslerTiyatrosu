//! Movie Night use cases before the result (screenings design sections 5–7 and A1–A2;
//! FR-13.1–FR-13.5, FR-13.10, FR-13.11). Closing the vote, the pick and the live steps come
//! with the minute job. Each test gets a fresh database with every migration applied.

mod common;

use chat::{RoomRole, testing as rooms};
use common::*;
use kernel::{Actor, FilmId, MovieNightId, RoomId};
use screenings::{
    CandidateSource, MAX_PAGE, MovieNight, NewMovieNight, NightCancelReason, NightState,
    NightTimeChange, ROOM_LIST_PAGE, ScreeningUser,
};
use sqlx::PgPool;
use time::Duration;

fn new_night(room: RoomId) -> NewMovieNight {
    NewMovieNight {
        room,
        title: Some("  Friday sci-fi  ".into()),
        starts_at: NOW + Duration::days(2),
        voting_deadline: NOW + Duration::days(1),
    }
}

fn films(night: &MovieNight) -> Vec<FilmId> {
    night.candidates.iter().map(|c| c.film.id).collect()
}

/// Ada's private room with Bob and Cem.
struct Room {
    world: World,
    ada: Actor,
    bob: Actor,
    cem: Actor,
    room: RoomId,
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
            ada,
            bob,
            cem,
            room,
        }
    }

    /// A night Bob created, which Bob is the only participant of.
    async fn night(&self) -> MovieNight {
        self.world
            .screenings
            .create_night(&self.bob, new_night(self.room))
            .await
            .unwrap()
    }

    async fn seen_by(&self, who: &Actor, night: MovieNightId) -> MovieNight {
        self.world.screenings.movie_night(who, night).await.unwrap()
    }
}

/// Cancels every open night of `room` directly, so a test can create more than a room holds
/// (SR-25).
async fn close_open_nights(db: &PgPool, room: RoomId) {
    sqlx::query(
        "UPDATE screenings.movie_nights SET state = 'cancelled', cancel_reason = 'creator'
          WHERE room_id = $1 AND state IN ('voting', 'awaiting_pick', 'scheduled', 'live')",
    )
    .bind(room.0)
    .execute(db)
    .await
    .unwrap();
}

// N1, N2: create (FR-13.1, FR-13.2)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_member_creates_a_night_and_is_its_first_participant(db: PgPool) {
    let r = Room::new(db).await;

    let night = r.night().await;

    assert_eq!(night.room, r.room);
    assert_eq!(night.title.as_deref(), Some("Friday sci-fi"), "trimmed");
    assert_eq!(night.created_by.as_ref().map(|u| u.id), Some(r.bob.id));
    assert_eq!(night.created_by_name, "bob");
    assert_eq!(night.state, NightState::Voting);
    assert_eq!(night.starts_at, NOW + Duration::days(2));
    assert_eq!(night.voting_deadline, NOW + Duration::days(1));
    assert_eq!(ids(&night.participants), vec![r.bob.id]);
    assert_eq!(night.participant_count, 1);
    assert!(night.me.participant);
    assert_eq!(
        (night.winner, night.ends_at, night.cancelled),
        (None, None, None)
    );
    assert!(!night.time_changed);

    let cards: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM chat.messages WHERE card_kind = 'movie_night' AND card_id = $1",
    )
    .bind(night.id.0)
    .fetch_one(&r.world.db)
    .await
    .unwrap();
    assert_eq!(cards, 1, "the card is in the room timeline (FR-11.15)");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn in_a_private_conversation_both_users_take_part(db: PgPool) {
    let r = Room::new(db).await;
    let conversation = rooms::conversation(&r.world.chat, r.ada.id, r.bob.id).await;

    let night = r
        .world
        .screenings
        .create_night(&r.ada, new_night(conversation))
        .await
        .unwrap();

    let mut both = vec![r.ada.id, r.bob.id];
    let mut participants = ids(&night.participants);
    both.sort();
    participants.sort();
    assert_eq!(participants, both);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn people_on_a_night_show_their_username_and_blue_tick(db: PgPool) {
    let r = Room::new(db).await;
    r.world.verify(&r.bob).await;
    let screenings = &r.world.screenings;
    let night = screenings
        .create_night(&r.bob, new_night(r.room))
        .await
        .unwrap();
    screenings.join_night(&r.cem, night.id).await.unwrap();
    screenings
        .add_candidate(&r.bob, night.id, MATRIX)
        .await
        .unwrap();

    let seen = r.seen_by(&r.ada, night.id).await;

    let bob = ScreeningUser {
        id: r.bob.id,
        username: "bob".into(),
        verified: true,
        photo_version: None,
    };
    let cem = ScreeningUser {
        id: r.cem.id,
        username: "cem".into(),
        verified: false,
        photo_version: None,
    };
    assert_eq!(seen.participants, vec![bob.clone(), cem]);
    assert_eq!(seen.created_by, Some(bob.clone()));
    let added = seen
        .candidates
        .iter()
        .find(|c| c.film.id == MATRIX)
        .unwrap();
    assert_eq!(added.added_by, Some(bob));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn times_outside_the_rules_and_bad_titles_are_refused(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;

    let inputs = [
        NewMovieNight {
            starts_at: NOW - Duration::minutes(1),
            ..new_night(r.room)
        },
        NewMovieNight {
            voting_deadline: NOW - Duration::minutes(1),
            ..new_night(r.room)
        },
        NewMovieNight {
            voting_deadline: NOW + Duration::days(2),
            ..new_night(r.room)
        },
        NewMovieNight {
            starts_at: NOW + Duration::days(180) + Duration::minutes(1),
            ..new_night(r.room)
        },
        NewMovieNight {
            title: Some("ş".repeat(81)),
            ..new_night(r.room)
        },
        NewMovieNight {
            title: Some("join at http://spam.example.com".into()),
            ..new_night(r.room)
        },
    ];
    for input in inputs {
        validation(screenings.create_night(&r.ada, input).await);
    }

    let untitled = screenings
        .create_night(
            &r.ada,
            NewMovieNight {
                title: Some("   ".into()),
                starts_at: NOW + Duration::days(180),
                ..new_night(r.room)
            },
        )
        .await
        .unwrap();
    assert_eq!(untitled.title, None);
}

// C3: suggestions at creation and after joins and leaves (FR-13.4, UC-10.2)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_new_night_gets_the_group_suggestions(db: PgPool) {
    let r = Room::new(db).await;
    r.world.films.answer(&[INCEPTION, ALIEN]);

    let night = r.night().await;

    assert_eq!(films(&night), vec![INCEPTION, ALIEN]);
    assert!(
        night
            .candidates
            .iter()
            .all(|c| c.source == CandidateSource::Suggested
                && c.added_by.is_none()
                && c.added_by_name.is_none())
    );
    assert_eq!(r.world.films.last_group(), vec![r.bob.id]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_join_replaces_the_unvoted_suggestions_and_keeps_the_voted_ones(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    r.world.films.answer(&[INCEPTION, ALIEN]);
    let night = r.night().await;
    screenings
        .vote(&r.bob, night.id, INCEPTION, false)
        .await
        .unwrap();

    r.world.films.answer(&[FilmId(1), FilmId(2)]);
    screenings.join_night(&r.cem, night.id).await.unwrap();

    let seen = r.seen_by(&r.cem, night.id).await;
    assert_eq!(films(&seen), vec![INCEPTION, FilmId(1), FilmId(2)]);
    assert_eq!(r.world.films.last_group(), vec![r.bob.id, r.cem.id]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_match_left_alone_keeps_the_suggestions(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let night = r.night().await;
    r.world.films.answer(&[INCEPTION, ALIEN]);
    screenings.join_night(&r.cem, night.id).await.unwrap();
    let asked = r.world.films.asked.lock().unwrap().len();

    // Bob, who created the night, leaves: Cem's personal list must not appear (SR-15, #268).
    r.world.films.answer(&[FilmId(1), FilmId(2)]);
    screenings.leave_night(&r.bob, night.id).await.unwrap();
    screenings.join_night(&r.cem, night.id).await.unwrap();

    assert_eq!(r.world.films.asked.lock().unwrap().len(), asked);
    assert_eq!(
        films(&r.seen_by(&r.ada, night.id).await),
        vec![INCEPTION, ALIEN]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_creator_left_alone_still_gets_suggestions(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let night = r.night().await;
    screenings.join_night(&r.cem, night.id).await.unwrap();

    r.world.films.answer(&[MATRIX]);
    screenings.leave_night(&r.cem, night.id).await.unwrap();

    assert_eq!(r.world.films.last_group(), vec![r.bob.id]);
    assert_eq!(films(&r.seen_by(&r.bob, night.id).await), vec![MATRIX]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn suggestions_never_pass_five_or_fill_the_list_beyond_ten(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let many: Vec<FilmId> = MORE_FILMS.map(FilmId).collect();
    r.world.films.answer(&many);

    let night = r.night().await;
    assert_eq!(night.candidates.len(), 5, "at most 5 suggestions (C1)");

    for film in [MATRIX, INCEPTION, ALIEN] {
        screenings
            .add_candidate(&r.bob, night.id, film)
            .await
            .unwrap();
    }
    for candidate in &night.candidates {
        screenings
            .vote(&r.bob, night.id, candidate.film.id, true)
            .await
            .unwrap();
    }
    screenings.join_night(&r.cem, night.id).await.unwrap();

    let seen = r.seen_by(&r.cem, night.id).await;
    assert_eq!(
        seen.candidates.len(),
        8,
        "5 voted suggestions stay, no room for more"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_failing_recommender_does_not_stop_a_night_or_a_join(db: PgPool) {
    let r = Room::new(db).await;
    r.world.films.set_down(true);

    let night = r.night().await;
    assert!(night.candidates.is_empty());
    r.world
        .screenings
        .join_night(&r.cem, night.id)
        .await
        .unwrap();

    r.world.films.set_down(false);
    r.world.films.answer(&[ALIEN]);
    r.world
        .screenings
        .leave_night(&r.cem, night.id)
        .await
        .unwrap();
    assert_eq!(
        films(&r.seen_by(&r.bob, night.id).await),
        vec![ALIEN],
        "retried (C4)"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn suspended_participants_are_left_out_of_the_group(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;
    r.world
        .screenings
        .join_night(&r.cem, night.id)
        .await
        .unwrap();
    identity::testing::suspend(&r.world.db, r.cem.id).await;

    r.world
        .screenings
        .join_night(&r.ada, night.id)
        .await
        .unwrap();

    assert_eq!(r.world.films.last_group(), vec![r.bob.id, r.ada.id]);
}

// A1: visibility (FR-13.11, FR-02.5)

#[sqlx::test(migrations = "../../db/migrations")]
async fn for_a_non_member_the_room_and_its_nights_do_not_exist(db: PgPool) {
    let r = Room::new(db).await;
    let eve = r.world.user("eve").await;
    let screenings = &r.world.screenings;
    let night = r.night().await;

    assert_not_found(screenings.create_night(&eve, new_night(r.room)).await);
    assert_not_found(screenings.movie_night(&eve, night.id).await);
    assert_not_found(screenings.room_nights(&eve, r.room, 1).await);
    assert_not_found(screenings.join_night(&eve, night.id).await);
    assert_not_found(screenings.vote(&eve, night.id, MATRIX, true).await);
    assert_not_found(screenings.cancel_night(&eve, night.id, None).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_member_who_left_and_a_closed_room_lose_the_nights(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let night = r.night().await;

    rooms::remove(&r.world.chat, r.room, r.cem.id).await;
    assert_not_found(screenings.movie_night(&r.cem, night.id).await);

    rooms::close(&r.world.chat, r.room).await;
    assert_not_found(screenings.movie_night(&r.bob, night.id).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_room_lists_its_nights_newest_first(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let first = r.night().await;
    let second = screenings
        .create_night(&r.ada, new_night(r.room))
        .await
        .unwrap();
    let elsewhere = r.world.room(&r.cem, &[]).await;
    screenings
        .create_night(&r.cem, new_night(elsewhere))
        .await
        .unwrap();

    let ids: Vec<_> = screenings
        .room_nights(&r.cem, r.room, 1)
        .await
        .unwrap()
        .items
        .into_iter()
        .map(|night| night.id)
        .collect();
    assert_eq!(ids, vec![second.id, first.id]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_room_lists_its_nights_twenty_a_page(db: PgPool) {
    let r = Room::new(db.clone()).await;
    let screenings = &r.world.screenings;
    let mut newest_first = Vec::new();
    let creators = [&r.ada, &r.bob, &r.cem];
    for n in 0..=ROOM_LIST_PAGE {
        // A room holds 5 open nights and a user creates 10 an hour (SR-25): the earlier ones are
        // cancelled, and three members take turns.
        if n % 5 == 0 {
            close_open_nights(&db, r.room).await;
        }
        let night = screenings
            .create_night(creators[n % 3], new_night(r.room))
            .await
            .unwrap();
        newest_first.insert(0, night.id);
    }

    let first = screenings.room_nights(&r.cem, r.room, 1).await.unwrap();
    let second = screenings.room_nights(&r.cem, r.room, 2).await.unwrap();
    let past_the_end = screenings.room_nights(&r.cem, r.room, 3).await.unwrap();

    let ids = |nights: &[MovieNight]| nights.iter().map(|n| n.id).collect::<Vec<_>>();
    assert_eq!((first.page, first.has_more), (1, true));
    assert_eq!(ids(&first.items), newest_first[..ROOM_LIST_PAGE]);
    assert_eq!((second.page, second.has_more), (2, false));
    assert_eq!(ids(&second.items), newest_first[ROOM_LIST_PAGE..]);
    assert!(past_the_end.items.is_empty() && !past_the_end.has_more);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_night_page_outside_one_to_a_thousand_is_refused(db: PgPool) {
    let r = Room::new(db).await;

    for page in [0, MAX_PAGE + 1] {
        validation(r.world.screenings.room_nights(&r.cem, r.room, page).await);
    }
}

// N3, N4: join and leave (FR-13.3)

#[sqlx::test(migrations = "../../db/migrations")]
async fn members_join_and_leave_while_voting_is_open_and_repeating_changes_nothing(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let night = r.night().await;

    screenings.join_night(&r.cem, night.id).await.unwrap();
    screenings.join_night(&r.cem, night.id).await.unwrap();
    let seen = r.seen_by(&r.cem, night.id).await;
    assert_eq!(ids(&seen.participants), vec![r.bob.id, r.cem.id]);
    assert!(seen.me.participant);

    screenings.leave_night(&r.cem, night.id).await.unwrap();
    screenings.leave_night(&r.cem, night.id).await.unwrap();
    let seen = r.seen_by(&r.cem, night.id).await;
    assert_eq!(ids(&seen.participants), vec![r.bob.id]);
    assert!(!seen.me.participant);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn joining_or_leaving_after_the_deadline_is_refused(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let night = r.night().await;
    screenings.join_night(&r.cem, night.id).await.unwrap();

    r.world.advance(Duration::days(1));

    assert_conflict(screenings.join_night(&r.ada, night.id).await);
    assert_conflict(screenings.leave_night(&r.cem, night.id).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn leaving_takes_the_votes_and_the_last_one_leaving_cancels_the_night(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let night = r.night().await;
    screenings
        .add_candidate(&r.bob, night.id, MATRIX)
        .await
        .unwrap();
    screenings.join_night(&r.cem, night.id).await.unwrap();
    screenings
        .vote(&r.cem, night.id, MATRIX, true)
        .await
        .unwrap();
    screenings
        .vote(&r.bob, night.id, MATRIX, true)
        .await
        .unwrap();
    assert_eq!(r.seen_by(&r.bob, night.id).await.finished_voters, 2);

    screenings.leave_night(&r.cem, night.id).await.unwrap();
    assert_eq!(r.seen_by(&r.bob, night.id).await.finished_voters, 1);

    screenings.leave_night(&r.bob, night.id).await.unwrap();
    let seen = r.seen_by(&r.bob, night.id).await;
    assert_eq!(seen.state, NightState::Cancelled);
    assert_eq!(seen.cancelled, Some(NightCancelReason::NoParticipants));
}

// C2: adding films (FR-13.4)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_participant_adds_films_and_others_may_not(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let night = r.night().await;

    assert_forbidden(screenings.add_candidate(&r.cem, night.id, MATRIX).await);

    screenings
        .add_candidate(&r.bob, night.id, MATRIX)
        .await
        .unwrap();
    let seen = r.seen_by(&r.cem, night.id).await;
    let added = &seen.candidates[0];
    assert_eq!(added.film.id, MATRIX);
    assert_eq!(added.film.title, "The Matrix");
    assert_eq!(added.source, CandidateSource::Added);
    assert_eq!(added.added_by.as_ref().map(|u| u.id), Some(r.bob.id));
    assert_eq!(added.added_by_name.as_deref(), Some("bob"));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_duplicate_a_full_list_and_an_unknown_film_are_refused(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let night = r.night().await;

    screenings
        .add_candidate(&r.bob, night.id, MATRIX)
        .await
        .unwrap();
    validation(screenings.add_candidate(&r.bob, night.id, MATRIX).await);
    validation(
        screenings
            .add_candidate(&r.bob, night.id, FilmId(999_999_999))
            .await,
    );

    for film in MORE_FILMS.take(9) {
        screenings
            .add_candidate(&r.bob, night.id, FilmId(film))
            .await
            .unwrap();
    }
    let message = validation(screenings.add_candidate(&r.bob, night.id, ALIEN).await);
    assert!(message.contains("10"), "{message}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn films_cannot_be_added_after_the_deadline(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;

    r.world.advance(Duration::days(1));

    assert_conflict(
        r.world
            .screenings
            .add_candidate(&r.bob, night.id, MATRIX)
            .await,
    );
}

// V1, V2: voting (FR-13.5)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_vote_repeats_and_changes_and_only_the_voter_sees_it(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let night = r.night().await;
    screenings
        .add_candidate(&r.bob, night.id, MATRIX)
        .await
        .unwrap();
    screenings
        .add_candidate(&r.bob, night.id, ALIEN)
        .await
        .unwrap();
    screenings.join_night(&r.cem, night.id).await.unwrap();

    screenings
        .vote(&r.bob, night.id, MATRIX, true)
        .await
        .unwrap();
    screenings
        .vote(&r.bob, night.id, MATRIX, true)
        .await
        .unwrap();
    screenings
        .vote(&r.bob, night.id, MATRIX, false)
        .await
        .unwrap();

    let mine = r.seen_by(&r.bob, night.id).await;
    assert_eq!(mine.candidates[0].my_vote, Some(false));
    assert_eq!(mine.candidates[1].my_vote, None);
    let theirs = r.seen_by(&r.cem, night.id).await;
    assert!(
        theirs.candidates.iter().all(|c| c.my_vote.is_none()),
        "votes stay private"
    );
    assert_eq!(
        theirs.finished_voters, 0,
        "Bob has not voted on every candidate"
    );

    screenings
        .vote(&r.bob, night.id, ALIEN, true)
        .await
        .unwrap();
    assert_eq!(r.seen_by(&r.cem, night.id).await.finished_voters, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_participants_vote_only_on_candidates_and_only_before_the_deadline(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let night = r.night().await;
    screenings
        .add_candidate(&r.bob, night.id, MATRIX)
        .await
        .unwrap();

    assert_forbidden(screenings.vote(&r.cem, night.id, MATRIX, true).await);
    validation(screenings.vote(&r.bob, night.id, ALIEN, true).await);

    r.world.advance(Duration::days(1));
    assert_conflict(screenings.vote(&r.bob, night.id, MATRIX, true).await);
}

// N6, N7: change the time and cancel (FR-13.10)

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_creator_and_room_moderators_change_the_time_and_others_may_not(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let night = r.night().await;
    let later = NightTimeChange {
        starts_at: NOW + Duration::days(3),
        voting_deadline: Some(NOW + Duration::days(2)),
    };

    assert_forbidden(
        screenings
            .change_night_time(&r.cem, night.id, later.clone())
            .await,
    );
    assert_forbidden(screenings.cancel_night(&r.cem, night.id, None).await);

    rooms::set_role(&r.world.chat, r.room, r.cem.id, RoomRole::Moderator).await;
    for who in [&r.bob, &r.ada, &r.cem] {
        let changed = screenings
            .change_night_time(who, night.id, later.clone())
            .await
            .unwrap();
        assert!(changed.time_changed);
        assert_eq!(changed.starts_at, NOW + Duration::days(3));
        assert_eq!(changed.voting_deadline, NOW + Duration::days(2));
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_new_time_follows_the_same_rules(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let night = r.night().await;

    for change in [
        NightTimeChange {
            starts_at: NOW + Duration::hours(12),
            voting_deadline: None,
        },
        NightTimeChange {
            starts_at: NOW + Duration::days(181),
            voting_deadline: None,
        },
    ] {
        validation(screenings.change_night_time(&r.bob, night.id, change).await);
    }
    let kept_deadline = screenings
        .change_night_time(
            &r.bob,
            night.id,
            NightTimeChange {
                starts_at: NOW + Duration::days(5),
                voting_deadline: None,
            },
        )
        .await
        .unwrap();
    assert_eq!(kept_deadline.voting_deadline, NOW + Duration::days(1));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn cancelling_records_who_did_it_and_a_cancelled_night_is_closed(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let by_creator = r.night().await;
    let by_owner = r.night().await;

    let cancelled = screenings
        .cancel_night(&r.bob, by_creator.id, None)
        .await
        .unwrap();
    assert_eq!(cancelled.state, NightState::Cancelled);
    assert_eq!(cancelled.cancelled, Some(NightCancelReason::Creator));
    let cancelled = screenings
        .cancel_night(&r.ada, by_owner.id, None)
        .await
        .unwrap();
    assert_eq!(cancelled.cancelled, Some(NightCancelReason::RoomModerator));

    assert_conflict(screenings.cancel_night(&r.bob, by_creator.id, None).await);
    assert_conflict(screenings.join_night(&r.cem, by_creator.id).await);
    assert_conflict(
        screenings
            .add_candidate(&r.bob, by_creator.id, MATRIX)
            .await,
    );
    assert_conflict(
        screenings
            .change_night_time(
                &r.bob,
                by_creator.id,
                NightTimeChange {
                    starts_at: NOW + Duration::days(3),
                    voting_deadline: None,
                },
            )
            .await,
    );
}

// A2: blocks and suspension (FR-13.11, FR-02.6, FR-02.10)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspended_participant_is_left_out_of_the_list_but_counted(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let night = r.night().await;
    screenings.join_night(&r.cem, night.id).await.unwrap();

    identity::testing::suspend(&r.world.db, r.cem.id).await;

    let seen = r.seen_by(&r.ada, night.id).await;
    assert_eq!(ids(&seen.participants), vec![r.bob.id]);
    assert_eq!(seen.participant_count, 2);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_blocked_user_is_hidden_from_participants_and_added_by(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let night = r.night().await;
    screenings
        .add_candidate(&r.bob, night.id, MATRIX)
        .await
        .unwrap();

    // Ada blocks Bob (FR-02.6).
    identity::testing::block(&r.world.db, r.ada.id, r.bob.id).await;
    let seen = r.seen_by(&r.ada, night.id).await;
    assert!(seen.participants.is_empty());
    assert_eq!(seen.participant_count, 1);
    assert_eq!(
        (
            seen.candidates[0].added_by.as_ref().map(|u| u.id),
            seen.candidates[0].added_by_name.as_deref()
        ),
        (None, None)
    );
}

// BG-SCR-03: who finished voting (UI-024, UI-077, W-NIGHT-04, M-NIGHT-03)

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_night_marks_who_finished_voting(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let night = r.night().await;
    screenings
        .add_candidate(&r.bob, night.id, MATRIX)
        .await
        .unwrap();
    screenings.join_night(&r.cem, night.id).await.unwrap();
    screenings
        .vote(&r.bob, night.id, MATRIX, false)
        .await
        .unwrap();

    let seen = r.seen_by(&r.cem, night.id).await;
    assert_eq!(seen.finished_voter_ids, vec![r.bob.id]);
    assert_eq!(seen.finished_voters, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_blocked_participants_mark_is_hidden_but_counted(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let night = r.night().await;
    screenings
        .add_candidate(&r.bob, night.id, MATRIX)
        .await
        .unwrap();
    screenings.join_night(&r.cem, night.id).await.unwrap();
    screenings
        .vote(&r.bob, night.id, MATRIX, true)
        .await
        .unwrap();
    screenings
        .vote(&r.cem, night.id, MATRIX, false)
        .await
        .unwrap();

    // Ada blocks Bob (A2): his mark is left out, Cem's stays, the count keeps both.
    identity::testing::block(&r.world.db, r.ada.id, r.bob.id).await;
    let seen = r.seen_by(&r.ada, night.id).await;
    assert_eq!(seen.finished_voter_ids, vec![r.cem.id]);
    assert_eq!(seen.finished_voters, 2);
}

// BG-SCR-05: the start before the latest move (UI-082; W-NIGHT-01, M-NIGHT-08)

#[sqlx::test(migrations = "../../db/migrations")]
async fn moving_a_night_keeps_its_previous_start(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let night = r.night().await;
    assert_eq!(night.previous_starts_at, None, "never moved");

    let changed = screenings
        .change_night_time(
            &r.bob,
            night.id,
            NightTimeChange {
                starts_at: NOW + Duration::days(3),
                voting_deadline: Some(NOW + Duration::days(1)),
            },
        )
        .await
        .unwrap();

    assert_eq!(changed.previous_starts_at, Some(NOW + Duration::days(2)));
    assert_eq!(
        r.seen_by(&r.cem, night.id).await.previous_starts_at,
        Some(NOW + Duration::days(2))
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn moving_only_the_deadline_keeps_the_previous_start_unchanged(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let night = r.night().await;
    screenings
        .change_night_time(
            &r.bob,
            night.id,
            NightTimeChange {
                starts_at: NOW + Duration::days(3),
                voting_deadline: Some(NOW + Duration::days(1)),
            },
        )
        .await
        .unwrap();

    let changed = screenings
        .change_night_time(
            &r.bob,
            night.id,
            NightTimeChange {
                starts_at: NOW + Duration::days(3),
                voting_deadline: Some(NOW + Duration::days(2)),
            },
        )
        .await
        .unwrap();

    assert_eq!(changed.previous_starts_at, Some(NOW + Duration::days(2)));
}

// BG-SCR-06: who cancelled, and the creator's note (W-NIGHT-01, M-NIGHT-08)

const NOTE: &str = "Half of us are sick, next week!";

async fn still_voting(r: &Room, night: MovieNightId) {
    assert_eq!(r.seen_by(&r.ada, night).await.state, NightState::Voting);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_cancelled_night_names_its_canceller_and_note(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;

    let cancelled = r
        .world
        .screenings
        .cancel_night(&r.bob, night.id, Some(&format!("  {NOTE}  ")))
        .await
        .unwrap();

    for seen in [cancelled, r.seen_by(&r.cem, night.id).await] {
        assert_eq!(seen.cancelled_by.map(|u| u.id), Some(r.bob.id));
        assert_eq!(seen.cancelled_by_name.as_deref(), Some("bob"));
        assert_eq!(seen.cancel_note.as_deref(), Some(NOTE));
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_moderator_cancelling_is_named(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;

    // Ada owns the room: a room moderator who did not create the night.
    let cancelled = r
        .world
        .screenings
        .cancel_night(&r.ada, night.id, None)
        .await
        .unwrap();

    assert_eq!(cancelled.cancelled, Some(NightCancelReason::RoomModerator));
    assert_eq!(cancelled.cancelled_by.map(|u| u.id), Some(r.ada.id));
    assert_eq!(cancelled.cancelled_by_name.as_deref(), Some("ada"));
    assert_eq!(cancelled.cancel_note, None);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_moderators_note_is_refused(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;

    let message = validation(
        r.world
            .screenings
            .cancel_night(&r.ada, night.id, Some(NOTE))
            .await,
    );

    assert_eq!(message, "Only the creator can add a note.");
    still_voting(&r, night.id).await;
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_long_note_is_refused(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;

    let message = validation(
        r.world
            .screenings
            .cancel_night(&r.bob, night.id, Some(&"ş".repeat(201)))
            .await,
    );

    assert_eq!(message, "The note can be at most 200 characters.");
    still_voting(&r, night.id).await;
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_blocked_note_is_refused(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;

    validation(
        r.world
            .screenings
            .cancel_night(
                &r.bob,
                night.id,
                Some("cheap tickets at http://spam.example.com"),
            )
            .await,
    );

    still_voting(&r, night.id).await;
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_blocked_room_moderator_canceller_is_hidden(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;
    r.world
        .screenings
        .cancel_night(&r.ada, night.id, None)
        .await
        .unwrap();

    // Cem blocks Ada (A2): Cem does not see who cancelled; Bob still does.
    identity::testing::block(&r.world.db, r.cem.id, r.ada.id).await;
    let hidden = r.seen_by(&r.cem, night.id).await;
    assert_eq!(
        (
            hidden.cancelled_by.map(|u| u.id),
            hidden.cancelled_by_name,
            hidden.cancel_note
        ),
        (None, None, None)
    );
    let shown = r.seen_by(&r.bob, night.id).await;
    assert_eq!(shown.cancelled_by.map(|u| u.id), Some(r.ada.id));
    assert_eq!(shown.cancelled_by_name.as_deref(), Some("ada"));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_blocked_creators_cancel_note_is_hidden_but_named(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;
    r.world
        .screenings
        .cancel_night(&r.bob, night.id, Some(NOTE))
        .await
        .unwrap();

    // Cem blocks Bob: the creator stays named on the card (A2), the note is hidden.
    identity::testing::block(&r.world.db, r.cem.id, r.bob.id).await;
    let blocked = r.seen_by(&r.cem, night.id).await;
    assert_eq!(blocked.cancelled_by_name.as_deref(), Some("bob"));
    assert_eq!(blocked.cancel_note, None);
    let shown = r.seen_by(&r.ada, night.id).await;
    assert_eq!(shown.cancel_note.as_deref(), Some(NOTE));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_deleted_cancellers_name_stays(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;
    r.world
        .screenings
        .cancel_night(&r.bob, night.id, Some(NOTE))
        .await
        .unwrap();

    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(r.bob.id.0)
        .execute(&r.world.db)
        .await
        .unwrap();

    let seen = r.seen_by(&r.ada, night.id).await;
    assert_eq!(seen.cancelled_by.map(|u| u.id), None);
    assert_eq!(seen.cancelled_by_name.as_deref(), Some("bob"));
    assert_eq!(seen.cancel_note.as_deref(), Some(NOTE));
}

// BG-CAT-11: `ends_at` is set in every state with a winner (W-HOME-01, M-HOME-01)

#[sqlx::test(migrations = "../../db/migrations")]
async fn live_night_view_always_has_ends_at(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let night = r.night().await;
    assert_eq!(night.ends_at, None, "null while voting");
    screenings
        .add_candidate(&r.bob, night.id, MATRIX)
        .await
        .unwrap();
    screenings
        .vote(&r.bob, night.id, MATRIX, true)
        .await
        .unwrap();
    let starts_at = night.starts_at;
    // Without a stored runtime: the default length (V6).
    let ends_at = starts_at + Duration::minutes(120);

    screenings.run_due(night.voting_deadline).await.unwrap();
    let scheduled = r.seen_by(&r.cem, night.id).await;
    screenings.run_due(starts_at).await.unwrap();
    let live = r.seen_by(&r.cem, night.id).await;
    screenings.run_due(ends_at).await.unwrap();
    let ended = r.seen_by(&r.cem, night.id).await;

    for (seen, state) in [
        (&scheduled, NightState::Scheduled),
        (&live, NightState::Live),
        (&ended, NightState::Ended),
    ] {
        assert_eq!(seen.state, state);
        assert!(seen.winner.is_some());
        assert_eq!(seen.ends_at, Some(ends_at), "{state:?}");
    }
}

// BG-SCR-07: directors and platforms on the film cards (UI-021; M-NIGHT-04, W-NIGHT-04,
// W-NIGHT-05). The platforms need catalog's real `platform_links` (BG-CAT-13): red until it lands.

/// MATRIX gets its details: the Wachowskis as directors (in credit order), and Netflix to stream
/// in Turkey and Prime Video to rent in Germany.
async fn describe_matrix(db: &PgPool) {
    for sql in [
        "INSERT INTO catalog.film_details (film_id, runtime_minutes) VALUES (603, 136)",
        "INSERT INTO catalog.people (id, name) VALUES (9339, 'Lilly Wachowski'),
                                                      (9340, 'Lana Wachowski')",
        "INSERT INTO catalog.credits (id, film_id, person_id, kind, department, job, position)
         VALUES ('c-lana', 603, 9340, 'crew', 'Directing', 'Director', 0),
                ('c-lilly', 603, 9339, 'crew', 'Directing', 'Director', 1)",
        "INSERT INTO catalog.providers (id, name, logo_path, display_priority)
         VALUES (8, 'Netflix', '/netflix.png', 1), (9, 'Amazon Prime Video', '/prime.png', 2)",
        "INSERT INTO catalog.film_providers (film_id, country, kind, provider_id)
         VALUES (603, 'TR', 'stream', 8), (603, 'DE', 'rent', 9)",
    ] {
        sqlx::query(sql).execute(db).await.unwrap();
    }
}

/// The cards of the night's candidates, as `who` sees them.
async fn cards(r: &Room, who: &Actor, night: MovieNightId) -> Vec<screenings::ScreeningFilm> {
    r.seen_by(who, night)
        .await
        .candidates
        .into_iter()
        .map(|candidate| candidate.film)
        .collect()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn candidates_carry_directors_and_platforms(db: PgPool) {
    let r = Room::new(db).await;
    describe_matrix(&r.world.db).await;
    let night = r.night().await;
    r.world
        .screenings
        .add_candidate(&r.bob, night.id, MATRIX)
        .await
        .unwrap();

    let film = cards(&r, &r.ada, night.id).await.remove(0);

    let directors: Vec<(i64, &str)> = film
        .directors
        .iter()
        .map(|person| (person.id.0, person.name.as_str()))
        .collect();
    assert_eq!(
        directors,
        vec![(9340, "Lana Wachowski"), (9339, "Lilly Wachowski")]
    );
    // Ada's country is the default, TR.
    assert_eq!(
        film.platforms,
        vec![screenings::ScreeningPlatform {
            key: "netflix".into(),
            name: "Netflix".into(),
            search_url: catalog::Platform::Netflix.search_url("The Matrix"),
            kinds: vec![catalog::WatchKind::Stream],
            logo_path: Some("/netflix.png".into()),
        }]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_without_details_has_empty_lists(db: PgPool) {
    let r = Room::new(db).await;
    describe_matrix(&r.world.db).await;
    let night = r.night().await;
    let screenings = &r.world.screenings;
    screenings
        .add_candidate(&r.bob, night.id, INCEPTION)
        .await
        .unwrap();
    screenings
        .add_candidate(&r.bob, night.id, MATRIX)
        .await
        .unwrap();

    let films = cards(&r, &r.ada, night.id).await;

    let inception = films.iter().find(|film| film.id == INCEPTION).unwrap();
    assert!(inception.directors.is_empty() && inception.platforms.is_empty());
    let matrix = films.iter().find(|film| film.id == MATRIX).unwrap();
    assert!(
        !matrix.directors.is_empty() && !matrix.platforms.is_empty(),
        "positive control: {matrix:?}"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn platforms_follow_the_viewers_country(db: PgPool) {
    let r = Room::new(db).await;
    describe_matrix(&r.world.db).await;
    let night = r.night().await;
    r.world
        .screenings
        .add_candidate(&r.bob, night.id, MATRIX)
        .await
        .unwrap();
    r.world.identity.change_country(&r.cem, "DE").await.unwrap();

    let keys = |films: Vec<screenings::ScreeningFilm>| -> Vec<(String, Vec<catalog::WatchKind>)> {
        films[0]
            .platforms
            .iter()
            .map(|platform| (platform.key.clone(), platform.kinds.clone()))
            .collect()
    };
    assert_eq!(
        keys(cards(&r, &r.ada, night.id).await),
        vec![("netflix".to_owned(), vec![catalog::WatchKind::Stream])],
        "TR"
    );
    assert_eq!(
        keys(cards(&r, &r.cem, night.id).await),
        vec![("prime_video".to_owned(), vec![catalog::WatchKind::Rent])],
        "DE"
    );
}
