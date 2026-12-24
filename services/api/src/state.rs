use std::sync::Arc;

use catalog::CatalogService;
use chat::{AccountDeletion, ChatService, MessageSource, RoomSource};
use identity::{
    AdminService, IdentityService, VerificationService, config::IdentityConfig, mail::Mailer,
};
use kernel::EventBus;
use moderation::{ContentKind, ModerationService};
use notification::NotificationService;
use profile::{ProfileService, S3PhotoStore, S3Settings};
use realtime::Hub;
use recommender::RecommenderService;
use screenings::ScreeningsService;
use sqlx::PgPool;

use crate::adapters::{
    MetInChatOrMatches, ModerationFilmScreen, ModerationTextScreen, NoticeSubjectsAdapter,
    ProfileAboutSource, ProfileChatPhotos, ProfileListSource, ProfileNotificationPhotos,
    ProfileRatingsSource, ProfileReviewSource, ProfileScreeningPhotos, WatchlistReleaseWatchers,
};
use crate::limits::RequestLimits;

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
    /// The admin panel (T-04): roles, suspensions, users, history and statistics.
    pub admin: AdminService,
    pub catalog: CatalogService,
    pub profile: ProfileService,
    pub moderation: ModerationService,
    pub recommender: RecommenderService,
    pub notification: NotificationService,
    pub chat: ChatService,
    pub screenings: ScreeningsService,
    /// Limits for every request (`limits.rs`); `main` replaces the defaults with the configured
    /// ones, tests with tighter ones.
    pub request_limits: RequestLimits,
}

impl AppState {
    /// `main` passes the SMTP mailer; tests pass `identity::mail::MemoryMailer` and
    /// `identity::testing::test_config()`.
    pub fn new(db: PgPool, identity: IdentityConfig, mailer: Arc<dyn Mailer>) -> Self {
        Self::with_photo_store(db, identity, mailer, None)
    }

    /// Like [`Self::new`], with profile photos in the S3 bucket `photo_store` names (`main`, from
    /// `S3_*`, issue #52). `None` keeps them in memory (`MemoryPhotoStore`): tests, and
    /// development without a bucket.
    pub fn with_photo_store(
        db: PgPool,
        identity: IdentityConfig,
        mailer: Arc<dyn Mailer>,
        photo_store: Option<S3Settings>,
    ) -> Self {
        let events = EventBus::default();
        let identity = IdentityService::new(db.clone(), identity, mailer, events.clone());
        let realtime = Hub::new();
        // Display names and photos on the staff tools' user cards (BG-STAFF-02, -04): one lookup
        // for both. It holds only the pool and the access policy, so no reference cycle.
        let profile_cards: Arc<dyn identity::ProfileCards> = Arc::new(
            profile::ProfileCardLookup::new(db.clone(), identity.policy()),
        );
        let moderation = ModerationService::new(db.clone(), identity.clone())
            .with_events(events.clone())
            .with_profile_cards(profile_cards.clone());
        let catalog = CatalogService::new(db.clone())
            .with_events(events.clone())
            .with_text_screen(Arc::new(ModerationFilmScreen(moderation.text_check())));
        // Application links also meet moderation's blocked domains (SEC-VER-02); decisions are
        // published on the shared bus after their commit.
        let verification = VerificationService::new(db.clone())
            .with_link_check(Arc::new(moderation.clone()))
            .with_events(events.clone())
            .with_profile_cards(profile_cards);
        // Built before chat, which asks recommender about matches. Their identity clones still
        // run chat's deletion step registered below: every clone shares the steps.
        let mut profile = ProfileService::new(
            db.clone(),
            events.clone(),
            identity.clone(),
            verification.clone(),
            catalog.clone(),
            Arc::new(ModerationTextScreen::new(moderation.clone())),
        );
        // The photo bucket goes in before anything holds a clone of profile (recommender's
        // ratings source, the moderation sources): `about_source` copies the store, and a
        // moderator's removal must delete the file from the bucket.
        if let Some(settings) = photo_store {
            profile = profile.with_photo_store(Arc::new(S3PhotoStore::new(settings)));
        }
        // Ratings and watched films come from profile (recommender D10).
        let recommender = RecommenderService::new(
            db.clone(),
            events.clone(),
            Arc::new(ProfileRatingsSource::new(profile.clone())),
        )
        // Popular films for the fallback of every recommendation list (FR-10.4).
        .with_popular(Arc::new(catalog.clone()))
        // Names, blue ticks and the access policy of the match routes; film posters.
        .with_people(identity.clone(), verification.clone())
        .with_film_summaries(catalog.clone())
        // Display names on twin, request and match cards (BG-SOC-02).
        .with_display_names(profile.clone());
        // Built before chat, which holds it (BG-CHAT-14). The subjects adapter holds pool-only
        // lookups for chat and screenings, so there is no reference cycle.
        let notification = NotificationService::new(
            db.clone(),
            identity.clone(),
            verification.clone(),
            realtime.clone(),
        )
        // Release-day reminders (FR-06.7): profile's watchlists, catalog's titles.
        .with_release_watchers(Arc::new(WatchlistReleaseWatchers::new(
            profile.clone(),
            catalog.clone(),
        )))
        // The names of a notice's room, night, event, review or list (BG-SOC-07).
        .with_subjects(Arc::new(NoticeSubjectsAdapter::new(
            chat::RoomNames::new(db.clone()),
            screenings::ScreeningSubjects::new(db.clone()),
            profile.clone(),
            catalog.clone(),
        )))
        // The profile photos of the users notices are about (#485).
        .with_photos(Arc::new(ProfileNotificationPhotos::new(profile.clone())));
        // Chat asks recommender whether two users are matched (FR-11.12).
        let chat = ChatService::new(
            db.clone(),
            events.clone(),
            moderation.clone(),
            realtime.clone(),
            identity.clone(),
            verification.clone(),
            recommender.clone(),
        )
        // Profile photos on chat's names (BG-CHAT-01).
        .with_photos(Arc::new(ProfileChatPhotos::new(profile.clone())))
        // Reading a conversation marks its message notice read (BG-CHAT-14).
        .with_notifications(notification.clone());
        // Moderation reads and removes chat content through these (moderation contract K5).
        moderation.set_source(ContentKind::Message, Arc::new(MessageSource::new(&chat)));
        moderation.set_source(ContentKind::Room, Arc::new(RoomSource::new(&chat)));
        // Who has met whom, so a user is reported after a block or with a private profile (SR-20).
        moderation.set_encounters(Arc::new(MetInChatOrMatches::new(
            chat::SharedRooms::new(db.clone()),
            recommender.match_lookup(),
        )));
        // And screenings' nights and events (screenings design M2).
        moderation.set_source(
            ContentKind::MovieNight,
            Arc::new(screenings::MovieNightSource::new(
                db.clone(),
                chat::RoomAccess::new(&chat),
            )),
        );
        moderation.set_source(
            ContentKind::FilmEvent,
            Arc::new(screenings::FilmEventSource::new(
                db.clone(),
                chat::RoomAccess::new(&chat),
            )),
        );
        // Account deletion runs chat's step in its transaction: rooms pass to the next owner,
        // private conversations close (ADR 0023, FR-11.7).
        let identity = identity.with_deletion_step(Arc::new(AccountDeletion::new(&chat)));
        // The link index keeps only a deleted account's nights and events (SR-22, #424 review).
        let identity = identity.with_deletion_step(Arc::new(moderation::AccountDeletion::new()));
        // Profiles, reviews and lists (FR-15.6). The sources hold no `ProfileService`, so no
        // cycle.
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
        // The `matches_only` privacy level asks recommender's matches (spec §11.2). The lookup
        // holds only the pool, so no reference cycle; every identity clone made above sees it.
        identity.bind_relationships(Arc::new(recommender.match_lookup()));
        // The admin statistics: each area counts its own records (ADR 0026). The sources hold
        // only the pool, so no reference cycle.
        let admin = AdminService::new(identity.clone(), verification.clone())
            .with_stats_source(Arc::new(profile::ProfileCounts::new(db.clone())))
            .with_stats_source(Arc::new(chat::ChatCounts::new(db.clone())))
            .with_stats_source(Arc::new(screenings::ScreeningsCounts::new(db.clone())))
            .with_stats_source(Arc::new(moderation::ModerationCounts::new(db.clone())));
        Self {
            screenings: ScreeningsService::new(
                db.clone(),
                identity.clone(),
                verification.clone(),
                catalog.clone(),
                chat.clone(),
                moderation.clone(),
                // The Movie Night candidates (screenings C3, FR-10.3).
                Arc::new(screenings::RecommendedFilms::new(recommender.clone())),
            )
            // The Movie Night and Film Event notices (screenings J2) for notification.
            .with_events(events.clone())
            // The profile photos next to the names (#483).
            .with_photos(Arc::new(ProfileScreeningPhotos::new(profile.clone()))),
            notification,
            identity,
            verification,
            admin,
            moderation,
            recommender,
            profile,
            catalog,
            chat,
            realtime,
            events,
            db,
            request_limits: RequestLimits::default(),
        }
    }
}
