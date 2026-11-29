use std::collections::HashMap;
use std::sync::Arc;

use catalog::CatalogService;
use chat::{ChatService, MessageSource, RoomSource};
use identity::{IdentityService, VerificationService, config::IdentityConfig, mail::Mailer};
use kernel::{EventBus, UserId};
use moderation::{ContentKind, ModerationService};
use notification::NotificationService;
use profile::ProfileService;
use realtime::Hub;
use recommender::RecommenderService;
use screenings::ScreeningsService;
use sqlx::PgPool;

use crate::adapters::{
    ModerationTextScreen, ProfileAboutSource, ProfileListSource, ProfileReviewSource,
};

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
    /// `main` passes the SMTP mailer; tests pass `identity::mail::MemoryMailer` and
    /// `identity::testing::test_config()`.
    pub fn new(db: PgPool, identity: IdentityConfig, mailer: Arc<dyn Mailer>) -> Self {
        let events = EventBus::default();
        let catalog = CatalogService::new(db.clone());
        let identity = IdentityService::new(db.clone(), identity, mailer, events.clone());
        let realtime = Hub::new();
        let moderation = ModerationService::new(db.clone(), identity.clone());
        let chat = ChatService::new(
            db.clone(),
            events.clone(),
            moderation.clone(),
            realtime.clone(),
        );
        // Moderation reads and removes chat content through these (moderation contract K5).
        moderation.set_source(ContentKind::Message, Arc::new(MessageSource::new(&chat)));
        moderation.set_source(ContentKind::Room, Arc::new(RoomSource::new(&chat)));
        let profile = ProfileService::new(
            db.clone(),
            events.clone(),
            identity.clone(),
            catalog.clone(),
            Arc::new(ModerationTextScreen::new(moderation.clone())),
        );
        // Profiles, reviews and lists (FR-15.6). The sources hold no `ProfileService`, so no
        // cycle. A photo store set later with `with_photo_store` must be set before this.
        moderation.set_source(
            ContentKind::User,
            Arc::new(ProfileAboutSource::new(profile.about_source())),
        );
        moderation.set_source(
            ContentKind::Review,
            Arc::new(ProfileReviewSource::new(profile.review_source())),
        );
        moderation.set_source(
            ContentKind::List,
            Arc::new(ProfileListSource::new(profile.list_source())),
        );
        Self {
            screenings: ScreeningsService::new(
                db.clone(),
                identity.clone(),
                chat.clone(),
                moderation.clone(),
                // Until recommender has group suggestions (NFR-22 fallback, screenings C3).
                Arc::new(screenings::PopularFilms::new(catalog.clone())),
            ),
            profile,
            identity,
            verification: VerificationService::new(db.clone()),
            moderation,
            // No ratings exist until profile's ratings table (WBS-8.1) is built; then an
            // adapter over `profile` replaces this empty source.
            recommender: RecommenderService::new(
                db.clone(),
                events.clone(),
                Arc::new(HashMap::<UserId, recommender::Ratings>::new()),
            )
            // Popular films for the fallback of every recommendation list (FR-10.4).
            .with_popular(Arc::new(catalog.clone())),
            notification: NotificationService::new(db.clone()),
            catalog,
            chat,
            realtime,
            events,
            db,
        }
    }
}
