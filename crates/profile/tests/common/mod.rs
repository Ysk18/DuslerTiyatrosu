//! Helpers shared by the profile tests.

use std::sync::Arc;

use async_trait::async_trait;
use catalog::CatalogService;
use kernel::{AppError, EventBus, UserId};
use profile::{ProfileService, ProfileText, TextScreen};
use sqlx::PgPool;
use uuid::Uuid;

/// Inserts a verified account without a password and returns its id, so profile rows can
/// reference `identity.users` (ADR 0020). Nobody can log in as it.
///
/// TODO: use `identity::testing::user` once #78 brings it to `develop`; this is the same SQL.
pub async fn new_user(db: &PgPool) -> UserId {
    let id = Uuid::now_v7();
    // The random tail of the v7 id: unique, and within the 3-30 characters of a username.
    let username = format!("t_{}", &id.simple().to_string()[8..]);
    sqlx::query(
        "INSERT INTO identity.users (id, email, username, email_verified_at)
         VALUES ($1, $2, $3, now())",
    )
    .bind(id)
    .bind(format!("{username}@solaris.test"))
    .bind(&username)
    .execute(db)
    .await
    .expect("insert a test user");
    UserId(id)
}

/// A profile service over `db` with real identity and catalog services, as `services/api`
/// wires it.
pub fn profile_service(db: &PgPool, events: EventBus) -> ProfileService {
    let (identity, _) = identity::testing::test_service(db.clone());
    ProfileService::new(
        db.clone(),
        events,
        identity,
        identity::VerificationService::new(db.clone()),
        CatalogService::new(db.clone()),
        Arc::new(FakeScreen),
    )
}

/// Like [`profile_service`], with a match lookup bound into identity, so the `matches_only`
/// privacy level works: add mutual matches to the returned `Matches` (recommender's job in the
/// app).
#[allow(dead_code, reason = "only the privacy tests use it")]
pub fn profile_service_with_matches(
    db: &PgPool,
    events: EventBus,
) -> (ProfileService, identity::testing::Matches) {
    let (identity, _) = identity::testing::test_service(db.clone());
    let matches = identity::testing::Matches::default();
    identity.bind_relationships(Arc::new(matches.clone()));
    let service = ProfileService::new(
        db.clone(),
        events,
        identity,
        identity::VerificationService::new(db.clone()),
        CatalogService::new(db.clone()),
        Arc::new(FakeScreen),
    );
    (service, matches)
}

/// The word the fake content filter blocks.
pub const BLOCKED_WORD: &str = "forbiddenword";

/// A content filter that blocks every text containing [`BLOCKED_WORD`] and lets the rest through
/// (the real one is moderation's, through `services/api`).
pub struct FakeScreen;

#[async_trait]
impl TextScreen for FakeScreen {
    async fn screen(&self, _: UserId, _: ProfileText, text: &str) -> Result<(), AppError> {
        if text.contains(BLOCKED_WORD) {
            Err(AppError::Validation("blocked by the filter".to_owned()))
        } else {
            Ok(())
        }
    }
}
