//! The notices screenings publishes for the notification area (screenings design J2; FR-13.9,
//! FR-13.10, FR-13.12, FR-14.5, FR-14.6): one `ScreeningNotice` with its recipients, after the
//! commit. On creation the other room members get it; otherwise the participants, never the
//! user who made the change, and never someone blocked with them (FR-12.5).

mod common;

use chat::testing as rooms;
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
        .cancel_night(&r.bob, night, None)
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
        .cancel_night(&r.ada, night, None)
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
    assert_forbidden(r.world.screenings.cancel_night(&r.cem, night, None).await);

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
        .cancel_event(&r.bob, event, None)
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

// ---------------------------------------------------------------------------------------------
// The minute job (J1): decided, pick needed, live, cancelled without a film, and the reminders
// ---------------------------------------------------------------------------------------------

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_decided_night_tells_every_participant(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;
    let screenings = &r.world.screenings;
    screenings
        .add_candidate(&r.bob, night, MATRIX)
        .await
        .unwrap();
    screenings.vote(&r.cem, night, MATRIX, true).await.unwrap();
    let mut rx = r.world.listen();

    screenings.run_due(DEADLINE).await.unwrap();

    assert_eq!(
        notices(&mut rx),
        vec![notice("night_decided", night.0, &[&r.bob, &r.cem])]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_night_without_a_yes_asks_its_creator_to_pick(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;
    r.world
        .screenings
        .add_candidate(&r.bob, night, MATRIX)
        .await
        .unwrap();
    let mut rx = r.world.listen();

    r.world.screenings.run_due(DEADLINE).await.unwrap();

    assert_eq!(
        notices(&mut rx),
        vec![notice("night_pick_needed", night.0, &[&r.bob])]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn with_the_creator_gone_the_room_moderators_are_asked_to_pick(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;
    r.world
        .screenings
        .add_candidate(&r.bob, night, MATRIX)
        .await
        .unwrap();
    chat::testing::set_role(&r.world.chat, r.room, r.cem.id, chat::RoomRole::Moderator).await;
    chat::testing::remove(&r.world.chat, r.room, r.bob.id).await;
    let mut rx = r.world.listen();

    r.world.screenings.run_due(DEADLINE).await.unwrap();

    // Ada owns the room, Cem moderates it (V5, FR-13.7 as amended on #87).
    assert_eq!(
        notices(&mut rx),
        vec![notice("night_pick_needed", night.0, &[&r.ada, &r.cem])]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_picked_film_tells_the_other_participants(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;
    let screenings = &r.world.screenings;
    screenings
        .add_candidate(&r.bob, night, MATRIX)
        .await
        .unwrap();
    screenings.run_due(DEADLINE).await.unwrap();
    let mut rx = r.world.listen();

    screenings.pick_film(&r.bob, night, MATRIX).await.unwrap();

    assert_eq!(
        notices(&mut rx),
        vec![notice("night_decided", night.0, &[&r.cem])]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_night_going_live_tells_every_participant_once(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;
    let screenings = &r.world.screenings;
    screenings
        .add_candidate(&r.bob, night, MATRIX)
        .await
        .unwrap();
    screenings.vote(&r.bob, night, MATRIX, true).await.unwrap();
    screenings.run_due(DEADLINE).await.unwrap();
    let mut rx = r.world.listen();

    screenings.run_due(STARTS_AT).await.unwrap();
    screenings.run_due(STARTS_AT).await.unwrap();

    assert_eq!(
        notices(&mut rx),
        vec![notice("night_live", night.0, &[&r.bob, &r.cem])]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_night_nobody_picked_for_is_cancelled_with_a_notice(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;
    let screenings = &r.world.screenings;
    screenings
        .add_candidate(&r.bob, night, MATRIX)
        .await
        .unwrap();
    screenings.run_due(DEADLINE).await.unwrap();
    let mut rx = r.world.listen();

    screenings.run_due(STARTS_AT).await.unwrap();

    assert_eq!(
        notices(&mut rx),
        vec![notice("night_cancelled", night.0, &[&r.bob, &r.cem])]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_hour_before_the_deadline_participants_who_have_not_voted_on_everything_are_reminded_once(
    db: PgPool,
) {
    let r = Room::new(db).await;
    let night = r.night().await;
    let screenings = &r.world.screenings;
    screenings
        .add_candidate(&r.bob, night, MATRIX)
        .await
        .unwrap();
    // Bob voted on the only candidate; Cem has not.
    screenings.vote(&r.bob, night, MATRIX, false).await.unwrap();
    let mut rx = r.world.listen();

    let early = screenings
        .run_due(DEADLINE - Duration::minutes(61))
        .await
        .unwrap();
    let due = screenings
        .run_due(DEADLINE - Duration::minutes(60))
        .await
        .unwrap();
    let again = screenings
        .run_due(DEADLINE - Duration::minutes(30))
        .await
        .unwrap();

    assert_eq!(
        (
            early.vote_reminders,
            due.vote_reminders,
            again.vote_reminders
        ),
        (0, 1, 0)
    );
    assert_eq!(
        notices(&mut rx),
        vec![notice("vote_reminder", night.0, &[&r.cem])]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_night_where_everyone_voted_sends_no_reminder(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night().await;
    let screenings = &r.world.screenings;
    screenings
        .add_candidate(&r.bob, night, MATRIX)
        .await
        .unwrap();
    screenings.vote(&r.bob, night, MATRIX, true).await.unwrap();
    screenings.vote(&r.cem, night, MATRIX, false).await.unwrap();
    let mut rx = r.world.listen();

    screenings
        .run_due(DEADLINE - Duration::minutes(60))
        .await
        .unwrap();

    assert_eq!(notices(&mut rx), vec![]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_day_before_an_event_everyone_going_is_reminded_once(db: PgPool) {
    let r = Room::new(db).await;
    let event = r.event().await;
    let starts = NOW + Duration::days(3);
    let mut rx = r.world.listen();

    let early = r
        .world
        .screenings
        .run_due(starts - Duration::hours(25))
        .await
        .unwrap();
    let due = r
        .world
        .screenings
        .run_due(starts - Duration::hours(24))
        .await
        .unwrap();
    let again = r
        .world
        .screenings
        .run_due(starts - Duration::hours(2))
        .await
        .unwrap();

    assert_eq!(
        (
            early.event_reminders,
            due.event_reminders,
            again.event_reminders
        ),
        (0, 1, 0)
    );
    assert_eq!(
        notices(&mut rx),
        vec![notice("event_reminder", event.0, &[&r.bob, &r.cem])]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_cancelled_event_sends_no_reminder(db: PgPool) {
    let r = Room::new(db).await;
    let event = r.event().await;
    r.world
        .screenings
        .cancel_event(&r.bob, event, None)
        .await
        .unwrap();
    let mut rx = r.world.listen();

    let report = r
        .world
        .screenings
        .run_due(NOW + Duration::days(3) - Duration::hours(24))
        .await
        .unwrap();

    assert_eq!(report.event_reminders, 0);
    assert_eq!(notices(&mut rx), vec![]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_deadline_moved_later_after_the_reminder_reminds_again(db: PgPool) {
    // #208 review: the reminder belongs to the deadline it was sent for.
    let r = Room::new(db).await;
    let night = r.night().await;
    let screenings = &r.world.screenings;
    screenings
        .add_candidate(&r.bob, night, MATRIX)
        .await
        .unwrap();
    let reminded = DEADLINE - Duration::minutes(60);
    assert_eq!(
        screenings.run_due(reminded).await.unwrap().vote_reminders,
        1
    );

    r.world.advance(reminded - NOW);
    let later = DEADLINE + Duration::hours(6);
    screenings
        .change_night_time(
            &r.bob,
            night,
            NightTimeChange {
                starts_at: STARTS_AT,
                voting_deadline: Some(later),
            },
        )
        .await
        .unwrap();
    let mut rx = r.world.listen();

    let old_time = screenings
        .run_due(DEADLINE - Duration::minutes(30))
        .await
        .unwrap();
    let new_time = screenings
        .run_due(later - Duration::minutes(60))
        .await
        .unwrap();

    assert_eq!((old_time.vote_reminders, new_time.vote_reminders), (0, 1));
    assert_eq!(
        notices(&mut rx),
        vec![notice("vote_reminder", night.0, &[&r.bob, &r.cem])]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_event_moved_later_after_the_reminder_reminds_again_and_one_moved_earlier_does_not(
    db: PgPool,
) {
    // #208 review: moved later, the reminder comes again a day before the new time. Moved
    // earlier, everyone going was reminded already and told about the change.
    let r = Room::new(db).await;
    let later = r.event().await;
    let earlier = r.event().await;
    let starts = NOW + Duration::days(3);
    let reminded = starts - Duration::hours(24);
    let screenings = &r.world.screenings;
    assert_eq!(
        screenings.run_due(reminded).await.unwrap().event_reminders,
        2
    );

    r.world.advance(reminded - NOW);
    let change = |starts_at| FilmEventChange {
        starts_at,
        venue_name: "Atlas 1948".into(),
        venue_address: "İstiklal Cd. 131, Beyoğlu".into(),
        festival_url: None,
        ticket_url: None,
        note: None,
    };
    let week_later = starts + Duration::days(7);
    screenings
        .change_event(&r.bob, later, change(week_later))
        .await
        .unwrap();
    screenings
        .change_event(&r.bob, earlier, change(starts - Duration::hours(12)))
        .await
        .unwrap();
    let mut rx = r.world.listen();

    let soon = screenings
        .run_due(starts - Duration::hours(20))
        .await
        .unwrap();
    let new_time = screenings
        .run_due(week_later - Duration::hours(24))
        .await
        .unwrap();

    assert_eq!((soon.event_reminders, new_time.event_reminders), (0, 1));
    assert_eq!(
        notices(&mut rx),
        vec![notice("event_reminder", later.0, &[&r.bob, &r.cem])]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_failing_reminder_claim_does_not_stop_the_other_steps(db: PgPool) {
    // #208 review: the reminders were behind `?`, so a failing claim stopped every night step of
    // that minute, and a failing event claim threw away the report of what was done.
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let decided = r.night().await;
    screenings
        .add_candidate(&r.bob, decided, MATRIX)
        .await
        .unwrap();
    screenings
        .vote(&r.bob, decided, MATRIX, true)
        .await
        .unwrap();
    // A second night whose voting reminder is due, and an event whose reminder is due.
    screenings
        .create_night(
            &r.bob,
            NewMovieNight {
                room: r.room,
                title: None,
                starts_at: STARTS_AT,
                voting_deadline: DEADLINE + Duration::minutes(30),
            },
        )
        .await
        .unwrap();
    let mut soon = new_event(r.room);
    soon.starts_at = DEADLINE + Duration::hours(2);
    screenings.create_event(&r.bob, soon).await.unwrap();
    // Both claims fail; nothing else writes these columns.
    sqlx::raw_sql(
        "CREATE FUNCTION public.refuse_claim() RETURNS trigger LANGUAGE plpgsql
             AS $$ BEGIN RAISE EXCEPTION 'claim refused'; END $$;
         CREATE TRIGGER refuse_vote_claim BEFORE UPDATE OF vote_reminder_at
             ON screenings.movie_nights FOR EACH ROW EXECUTE FUNCTION public.refuse_claim();
         CREATE TRIGGER refuse_event_claim BEFORE UPDATE OF reminder_at
             ON screenings.film_events FOR EACH ROW EXECUTE FUNCTION public.refuse_claim();",
    )
    .execute(&r.world.db)
    .await
    .unwrap();
    r.world.advance(DEADLINE - NOW);

    let report = screenings.run_due(DEADLINE).await.unwrap();

    assert_eq!(report.decided, 1, "the vote still closes");
    assert_eq!((report.vote_reminders, report.event_reminders), (0, 0));
    let night = screenings.movie_night(&r.bob, decided).await.unwrap();
    assert_eq!(night.winner.map(|film| film.id), Some(MATRIX));
}

/// SR-23 (#276): in a private conversation both users take part in every night. Once a block
/// exists between them (either way) the conversation is hidden from both, so the jobs' notices
/// (the vote reminder, the decision, live, cancelled) reach neither: they have no actor to
/// filter by, so screenings asks chat who still sees the room.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_job_notice_does_not_cross_a_block_in_a_private_conversation(db: PgPool) {
    let world = World::new(db).await;
    let ada = world.user("ada").await;
    let bob = world.user("bob").await;
    let cem = world.user("cem").await;
    let conversation = rooms::conversation(&world.chat, ada.id, bob.id).await;
    let other = rooms::conversation(&world.chat, ada.id, cem.id).await;
    let screenings = &world.screenings;
    let mut nights = Vec::new();
    for room in [conversation, other] {
        let night = screenings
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
        screenings
            .add_candidate(&ada, night.id, MATRIX)
            .await
            .unwrap();
        screenings.vote(&ada, night.id, MATRIX, true).await.unwrap();
        nights.push(night.id);
    }
    identity::testing::block(&world.db, bob.id, ada.id).await;
    let mut rx = world.listen();

    screenings.run_due(DEADLINE).await.unwrap();

    // Only the night of the conversation without a block tells its participants.
    assert_eq!(
        notices(&mut rx),
        vec![notice("night_decided", nights[1].0, &[&ada, &cem])]
    );
}
