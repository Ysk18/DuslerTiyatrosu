use std::sync::Arc;

use catalog::CatalogService;
use chat::ChatService;
use identity::{IdentityService, config::IdentityConfig, mail::Mailer};
use kernel::EventBus;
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
        Self {
            moderation: ModerationService::new(db.clone(), identity.clone()),
            identity,
            events,
            catalog: CatalogService::new(db.clone()),
            profile: ProfileService::new(db.clone()),
            recommender: RecommenderService::new(db.clone()),
            notification: NotificationService::new(db.clone()),
            chat: ChatService::new(db.clone()),
            screenings: ScreeningsService::new(db.clone()),
            db,
        }
    }
}
