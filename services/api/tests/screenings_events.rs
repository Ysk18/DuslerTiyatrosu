//! `services/api` forwards chat's room events to screenings (screenings design A3): a member
//! who leaves a room through chat leaves its open Movie Nights.

use std::sync::Arc;

use api::AppState;
use chat::{RoomKind, testing as rooms};
use identity::{mail::MemoryMailer, testing};
use kernel::{Actor, Role, SessionId, UserId};
use screenings::NewMovieNight;
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

const PASSWORD: &str = "correct horse battery staple";

fn actor(id: UserId) -> Actor {
    Actor {
        id,
        role: Role::User,
        session: SessionId(Uuid::now_v7()),
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn leaving_a_room_in_chat_leaves_its_movie_nights(db: PgPool) {
    let mailer = Arc::new(MemoryMailer::default());
    let state = AppState::new(db, testing::test_config(), mailer.clone());
    api::jobs::spawn(&state);
    let mut users = Vec::new();
    for name in ["ada", "bob"] {
        let id = testing::register_and_verify(
            &state.identity,
            &mailer,
            &format!("{name}@solaris.test"),
            name,
            PASSWORD,
        )
        .await;
        users.push(actor(id));
    }
    let (ada, bob) = (&users[0], &users[1]);
    let room = rooms::room(&state.chat, RoomKind::Private, ada.id, &[bob.id]).await;
    let now = OffsetDateTime::now_utc();
    let night = state
        .screenings
        .create_night(
            ada,
            NewMovieNight {
                room,
                title: None,
                starts_at: now + Duration::days(2),
                voting_deadline: now + Duration::days(1),
            },
        )
        .await
        .unwrap();
    state.screenings.join_night(bob, night.id).await.unwrap();

    state.chat.leave_room(bob, room).await.unwrap();

    // The event is handled in the background; wait for it, at most five seconds.
    for _ in 0..100 {
        let seen = state.screenings.movie_night(ada, night.id).await.unwrap();
        if seen.participant_count == 1 {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("bob is still taking part after leaving the room");
}
