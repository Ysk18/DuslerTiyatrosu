use std::collections::HashMap;
use std::sync::Arc;

use catalog::CatalogService;
use chat::ChatService;
use identity::{IdentityService, config::IdentityConfig, mail::Mailer};
use kernel::{EventBus, UserId};
use moderation::ModerationService;
use notification::NotificationService;
use profile::ProfileService;
use recommender::RecommenderService;
use screenings::ScreeningsService;
use sqlx::PgPool;

/// Every service of the application, built once at startup.
///
/// This is the only place where areas are wired together: when a service needs another one
/// (or a trait implementation such as `identity::RelationshipLookup`), pass it in here, in
/// dependency order.
#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub events: EventBus,
    pub identity: IdentityService,
    pub catalog: CatalogService,
    pub profile: ProfileService,
    pub moderation: ModerationService,
    pub recommender: RecommenderService,
    pub notification: NotificationService,
    pub chat: ChatService,
    pub screenings: ScreeningsService,
}

impl AppState {
    /// `main` passes the SMTP mailer; tests pass `identity::mail::MemoryMailer` and
    /// `identity::testing::test_config()`.
    pub fn new(db: PgPool, identity: IdentityConfig, mailer: Arc<dyn Mailer>) -> Self {
        let events = EventBus::default();
        let identity = IdentityService::new(db.clone(), identity, mailer, events.clone());
        let moderation = ModerationService::new(db.clone());
        let chat = ChatService::new(db.clone());
        let catalog = CatalogService::new(db.clone());
        Self {
            screenings: ScreeningsService::new(
                db.clone(),
                identity.clone(),
                chat.clone(),
                moderation.clone(),
                // Until recommender has group suggestions (NFR-22 fallback, screenings C3).
                Arc::new(screenings::PopularFilms::new(catalog.clone())),
            ),
            identity,
            catalog,
            profile: ProfileService::new(db.clone()),
            moderation,
            // No ratings exist until profile's ratings table (WBS-8.1) is built; then an
            // adapter over `profile` replaces this empty source.
            recommender: RecommenderService::new(
                db.clone(),
                events.clone(),
                Arc::new(HashMap::<UserId, recommender::Ratings>::new()),
            ),
            notification: NotificationService::new(db.clone()),
            chat,
            events,
            db,
        }
    }
}
