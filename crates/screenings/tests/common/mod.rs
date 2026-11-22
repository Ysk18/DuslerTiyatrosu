//! Shared set-up of the screenings use-case tests: real users (the tables reference
//! `identity.users`), catalogue films, chat rooms from `chat::testing`, and a fixed clock.

#![allow(dead_code, reason = "each test file uses a different part")]

use std::sync::Arc;

use chat::{ChatService, RoomKind, testing as rooms};
use identity::IdentityService;
use identity::testing::{FixedClock, register_and_verify, test_service};
use kernel::{Actor, AppError, FilmId, Role, RoomId, SessionId, UserId};
use moderation::ModerationService;
use screenings::ScreeningsService;
use sqlx::PgPool;
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

pub const PASSWORD: &str = "correct horse battery staple";
pub const NOW: OffsetDateTime = datetime!(2026-11-23 18:00 UTC);
pub const MATRIX: FilmId = FilmId(603);
pub const INCEPTION: FilmId = FilmId(27205);
pub const ALIEN: FilmId = FilmId(348);

pub struct World {
    pub db: PgPool,
    pub identity: IdentityService,
    pub chat: ChatService,
    pub screenings: ScreeningsService,
    pub clock: FixedClock,
}

impl World {
    pub async fn new(db: PgPool) -> Self {
        let (identity, _) = test_service(db.clone());
        let chat = ChatService::new(db.clone());
        let moderation = ModerationService::new(db.clone());
        let clock = FixedClock::new(NOW);
        let screenings =
            ScreeningsService::new(db.clone(), identity.clone(), chat.clone(), moderation)
                .with_clock(Arc::new(clock.clone()));
        for (film, title) in [
            (MATRIX, "The Matrix"),
            (INCEPTION, "Inception"),
            (ALIEN, "Alien"),
        ] {
            sqlx::query(
                "INSERT INTO catalog.films (id, title, original_title) VALUES ($1, $2, $2)",
            )
            .bind(film.0)
            .bind(title)
            .execute(&db)
            .await
            .expect("insert a film");
        }
        Self {
            db,
            identity,
            chat,
            screenings,
            clock,
        }
    }

    /// A verified user with the `User` role, as an actor.
    pub async fn user(&self, name: &str) -> Actor {
        let (identity, mailer) = test_service(self.db.clone());
        let id = register_and_verify(
            &identity,
            &mailer,
            &format!("{name}@solaris.test"),
            name,
            PASSWORD,
        )
        .await;
        actor(id)
    }

    /// A private room of `owner` with `members`.
    pub async fn room(&self, owner: &Actor, members: &[&Actor]) -> RoomId {
        let members: Vec<UserId> = members.iter().map(|m| m.id).collect();
        rooms::room(&self.chat, RoomKind::Private, owner.id, &members).await
    }

    pub fn advance(&self, duration: time::Duration) {
        self.clock.advance(duration.whole_seconds());
    }
}

pub fn actor(id: UserId) -> Actor {
    Actor {
        id,
        role: Role::User,
        session: SessionId(Uuid::now_v7()),
    }
}

pub fn assert_not_found<T: std::fmt::Debug>(result: Result<T, AppError>) {
    assert!(
        matches!(result, Err(AppError::NotFound)),
        "expected NotFound, got {result:?}"
    );
}

pub fn assert_forbidden<T: std::fmt::Debug>(result: Result<T, AppError>) {
    assert!(
        matches!(result, Err(AppError::Forbidden)),
        "expected Forbidden, got {result:?}"
    );
}

pub fn assert_conflict<T: std::fmt::Debug>(result: Result<T, AppError>) {
    assert!(
        matches!(result, Err(AppError::Conflict(_))),
        "expected Conflict, got {result:?}"
    );
}

/// The message of a `Validation` error.
pub fn validation<T: std::fmt::Debug>(result: Result<T, AppError>) -> String {
    match result {
        Err(AppError::Validation(message)) => message,
        other => panic!("expected Validation, got {other:?}"),
    }
}
