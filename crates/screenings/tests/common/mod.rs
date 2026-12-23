//! Shared set-up of the screenings use-case tests: real users (the tables reference
//! `identity.users`), catalogue films, chat rooms from `chat::testing`, and a fixed clock.

#![allow(dead_code, reason = "each test file uses a different part")]

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;

use chat::{ChatService, RoomKind, testing as rooms};
use identity::testing::{FixedClock, register_and_verify, test_service};
use identity::{AccountType, ApplicationForm, IdentityService, VerificationService};
use kernel::{Actor, AppError, FilmId, Role, RoomId, SessionId, UserId};
use moderation::ModerationService;
use realtime::{Connection, Hub, Outgoing};
use screenings::{GroupFilms, ScreeningUser, ScreeningsService, TieScore};
use sqlx::PgPool;
use time::OffsetDateTime;
use time::macros::datetime;
use uuid::Uuid;

pub const PASSWORD: &str = "correct horse battery staple";
pub const NOW: OffsetDateTime = datetime!(2026-11-23 18:00 UTC);
pub const MATRIX: FilmId = FilmId(603);
pub const INCEPTION: FilmId = FilmId(27205);
pub const ALIEN: FilmId = FilmId(348);
/// Twelve more catalogue films, `FilmId(1)` to `FilmId(12)`, for full candidate lists.
pub const MORE_FILMS: std::ops::RangeInclusive<i64> = 1..=12;

/// The group suggestions the tests control (screenings design C3). Answers what it was told,
/// or fails when `down` is set (C4).
#[derive(Default)]
pub struct FakeFilms {
    pub answers: Mutex<Vec<FilmId>>,
    pub down: Mutex<bool>,
    /// The groups it was asked about, in order.
    pub asked: Mutex<Vec<Vec<UserId>>>,
    /// The group scores it gives for a tie (V4); `None` is an unavailable engine.
    pub scores: Mutex<Option<HashMap<FilmId, TieScore>>>,
    /// The groups it was asked to score, in order.
    pub scored: Mutex<Vec<Vec<UserId>>>,
}

impl FakeFilms {
    pub fn answer(&self, films: &[FilmId]) {
        *self.answers.lock().unwrap() = films.to_vec();
    }

    pub fn set_down(&self, down: bool) {
        *self.down.lock().unwrap() = down;
    }

    pub fn score(&self, scores: &[(FilmId, f64)]) {
        *self.scores.lock().unwrap() = Some(
            scores
                .iter()
                .map(|&(film, mean)| {
                    (
                        film,
                        TieScore {
                            passes_floor: true,
                            mean,
                        },
                    )
                })
                .collect(),
        );
    }

    pub fn last_scored_group(&self) -> Vec<UserId> {
        self.scored
            .lock()
            .unwrap()
            .last()
            .cloned()
            .unwrap_or_default()
    }

    pub fn last_group(&self) -> Vec<UserId> {
        self.asked
            .lock()
            .unwrap()
            .last()
            .cloned()
            .unwrap_or_default()
    }
}

#[async_trait]
impl GroupFilms for FakeFilms {
    async fn suggestions(
        &self,
        group: &[UserId],
        exclude: &[FilmId],
        limit: usize,
    ) -> Result<Vec<FilmId>, AppError> {
        self.asked.lock().unwrap().push(group.to_vec());
        if *self.down.lock().unwrap() {
            return Err(AppError::internal("recommender down"));
        }
        let answers = self.answers.lock().unwrap().clone();
        Ok(answers
            .into_iter()
            .filter(|film| !exclude.contains(film))
            .take(limit)
            .collect())
    }

    async fn scores(
        &self,
        group: &[UserId],
        films: &[FilmId],
    ) -> Result<Option<HashMap<FilmId, TieScore>>, AppError> {
        self.scored.lock().unwrap().push(group.to_vec());
        Ok(self.scores.lock().unwrap().clone().map(|scores| {
            scores
                .into_iter()
                .filter(|(film, _)| films.contains(film))
                .collect()
        }))
    }
}

pub struct World {
    pub db: PgPool,
    /// Chat's hub: the tests watch the live updates on it (design J3).
    pub hub: Hub,
    pub identity: IdentityService,
    pub chat: ChatService,
    pub screenings: ScreeningsService,
    /// The moderation service screenings screens its texts with (SR-02 tests).
    pub moderation: ModerationService,
    pub clock: FixedClock,
    pub films: Arc<FakeFilms>,
    /// The shared event bus: the tests read the published `ScreeningNotice`s (design J2).
    pub bus: kernel::EventBus,
}

impl World {
    pub async fn new(db: PgPool) -> Self {
        let (identity, _) = test_service(db.clone());
        let moderation = ModerationService::new(db.clone(), identity.clone());
        let hub = Hub::new();
        let chat = ChatService::new(
            db.clone(),
            kernel::EventBus::default(),
            moderation.clone(),
            hub.clone(),
            identity.clone(),
            VerificationService::new(db.clone()),
            // Without ratings: chat asks it only about matches, for private conversations.
            recommender::RecommenderService::new(
                db.clone(),
                kernel::EventBus::default(),
                Arc::new(std::collections::HashMap::<
                    kernel::UserId,
                    recommender::Ratings,
                >::new()),
            ),
        );
        let clock = FixedClock::new(NOW);
        let films = Arc::new(FakeFilms::default());
        let bus = kernel::EventBus::default();
        let screenings = ScreeningsService::new(
            db.clone(),
            identity.clone(),
            VerificationService::new(db.clone()),
            catalog::CatalogService::new(db.clone()),
            chat.clone(),
            moderation.clone(),
            films.clone(),
        )
        .with_clock(Arc::new(clock.clone()))
        .with_events(bus.clone());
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
        sqlx::query(
            "INSERT INTO catalog.films (id, title, original_title)
             SELECT n, 'Film ' || n, 'Film ' || n FROM generate_series($1::bigint, $2::bigint) n",
        )
        .bind(MORE_FILMS.start())
        .bind(MORE_FILMS.end())
        .execute(&db)
        .await
        .expect("insert more films");
        Self {
            db,
            hub,
            identity,
            chat,
            screenings,
            moderation,
            clock,
            films,
            bus,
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

    /// Gives `who` the blue tick through an application an admin approves (T-03).
    pub async fn verify(&self, who: &Actor) {
        let verification = VerificationService::new(self.db.clone());
        let application = verification
            .apply(
                who,
                ApplicationForm {
                    account_type: AccountType::FilmClub,
                    description: "A film club that meets every Friday night.".into(),
                    link: "https://example.org/club".into(),
                },
            )
            .await
            .expect("apply for the blue tick");
        let suffix = &Uuid::now_v7().simple().to_string()[20..];
        let admin = self.user(&format!("admin{suffix}")).await;
        identity::testing::set_role(&self.db, admin.id, Role::Admin).await;
        let admin = Actor {
            role: Role::Admin,
            ..admin
        };
        verification
            .approve(&admin, application.id)
            .await
            .expect("approve the blue tick");
    }

    /// A connection of `who` with `room` open, as the app has it on screen.
    pub fn watch(&self, who: &Actor, room: RoomId) -> Connection {
        let connection = self.hub.connect(who.id, SessionId(Uuid::now_v7()));
        self.hub.join_room(who.id, room);
        connection
    }

    /// Starts listening to the bus: the notices published from now on.
    pub fn listen(&self) -> tokio::sync::broadcast::Receiver<kernel::DomainEvent> {
        self.bus.subscribe()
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

/// Gives `film` a release date and a poster, as the catalogue import would.
pub async fn describe_film(db: &PgPool, film: FilmId, released: &str, poster: &str) {
    sqlx::query("UPDATE catalog.films SET release_date = $2::date, poster_path = $3 WHERE id = $1")
        .bind(film.0)
        .bind(released)
        .bind(poster)
        .execute(db)
        .await
        .unwrap();
}

/// The user ids of a participant or going list, in its order.
pub fn ids(users: &[ScreeningUser]) -> Vec<UserId> {
    users.iter().map(|user| user.id).collect()
}

pub fn assert_validation<T: std::fmt::Debug>(result: Result<T, AppError>) {
    assert!(
        matches!(result, Err(AppError::Validation(_))),
        "expected Validation, got {result:?}"
    );
}

/// The frames `connection` received so far, as `(kind, data)`.
pub fn frames(connection: &mut Connection) -> Vec<(String, serde_json::Value)> {
    let mut frames = Vec::new();
    while let Ok(outgoing) = connection.try_recv() {
        if let Outgoing::Frame(envelope) = outgoing {
            frames.push((envelope.kind, envelope.data));
        }
    }
    frames
}

/// One published `ScreeningNotice`: its kind, target and recipients (sorted).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub kind: &'static str,
    pub target: Uuid,
    pub recipients: Vec<UserId>,
}

/// The `ScreeningNotice`s published since `rx` started listening, in order.
pub fn notices(rx: &mut tokio::sync::broadcast::Receiver<kernel::DomainEvent>) -> Vec<Notice> {
    let mut found = Vec::new();
    while let Ok(event) = rx.try_recv() {
        if let kernel::DomainEvent::ScreeningNotice {
            kind,
            target,
            mut recipients,
            ..
        } = event
        {
            recipients.sort_by_key(|user| user.0);
            found.push(Notice {
                kind,
                target,
                recipients,
            });
        }
    }
    found
}

/// `users`, sorted as [`notices`] sorts the recipients.
pub fn sorted(users: &[&Actor]) -> Vec<UserId> {
    let mut ids: Vec<UserId> = users.iter().map(|user| user.id).collect();
    ids.sort_by_key(|user| user.0);
    ids
}
