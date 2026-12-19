//! The minute job of Movie Nights (screenings design J1 steps 2–4, V3–V6; FR-13.6–FR-13.9):
//! closing the vote at the deadline, the winner and its tie-break, waiting for a pick, going
//! live and ending. Every step is a conditional update, so a repeated or late run does each
//! step once (NFR-33).

mod common;

use common::*;
use kernel::{Actor, FilmId, MovieNightId};
use screenings::{
    DueReport, MovieNight, NewMovieNight, NightCancelReason, NightDecision, NightState,
};
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};

const STARTS_AT: OffsetDateTime = NOW.saturating_add(Duration::days(2));
const DEADLINE: OffsetDateTime = NOW.saturating_add(Duration::days(1));

/// Ada's private room with Bob and Cem; Bob plans a night, Cem joins it.
struct Night {
    world: World,
    bob: Actor,
    cem: Actor,
    id: MovieNightId,
}

impl Night {
    async fn new(db: PgPool) -> Self {
        let world = World::new(db).await;
        let ada = world.user("ada").await;
        let bob = world.user("bob").await;
        let cem = world.user("cem").await;
        let room = world.room(&ada, &[&bob, &cem]).await;
        let night = world
            .screenings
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
        world.screenings.join_night(&cem, night.id).await.unwrap();
        Self {
            world,
            bob,
            cem,
            id: night.id,
        }
    }

    /// Bob adds MATRIX, then Cem adds INCEPTION: MATRIX is the one added first.
    async fn with_two_films(db: PgPool) -> Self {
        let night = Self::new(db).await;
        let screenings = &night.world.screenings;
        screenings
            .add_candidate(&night.bob, night.id, MATRIX)
            .await
            .unwrap();
        night.world.advance(Duration::minutes(1));
        screenings
            .add_candidate(&night.cem, night.id, INCEPTION)
            .await
            .unwrap();
        night
    }

    async fn vote(&self, who: &Actor, film: FilmId) {
        self.world
            .screenings
            .vote(who, self.id, film, true)
            .await
            .unwrap();
    }

    async fn run(&self, now: OffsetDateTime) -> DueReport {
        self.world.screenings.run_due(now).await.unwrap()
    }

    async fn seen(&self) -> MovieNight {
        self.world
            .screenings
            .movie_night(&self.bob, self.id)
            .await
            .unwrap()
    }
}

fn winner(night: &MovieNight) -> Option<FilmId> {
    night.winner.as_ref().map(|film| film.id)
}

// V3: closing at the deadline, not earlier (FR-13.6)

#[sqlx::test(migrations = "../../db/migrations")]
async fn voting_closes_at_the_deadline_with_the_most_yes_votes(db: PgPool) {
    let night = Night::with_two_films(db).await;
    night.vote(&night.bob, MATRIX).await;
    night.vote(&night.cem, MATRIX).await;
    night.vote(&night.cem, INCEPTION).await;

    night.run(DEADLINE - Duration::seconds(1)).await;
    assert_eq!(night.seen().await.state, NightState::Voting, "not earlier");

    let report = night.run(DEADLINE).await;
    let seen = night.seen().await;
    assert_eq!(report.decided, 1);
    assert_eq!(seen.state, NightState::Scheduled);
    assert_eq!(winner(&seen), Some(MATRIX));
    assert_eq!(seen.ends_at, Some(STARTS_AT + Duration::minutes(120)), "V6");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_winners_runtime_sets_when_the_night_ends(db: PgPool) {
    let night = Night::with_two_films(db).await;
    sqlx::query("INSERT INTO catalog.film_details (film_id, runtime_minutes) VALUES ($1, 136)")
        .bind(MATRIX.0)
        .execute(&night.world.db)
        .await
        .unwrap();
    night.vote(&night.bob, MATRIX).await;

    night.run(DEADLINE).await;

    let seen = night.seen().await;
    assert_eq!(seen.ends_at, Some(STARTS_AT + Duration::minutes(136)));
    assert_eq!(seen.winner.unwrap().runtime_minutes, Some(136));
}

// V4: a tie (FR-13.7)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_tie_goes_to_the_better_group_score_of_the_final_participants(db: PgPool) {
    let night = Night::with_two_films(db).await;
    night.vote(&night.bob, MATRIX).await;
    night.vote(&night.cem, INCEPTION).await;
    night.world.films.score(&[(MATRIX, 3.1), (INCEPTION, 4.2)]);

    night.run(DEADLINE).await;

    assert_eq!(winner(&night.seen().await), Some(INCEPTION));
    let mut group = night.world.films.last_scored_group();
    group.sort();
    let mut expected = vec![night.bob.id, night.cem.id];
    expected.sort();
    assert_eq!(group, expected);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_tie_without_an_engine_goes_to_the_film_added_first(db: PgPool) {
    let night = Night::with_two_films(db).await;
    night.vote(&night.bob, MATRIX).await;
    night.vote(&night.cem, INCEPTION).await;

    night.run(DEADLINE).await;

    assert_eq!(winner(&night.seen().await), Some(MATRIX));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_tie_with_an_unscored_film_goes_to_the_film_added_first(db: PgPool) {
    let night = Night::with_two_films(db).await;
    night.vote(&night.bob, MATRIX).await;
    night.vote(&night.cem, INCEPTION).await;
    night.world.films.score(&[(INCEPTION, 4.9)]);

    night.run(DEADLINE).await;

    assert_eq!(
        winner(&night.seen().await),
        Some(MATRIX),
        "Q3, the strict reading"
    );
}

// V5: no "yes" vote

#[sqlx::test(migrations = "../../db/migrations")]
async fn without_a_yes_vote_the_night_waits_for_a_pick_until_the_start(db: PgPool) {
    let night = Night::with_two_films(db).await;
    night
        .world
        .screenings
        .vote(&night.bob, night.id, MATRIX, false)
        .await
        .unwrap();

    night.run(DEADLINE).await;
    let seen = night.seen().await;
    assert_eq!(seen.state, NightState::AwaitingPick);
    assert_eq!((winner(&seen), seen.ends_at), (None, None));

    night.run(STARTS_AT - Duration::seconds(1)).await;
    assert_eq!(night.seen().await.state, NightState::AwaitingPick);

    let report = night.run(STARTS_AT).await;
    let seen = night.seen().await;
    assert_eq!(report.cancelled, 1);
    assert_eq!(seen.state, NightState::Cancelled);
    assert_eq!(seen.cancelled, Some(NightCancelReason::NoFilm));
}

// FR-13.9: live and ended

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_scheduled_night_goes_live_at_the_start_and_ends_after_the_film(db: PgPool) {
    let night = Night::with_two_films(db).await;
    night.vote(&night.bob, MATRIX).await;
    night.run(DEADLINE).await;
    let ends_at = night.seen().await.ends_at.unwrap();

    night.run(STARTS_AT - Duration::seconds(1)).await;
    assert_eq!(night.seen().await.state, NightState::Scheduled);

    let report = night.run(STARTS_AT).await;
    assert_eq!(report.live, 1);
    assert_eq!(night.seen().await.state, NightState::Live);

    night.run(ends_at - Duration::seconds(1)).await;
    assert_eq!(night.seen().await.state, NightState::Live);

    let report = night.run(ends_at).await;
    assert_eq!(report.ended, 1);
    assert_eq!(night.seen().await.state, NightState::Ended);
}

// NFR-33: each step once

#[sqlx::test(migrations = "../../db/migrations")]
async fn running_the_job_twice_does_each_step_once(db: PgPool) {
    let night = Night::with_two_films(db).await;
    night.vote(&night.bob, MATRIX).await;

    assert_eq!(night.run(DEADLINE).await.decided, 1);
    assert_eq!(night.run(DEADLINE).await, DueReport::default());
    assert_eq!(winner(&night.seen().await), Some(MATRIX));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_late_run_catches_up_on_every_step(db: PgPool) {
    let night = Night::with_two_films(db).await;
    night.vote(&night.bob, MATRIX).await;

    let report = night
        .run(STARTS_AT + Duration::minutes(120) + Duration::hours(1))
        .await;

    assert_eq!((report.decided, report.live, report.ended), (1, 1, 1));
    let seen = night.seen().await;
    assert_eq!(seen.state, NightState::Ended);
    assert_eq!(winner(&seen), Some(MATRIX));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_cancelled_night_is_left_alone(db: PgPool) {
    let night = Night::with_two_films(db).await;
    night.vote(&night.bob, MATRIX).await;
    night
        .world
        .screenings
        .cancel_night(&night.bob, night.id, None)
        .await
        .unwrap();

    assert_eq!(night.run(DEADLINE).await, DueReport::default());
    assert_eq!(night.seen().await.state, NightState::Cancelled);
}

// BG-SCR-04: the winner's "yes" count and how it won (UI-145, UI-026; W-NIGHT-05, M-NIGHT-05)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_clear_winner_is_decided_by_votes_with_its_yes_count(db: PgPool) {
    let night = Night::with_two_films(db).await;
    night.vote(&night.bob, MATRIX).await;
    night.vote(&night.cem, MATRIX).await;
    night.vote(&night.cem, INCEPTION).await;

    night.run(DEADLINE).await;

    let seen = night.seen().await;
    assert_eq!(winner(&seen), Some(MATRIX));
    assert_eq!(
        (seen.decision, seen.winner_yes),
        (Some(NightDecision::Votes), Some(2))
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_tie_is_decided_by_tie_break(db: PgPool) {
    let night = Night::with_two_films(db).await;
    night.vote(&night.bob, MATRIX).await;
    night.vote(&night.cem, INCEPTION).await;

    night.run(DEADLINE).await;

    let seen = night.seen().await;
    assert_eq!(winner(&seen), Some(MATRIX));
    assert_eq!(
        (seen.decision, seen.winner_yes),
        (Some(NightDecision::TieBreak), Some(1))
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_deleted_voter_does_not_change_the_stored_yes_count(db: PgPool) {
    let night = Night::with_two_films(db).await;
    night.vote(&night.bob, MATRIX).await;
    night.vote(&night.cem, MATRIX).await;
    night.run(DEADLINE).await;

    // Cem's account goes, and with it Cem's votes (ADR 0020); the result stays.
    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(night.cem.id.0)
        .execute(&night.world.db)
        .await
        .unwrap();

    let seen = night.seen().await;
    assert_eq!(
        (seen.decision, seen.winner_yes),
        (Some(NightDecision::Votes), Some(2))
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_night_still_voting_has_no_decision(db: PgPool) {
    let night = Night::with_two_films(db).await;
    night.vote(&night.bob, MATRIX).await;

    let seen = night.seen().await;
    assert_eq!((seen.decision, seen.winner_yes), (None, None));
}
