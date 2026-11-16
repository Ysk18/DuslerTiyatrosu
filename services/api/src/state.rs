use catalog::CatalogService;
use chat::ChatService;
use identity::{IdentityService, VerificationService};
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
    /// Verified accounts (T-03): the blue tick and who may open public rooms.
    pub verification: VerificationService,
    pub catalog: CatalogService,
    pub profile: ProfileService,
    pub moderation: ModerationService,
    pub recommender: RecommenderService,
    pub notification: NotificationService,
    pub chat: ChatService,
    pub screenings: ScreeningsService,
}

impl AppState {
    pub fn new(db: PgPool) -> Self {
        Self {
            events: EventBus::default(),
            identity: IdentityService::new(db.clone()),
            verification: VerificationService::new(db.clone()),
            catalog: CatalogService::new(db.clone()),
            profile: ProfileService::new(db.clone()),
            moderation: ModerationService::new(db.clone()),
            recommender: RecommenderService::new(db.clone()),
            notification: NotificationService::new(db.clone()),
            chat: ChatService::new(db.clone()),
            screenings: ScreeningsService::new(db.clone()),
            db,
        }
    }
}
