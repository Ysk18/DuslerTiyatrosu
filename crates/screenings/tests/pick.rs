//! Picking the film when nobody voted "yes" (screenings design V5; FR-13.7 as amended on #87):
//! the creator picks one of the candidates; when the creator is no longer a member of the room,
//! a room moderator may pick. Nobody picks after the start: the minute job cancels the night.

mod common;

use chat::{RoomRole, testing as rooms};
use common::*;
use kernel::{Actor, MovieNightId, RoomId};
use screenings::{MovieNight, NewMovieNight, NightCancelReason, NightDecision, NightState};
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};

const STARTS_AT: OffsetDateTime = NOW.saturating_add(Duration::days(2));
const DEADLINE: OffsetDateTime = NOW.saturating_add(Duration::days(1));

/// Ada's private room with Bob and Cem; Bob's night closed without a "yes" vote.
struct Unpicked {
    world: World,
    room: RoomId,
    ada: Actor,
    bob: Actor,
    cem: Actor,
    id: MovieNightId,
}

impl Unpicked {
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
        screenings
            .add_candidate(&bob, night.id, MATRIX)
            .await
            .unwrap();
        screenings
            .add_candidate(&cem, night.id, INCEPTION)
            .await
            .unwrap();
        world.advance(DEADLINE - NOW);
        screenings.run_due(DEADLINE).await.unwrap();
        Self {
            world,
            room,
            ada,
            bob,
            cem,
            id: night.id,
        }
    }

    async fn seen(&self) -> MovieNight {
        self.world
            .screenings
            .movie_night(&self.cem, self.id)
            .await
            .unwrap()
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_creator_picks_a_candidate_and_the_night_is_scheduled(db: PgPool) {
    let night = Unpicked::new(db).await;
    assert_eq!(night.seen().await.state, NightState::AwaitingPick);

    night
        .world
        .screenings
        .pick_film(&night.bob, night.id, INCEPTION)
        .await
        .unwrap();

    let seen = night.seen().await;
    assert_eq!(seen.state, NightState::Scheduled);
    assert_eq!(seen.winner.map(|film| film.id), Some(INCEPTION));
    assert_eq!(seen.ends_at, Some(STARTS_AT + Duration::minutes(120)));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn while_the_creator_is_in_the_room_nobody_else_picks(db: PgPool) {
    let night = Unpicked::new(db).await;
    let screenings = &night.world.screenings;

    assert_forbidden(screenings.pick_film(&night.cem, night.id, MATRIX).await);
    assert_forbidden(screenings.pick_film(&night.ada, night.id, MATRIX).await);
    assert_eq!(night.seen().await.state, NightState::AwaitingPick);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_moderator_picks_when_the_creator_has_left_the_room(db: PgPool) {
    let night = Unpicked::new(db).await;
    let screenings = &night.world.screenings;
    rooms::set_role(
        &night.world.chat,
        night.room,
        night.cem.id,
        RoomRole::Moderator,
    )
    .await;
    rooms::remove(&night.world.chat, night.room, night.bob.id).await;

    screenings
        .pick_film(&night.cem, night.id, MATRIX)
        .await
        .unwrap();

    assert_eq!(night.seen().await.winner.map(|film| film.id), Some(MATRIX));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_moderator_picks_when_the_creator_deleted_their_account(db: PgPool) {
    // #90 review: account deletion leaves the night with no creator (`created_by` is NULL, A4),
    // so a room moderator decides, as when the creator left the room.
    let night = Unpicked::new(db).await;
    let screenings = &night.world.screenings;
    rooms::set_role(
        &night.world.chat,
        night.room,
        night.cem.id,
        RoomRole::Moderator,
    )
    .await;
    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(night.bob.id)
        .execute(&night.world.db)
        .await
        .unwrap();
    assert_eq!(night.seen().await.created_by, None);

    screenings
        .pick_film(&night.cem, night.id, MATRIX)
        .await
        .unwrap();

    assert_eq!(night.seen().await.winner.map(|film| film.id), Some(MATRIX));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_member_without_a_room_role_cannot_pick_for_a_creator_who_left(db: PgPool) {
    let night = Unpicked::new(db).await;
    rooms::remove(&night.world.chat, night.room, night.bob.id).await;

    assert_forbidden(
        night
            .world
            .screenings
            .pick_film(&night.cem, night.id, MATRIX)
            .await,
    );
    night
        .world
        .screenings
        .pick_film(&night.ada, night.id, MATRIX)
        .await
        .expect("the room owner may");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_a_candidate_can_be_picked_and_only_once(db: PgPool) {
    let night = Unpicked::new(db).await;
    let screenings = &night.world.screenings;

    assert_validation(screenings.pick_film(&night.bob, night.id, ALIEN).await);
    screenings
        .pick_film(&night.bob, night.id, MATRIX)
        .await
        .unwrap();
    assert_conflict(screenings.pick_film(&night.bob, night.id, INCEPTION).await);
    assert_eq!(night.seen().await.winner.map(|film| film.id), Some(MATRIX));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn there_is_nothing_to_pick_while_voting_is_open(db: PgPool) {
    let world = World::new(db).await;
    let ada = world.user("ada").await;
    let room = world.room(&ada, &[]).await;
    let night = world
        .screenings
        .create_night(
            &ada,
            NewMovieNight {
                room,
                title: None,
                starts_at: STARTS_AT,
                voting_deadline: DEADLINE,
            },
        )
        .await
        .unwrap();
    world
        .screenings
        .add_candidate(&ada, night.id, MATRIX)
        .await
        .unwrap();

    assert_conflict(world.screenings.pick_film(&ada, night.id, MATRIX).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_pick_after_the_start_is_too_late_and_the_night_is_cancelled(db: PgPool) {
    let night = Unpicked::new(db).await;
    night.world.advance(STARTS_AT - DEADLINE);

    assert_conflict(
        night
            .world
            .screenings
            .pick_film(&night.bob, night.id, MATRIX)
            .await,
    );
    night.world.screenings.run_due(STARTS_AT).await.unwrap();
    let seen = night.seen().await;
    assert_eq!(seen.state, NightState::Cancelled);
    assert_eq!(seen.cancelled, Some(NightCancelReason::NoFilm));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn outsiders_get_not_found(db: PgPool) {
    let night = Unpicked::new(db).await;
    let eve = night.world.user("eve").await;

    assert_not_found(
        night
            .world
            .screenings
            .pick_film(&eve, night.id, MATRIX)
            .await,
    );
}

// BG-SCR-04: a pick is told apart from a vote (UI-145, W-NIGHT-05, M-NIGHT-05.no-yes-creator-picks)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_pick_is_decided_by_pick_with_zero_yes(db: PgPool) {
    let night = Unpicked::new(db).await;
    night
        .world
        .screenings
        .pick_film(&night.bob, night.id, INCEPTION)
        .await
        .unwrap();

    let seen = night.seen().await;
    assert_eq!(
        (seen.decision, seen.winner_yes),
        (Some(NightDecision::Pick), Some(0))
    );
}
