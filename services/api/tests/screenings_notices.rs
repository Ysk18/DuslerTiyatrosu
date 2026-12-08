//! Screenings' notices reach the shared bus (`AppState::events`) and become notifications: a
//! new Movie Night tells the other room members (screenings design J2, FR-12.1).

use std::sync::Arc;

use api::AppState;
use chat::{RoomKind, testing as rooms};
use identity::mail::MemoryMailer;
use identity::testing::{register_and_verify, test_config};
use kernel::{Actor, DomainEvent, Role, SessionId};
use screenings::NewMovieNight;
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

fn actor(id: kernel::UserId) -> Actor {
    Actor {
        id,
        role: Role::User,
        session: SessionId(Uuid::now_v7()),
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_new_night_becomes_a_notification_for_the_other_members(db: PgPool) {
    let mailer = Arc::new(MemoryMailer::default());
    let state = AppState::new(db, test_config(), mailer.clone());
    let ada = actor(
        register_and_verify(
            &state.identity,
            &mailer,
            "ada@solaris.test",
            "ada",
            "a long password 1",
        )
        .await,
    );
    let bob = actor(
        register_and_verify(
            &state.identity,
            &mailer,
            "bob@solaris.test",
            "bob",
            "a long password 1",
        )
        .await,
    );
    let room = rooms::room(&state.chat, RoomKind::Private, ada.id, &[bob.id]).await;
    let mut events = state.events.subscribe();

    let now = OffsetDateTime::now_utc();
    let night = state
        .screenings
        .create_night(
            &ada,
            NewMovieNight {
                room,
                title: None,
                starts_at: now + Duration::days(2),
                voting_deadline: now + Duration::days(1),
            },
        )
        .await
        .unwrap();

    let notice = std::iter::from_fn(|| events.try_recv().ok())
        .find(|event| matches!(event, DomainEvent::ScreeningNotice { .. }))
        .expect("a screening notice on the shared bus");
    let DomainEvent::ScreeningNotice {
        kind,
        target,
        ref recipients,
        ..
    } = notice
    else {
        unreachable!()
    };
    assert_eq!(
        (kind, target, recipients.clone()),
        ("night_created", night.id.0, vec![bob.id])
    );

    // notification turns it into Bob's notification (FR-12.1).
    state.notification.handle_event(&notice).await.unwrap();
    let page = state.notification.list(&bob, 1).await.unwrap();
    assert_eq!(page.unread, 1);
}
