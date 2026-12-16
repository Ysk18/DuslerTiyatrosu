//! The `screenings` schema (screenings design, section 3): what the database itself guarantees,
//! before any use case runs. Account deletion follows ADR 0020 and `db/CLAUDE.md`: a user's own
//! rows go with the account; nights, events and candidates they created stay with a name.
//! Each test gets a fresh database with every migration applied.

use identity::testing::{register_and_verify, test_service};
use kernel::UserId;
use sqlx::PgPool;
use uuid::Uuid;

const PASSWORD: &str = "correct horse battery staple";
const FILM: i64 = 603;
const OTHER_FILM: i64 = 27205;

async fn user(db: &PgPool, name: &str) -> UserId {
    let (identity, mailer) = test_service(db.clone());
    register_and_verify(
        &identity,
        &mailer,
        &format!("{name}@solaris.test"),
        name,
        PASSWORD,
    )
    .await
}

async fn delete_account(db: &PgPool, user: UserId) {
    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(user.0)
        .execute(db)
        .await
        .unwrap();
}

async fn films(db: &PgPool) {
    for (id, title) in [(FILM, "The Matrix"), (OTHER_FILM, "Inception")] {
        sqlx::query("INSERT INTO catalog.films (id, title, original_title) VALUES ($1, $2, $2)")
            .bind(id)
            .bind(title)
            .execute(db)
            .await
            .unwrap();
    }
}

/// A night in voting, created by `creator`, starting in two days.
async fn night(db: &PgPool, creator: UserId) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO screenings.movie_nights
             (id, room_id, created_by, created_by_name, starts_at, voting_deadline)
         VALUES ($1, $2, $3, 'ada', now() + interval '2 days', now() + interval '1 day')",
    )
    .bind(id)
    .bind(Uuid::now_v7())
    .bind(creator.0)
    .execute(db)
    .await
    .unwrap();
    id
}

async fn join(db: &PgPool, night: Uuid, user: UserId) {
    sqlx::query("INSERT INTO screenings.night_participants (night_id, user_id) VALUES ($1, $2)")
        .bind(night)
        .bind(user.0)
        .execute(db)
        .await
        .unwrap();
}

async fn add_candidate(db: &PgPool, night: Uuid, film: i64, by: UserId) {
    sqlx::query(
        "INSERT INTO screenings.night_candidates (night_id, film_id, source, added_by, added_by_name)
         VALUES ($1, $2, 'added', $3, 'ada')",
    )
    .bind(night)
    .bind(film)
    .bind(by.0)
    .execute(db)
    .await
    .unwrap();
}

async fn vote(db: &PgPool, night: Uuid, film: i64, user: UserId) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO screenings.night_votes (night_id, film_id, user_id, yes)
         VALUES ($1, $2, $3, true)",
    )
    .bind(night)
    .bind(film)
    .bind(user.0)
    .execute(db)
    .await
    .map(|_| ())
}

/// An upcoming event at a venue, created by `creator`.
async fn event(db: &PgPool, creator: UserId) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO screenings.film_events
             (id, room_id, created_by, created_by_name, film_id, starts_at, venue_name, venue_address)
         VALUES ($1, $2, $3, 'ada', $4, now() + interval '3 days', 'Atlas 1948', 'Beyoğlu')",
    )
    .bind(id)
    .bind(Uuid::now_v7())
    .bind(creator.0)
    .bind(FILM)
    .execute(db)
    .await
    .unwrap();
    id
}

async fn count(db: &PgPool, sql: &'static str, id: Uuid) -> i64 {
    sqlx::query_scalar(sql)
        .bind(id)
        .fetch_one(db)
        .await
        .unwrap()
}

fn assert_check_violation(result: Result<sqlx::postgres::PgQueryResult, sqlx::Error>) {
    let error = result.expect_err("the database accepted a row it must refuse");
    let code = error
        .as_database_error()
        .and_then(|e| e.code())
        .map(|c| c.into_owned());
    assert_eq!(
        code.as_deref(),
        Some("23514"),
        "expected a CHECK violation: {error}"
    );
}

// Account deletion (ADR 0020, screenings design A4)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_night_stays_with_its_creators_name_when_the_creator_deletes_their_account(db: PgPool) {
    let ada = user(&db, "ada").await;
    let night = night(&db, ada).await;

    delete_account(&db, ada).await;

    let (created_by, name): (Option<Uuid>, String) = sqlx::query_as(
        "SELECT created_by, created_by_name FROM screenings.movie_nights WHERE id = $1",
    )
    .bind(night)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!((created_by, name.as_str()), (None, "ada"));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_deleted_account_takes_its_participation_and_votes_and_leaves_its_candidate(db: PgPool) {
    films(&db).await;
    let ada = user(&db, "ada").await;
    let bob = user(&db, "bob").await;
    let night = night(&db, ada).await;
    join(&db, night, ada).await;
    join(&db, night, bob).await;
    add_candidate(&db, night, FILM, bob).await;
    vote(&db, night, FILM, bob).await.unwrap();

    delete_account(&db, bob).await;

    let participants = "SELECT count(*) FROM screenings.night_participants WHERE night_id = $1";
    let votes = "SELECT count(*) FROM screenings.night_votes WHERE night_id = $1";
    let kept = "SELECT count(*) FROM screenings.night_candidates
                 WHERE night_id = $1 AND added_by IS NULL AND added_by_name = 'ada'";
    assert_eq!(count(&db, participants, night).await, 1);
    assert_eq!(count(&db, votes, night).await, 0);
    assert_eq!(count(&db, kept, night).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_event_stays_and_its_going_list_loses_a_deleted_account(db: PgPool) {
    films(&db).await;
    let ada = user(&db, "ada").await;
    let bob = user(&db, "bob").await;
    let event = event(&db, ada).await;
    sqlx::query(
        "INSERT INTO screenings.event_participants (event_id, user_id, has_ticket)
         VALUES ($1, $2, true)",
    )
    .bind(event)
    .bind(bob.0)
    .execute(&db)
    .await
    .unwrap();

    delete_account(&db, bob).await;
    delete_account(&db, ada).await;

    let going = "SELECT count(*) FROM screenings.event_participants WHERE event_id = $1";
    let kept = "SELECT count(*) FROM screenings.film_events
                 WHERE id = $1 AND created_by IS NULL AND created_by_name = 'ada'";
    assert_eq!(count(&db, going, event).await, 0);
    assert_eq!(count(&db, kept, event).await, 1);
}

// Integrity (screenings design sections 3, 4, 6 and 7)

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_a_participant_can_vote_and_only_on_a_candidate(db: PgPool) {
    films(&db).await;
    let ada = user(&db, "ada").await;
    let bob = user(&db, "bob").await;
    let night = night(&db, ada).await;
    join(&db, night, ada).await;
    add_candidate(&db, night, FILM, ada).await;

    assert!(
        vote(&db, night, FILM, bob).await.is_err(),
        "bob is no participant"
    );
    assert!(
        vote(&db, night, OTHER_FILM, ada).await.is_err(),
        "not a candidate"
    );
    vote(&db, night, FILM, ada).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn leaving_a_night_removes_the_votes(db: PgPool) {
    films(&db).await;
    let ada = user(&db, "ada").await;
    let night = night(&db, ada).await;
    join(&db, night, ada).await;
    add_candidate(&db, night, FILM, ada).await;
    vote(&db, night, FILM, ada).await.unwrap();

    sqlx::query("DELETE FROM screenings.night_participants WHERE night_id = $1")
        .bind(night)
        .execute(&db)
        .await
        .unwrap();

    let votes = "SELECT count(*) FROM screenings.night_votes WHERE night_id = $1";
    assert_eq!(count(&db, votes, night).await, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_on_a_night_or_an_event_cannot_be_deleted(db: PgPool) {
    films(&db).await;
    let ada = user(&db, "ada").await;
    let night = night(&db, ada).await;
    add_candidate(&db, night, OTHER_FILM, ada).await;
    event(&db, ada).await;

    for film in [FILM, OTHER_FILM] {
        let deleted = sqlx::query("DELETE FROM catalog.films WHERE id = $1")
            .bind(film)
            .execute(&db)
            .await;
        assert!(deleted.is_err(), "film {film} was deleted");
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_night_keeps_its_times_state_and_reason_consistent(db: PgPool) {
    let ada = user(&db, "ada").await;
    let night = night(&db, ada).await;
    let update = |sql: &'static str| sqlx::query(sql).bind(night).execute(&db);

    // N1: the deadline comes before the start.
    assert_check_violation(
        update("UPDATE screenings.movie_nights SET voting_deadline = starts_at WHERE id = $1")
            .await,
    );
    // Section 4: a state outside the diagram.
    assert_check_violation(
        update("UPDATE screenings.movie_nights SET state = 'paused' WHERE id = $1").await,
    );
    // A cancelled night has a reason, and only a cancelled night has one.
    assert_check_violation(
        update("UPDATE screenings.movie_nights SET state = 'cancelled' WHERE id = $1").await,
    );
    assert_check_violation(
        update("UPDATE screenings.movie_nights SET cancel_reason = 'creator' WHERE id = $1").await,
    );
    // V6: scheduled, live and ended nights have a winner and an end.
    assert_check_violation(
        update("UPDATE screenings.movie_nights SET state = 'scheduled' WHERE id = $1").await,
    );
    // Title: 1–80 characters.
    assert_check_violation(
        update("UPDATE screenings.movie_nights SET title = '' WHERE id = $1").await,
    );
    assert_check_violation(
        update("UPDATE screenings.movie_nights SET title = repeat('ş', 81) WHERE id = $1").await,
    );
    update("UPDATE screenings.movie_nights SET title = repeat('ş', 80) WHERE id = $1")
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_event_keeps_its_texts_and_cancellation_consistent(db: PgPool) {
    films(&db).await;
    let ada = user(&db, "ada").await;
    let event = event(&db, ada).await;
    let update = |sql: &'static str| sqlx::query(sql).bind(event).execute(&db);

    assert_check_violation(
        update("UPDATE screenings.film_events SET venue_name = repeat('a', 101) WHERE id = $1")
            .await,
    );
    assert_check_violation(
        update("UPDATE screenings.film_events SET venue_address = '' WHERE id = $1").await,
    );
    assert_check_violation(
        update("UPDATE screenings.film_events SET note = repeat('a', 501) WHERE id = $1").await,
    );
    assert_check_violation(
        update("UPDATE screenings.film_events SET cancelled_at = now() WHERE id = $1").await,
    );
    update(
        "UPDATE screenings.film_events SET cancelled_at = now(), cancel_reason = 'creator'
          WHERE id = $1",
    )
    .await
    .unwrap();
}

// BG-SCR-04: a winner is stored with how it was decided and its "yes" count.

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_winner_needs_a_decision_and_a_yes_count(db: PgPool) {
    films(&db).await;
    let ada = user(&db, "ada").await;
    let night = night(&db, ada).await;
    add_candidate(&db, night, FILM, ada).await;
    let decide = |sql: &'static str| sqlx::query(sql).bind(night).execute(&db);

    // A winner without a decision, or a decision without a yes count, is refused.
    assert_check_violation(
        decide(
            "UPDATE screenings.movie_nights SET state = 'scheduled', winner_film_id = 603, \
                ends_at = starts_at + interval '2 hours' WHERE id = $1",
        )
        .await,
    );
    assert_check_violation(
        decide(
            "UPDATE screenings.movie_nights SET state = 'scheduled', winner_film_id = 603, \
                ends_at = starts_at + interval '2 hours', decision = 'votes' WHERE id = $1",
        )
        .await,
    );
    // A decision outside the three, or a negative count.
    assert_check_violation(
        decide(
            "UPDATE screenings.movie_nights SET state = 'scheduled', winner_film_id = 603, \
                ends_at = starts_at + interval '2 hours', decision = 'luck', winner_yes = 1 \
                WHERE id = $1",
        )
        .await,
    );
    assert_check_violation(
        decide(
            "UPDATE screenings.movie_nights SET state = 'scheduled', winner_film_id = 603, \
                ends_at = starts_at + interval '2 hours', decision = 'votes', winner_yes = -1 \
                WHERE id = $1",
        )
        .await,
    );
    // No decision without a winner.
    assert_check_violation(
        decide(
            "UPDATE screenings.movie_nights SET decision = 'pick', winner_yes = 0 WHERE id = $1",
        )
        .await,
    );
    decide(
        "UPDATE screenings.movie_nights SET state = 'scheduled', winner_film_id = 603, \
            ends_at = starts_at + interval '2 hours', decision = 'votes', winner_yes = 2 \
            WHERE id = $1",
    )
    .await
    .unwrap();
}

// BG-SCR-06: a cancel note follows the canceller's name (ADR 0020) and is 1–200 characters.

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_note_needs_a_cancellers_name(db: PgPool) {
    films(&db).await;
    let ada = user(&db, "ada").await;
    let night = night(&db, ada).await;
    let event = event(&db, ada).await;
    let night_update = |sql: &'static str| sqlx::query(sql).bind(night).execute(&db);
    let event_update = |sql: &'static str| sqlx::query(sql).bind(event).execute(&db);

    assert_check_violation(
        night_update("UPDATE screenings.movie_nights SET cancel_note = 'Sick' WHERE id = $1").await,
    );
    assert_check_violation(
        event_update("UPDATE screenings.film_events SET cancel_note = 'Sick' WHERE id = $1").await,
    );
    assert_check_violation(
        night_update(
            "UPDATE screenings.movie_nights SET cancelled_by_name = 'ada', cancel_note = '' \
             WHERE id = $1",
        )
        .await,
    );
    assert_check_violation(
        night_update(
            "UPDATE screenings.movie_nights SET cancelled_by_name = 'ada', \
             cancel_note = repeat('ş', 201) WHERE id = $1",
        )
        .await,
    );
    night_update(
        "UPDATE screenings.movie_nights SET cancelled_by_name = 'ada', \
         cancel_note = repeat('ş', 200) WHERE id = $1",
    )
    .await
    .unwrap();
    event_update(
        "UPDATE screenings.film_events SET cancelled_by_name = 'ada', cancel_note = 'Sick' \
         WHERE id = $1",
    )
    .await
    .unwrap();
}
