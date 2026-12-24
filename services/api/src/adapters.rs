//! Implementations of one area's port by another area in the same layer. Such areas cannot
//! depend on each other, so the adapter lives here, where every area is visible.

use std::collections::{HashMap, HashSet};

use async_trait::async_trait;
use catalog::{CatalogService, FilmTextScreen};
use chat::{ChatPhotos, RoomNames};
use kernel::{Actor, AppError, FilmId, Role, SessionId, UserId};
use moderation::{
    ContentContext, ContentKind, ContentRef, ContentSnapshot, ContentSource, ContextReview,
    ModerationService,
};
use notification::{
    NoticeSubjects, NotificationPhotos, ReleaseWatchers, ReleasedFilm, Subject, SubjectFilm,
    SubjectOf,
};
use profile::{AboutSource, ListSource, ProfileService, ProfileText, ReviewSource, TextScreen};
use recommender::{Ratings, RatingsSource};
use screenings::{ScreeningPhotos, ScreeningSubjects};
use uuid::Uuid;

/// `profile`'s text screen, implemented by the moderation filter (moderation contract, K1).
#[derive(Clone)]
pub struct ModerationTextScreen {
    moderation: ModerationService,
}

impl ModerationTextScreen {
    pub fn new(moderation: ModerationService) -> Self {
        Self { moderation }
    }
}

#[async_trait]
impl TextScreen for ModerationTextScreen {
    async fn screen(
        &self,
        author: UserId,
        target: ProfileText,
        text: &str,
    ) -> Result<(), AppError> {
        let target = match target {
            ProfileText::Profile(user) => ContentRef {
                kind: ContentKind::User,
                id: user.0,
            },
            ProfileText::Review(id) => ContentRef {
                kind: ContentKind::Review,
                id,
            },
            ProfileText::List(id) => ContentRef {
                kind: ContentKind::List,
                id,
            },
        };
        self.moderation.screen(author, target, text).await
    }
}

/// `catalog`'s screen for upcoming films from TMDB, by the same filter (SEC-CAT-06). It holds
/// only the word lists, not the `ModerationService`: moderation's review source holds catalog,
/// and the service would close a reference cycle that keeps the state alive.
#[derive(Clone)]
pub struct ModerationFilmScreen(pub moderation::TextCheck);

impl FilmTextScreen for ModerationFilmScreen {
    fn allows(&self, text: &str) -> bool {
        self.0.allows(text)
    }
}

/// Moderation's `ContentSource` for reviews (`ContentKind::Review`, K5), over profile's
/// [`ReviewSource`]. It only maps types: the rules are profile's.
#[derive(Clone)]
pub struct ProfileReviewSource {
    reviews: ReviewSource,
}

impl ProfileReviewSource {
    pub fn new(reviews: ReviewSource) -> Self {
        Self { reviews }
    }
}

#[async_trait]
impl ContentSource for ProfileReviewSource {
    async fn snapshot(&self, viewer: &Actor, id: Uuid) -> Result<ContentSnapshot, AppError> {
        let (author, text) = self.reviews.snapshot(viewer, id).await?;
        Ok(ContentSnapshot::by(author, text))
    }

    async fn remove(&self, id: Uuid) -> Result<(), AppError> {
        self.reviews.remove(id).await
    }

    async fn restore(&self, id: Uuid) -> Result<(), AppError> {
        self.reviews.restore(id).await
    }

    /// The review's film, rating and spoiler mark for the queue panel (BG-STAFF-05); `around`
    /// does not apply to a review.
    async fn context(&self, id: Uuid, _around: u8) -> Result<Option<ContentContext>, AppError> {
        Ok(self.reviews.context(id).await?.map(|facts| ContentContext {
            room: None,
            around: Vec::new(),
            review: Some(ContextReview {
                entry: facts.entry,
                film: facts.film,
                film_title: facts.film_title,
                film_year: facts.film_year,
                half_stars: facts.half_stars,
                spoiler: facts.spoiler,
                watched_on: facts.watched_on,
            }),
            screening: None,
        }))
    }
}

/// The recommender's `RatingsSource` over profile's ratings and diary (recommender design D10):
/// matching and recommendations read the ratings users log, and leave out every film a user
/// rated or logged. `recommender` is a layer above `profile` and could call it directly; the
/// port keeps its rule "ratings only through `RatingsSource`", and this adapter only forwards.
#[derive(Clone)]
pub struct ProfileRatingsSource {
    profile: ProfileService,
}

impl ProfileRatingsSource {
    pub fn new(profile: ProfileService) -> Self {
        Self { profile }
    }
}

#[async_trait]
impl RatingsSource for ProfileRatingsSource {
    async fn all_ratings(&self) -> Result<HashMap<UserId, Ratings>, AppError> {
        self.profile.all_ratings().await
    }

    async fn ratings_of(&self, users: &[UserId]) -> Result<HashMap<UserId, Ratings>, AppError> {
        self.profile.ratings_of(users).await
    }

    async fn watched_films(
        &self,
        users: &[UserId],
    ) -> Result<HashMap<UserId, HashSet<FilmId>>, AppError> {
        self.profile.watched_films(users).await
    }
}

/// Moderation's `ContentSource` for custom lists (`ContentKind::List`, K5), over profile's
/// [`ListSource`].
#[derive(Clone)]
pub struct ProfileListSource {
    lists: ListSource,
}

impl ProfileListSource {
    pub fn new(lists: ListSource) -> Self {
        Self { lists }
    }
}

#[async_trait]
impl ContentSource for ProfileListSource {
    async fn snapshot(&self, viewer: &Actor, id: Uuid) -> Result<ContentSnapshot, AppError> {
        let (author, text) = self.lists.snapshot(viewer, id).await?;
        Ok(ContentSnapshot::by(author, text))
    }

    async fn remove(&self, id: Uuid) -> Result<(), AppError> {
        self.lists.remove(id).await
    }

    async fn restore(&self, id: Uuid) -> Result<(), AppError> {
        self.lists.restore(id).await
    }
}

/// Moderation's `ContentSource` for a user's profile (`ContentKind::User`, K5): display name,
/// bio and photo, over profile's [`AboutSource`]. The content id is the `UserId`.
#[derive(Clone)]
pub struct ProfileAboutSource {
    profiles: AboutSource,
}

impl ProfileAboutSource {
    pub fn new(profiles: AboutSource) -> Self {
        Self { profiles }
    }
}

#[async_trait]
impl ContentSource for ProfileAboutSource {
    async fn snapshot(&self, viewer: &Actor, id: Uuid) -> Result<ContentSnapshot, AppError> {
        let (author, text) = self.profiles.snapshot(viewer, id).await?;
        Ok(ContentSnapshot::by(author, text))
    }

    async fn remove(&self, id: Uuid) -> Result<(), AppError> {
        self.profiles.remove(id).await
    }

    async fn restore(&self, id: Uuid) -> Result<(), AppError> {
        self.profiles.restore(id).await
    }
}

/// Notification's [`ReleaseWatchers`] (FR-06.7): the watchlists are profile's, the title is
/// catalog's.
#[derive(Clone)]
pub struct WatchlistReleaseWatchers {
    profile: ProfileService,
    catalog: CatalogService,
}

impl WatchlistReleaseWatchers {
    pub fn new(profile: ProfileService, catalog: CatalogService) -> Self {
        Self { profile, catalog }
    }
}

#[async_trait]
impl ReleaseWatchers for WatchlistReleaseWatchers {
    async fn released(&self, film: FilmId) -> Result<Option<ReleasedFilm>, AppError> {
        let Some(summary) = self.catalog.summaries(&[film]).await?.remove(&film) else {
            return Ok(None);
        };
        let watchers = self
            .profile
            .watchers(&[film])
            .await?
            .into_iter()
            .map(|(user, _)| user)
            .collect();
        Ok(Some(ReleasedFilm {
            title: summary.title,
            poster_path: summary.poster_path,
            watchers,
        }))
    }
}

/// Chat's `ChatPhotos` over profile's photo versions (BG-CHAT-01): the lobby's privacy rule for
/// the viewer is profile's. It only forwards.
#[derive(Clone)]
pub struct ProfileChatPhotos {
    profile: ProfileService,
}

impl ProfileChatPhotos {
    pub fn new(profile: ProfileService) -> Self {
        Self { profile }
    }
}

#[async_trait]
impl ChatPhotos for ProfileChatPhotos {
    async fn photo_versions(
        &self,
        viewer: Option<&Actor>,
        users: &[UserId],
    ) -> Result<HashMap<UserId, String>, AppError> {
        self.profile.photo_versions(viewer, users).await
    }
}

/// Screenings' `ScreeningPhotos` over profile's photo versions (#483): the lobby's privacy rule
/// for the viewer is profile's. It only forwards.
#[derive(Clone)]
pub struct ProfileScreeningPhotos {
    profile: ProfileService,
}

impl ProfileScreeningPhotos {
    pub fn new(profile: ProfileService) -> Self {
        Self { profile }
    }
}

#[async_trait]
impl ScreeningPhotos for ProfileScreeningPhotos {
    async fn photo_versions(
        &self,
        viewer: &Actor,
        users: &[UserId],
    ) -> Result<HashMap<UserId, String>, AppError> {
        self.profile.photo_versions(Some(viewer), users).await
    }
}

/// Notification's `NotificationPhotos` over profile's photo versions (#485): the lobby's privacy
/// rule for the reader is profile's. The reader is checked as a member browsing, as the
/// recommender does: the session plays no part in the check. It only forwards.
#[derive(Clone)]
pub struct ProfileNotificationPhotos {
    profile: ProfileService,
}

impl ProfileNotificationPhotos {
    pub fn new(profile: ProfileService) -> Self {
        Self { profile }
    }
}

#[async_trait]
impl NotificationPhotos for ProfileNotificationPhotos {
    async fn photo_versions(
        &self,
        reader: UserId,
        users: &[UserId],
    ) -> Result<HashMap<UserId, String>, AppError> {
        let reader = Actor {
            id: reader,
            role: Role::User,
            session: SessionId(Uuid::nil()),
        };
        self.profile.photo_versions(Some(&reader), users).await
    }
}

/// Notification's `NoticeSubjects` (BG-SOC-07) over chat's room names, screenings' night and
/// event subjects, profile's review films and list titles and catalog's titles and posters. It
/// holds pool-only lookups for chat and screenings and no service that holds notification, so
/// there is no reference cycle. It only maps and forwards.
#[derive(Clone)]
pub struct NoticeSubjectsAdapter {
    rooms: RoomNames,
    screenings: ScreeningSubjects,
    profile: ProfileService,
    catalog: CatalogService,
}

impl NoticeSubjectsAdapter {
    pub fn new(
        rooms: RoomNames,
        screenings: ScreeningSubjects,
        profile: ProfileService,
        catalog: CatalogService,
    ) -> Self {
        Self {
            rooms,
            screenings,
            profile,
            catalog,
        }
    }

    /// `film`'s title and poster from the catalogue.
    async fn film(&self, film: Option<FilmId>) -> Result<Option<SubjectFilm>, AppError> {
        let Some(id) = film else { return Ok(None) };
        let summary = self.catalog.summaries(&[id]).await?.remove(&id);
        Ok(summary.map(|film| SubjectFilm {
            id,
            title: film.title,
            poster_path: film.poster_path,
        }))
    }
}

#[async_trait]
impl NoticeSubjects for NoticeSubjectsAdapter {
    async fn subject(&self, of: SubjectOf) -> Result<Subject, AppError> {
        Ok(match of {
            SubjectOf::Room(room) => Subject {
                room: self.rooms.room_name(room).await?,
                ..Subject::default()
            },
            SubjectOf::MovieNight(night) => {
                let Some(night) = self.screenings.night_subject(night).await? else {
                    return Ok(Subject::default());
                };
                Subject {
                    room: self.rooms.room_name(night.room).await?,
                    night_title: night.title,
                    film: self.film(night.winner).await?,
                    ..Subject::default()
                }
            }
            SubjectOf::FilmEvent(event) => {
                let Some(event) = self.screenings.event_subject(event).await? else {
                    return Ok(Subject::default());
                };
                Subject {
                    room: self.rooms.room_name(event.room).await?,
                    film: self.film(Some(event.film)).await?,
                    venue: Some(event.venue_name),
                    ..Subject::default()
                }
            }
            SubjectOf::Review(review) => Subject {
                film: self.film(self.profile.review_film(review).await?).await?,
                ..Subject::default()
            },
            SubjectOf::List(list) => Subject {
                list_title: self.profile.list_title(list).await?,
                ..Subject::default()
            },
        })
    }
}

/// Moderation's `Encounters` (SR-20) over chat's `SharedRooms` and recommender's `MatchLookup`:
/// two users met when they share a private conversation or a room, are matched, or one asked
/// the other for a match. Both lookups hold only the pool, so moderation holding this makes no
/// reference cycle.
#[derive(Clone)]
pub struct MetInChatOrMatches {
    rooms: chat::SharedRooms,
    matches: recommender::MatchLookup,
}

impl MetInChatOrMatches {
    pub fn new(rooms: chat::SharedRooms, matches: recommender::MatchLookup) -> Self {
        Self { rooms, matches }
    }
}

#[async_trait]
impl moderation::Encounters for MetInChatOrMatches {
    async fn have_met(&self, a: kernel::UserId, b: kernel::UserId) -> Result<bool, AppError> {
        Ok(self.rooms.have_shared(a, b).await? || self.matches.have_met(a, b).await?)
    }
}
