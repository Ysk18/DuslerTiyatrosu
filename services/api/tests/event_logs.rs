//! A failed event handler logs the error, never the event: a rating event names the user and
//! the film they rated, a room event names the member (SR-40, #293; no personal data in logs).

use std::sync::Arc;

use api::AppState;
use identity::{mail::MemoryMailer, testing};
use kernel::{DomainEvent, FilmId, RoomId, UserId};
use sqlx::PgPool;
use uuid::Uuid;

#[sqlx::test(migrator = "api::MIGRATOR")]
#[tracing_test::traced_test]
async fn a_failed_event_handler_logs_no_user_or_film(db: PgPool) {
    let state = AppState::new(
        db.clone(),
        testing::test_config(),
        Arc::new(MemoryMailer::default()),
    );
    // Every handler that touches the database fails from here on.
    db.close().await;
    let user = UserId(Uuid::from_u128(0x5ec0_0040));
    let film = FilmId(424_242);

    for event in [
        DomainEvent::RatingLogged { user, film },
        DomainEvent::RoomMemberLeft {
            room: RoomId(Uuid::from_u128(0x5ec0_0041)),
            user,
        },
    ] {
        api::jobs::forward(&state.recommender, &state.screenings, &event).await;
    }

    assert!(logs_contain("recommender could not handle an event"));
    assert!(logs_contain("screenings could not handle an event"));
    assert!(!logs_contain(&user.0.to_string()), "no user id");
    assert!(!logs_contain("424242"), "no film id");
}
