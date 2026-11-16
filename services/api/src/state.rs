use std::sync::Arc;

use catalog::CatalogService;
use chat::{ChatService, MessageSource, RoomSource};
use identity::IdentityService;
use kernel::EventBus;
use moderation::{ContentKind, ModerationService};
use notification::NotificationService;
use profile::ProfileService;
use realtime::Hub;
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
    /// The WebSocket hub (WBS-16.6): `/ws` registers connections, the areas publish to it.
    pub realtime: Hub,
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
    pub fn new(db: PgPool) -> Self {
        let events = EventBus::default();
        let realtime = Hub::new();
        let moderation = ModerationService::new(db.clone());
        let chat = ChatService::new(
            db.clone(),
            events.clone(),
            moderation.clone(),
            realtime.clone(),
        );
        // Moderation reads and removes chat content through these (moderation contract K5).
        moderation.set_source(ContentKind::Message, Arc::new(MessageSource(chat.clone())));
        moderation.set_source(ContentKind::Room, Arc::new(RoomSource(chat.clone())));
        Self {
            identity: IdentityService::new(db.clone()),
            catalog: CatalogService::new(db.clone()),
            profile: ProfileService::new(db.clone()),
            recommender: RecommenderService::new(db.clone()),
            notification: NotificationService::new(db.clone()),
            screenings: ScreeningsService::new(db.clone()),
            moderation,
            chat,
            realtime,
            events,
            db,
        }
    }
}
