use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use axum::body::Bytes;
use catalog::CatalogService;
use identity::{AccessPolicy, IdentityService, KeyedLimit, Quota, Scope, VerificationService};
use kernel::{Actor, AppError, DomainEvent, EventBus, FilmId, UserId};
use sqlx::{PgConnection, PgPool};
use time::OffsetDateTime;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use uuid::Uuid;

use crate::{
    ProfileText, TextScreen, cards, domain,
    domain::{Stars, WatchlistSort},
    photos::{MemoryPhotoStore, PhotoStore},
    store,
};

/// A film to log in the diary (FR-08.1).
#[derive(Debug, Clone, PartialEq)]
pub struct LogFilm {
    pub film: FilmId,
    /// `YYYY-MM-DD`, at most tomorrow in UTC (the app sends the user's local today by default).
    pub watched_on: String,
    /// 0.5–5 stars in half-star steps; it also becomes the current rating of the film.
    pub rating: Option<f32>,
    pub rewatch: bool,
}

/// The new values of a diary entry (FR-08.4). The film of an entry does not change.
#[derive(Debug, Clone, PartialEq)]
pub struct EntryChange {
    pub watched_on: String,
    pub rating: Option<f32>,
    pub rewatch: bool,
}

/// One viewing in a diary.
#[derive(Debug, Clone, PartialEq)]
pub struct DiaryEntry {
    pub id: Uuid,
    pub film: FilmId,
    /// `YYYY-MM-DD`.
    pub watched_on: String,
    /// The rating given in this log, if any.
    pub rating: Option<f32>,
    pub rewatch: bool,
    /// The review of this viewing (FR-08.3), unless there is none, a moderator removed it, or
    /// the viewer may not see the owner's reviews.
    pub review: Option<Review>,
}

/// A review of a diary entry (FR-08.3).
#[derive(Debug, Clone, PartialEq)]
pub struct Review {
    pub id: Uuid,
    pub text: String,
    /// The apps keep the text hidden until the reader chooses to show it.
    pub spoiler: bool,
}

/// A film as profile lists show it (D4 of the profile API design): enough for a poster card.
#[derive(Debug, Clone, PartialEq)]
pub struct FilmCard {
    pub id: FilmId,
    pub title: String,
    pub release_year: Option<i32>,
    /// TMDB image path (`/abc.jpg`); clients build the image URL.
    pub poster_path: Option<String>,
    /// `YYYY-MM-DD`: the Turkish release date when known, else the primary release date; `None`
    /// when the catalogue has none (BG-PROF-04).
    pub release_date: Option<String>,
    /// `release_date` is the Turkish date.
    pub turkish_date: bool,
    /// Directors in credit order; empty when the film's details are not stored.
    pub directors: Vec<catalog::Director>,
}

/// Most ids one `CatalogService::release_dates` call takes.
const CATALOG_DATES_BOUND: usize = 1000;

/// One page of a list, [`domain::PAGE_SIZE`] items at most.
#[derive(Debug, Clone, PartialEq)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub page: u32,
    pub has_more: bool,
    /// Items matching the request's filters, over all pages (BG-PROF-03).
    pub total: u32,
}

/// A diary entry with its film, as a visitor's diary shows it (FR-08.5).
#[derive(Debug, Clone, PartialEq)]
pub struct DiaryItem {
    pub entry: DiaryEntry,
    pub film: FilmCard,
}

/// A film on the shelves (FR-07.6): watched at least once.
#[derive(Debug, Clone, PartialEq)]
pub struct ShelfFilm {
    pub film: FilmCard,
    /// The latest watch date (`YYYY-MM-DD`) in the chosen year, or ever.
    pub last_watched: String,
    /// The owner's current rating in stars.
    pub rating: Option<f32>,
}

/// The texts of a new or changed list (FR-07.7).
#[derive(Debug, Clone, PartialEq)]
pub struct ListTexts {
    /// 1–100 characters.
    pub title: String,
    /// At most 1000 characters; empty means none.
    pub description: Option<String>,
}

/// A list in a cinema's list of lists.
#[derive(Debug, Clone, PartialEq)]
pub struct ListSummary {
    pub id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub film_count: i64,
    /// The first four films, for the poster preview.
    pub preview: Vec<FilmCard>,
}

/// One list with a page of its films.
#[derive(Debug, Clone, PartialEq)]
pub struct ListView {
    pub id: Uuid,
    pub owner: UserId,
    pub username: String,
    pub title: String,
    pub description: Option<String>,
    /// In the owner's order.
    pub films: Page<FilmCard>,
    /// The owner's display name, as the lobby shows it to the viewer (BG-PROF-10).
    pub owner_display_name: Option<String>,
    /// The owner's photo version, as the lobby shows it to the viewer.
    pub owner_photo_version: Option<String>,
    /// The owner is verified (blue tick).
    pub owner_verified: bool,
    /// Last change of the texts or the films.
    pub updated_at: OffsetDateTime,
}

/// The texts a user writes about themselves in their lobby (FR-07.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct About {
    /// 1–50 characters on one line; `None`: no display name (BG-PROF-06).
    pub display_name: Option<String>,
    /// At most 300 characters; `None`: no bio.
    pub bio: Option<String>,
}

/// The cinema lobby (FR-07.1): what this part can show of it so far.
#[derive(Debug, Clone, PartialEq)]
pub struct Lobby {
    pub user: UserId,
    pub username: String,
    /// `None` until the owner sets one; the apps then show the username alone.
    pub display_name: Option<String>,
    /// `None`: no bio.
    pub bio: Option<String>,
    /// In the owner's order, at most four.
    pub favorites: Vec<FilmCard>,
    /// Changes with every new photo (FR-07.4); `None`: no photo, the apps show the default image.
    pub photo_version: Option<String>,
    /// A verified account (FR-03.4): the apps show the blue tick after the username.
    pub verified: bool,
    /// The blue tick's account type; `None` unless `verified` (BG-PROF-02).
    pub account_type: Option<identity::AccountType>,
    /// Which sections the viewer may open (BG-PROF-01).
    pub sections: LobbySections,
    /// Different films in the diary; `None` when the diary is hidden from the viewer.
    pub film_count: Option<u32>,
    /// Reviews not removed by moderation; `None` when the reviews are hidden.
    pub review_count: Option<u32>,
    /// Lists not removed by moderation; `None` when the lists are hidden.
    pub list_count: Option<u32>,
}

/// Which sections of a cinema a viewer may open (FR-02.3, FR-07.8; BG-PROF-01).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LobbySections {
    /// The diary, the Watched shelf and individual ratings.
    pub diary: bool,
    pub reviews: bool,
    pub lists: bool,
    pub watchlist: bool,
    pub stats: bool,
}

/// One film of the caller's many-film state (BG-PROF-09).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FilmStateItem {
    pub film: FilmId,
    /// The current rating in stars.
    pub rating: Option<f32>,
    pub on_watchlist: bool,
    /// Diary entries of this film.
    pub viewings: u32,
    /// Rated or logged.
    pub watched: bool,
}

/// One of a year's best-rated films (BG-PROF-16).
#[derive(Debug, Clone, PartialEq)]
pub struct TopRatedFilm {
    pub film: FilmCard,
    /// Current rating in stars.
    pub rating: f32,
}

/// One diary entry with its owner, as a link opens it (BG-PROF-15).
#[derive(Debug, Clone, PartialEq)]
pub struct EntryView {
    pub owner: UserId,
    pub username: String,
    pub item: DiaryItem,
}

/// The facts of a review a Moderator sees in the queue (W-MOD-01 `.1600-review`; BG-STAFF-05).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewFacts {
    pub entry: Uuid,
    pub film: FilmId,
    pub film_title: String,
    pub film_year: Option<i32>,
    /// 1–10 half stars of that log; `None`: not rated.
    pub half_stars: Option<i16>,
    pub spoiler: bool,
    pub watched_on: time::Date,
}

/// A profile photo as it is served.
#[derive(Debug, Clone, PartialEq)]
pub struct Photo {
    pub content_type: String,
    pub bytes: Bytes,
    /// The lobby's `photo_version`, used as the HTTP `ETag`.
    pub version: String,
}

/// The caller's own state of one film, for the buttons of a film page.
#[derive(Debug, Clone, PartialEq)]
pub struct FilmState {
    /// The current rating in stars.
    pub rating: Option<f32>,
    pub on_watchlist: bool,
    /// The film is in the diary at least once, so a new log is a rewatch (UC-08.1 A2).
    pub logged: bool,
    /// Diary entries of this film (BG-PROF-08).
    pub viewings: u32,
    /// The latest watch date (`YYYY-MM-DD`); `None` without viewings.
    pub last_watched: Option<String>,
    /// The diary entry of that latest viewing; `None` without viewings.
    pub last_entry_id: Option<Uuid>,
    /// The caller's lists (not removed) that hold the film, newest list first.
    pub lists: Vec<Uuid>,
}

/// A review as the film page shows it (FR-08.7).
#[derive(Debug, Clone, PartialEq)]
pub struct FilmReview {
    pub id: Uuid,
    pub author: UserId,
    /// The author's current username, for the link to their cinema (FR-07.8).
    pub username: String,
    pub text: String,
    /// The apps keep the text hidden until the reader chooses to show it (FR-08.3).
    pub spoiler: bool,
    /// The viewing the review belongs to (`YYYY-MM-DD`); `None` when the viewer may not see
    /// the author's diary (SEC-PROF-10).
    pub watched_on: Option<String>,
    /// The rating given in that log, in stars; `None` when not rated or when the viewer may not
    /// see the author's diary.
    pub rating: Option<f32>,
    /// Whether that log is a rewatch; `None` when the viewer may not see the author's diary.
    pub rewatch: Option<bool>,
    /// The author's display name as their lobby shows it to the viewer (BG-PROF-18).
    pub display_name: Option<String>,
    /// The author's [`Lobby::photo_version`]; `None` without a photo or when the viewer may not
    /// see their profile (#431).
    pub photo_version: Option<String>,
    /// The author's blue tick (BG-PROF-18).
    pub verified: bool,
}

/// The film page's Solaris data (FR-08.7): the average rating and a page of the reviews the
/// viewer may see.
#[derive(Debug, Clone, PartialEq)]
pub struct FilmReviews {
    /// Ten half-star steps from 0.5 to 5 (index 0 is 0.5 stars), each with the ratings in the
    /// average (BG-PROF-17).
    pub rating_distribution: [i64; 10],
    /// Average of the current ratings in stars, two decimals; `None` without ratings.
    ///
    /// Every rating counts, whatever the rater's privacy levels, also when it is the only one
    /// (then the average is that rating). Ratings feed matching and recommendations the same
    /// way (issue #49); privacy controls only what people see of a user's own sections. Accepted
    /// risk SEC-PROF-11. The one exception: ratings of users suspended now are left out, as
    /// their reviews are hidden, so a suspended account does not move a film's score.
    pub average_rating: Option<f32>,
    /// The ratings in the average (suspended users left out).
    pub rating_count: i64,
    /// Newest first.
    pub reviews: Page<FilmReview>,
}

/// Use cases of the profile area. Other crates reach profile data only through this type.
#[derive(Clone)]
pub struct ProfileService {
    db: PgPool,
    events: EventBus,
    identity: IdentityService,
    /// Identity's verified accounts, for the blue tick in the lobby (FR-03.4).
    verification: VerificationService,
    catalog: CatalogService,
    /// Moderation's filter for reviews, names, bios and list texts (FR-15.1).
    screen: Arc<dyn TextScreen>,
    /// SEC-PROF-01: every profile write route counts here first.
    write_limit: KeyedLimit,
    /// Photo files (FR-07.4): in memory unless [`ProfileService::with_photo_store`] sets the S3 store.
    photos: Arc<dyn PhotoStore>,
    /// SEC-PROF-06: photo uploads per user, on top of the write limit.
    photo_limit: KeyedLimit,
    /// SR-13: places for uploads being read, shared by every clone.
    upload_places: Arc<Semaphore>,
}

/// A started photo upload (SR-13): its place among the
/// [`domain::MAX_CONCURRENT_PHOTO_UPLOADS`] and its counted photo slot. Take it with
/// [`ProfileService::start_photo_upload`] before reading the body; dropping it frees the place.
pub struct PhotoUpload {
    user: UserId,
    _place: OwnedSemaphorePermit,
}

impl ProfileService {
    pub fn new(
        db: PgPool,
        events: EventBus,
        identity: IdentityService,
        verification: VerificationService,
        catalog: CatalogService,
        screen: Arc<dyn TextScreen>,
    ) -> Self {
        Self {
            db,
            events,
            identity,
            verification,
            catalog,
            screen,
            write_limit: KeyedLimit::new(
                "profile_write_per_user",
                Quota::per_minute(domain::WRITES_PER_MINUTE),
            ),
            photos: Arc::new(MemoryPhotoStore::default()),
            photo_limit: KeyedLimit::new(
                "profile_photo_per_user",
                Quota::per_hour(domain::PHOTO_UPLOADS_PER_HOUR),
            ),
            upload_places: Arc::new(Semaphore::new(domain::MAX_CONCURRENT_PHOTO_UPLOADS)),
        }
    }

    /// Sets where photo files are stored (the default keeps them in memory).
    pub fn with_photo_store(mut self, photos: Arc<dyn PhotoStore>) -> Self {
        self.photos = photos;
        self
    }

    /// Counts one write of `user` (SEC-PROF-01): every profile write route calls it before the
    /// use case. `RateLimited` over [`domain::WRITES_PER_MINUTE`] writes a minute.
    pub fn check_write_limit(&self, user: UserId) -> Result<(), AppError> {
        self.write_limit.check(&user.0.to_string())
    }

    /// Every hour: forget idle rate-limit keys (identity's `KeyedLimit` rule).
    pub fn retain_recent(&self) {
        self.write_limit.retain_recent();
        self.photo_limit.retain_recent();
    }

    /// Sets `user`'s current rating of `film`, replacing an older one (FR-08.2), and publishes
    /// `RatingLogged`.
    ///
    /// - `Validation`: not 0.5–5 stars in half-star steps, or a film that is not released yet; an
    ///   older rating is kept.
    /// - `NotFound`: the film is not in the catalogue.
    pub async fn rate(&self, user: UserId, film: FilmId, stars: f32) -> Result<(), AppError> {
        let stars = Stars::new(stars)?;
        self.check_released(film).await?;
        store::upsert_rating(&self.db, user, film, stars.half_stars())
            .await
            .map_err(unknown_film_is_not_found)?;
        self.events
            .publish(DomainEvent::RatingLogged { user, film });
        Ok(())
    }

    /// Refuses a film that is not out anywhere yet: nobody has seen it. An unknown film passes
    /// and is refused where it is stored.
    async fn check_released(&self, film: FilmId) -> Result<(), AppError> {
        let today = catalog::today_in_istanbul();
        match self.catalog.upcoming_release(film, today).await? {
            Some(release) if !release.released => Err(domain::not_released()),
            _ => Ok(()),
        }
    }

    /// Removes `user`'s rating of `film`. Removing a rating that does not exist is not an
    /// error; `RatingLogged` is published only when a rating was removed.
    pub async fn remove_rating(&self, user: UserId, film: FilmId) -> Result<(), AppError> {
        let removed = store::delete_rating(&self.db, user, film)
            .await
            .map_err(AppError::internal)?;
        if removed {
            self.events
                .publish(DomainEvent::RatingLogged { user, film });
        }
        Ok(())
    }

    /// `user`'s current rating of `film` in stars, if any. This is the user's own data: a
    /// view of another user's ratings must pass identity's privacy check first.
    pub async fn rating_of(&self, user: UserId, film: FilmId) -> Result<Option<f32>, AppError> {
        let half_stars = store::rating(&self.db, user, film)
            .await
            .map_err(AppError::internal)?;
        Ok(half_stars.map(domain::stars_from_half))
    }

    /// Every user's ratings in stars, for the recommender's taste matching (T-09, T-10). Users
    /// without ratings are left out. This is a bulk read for computing matches, not a view of
    /// other users' ratings, so no privacy check applies.
    pub async fn all_ratings(&self) -> Result<HashMap<UserId, HashMap<FilmId, f32>>, AppError> {
        let rows = store::all_ratings(&self.db)
            .await
            .map_err(AppError::internal)?;
        Ok(group_by_user(rows))
    }

    /// The ratings of `users` in stars, for the recommender's fold-in of the users whose
    /// ratings changed (T-09). Users without ratings are left out. A bulk read like
    /// [`ProfileService::all_ratings`], so no privacy check applies.
    pub async fn ratings_of(
        &self,
        users: &[UserId],
    ) -> Result<HashMap<UserId, HashMap<FilmId, f32>>, AppError> {
        if users.is_empty() {
            return Ok(HashMap::new());
        }
        let rows = store::ratings_of(&self.db, users)
            .await
            .map_err(AppError::internal)?;
        Ok(group_by_user(rows))
    }

    /// The films each of `users` watched: rated, or logged in the diary (recommender D10), so
    /// recommendations leave them out. Users who watched nothing are left out. A bulk read for
    /// a user's own recommendations, like [`ProfileService::ratings_of`], so no privacy check
    /// applies.
    pub async fn watched_films(
        &self,
        users: &[UserId],
    ) -> Result<HashMap<UserId, HashSet<FilmId>>, AppError> {
        if users.is_empty() {
            return Ok(HashMap::new());
        }
        let rows = store::watched_films(&self.db, users)
            .await
            .map_err(AppError::internal)?;
        let mut watched: HashMap<UserId, HashSet<FilmId>> = HashMap::new();
        for (user, film) in rows {
            watched.entry(user).or_default().insert(film);
        }
        Ok(watched)
    }

    /// Those of `films` that `user` watched (rated or logged), for the marks on a person's
    /// filmography. The user's own data, so no privacy check applies.
    ///
    /// - `Validation`: more than [`domain::MAX_WATCHED_FILMS`] films.
    pub async fn watched_among(
        &self,
        user: UserId,
        films: &[FilmId],
    ) -> Result<Vec<FilmId>, AppError> {
        if films.len() > domain::MAX_WATCHED_FILMS {
            return Err(AppError::Validation(format!(
                "Ask about at most {} films.",
                domain::MAX_WATCHED_FILMS
            )));
        }
        store::watched_among(&self.db, user, films)
            .await
            .map_err(AppError::internal)
    }

    /// Adds `film` to `user`'s watchlist (FR-08.6). A film that is already on it keeps its
    /// place.
    ///
    /// - `NotFound`: the film is not in the catalogue.
    pub async fn add_to_watchlist(&self, user: UserId, film: FilmId) -> Result<(), AppError> {
        store::add_to_watchlist(&self.db, user, film)
            .await
            .map_err(unknown_film_is_not_found)
    }

    /// Removes `film` from `user`'s watchlist. Removing a film that is not on it is not an
    /// error.
    pub async fn remove_from_watchlist(&self, user: UserId, film: FilmId) -> Result<(), AppError> {
        store::remove_from_watchlist(&self.db, user, film)
            .await
            .map_err(AppError::internal)
    }

    /// `user`'s watchlist, most recently added first, as the profile shows it (FR-07.5). This
    /// is the user's own data: a view of another user's watchlist must pass identity's privacy
    /// check (the watchlist section) first.
    pub async fn watchlist(&self, user: UserId) -> Result<Vec<FilmId>, AppError> {
        store::watchlist(&self.db, user, None, 0)
            .await
            .map_err(AppError::internal)
    }

    /// Whether `film` is on `user`'s watchlist, e.g. to mark it as added (UC-06.1).
    pub async fn is_on_watchlist(&self, user: UserId, film: FilmId) -> Result<bool, AppError> {
        store::is_on_watchlist(&self.db, user, film)
            .await
            .map_err(AppError::internal)
    }

    /// Every `(user, film)` pair where one of `films` is on the user's watchlist, for the daily
    /// release reminders of T-06 (FR-06.7). A bulk read for a job, not a view of other users'
    /// data, so no privacy check applies; the reminder goes to the watchlist's own owner.
    pub async fn watchers(&self, films: &[FilmId]) -> Result<Vec<(UserId, FilmId)>, AppError> {
        if films.is_empty() {
            return Ok(Vec::new());
        }
        store::watchers(&self.db, films)
            .await
            .map_err(AppError::internal)
    }

    /// Logs a viewing of `entry.film` in `user`'s diary (FR-08.1) and returns the entry's id.
    /// A rating also becomes the user's current rating of the film (FR-08.2, `RatingLogged`
    /// is published), unless a newer viewing of the film has a rating: a back-dated log keeps
    /// the rating of the newer viewing. The film leaves the watchlist (FR-08.6). All or
    /// nothing.
    ///
    /// - `Validation`: a bad rating, a film that is not released yet, or a watch date that is
    ///   malformed, does not exist or is later than tomorrow in UTC.
    /// - `NotFound`: the film is not in the catalogue.
    /// - `RateLimited`: `user` already logged [`domain::MAX_LOGS_PER_DAY`] films in the last 24
    ///   hours (SR-14); nothing is stored.
    pub async fn log_film(&self, user: UserId, entry: LogFilm) -> Result<Uuid, AppError> {
        let stars = entry.rating.map(Stars::new).transpose()?;
        self.check_released(entry.film).await?;
        let half_stars = stars.map(Stars::half_stars);
        let mut tx = self.db.begin().await.map_err(AppError::internal)?;
        check_watch_date(&mut tx, &entry.watched_on).await?;
        store::lock_user_logs(&mut tx, user)
            .await
            .map_err(AppError::internal)?;
        let (recent, retry_after) = store::recent_logs(&mut tx, user)
            .await
            .map_err(AppError::internal)?;
        if recent >= domain::MAX_LOGS_PER_DAY {
            return Err(AppError::RateLimited {
                retry_after_secs: u64::try_from(retry_after).unwrap_or(0).max(1),
            });
        }
        let id = Uuid::now_v7();
        store::insert_entry(
            &mut *tx,
            id,
            user,
            entry.film,
            &entry.watched_on,
            half_stars,
            entry.rewatch,
        )
        .await
        .map_err(unknown_film_is_not_found)?;
        let rating_changed = rate_if_newest(&mut tx, user, entry.film, id, half_stars).await?;
        store::remove_from_watchlist(&mut *tx, user, entry.film)
            .await
            .map_err(AppError::internal)?;
        tx.commit().await.map_err(AppError::internal)?;
        if rating_changed {
            self.events.publish(DomainEvent::RatingLogged {
                user,
                film: entry.film,
            });
        }
        Ok(id)
    }

    /// Changes one of `user`'s diary entries (FR-08.4) under the same rules as a log. A rating
    /// becomes the current rating only if no newer viewing of the film has a rating, so
    /// editing an older viewing keeps the rating of the newer one. Removing the rating from an
    /// entry keeps the current one.
    ///
    /// - `NotFound`: `user` has no entry with this id (another user's entry included).
    pub async fn edit_entry(
        &self,
        user: UserId,
        id: Uuid,
        change: EntryChange,
    ) -> Result<(), AppError> {
        let stars = change.rating.map(Stars::new).transpose()?;
        let half_stars = stars.map(Stars::half_stars);
        let mut tx = self.db.begin().await.map_err(AppError::internal)?;
        check_watch_date(&mut tx, &change.watched_on).await?;
        let film = store::update_entry(
            &mut *tx,
            user,
            id,
            &change.watched_on,
            half_stars,
            change.rewatch,
        )
        .await
        .map_err(AppError::internal)?
        .ok_or(AppError::NotFound)?;
        let rating_changed = rate_if_newest(&mut tx, user, film, id, half_stars).await?;
        tx.commit().await.map_err(AppError::internal)?;
        if rating_changed {
            self.events
                .publish(DomainEvent::RatingLogged { user, film });
        }
        Ok(())
    }

    /// Deletes one of `user`'s diary entries (FR-08.4). The current rating of the film stays. The
    /// entry and its review are kept for [`domain::UNDO_WINDOW`] so [`Self::restore_entry`] can
    /// bring them back (BG-PROF-14).
    ///
    /// - `NotFound`: `user` has no entry with this id (another user's entry included).
    pub async fn delete_entry(&self, user: UserId, id: Uuid) -> Result<(), AppError> {
        let deleted = store::delete_entry(&self.db, user, id)
            .await
            .map_err(AppError::internal)?;
        if deleted {
            Ok(())
        } else {
            Err(AppError::NotFound)
        }
    }

    /// Brings back one of `user`'s entries deleted in the last [`domain::UNDO_WINDOW`], with the
    /// same id and its review (BG-PROF-14). A review removed by moderation comes back removed.
    ///
    /// - `NotFound`: no entry of `user` deleted within the window.
    pub async fn restore_entry(&self, user: UserId, id: Uuid) -> Result<(), AppError> {
        let since = OffsetDateTime::now_utc() - domain::UNDO_WINDOW;
        let restored = store::restore_entry(&self.db, user, id, since)
            .await
            .map_err(AppError::internal)?;
        // Ratings and the watchlist were untouched by the delete, so nothing else changes.
        if restored {
            Ok(())
        } else {
            Err(AppError::NotFound)
        }
    }

    /// Every hour: forgets deleted entries older than the undo window (BG-PROF-14). Returns how
    /// many were purged.
    pub async fn purge_deleted_entries(&self) -> Result<u64, AppError> {
        let before = OffsetDateTime::now_utc() - domain::UNDO_WINDOW;
        store::purge_deleted_entries(&self.db, before)
            .await
            .map_err(AppError::internal)
    }

    /// `user`'s diary, newest viewing first, optionally limited to a year or a month of a year
    /// (FR-08.5). This is the user's own data: a view of another user's diary must pass
    /// identity's privacy check (the diary section) first.
    ///
    /// - `Validation`: a month without a year, or a month outside 1–12.
    pub async fn diary(
        &self,
        user: UserId,
        year: Option<i32>,
        month: Option<u32>,
    ) -> Result<Vec<DiaryEntry>, AppError> {
        domain::check_period(year, month)?;
        let month = month.map(|month| month as i32);
        let rows = store::diary(&self.db, user, year, month, None, 0)
            .await
            .map_err(AppError::internal)?;
        Ok(rows.into_iter().map(entry).collect())
    }

    /// Replaces `user`'s favorite films with `films`, in this order (FR-07.2). Adding,
    /// reordering and removing favorites all send the whole new list; the change is all or
    /// nothing.
    ///
    /// - `Validation`: more than four films, or the same film twice.
    /// - `NotFound`: a film is not in the catalogue.
    pub async fn set_favorites(&self, user: UserId, films: &[FilmId]) -> Result<(), AppError> {
        domain::check_favorites(films)?;
        store::replace_favorites(&self.db, user, films)
            .await
            .map_err(unknown_film_is_not_found)
    }

    /// `user`'s favorite films in the chosen order. This is the user's own data: a view of
    /// another user's lobby must pass identity's privacy check first (FR-07.8).
    pub async fn favorites(&self, user: UserId) -> Result<Vec<FilmId>, AppError> {
        store::favorites(&self.db, user)
            .await
            .map_err(AppError::internal)
    }

    /// `user`'s own rating of `film`, whether it is on their watchlist, how often and when they
    /// last watched it, and which of their lists hold it (BG-PROF-08).
    pub async fn film_state(&self, user: UserId, film: FilmId) -> Result<FilmState, AppError> {
        let (viewings, last_watched, last_entry_id) = store::film_viewings(&self.db, user, film)
            .await
            .map_err(AppError::internal)?;
        Ok(FilmState {
            rating: self.rating_of(user, film).await?,
            on_watchlist: self.is_on_watchlist(user, film).await?,
            logged: viewings > 0,
            viewings: u32::try_from(viewings).unwrap_or(u32::MAX),
            last_watched,
            last_entry_id,
            lists: store::lists_with_film(&self.db, user, film)
                .await
                .map_err(AppError::internal)?,
        })
    }

    /// `user`'s own state of each of `films` (BG-PROF-09): one item per distinct film, in the
    /// given order. Ids that are not films answer empty states. The caller passes 1–100 ids.
    pub async fn film_states(
        &self,
        user: UserId,
        films: &[FilmId],
    ) -> Result<Vec<FilmStateItem>, AppError> {
        let mut seen = HashSet::new();
        let films: Vec<FilmId> = films
            .iter()
            .copied()
            .filter(|film| seen.insert(*film))
            .collect();
        // Three bounded reads by primary key or the diary's user index; ids that are not films
        // simply match nothing, so they answer empty states (no catalogue lookup).
        let ratings: HashMap<FilmId, i16> = store::ratings_of_films(&self.db, user, &films)
            .await
            .map_err(AppError::internal)?
            .into_iter()
            .collect();
        let watchlist: HashSet<FilmId> = store::watchlisted_films(&self.db, user, &films)
            .await
            .map_err(AppError::internal)?
            .into_iter()
            .collect();
        let viewings: HashMap<FilmId, i64> = store::viewings_of_films(&self.db, user, &films)
            .await
            .map_err(AppError::internal)?
            .into_iter()
            .collect();
        Ok(films
            .into_iter()
            .map(|film| {
                let rating = ratings.get(&film).copied().map(domain::stars_from_half);
                let viewings = viewings
                    .get(&film)
                    .map_or(0, |count| u32::try_from(*count).unwrap_or(u32::MAX));
                FilmStateItem {
                    film,
                    rating,
                    on_watchlist: watchlist.contains(&film),
                    viewings,
                    // Rated or logged, as everywhere (recommender D10).
                    watched: rating.is_some() || viewings > 0,
                }
            })
            .collect())
    }

    /// Writes the review of one of `user`'s diary entries, or replaces its text and spoiler mark
    /// (FR-08.3). The text passes the content filter first; a blocked text stores nothing.
    ///
    /// - `NotFound`: `user` has no entry with this id.
    /// - `Validation`: empty, longer than 5000 characters, or blocked by the filter.
    /// - `Conflict`: a moderator removed the review of this entry.
    pub async fn write_review(
        &self,
        user: UserId,
        entry: Uuid,
        text: &str,
        spoiler: bool,
    ) -> Result<(), AppError> {
        let text = domain::review_text(text)?;
        let id = match store::review_of_entry(&self.db, user, entry)
            .await
            .map_err(AppError::internal)?
            .ok_or(AppError::NotFound)?
        {
            Some((_, true)) => return Err(removed_review()),
            Some((id, false)) => id,
            None => Uuid::now_v7(),
        };
        self.screen
            .screen(user, ProfileText::Review(id), text)
            .await?;
        // The entry can be deleted meanwhile: its key is gone, so the entry is not found.
        let written = store::upsert_review(&self.db, id, entry, text, spoiler)
            .await
            .map_err(unknown_film_is_not_found)?;
        if written {
            Ok(())
        } else {
            Err(removed_review())
        }
    }

    /// Deletes the review of one of `user`'s entries; an entry without a review is fine. A
    /// review a moderator removed is kept (SR-37: a later write is still `Conflict`), and the
    /// answer is the same as for an entry without a review, so nothing new is told.
    ///
    /// - `NotFound`: `user` has no entry with this id.
    pub async fn delete_review(&self, user: UserId, entry: Uuid) -> Result<(), AppError> {
        if store::delete_review(&self.db, user, entry)
            .await
            .map_err(AppError::internal)?
        {
            Ok(())
        } else {
            Err(AppError::NotFound)
        }
    }

    /// Creates a custom list for `user` (FR-07.7) and returns its id. The texts pass the content
    /// filter first.
    ///
    /// - `Validation`: a bad title or description, one blocked by the filter, or already
    ///   [`domain::MAX_LISTS`] lists.
    pub async fn create_list(&self, user: UserId, texts: ListTexts) -> Result<Uuid, AppError> {
        let (title, description) = domain::list_texts(&texts.title, texts.description.as_deref())?;
        let id = Uuid::now_v7();
        self.screen_list(user, id, title, description).await?;
        let mut tx = self.db.begin().await.map_err(AppError::internal)?;
        store::lock_user_lists(&mut tx, user)
            .await
            .map_err(AppError::internal)?;
        if store::count_lists(&mut tx, user)
            .await
            .map_err(AppError::internal)?
            >= domain::MAX_LISTS
        {
            return Err(AppError::Validation(format!(
                "You can have at most {} lists.",
                domain::MAX_LISTS
            )));
        }
        store::insert_list(&mut tx, id, user, title, description)
            .await
            .map_err(AppError::internal)?;
        tx.commit().await.map_err(AppError::internal)?;
        Ok(id)
    }

    /// Changes the title and description of one of `user`'s lists.
    ///
    /// - `NotFound`: not their list. `Conflict`: a moderator removed it.
    /// - `Validation`: bad texts, or blocked by the filter.
    pub async fn change_list(
        &self,
        user: UserId,
        list: Uuid,
        texts: ListTexts,
    ) -> Result<(), AppError> {
        let (title, description) = domain::list_texts(&texts.title, texts.description.as_deref())?;
        self.own_list(user, list).await?;
        self.screen_list(user, list, title, description).await?;
        if store::update_list(&self.db, list, title, description)
            .await
            .map_err(AppError::internal)?
        {
            Ok(())
        } else {
            Err(removed_list())
        }
    }

    /// Deletes one of `user`'s lists with its films (a removed one too).
    ///
    /// - `NotFound`: not their list.
    pub async fn delete_list(&self, user: UserId, list: Uuid) -> Result<(), AppError> {
        if store::delete_list(&self.db, user, list)
            .await
            .map_err(AppError::internal)?
        {
            Ok(())
        } else {
            Err(AppError::NotFound)
        }
    }

    /// Adds `film` after the last film of one of `user`'s lists.
    ///
    /// - `NotFound`: not their list, or not a film in the catalogue.
    /// - `Conflict`: the film is already on the list (FR-07.7), or a moderator removed the list.
    /// - `Validation`: the list already holds [`domain::MAX_LIST_FILMS`] films.
    pub async fn add_to_list(
        &self,
        user: UserId,
        list: Uuid,
        film: FilmId,
    ) -> Result<(), AppError> {
        let mut tx = self.db.begin().await.map_err(AppError::internal)?;
        store::lock_user_lists(&mut tx, user)
            .await
            .map_err(AppError::internal)?;
        self.own_list_in(&mut tx, user, list).await?;
        if store::count_list_films(&mut tx, list)
            .await
            .map_err(AppError::internal)?
            >= domain::MAX_LIST_FILMS
        {
            return Err(AppError::Validation(format!(
                "A list can hold at most {} films.",
                domain::MAX_LIST_FILMS
            )));
        }
        store::add_list_film(&mut tx, list, film)
            .await
            .map_err(|error| match &error {
                sqlx::Error::Database(db_error) if db_error.is_unique_violation() => {
                    AppError::Conflict("This film is already on the list.".to_owned())
                }
                _ => unknown_film_is_not_found(error),
            })?;
        store::touch_list(&mut tx, list)
            .await
            .map_err(AppError::internal)?;
        tx.commit().await.map_err(AppError::internal)
    }

    /// Takes `film` off one of `user`'s lists; a film that is not on it is fine.
    ///
    /// - `NotFound`: not their list. `Conflict`: a moderator removed it.
    pub async fn remove_from_list(
        &self,
        user: UserId,
        list: Uuid,
        film: FilmId,
    ) -> Result<(), AppError> {
        let mut tx = self.db.begin().await.map_err(AppError::internal)?;
        self.own_list_in(&mut tx, user, list).await?;
        // Only a real removal changes the list's "updated" time (BG-PROF-10).
        if store::remove_list_film(&mut tx, list, film)
            .await
            .map_err(AppError::internal)?
        {
            store::touch_list(&mut tx, list)
                .await
                .map_err(AppError::internal)?;
        }
        tx.commit().await.map_err(AppError::internal)
    }

    /// Puts the films of one of `user`'s lists in a new order.
    ///
    /// - `NotFound`: not their list. `Conflict`: a moderator removed it.
    /// - `Validation`: `films` is not exactly the list's films, each once.
    pub async fn reorder_list(
        &self,
        user: UserId,
        list: Uuid,
        films: &[FilmId],
    ) -> Result<(), AppError> {
        let mut tx = self.db.begin().await.map_err(AppError::internal)?;
        store::lock_user_lists(&mut tx, user)
            .await
            .map_err(AppError::internal)?;
        self.own_list_in(&mut tx, user, list).await?;
        let current = store::list_films(&mut *tx, list, None, 0)
            .await
            .map_err(AppError::internal)?;
        domain::check_reorder(&current, films)?;
        store::set_list_order(&mut tx, list, films)
            .await
            .map_err(AppError::internal)?;
        store::touch_list(&mut tx, list)
            .await
            .map_err(AppError::internal)?;
        tx.commit().await.map_err(AppError::internal)
    }

    /// Replaces the films of one of `user`'s lists with `films`, in this order (BG-PROF-11): adds,
    /// removes and orders at once. The caller counted the write first.
    ///
    /// - `NotFound`: not `user`'s list, or a film is not in the catalogue.
    /// - `Conflict`: a moderator removed the list.
    /// - `Validation`: more than [`domain::MAX_LIST_FILMS`] films, or one twice.
    pub async fn replace_list_films(
        &self,
        user: UserId,
        list: Uuid,
        films: &[FilmId],
    ) -> Result<(), AppError> {
        domain::check_list_films(films)?;
        let mut tx = self.db.begin().await.map_err(AppError::internal)?;
        store::lock_user_lists(&mut tx, user)
            .await
            .map_err(AppError::internal)?;
        self.own_list_in(&mut tx, user, list).await?;
        store::replace_list_films(&mut tx, list, films)
            .await
            .map_err(unknown_film_is_not_found)?;
        store::touch_list(&mut tx, list)
            .await
            .map_err(AppError::internal)?;
        tx.commit().await.map_err(AppError::internal)
    }

    /// Moves one film of one of `user`'s lists to `position` (1 = first; BG-PROF-12). The caller
    /// counted the write first.
    ///
    /// - `NotFound`: not `user`'s list, or the film is not on it.
    /// - `Conflict`: a moderator removed the list.
    /// - `Validation`: `position` is 0 or beyond the end.
    pub async fn move_list_film(
        &self,
        user: UserId,
        list: Uuid,
        film: FilmId,
        position: u32,
    ) -> Result<(), AppError> {
        let mut tx = self.db.begin().await.map_err(AppError::internal)?;
        store::lock_user_lists(&mut tx, user)
            .await
            .map_err(AppError::internal)?;
        self.own_list_in(&mut tx, user, list).await?;
        let current = store::list_films(&mut *tx, list, None, 0)
            .await
            .map_err(AppError::internal)?;
        let order = domain::move_film(&current, film, position)?;
        if order == current {
            // Moving to its own place changes nothing, not even the list's time.
            return Ok(());
        }
        store::set_list_order(&mut tx, list, &order)
            .await
            .map_err(AppError::internal)?;
        store::touch_list(&mut tx, list)
            .await
            .map_err(AppError::internal)?;
        tx.commit().await.map_err(AppError::internal)
    }

    /// One page of the lists of `username`, newest first, each with its first four films
    /// (FR-07.7, FR-07.8). Removed lists are left out.
    ///
    /// - `NotFound`: no such user, or `viewer` may not see their lists.
    pub async fn visible_lists(
        &self,
        viewer: Option<&Actor>,
        username: &str,
        page: u32,
    ) -> Result<Page<ListSummary>, AppError> {
        domain::check_page(page)?;
        let owner = self.visible_owner(viewer, username, Scope::Lists).await?;
        let rows = store::user_lists(&self.db, owner, domain::PAGE_SIZE + 1, domain::offset(page))
            .await
            .map_err(AppError::internal)?;
        let (rows, has_more) = domain::split_page(rows);
        let ids: Vec<Uuid> = rows.iter().map(|(id, _, _, _)| *id).collect();
        let firsts = store::first_list_films(&self.db, &ids, 4)
            .await
            .map_err(AppError::internal)?;
        let films: Vec<FilmId> = firsts.iter().map(|(_, film)| *film).collect();
        let cards: HashMap<FilmId, FilmCard> = self
            .cards(&films)
            .await?
            .into_iter()
            .map(|card| (card.id, card))
            .collect();
        let items = rows
            .into_iter()
            .map(|(id, title, description, film_count)| ListSummary {
                id,
                title,
                description,
                film_count,
                preview: firsts
                    .iter()
                    .filter(|(list, _)| *list == id)
                    .filter_map(|(_, film)| cards.get(film).cloned())
                    .collect(),
            })
            .collect();
        Ok(Page {
            items,
            page,
            has_more,
            total: self.total(store::lists_count(&self.db, owner).await)?,
        })
    }

    /// A list with one page of its films (FR-07.7, FR-07.8).
    ///
    /// - `NotFound`: no such list, a removed one, or `viewer` may not see its owner's lists.
    pub async fn visible_list(
        &self,
        viewer: Option<&Actor>,
        list: Uuid,
        page: u32,
    ) -> Result<ListView, AppError> {
        domain::check_page(page)?;
        let (owner, title, description, updated_at) = store::list_info(&self.db, list)
            .await
            .map_err(AppError::internal)?
            .ok_or(AppError::NotFound)?;
        self.identity
            .policy()
            .ensure_can_view(viewer, owner, Scope::Lists)
            .await?;
        let username = self
            .identity
            .usernames(&[owner])
            .await?
            .remove(&owner)
            .ok_or(AppError::NotFound)?;
        let films = store::list_films(
            &self.db,
            list,
            Some(domain::PAGE_SIZE + 1),
            domain::offset(page),
        )
        .await
        .map_err(AppError::internal)?;
        let (films, has_more) = domain::split_page(films);
        let owner_display_name = store::about_of(&self.db, owner)
            .await
            .map_err(AppError::internal)?
            .and_then(|(display_name, _)| display_name);
        let owner_photo_version = store::photo_of(&self.db, owner)
            .await
            .map_err(AppError::internal)?
            .map(|(key, _)| photo_version(&key).to_owned());
        let owner_verified = self
            .verification
            .is_verified(&[owner])
            .await?
            .contains(&owner);
        Ok(ListView {
            id: list,
            owner,
            username,
            title,
            description,
            films: Page {
                items: self.cards(&films).await?,
                page,
                has_more,
                total: 0,
            },
            // The list's `Scope::Lists` check above implies `Scope::Profile` (a section is never
            // more visible than the profile), so the owner's name and photo are shown with it.
            owner_display_name,
            owner_photo_version,
            owner_verified,
            updated_at,
        })
    }

    /// How moderation reads and removes lists (K5); adapted like [`Self::review_source`].
    pub fn list_source(&self) -> ListSource {
        ListSource {
            db: self.db.clone(),
            policy: self.identity.policy(),
        }
    }

    /// How moderation reads and removes a whole profile's texts and photo (K5,
    /// `ContentKind::User`); adapted like [`Self::review_source`]. It takes the photo store as
    /// it is now, so call it after [`Self::with_photo_store`].
    pub fn about_source(&self) -> AboutSource {
        AboutSource {
            db: self.db.clone(),
            policy: self.identity.policy(),
            photos: self.photos.clone(),
        }
    }

    /// `NotFound` unless `list` is `user`'s; `Conflict` when a moderator removed it.
    async fn own_list(&self, user: UserId, list: Uuid) -> Result<(), AppError> {
        list_state(
            store::own_list_removed(&self.db, user, list)
                .await
                .map_err(AppError::internal)?,
        )
    }

    async fn own_list_in(
        &self,
        db: &mut PgConnection,
        user: UserId,
        list: Uuid,
    ) -> Result<(), AppError> {
        list_state(
            store::own_list_removed(db, user, list)
                .await
                .map_err(AppError::internal)?,
        )
    }

    /// A list's title and description pass the filter as one text.
    async fn screen_list(
        &self,
        user: UserId,
        list: Uuid,
        title: &str,
        description: Option<&str>,
    ) -> Result<(), AppError> {
        let text = match description {
            Some(description) => format!("{title}\n\n{description}"),
            None => title.to_owned(),
        };
        self.screen
            .screen(user, ProfileText::List(list), &text)
            .await
    }

    /// How moderation reads and removes reviews (K5); `services/api` adapts it to moderation's
    /// `ContentSource`.
    pub fn review_source(&self) -> ReviewSource {
        ReviewSource {
            db: self.db.clone(),
            policy: self.identity.policy(),
            catalog: self.catalog.clone(),
        }
    }

    /// The lobby of the cinema named `username` (FR-07.1, FR-07.8).
    ///
    /// - `NotFound`: no such user, or `viewer` may not see their profile.
    pub async fn lobby(&self, viewer: Option<&Actor>, username: &str) -> Result<Lobby, AppError> {
        let owner = self.visible_owner(viewer, username, Scope::Profile).await?;
        let username = self
            .identity
            .usernames(&[owner])
            .await?
            .remove(&owner)
            .ok_or(AppError::NotFound)?;
        let favorites = self.favorites(owner).await?;
        let photo = store::photo_of(&self.db, owner)
            .await
            .map_err(AppError::internal)?;
        let (display_name, bio) = match self.about(owner).await? {
            Some(about) => (about.display_name, about.bio),
            None => (None, None),
        };
        // The tick and its account type are public (FR-03.4); the approval date is not shown.
        let account_type = self
            .verification
            .verified_as(owner)
            .await?
            .map(|(account_type, _)| account_type);
        let verified = account_type.is_some();
        let sections = self.lobby_sections(viewer, owner).await?;
        let (film_count, review_count, list_count) = store::lobby_counts(&self.db, owner)
            .await
            .map_err(AppError::internal)?;
        // A hidden section's count is never shown, not even as 0 (BG-PROF-01).
        let count =
            |visible: bool, count: i64| visible.then(|| u32::try_from(count).unwrap_or(u32::MAX));
        Ok(Lobby {
            user: owner,
            username,
            display_name,
            bio,
            favorites: self.cards(&favorites).await?,
            photo_version: photo.map(|(key, _)| photo_version(&key).to_owned()),
            verified,
            account_type,
            sections,
            film_count: count(sections.diary, film_count),
            review_count: count(sections.reviews, review_count),
            list_count: count(sections.lists, list_count),
        })
    }

    /// Which sections of `owner`'s cinema `viewer` may open (BG-PROF-01): one
    /// `visible_owners` call per section, the same rule as each section's own route. The owner
    /// gets every section; staff get what any visitor gets (FR-02.4).
    async fn lobby_sections(
        &self,
        viewer: Option<&Actor>,
        owner: UserId,
    ) -> Result<LobbySections, AppError> {
        let policy = self.identity.policy();
        let mut visible = [false; 5];
        let scopes = [
            Scope::Diary,
            Scope::Reviews,
            Scope::Lists,
            Scope::Watchlist,
            Scope::Stats,
        ];
        for (flag, scope) in visible.iter_mut().zip(scopes) {
            *flag = policy
                .visible_owners(viewer, &[owner], scope)
                .await?
                .contains(&owner);
        }
        let [diary, reviews, lists, watchlist, stats] = visible;
        Ok(LobbySections {
            diary,
            reviews,
            lists,
            watchlist,
            stats,
        })
    }

    /// Sets `user`'s display name and bio (FR-07.3) and returns them as stored: trimmed, a blank
    /// name or bio as `None` (BG-PROF-06: the apps then show the username). What is set passes
    /// the content filter first, as one text; a refusal stores nothing and keeps the previous
    /// texts (UC-07.1 E2, E4). Clearing both removes the row.
    ///
    /// - `Validation`: a too long display name or bio, control characters, or a text blocked by
    ///   the filter.
    pub async fn set_about(
        &self,
        user: UserId,
        display_name: Option<&str>,
        bio: Option<&str>,
    ) -> Result<About, AppError> {
        let (display_name, bio) = domain::about_texts(display_name, bio)?;
        // The filter screens only what is set, as one text (BG-PROF-06).
        let text = match (display_name, bio) {
            (Some(name), Some(bio)) => Some(format!("{name}\n\n{bio}")),
            (Some(text), None) | (None, Some(text)) => Some(text.to_owned()),
            (None, None) => None,
        };
        match text {
            Some(text) => {
                self.screen
                    .screen(user, ProfileText::Profile(user), &text)
                    .await?;
                store::set_about(&self.db, user, display_name, bio).await
            }
            // Nothing left: no row, as for a user who never set them.
            None => store::delete_about(&self.db, user).await,
        }
        .map_err(AppError::internal)?;
        Ok(About {
            display_name: display_name.map(str::to_owned),
            bio: bio.map(str::to_owned),
        })
    }

    /// `user`'s display name and bio; `None` until they set them. Their own data: other users
    /// read it through [`Self::lobby`], which checks the privacy level.
    pub async fn about(&self, user: UserId) -> Result<Option<About>, AppError> {
        let about = store::about_of(&self.db, user)
            .await
            .map_err(AppError::internal)?;
        Ok(about.map(|(display_name, bio)| About { display_name, bio }))
    }

    /// Makes `upload` `user`'s profile photo, replacing an older one (FR-07.4), and returns the
    /// new [`Lobby::photo_version`]. The file type is judged by its bytes and its metadata is
    /// removed first (SEC-PROF-06).
    ///
    /// - `RateLimited`: over [`domain::PHOTO_UPLOADS_PER_HOUR`] uploads in an hour, or
    ///   [`domain::MAX_CONCURRENT_PHOTO_UPLOADS`] uploads already running.
    /// - `Validation`: over 5 MB, not a JPEG, PNG or WebP, broken, animated or too many pixels.
    pub async fn set_photo(&self, user: UserId, upload: &[u8]) -> Result<String, AppError> {
        let started = self.start_photo_upload(user)?;
        self.save_photo(started, upload).await
    }

    /// Starts a photo upload of `user` before its body is read (SR-13): takes one of the
    /// [`domain::MAX_CONCURRENT_PHOTO_UPLOADS`] places, then counts one of the user's photos an
    /// hour. Refused by either: `RateLimited`, and nothing is counted for a missing place.
    pub fn start_photo_upload(&self, user: UserId) -> Result<PhotoUpload, AppError> {
        let place = self
            .upload_places
            .clone()
            .try_acquire_owned()
            .map_err(|_| {
                tracing::info!(
                    limit = "profile_photo_uploads_at_once",
                    "rate limit refused"
                );
                AppError::RateLimited {
                    retry_after_secs: 1,
                }
            })?;
        self.photo_limit.check(&user.0.to_string())?;
        Ok(PhotoUpload {
            user,
            _place: place,
        })
    }

    /// Saves the body of a started upload as its user's photo; see [`Self::set_photo`]. The place
    /// is freed when this returns.
    pub async fn save_photo(
        &self,
        started: PhotoUpload,
        upload: &[u8],
    ) -> Result<String, AppError> {
        let user = started.user;
        let photo = domain::photo::check_photo(upload)?;
        let key = format!("{}.{}", Uuid::now_v7(), photo.format.extension());
        let size = i32::try_from(photo.bytes.len()).map_err(AppError::internal)?;
        let content_type = photo.format.content_type();
        // The object first: if the row fails, the hourly clean-up removes the unnamed object.
        self.photos
            .put(&key, content_type, Bytes::from(photo.bytes))
            .await?;
        let old = store::replace_photo(&self.db, user, &key, content_type, size)
            .await
            .map_err(AppError::internal)?;
        if let Some(old) = old {
            self.forget_photo(&old).await;
        }
        Ok(photo_version(&key).to_owned())
    }

    /// Removes `user`'s photo; the lobby shows the default image again. Harmless without one.
    pub async fn remove_photo(&self, user: UserId) -> Result<(), AppError> {
        let old = store::remove_photo(&self.db, user)
            .await
            .map_err(AppError::internal)?;
        if let Some(old) = old {
            self.forget_photo(&old).await;
        }
        Ok(())
    }

    /// The photo of `username` for `viewer`, with the lobby's privacy rule (`Scope::Profile`).
    /// `NotFound`: no such user, the profile is hidden, no photo, or its file is gone.
    pub async fn visible_photo(
        &self,
        viewer: Option<&Actor>,
        username: &str,
    ) -> Result<Photo, AppError> {
        let owner = self.visible_owner(viewer, username, Scope::Profile).await?;
        let (key, content_type) = store::photo_of(&self.db, owner)
            .await
            .map_err(AppError::internal)?
            .ok_or(AppError::NotFound)?;
        let bytes = self.photos.get(&key).await?.ok_or(AppError::NotFound)?;
        Ok(Photo {
            content_type,
            bytes,
            version: photo_version(&key).to_owned(),
        })
    }

    /// Every hour: removes stored photo files that no photo row names (a replaced photo whose
    /// removal failed, an upload whose row failed, a deleted account's photo, SEC-ID-09).
    /// Files younger than an hour are left alone, so an upload in progress keeps its file.
    /// Returns how many files were removed.
    pub async fn sweep_photos(&self) -> Result<usize, AppError> {
        let old = self
            .photos
            .keys_older_than(std::time::Duration::from_secs(60 * 60))
            .await?;
        if old.is_empty() {
            return Ok(0);
        }
        let named: std::collections::HashSet<String> = store::named_photo_keys(&self.db, &old)
            .await
            .map_err(AppError::internal)?
            .into_iter()
            .collect();
        let mut removed = 0;
        for key in old.iter().filter(|key| !named.contains(*key)) {
            self.photos.delete(key).await?;
            removed += 1;
        }
        Ok(removed)
    }

    /// Removes a replaced photo's file. A failure is only logged: the hourly clean-up retries.
    async fn forget_photo(&self, key: &str) {
        if let Err(error) = self.photos.delete(key).await {
            tracing::warn!(%error, "profile: removing a replaced photo failed; the clean-up retries");
        }
    }

    /// One page of the diary of `username` (FR-08.5), newest viewing first, optionally of a year
    /// or a month of a year.
    ///
    /// - `NotFound`: no such user, or `viewer` may not see their diary.
    /// - `Validation`: a bad period or page.
    pub async fn visible_diary(
        &self,
        viewer: Option<&Actor>,
        username: &str,
        year: Option<i32>,
        month: Option<u32>,
        page: u32,
    ) -> Result<Page<DiaryItem>, AppError> {
        domain::check_period(year, month)?;
        domain::check_page(page)?;
        let owner = self.visible_owner(viewer, username, Scope::Diary).await?;
        let rows = store::diary(
            &self.db,
            owner,
            year,
            month.map(|month| month as i32),
            Some(domain::PAGE_SIZE + 1),
            domain::offset(page),
        )
        .await
        .map_err(AppError::internal)?;
        let (mut entries, has_more): (Vec<DiaryEntry>, bool) =
            domain::split_page(rows.into_iter().map(entry).collect());
        // Reviews are their own privacy section (FR-02.3): a visible diary can hide them.
        let reviews_visible = self
            .identity
            .policy()
            .visible_owners(viewer, &[owner], Scope::Reviews)
            .await?
            .contains(&owner);
        if !reviews_visible {
            entries.iter_mut().for_each(|entry| entry.review = None);
        }
        let films: Vec<FilmId> = entries.iter().map(|entry| entry.film).collect();
        // A rewatched film appears more than once, so the cards are looked up, not taken.
        let cards: HashMap<FilmId, FilmCard> = self
            .cards(&films)
            .await?
            .into_iter()
            .map(|card| (card.id, card))
            .collect();
        let items = entries
            .into_iter()
            .filter_map(|entry| {
                let film = cards.get(&entry.film)?.clone();
                Some(DiaryItem { entry, film })
            })
            .collect();
        Ok(Page {
            items,
            page,
            has_more,
            total: self.total(
                store::diary_count(&self.db, owner, year, month.map(|month| month as i32)).await,
            )?,
        })
    }

    /// The viewings per month of `username`'s diary in `year`, January first (BG-PROF-13). It
    /// follows the diary's level, not the statistics'.
    ///
    /// - `NotFound`: no such user, or `viewer` may not see their diary.
    /// - `Validation`: a year outside 1–9999.
    pub async fn visible_diary_months(
        &self,
        viewer: Option<&Actor>,
        username: &str,
        year: i32,
    ) -> Result<[u32; 12], AppError> {
        domain::stats::check_year(year)?;
        let owner = self.visible_owner(viewer, username, Scope::Diary).await?;
        let rows = store::year_months(&self.db, owner, year)
            .await
            .map_err(AppError::internal)?;
        // Months without viewings are missing from the rows: they count 0.
        let mut months = [0u32; 12];
        for (month, viewings) in rows {
            let index = usize::try_from(month - 1).ok();
            if let Some(slot) = index.and_then(|index| months.get_mut(index)) {
                *slot = u32::try_from(viewings).unwrap_or(u32::MAX);
            }
        }
        Ok(months)
    }

    /// One diary entry by id with its owner (BG-PROF-15), as `viewer` may see it: the diary
    /// section must be visible, and the review only with the reviews section.
    ///
    /// - `NotFound`: no such entry, or the owner's diary is hidden from `viewer`.
    pub async fn visible_entry(
        &self,
        viewer: Option<&Actor>,
        id: Uuid,
    ) -> Result<EntryView, AppError> {
        let (owner, row) = store::diary_entry(&self.db, id)
            .await
            .map_err(AppError::internal)?
            .ok_or(AppError::NotFound)?;
        // The same checks as the diary page: suspension, block and the diary's level.
        let policy = self.identity.policy();
        policy.ensure_can_view(viewer, owner, Scope::Diary).await?;
        let mut entry = entry(row);
        let reviews_visible = policy
            .visible_owners(viewer, &[owner], Scope::Reviews)
            .await?
            .contains(&owner);
        if !reviews_visible {
            entry.review = None;
        }
        let username = self
            .identity
            .usernames(&[owner])
            .await?
            .remove(&owner)
            .ok_or(AppError::NotFound)?;
        let film = self
            .cards(&[entry.film])
            .await?
            .into_iter()
            .next()
            .ok_or(AppError::NotFound)?;
        Ok(EntryView {
            owner,
            username,
            item: DiaryItem { entry, film },
        })
    }

    /// One page of the shelves of `username` (FR-07.6): every film they logged once, sorted
    /// by `sort`, optionally only films watched in `year`. The shelves show the diary, so they
    /// follow its privacy section.
    ///
    /// - `NotFound`: no such user, or `viewer` may not see their diary.
    /// - `Validation`: a bad year or page.
    pub async fn visible_shelves(
        &self,
        viewer: Option<&Actor>,
        username: &str,
        sort: domain::ShelfSort,
        year: Option<i32>,
        page: u32,
    ) -> Result<Page<ShelfFilm>, AppError> {
        domain::check_period(year, None)?;
        domain::check_page(page)?;
        let owner = self.visible_owner(viewer, username, Scope::Diary).await?;
        let (rows, has_more) = match sort {
            domain::ShelfSort::Watched | domain::ShelfSort::Rating => {
                let rows = store::shelves(
                    &self.db,
                    owner,
                    year,
                    sort == domain::ShelfSort::Rating,
                    Some(domain::PAGE_SIZE + 1),
                    domain::offset(page),
                )
                .await
                .map_err(AppError::internal)?;
                domain::split_page(rows)
            }
            // The release year is catalog's: read the most recently watched films (at most
            // every film the pages can show, SR-14), sort them by the year of their shown
            // release date here, then cut the page. Catalog takes the dates in chunks of its
            // bound.
            domain::ShelfSort::Release => {
                let mut rows = store::shelves(
                    &self.db,
                    owner,
                    year,
                    false,
                    Some(domain::MAX_SHELF_SCAN),
                    0,
                )
                .await
                .map_err(AppError::internal)?;
                let films: Vec<FilmId> = rows.iter().map(|(film, _, _)| *film).collect();
                let mut years: HashMap<FilmId, i32> = HashMap::new();
                for chunk in films.chunks(CATALOG_DATES_BOUND) {
                    years.extend(
                        self.catalog
                            .release_dates(chunk)
                            .await?
                            .into_iter()
                            .map(|(film, date)| (film, date.date.year())),
                    );
                }
                rows.sort_by_key(|(film, last_watched, _)| {
                    let year = years.get(film).copied();
                    (
                        std::cmp::Reverse(year.is_some()),
                        std::cmp::Reverse(year),
                        std::cmp::Reverse(last_watched.clone()),
                        std::cmp::Reverse(film.0),
                    )
                });
                let skip = usize::try_from(domain::offset(page)).unwrap_or(usize::MAX);
                domain::split_page(
                    rows.into_iter()
                        .skip(skip)
                        .take(domain::PAGE_SIZE as usize + 1)
                        .collect(),
                )
            }
        };
        let films: Vec<FilmId> = rows.iter().map(|(film, _, _)| *film).collect();
        let mut cards: HashMap<FilmId, FilmCard> = self
            .cards(&films)
            .await?
            .into_iter()
            .map(|card| (card.id, card))
            .collect();
        let items = rows
            .into_iter()
            .filter_map(|(film, last_watched, half_stars)| {
                Some(ShelfFilm {
                    film: cards.remove(&film)?,
                    last_watched,
                    rating: half_stars.map(domain::stars_from_half),
                })
            })
            .collect();
        Ok(Page {
            items,
            page,
            has_more,
            total: self.total(store::shelves_count(&self.db, owner, year).await)?,
        })
    }

    /// One page of the watchlist of `username` (FR-07.5, FR-08.6), most recently added first.
    ///
    /// - `NotFound`: no such user, or `viewer` may not see their watchlist.
    /// - `Validation`: a bad page.
    pub async fn visible_watchlist(
        &self,
        viewer: Option<&Actor>,
        username: &str,
        sort: WatchlistSort,
        unreleased: bool,
        page: u32,
    ) -> Result<Page<FilmCard>, AppError> {
        domain::check_page(page)?;
        let owner = self
            .visible_owner(viewer, username, Scope::Watchlist)
            .await?;
        if sort != WatchlistSort::Added || unreleased {
            return self.dated_watchlist(owner, sort, unreleased, page).await;
        }
        let films = store::watchlist(
            &self.db,
            owner,
            Some(domain::PAGE_SIZE + 1),
            domain::offset(page),
        )
        .await
        .map_err(AppError::internal)?;
        let (films, has_more) = domain::split_page(films);
        Ok(Page {
            items: self.cards(&films).await?,
            page,
            has_more,
            total: self.total(store::watchlist_count(&self.db, owner).await)?,
        })
    }

    /// The year's best-rated films of `username` by current rating, at most six (BG-PROF-16);
    /// `None` when `viewer` may see the statistics but not the diary (individual ratings are diary
    /// data). The owner always gets them.
    ///
    /// - `NotFound`: no such user, or `viewer` may not see their statistics.
    /// - `Validation`: a year outside 1–9999.
    pub async fn visible_top_rated(
        &self,
        viewer: Option<&Actor>,
        username: &str,
        year: i32,
    ) -> Result<Option<Vec<TopRatedFilm>>, AppError> {
        domain::stats::check_year(year)?;
        let owner = self.visible_owner(viewer, username, Scope::Stats).await?;
        // Individual ratings are diary data (SEC-PROF-09): the statistics alone do not show them.
        let diary_visible = self
            .identity
            .policy()
            .visible_owners(viewer, &[owner], Scope::Diary)
            .await?
            .contains(&owner);
        if !diary_visible {
            return Ok(None);
        }
        let rated = store::year_rated_films(&self.db, owner, year)
            .await
            .map_err(AppError::internal)?;
        let top = domain::stats::top_rated(&rated);
        let films: Vec<FilmId> = top.iter().map(|(film, _)| *film).collect();
        let mut cards: HashMap<FilmId, FilmCard> = self
            .cards(&films)
            .await?
            .into_iter()
            .map(|card| (card.id, card))
            .collect();
        Ok(Some(
            top.into_iter()
                .filter_map(|(film, half_stars)| {
                    Some(TopRatedFilm {
                        film: cards.remove(&film)?,
                        rating: domain::stars_from_half(half_stars),
                    })
                })
                .collect(),
        ))
    }

    /// The statistics of `username` for `year` (FR-08.8): films and viewings, watch time, films
    /// per month, the rating distribution and the most-watched genres and directors. The rules
    /// are in [`domain::stats`]. Statistics are their own privacy section (FR-02.3), so the owner
    /// can share them (SC-08.1) while keeping the diary private.
    ///
    /// - `NotFound`: no such user, or `viewer` may not see their statistics.
    /// - `Validation`: a year outside 1–9999.
    pub async fn visible_stats(
        &self,
        viewer: Option<&Actor>,
        username: &str,
        year: i32,
    ) -> Result<domain::stats::YearStats, AppError> {
        domain::stats::check_year(year)?;
        let owner = self.visible_owner(viewer, username, Scope::Stats).await?;
        // At most MAX_STATS_FILMS films (SR-14); viewings per month count every viewing.
        let rows = store::year_films(&self.db, owner, year, domain::MAX_STATS_FILMS)
            .await
            .map_err(AppError::internal)?;
        let months = store::year_months(&self.db, owner, year)
            .await
            .map_err(AppError::internal)?;
        let ids: Vec<FilmId> = rows.iter().map(|(film, _, _)| *film).collect();
        let mut summaries = self.catalog.summaries(&ids).await?;
        let films: Vec<domain::stats::WatchedFilm> = rows
            .into_iter()
            .map(|(film, viewings, half_stars)| {
                // The film keys are `RESTRICT`, so a film is never missing; if it were, its
                // viewings still count, without runtime, genres or directors.
                let summary = summaries.remove(&film);
                domain::stats::WatchedFilm {
                    viewings: u32::try_from(viewings).unwrap_or(u32::MAX),
                    half_stars,
                    runtime_minutes: summary.as_ref().and_then(|s| s.runtime_minutes),
                    genres: summary
                        .as_ref()
                        .map(|s| s.genres.clone())
                        .unwrap_or_default(),
                    directors: summary
                        .map(|s| {
                            s.directors
                                .into_iter()
                                .map(|director| (director.id, director.name))
                                .collect()
                        })
                        .unwrap_or_default(),
                }
            })
            .collect();
        Ok(domain::stats::year_stats(year, &films, &months))
    }

    /// The film page's average Solaris rating and one page of its reviews, newest first
    /// (FR-08.7). A review is shown only when `viewer` may see its author's reviews
    /// (`Scope::Reviews`: privacy, suspension) and no block stands between them (FR-02.6);
    /// removed reviews (FR-15.6) are shown to nobody. The watch date, rating and rewatch mark of
    /// a review are diary data: they come only when `viewer` may also see the author's diary
    /// (`Scope::Diary`, one policy call for the page's authors) or wrote it (SEC-PROF-10). The
    /// average counts every current rating
    /// except those of suspended users, without a privacy check (see
    /// [`FilmReviews::average_rating`]), so it is the same for every viewer.
    ///
    /// One review per author: their newest review of the film (SR-12; their diary still holds
    /// all of them). Bounded for a film with many reviews: only the newest
    /// [`domain::REVIEW_WINDOW`] of those ids are read, suspended and blocked authors left out
    /// in SQL, filtered by privacy, and the texts of the one page are read by id.
    ///
    /// - `NotFound`: the film is not in the catalogue.
    /// - `Validation`: a bad page.
    pub async fn film_reviews(
        &self,
        viewer: Option<&Actor>,
        film: FilmId,
        page: u32,
    ) -> Result<FilmReviews, AppError> {
        domain::check_page(page)?;
        if self.catalog.summaries(&[film]).await?.is_empty() {
            return Err(AppError::NotFound);
        }
        let policy = self.identity.policy();
        // One identity query and one SQL aggregate, however many users rated the film.
        let suspended: Vec<UserId> = policy.suspended_now().await?.into_iter().collect();
        let (average, rating_count) = store::film_rating(&self.db, film, &suspended)
            .await
            .map_err(AppError::internal)?;
        // The same raters as the average, one bucket per half star, 0.5 stars first.
        let mut rating_distribution = [0i64; 10];
        for (half_stars, count) in store::film_rating_counts(&self.db, film, &suspended)
            .await
            .map_err(AppError::internal)?
        {
            let bucket = usize::try_from(half_stars - 1).ok();
            if let Some(slot) = bucket.and_then(|bucket| rating_distribution.get_mut(bucket)) {
                *slot = count;
            }
        }

        // The newest review of each author, without the suspended and blocked authors the
        // service already knows (SR-12), then the visible authors among them (privacy), then
        // the page by id.
        let mut excluded = suspended;
        if let Some(viewer) = viewer {
            excluded.extend(policy.blocked_with(viewer.id).await?);
        }
        let window = store::film_review_window(&self.db, film, &excluded, domain::REVIEW_WINDOW)
            .await
            .map_err(AppError::internal)?;
        // One review per author, so the window's authors are distinct.
        let authors: Vec<UserId> = window.iter().map(|(_, author)| *author).collect();
        let visible = policy
            .visible_owners(viewer, &authors, Scope::Reviews)
            .await?;
        let shown: Vec<Uuid> = window
            .into_iter()
            .filter(|(_, author)| visible.contains(author))
            .map(|(id, _)| id)
            .skip(usize::try_from(domain::offset(page)).unwrap_or(usize::MAX))
            .take(domain::PAGE_SIZE as usize + 1)
            .collect();
        let (shown, has_more) = domain::split_page(shown);
        let mut rows: HashMap<Uuid, store::FilmReviewRow> = if shown.is_empty() {
            HashMap::new()
        } else {
            store::reviews_by_id(&self.db, &shown)
                .await
                .map_err(AppError::internal)?
                .into_iter()
                .map(|row| (row.0, row))
                .collect()
        };
        let mut author_ids: Vec<UserId> = rows.values().map(|row| row.1).collect();
        author_ids.sort_unstable_by_key(|author| author.0);
        author_ids.dedup();
        let names = self.identity.usernames(&author_ids).await?;
        // The lobby's name and photo rule (Scope::Profile, BG-PROF-19) and the tick; a page has
        // at most PAGE_SIZE authors, inside the lookups' bound.
        let display_names = self.display_names(viewer, &author_ids).await?;
        let photo_versions = self.photo_versions(viewer, &author_ids).await?;
        let verified = self.verification.is_verified(&author_ids).await?;
        // The date, rating and rewatch mark are diary data: one more policy call over the
        // page's authors.
        let diary_visible = policy
            .visible_owners(viewer, &author_ids, Scope::Diary)
            .await?;
        // In the window's order; a review removed since the window was read is left out.
        let items = shown
            .iter()
            .filter_map(|id| {
                let (id, author, text, spoiler, watched_on, half_stars, rewatch) =
                    rows.remove(id)?;
                let viewing = domain::shown_viewing(
                    diary_visible.contains(&author),
                    viewer.is_some_and(|viewer| viewer.id == author),
                    domain::Viewing {
                        watched_on,
                        rating: half_stars.map(domain::stars_from_half),
                        rewatch,
                    },
                );
                let (watched_on, rating, rewatch) = match viewing {
                    Some(v) => (Some(v.watched_on), v.rating, Some(v.rewatch)),
                    None => (None, None, None),
                };
                Some(FilmReview {
                    id,
                    author,
                    username: names.get(&author)?.clone(),
                    text,
                    spoiler,
                    watched_on,
                    rating,
                    rewatch,
                    display_name: display_names.get(&author).cloned(),
                    photo_version: photo_versions.get(&author).cloned(),
                    verified: verified.contains(&author),
                })
            })
            .collect();
        Ok(FilmReviews {
            rating_distribution,
            average_rating: average.map(domain::average_stars),
            rating_count,
            reviews: Page {
                items,
                page,
                has_more,
                // Not shown: the reviews page has no total.
                total: 0,
            },
        })
    }

    /// The user named `username` when `viewer` may see their `scope` (FR-07.8); `NotFound` for
    /// an unknown name and for hidden content alike.
    async fn visible_owner(
        &self,
        viewer: Option<&Actor>,
        username: &str,
        scope: Scope,
    ) -> Result<UserId, AppError> {
        let owner = self.identity.user_id_by_username(username).await?;
        self.identity
            .policy()
            .ensure_can_view(viewer, owner, scope)
            .await?;
        Ok(owner)
    }

    /// A section's total (BG-PROF-03) from its count query, read only after the section's
    /// privacy check passed.
    fn total(&self, count: Result<i64, sqlx::Error>) -> Result<u32, AppError> {
        let count = count.map_err(AppError::internal)?;
        Ok(u32::try_from(count).unwrap_or(u32::MAX))
    }

    /// Cards of `films` in the same order. A film missing from the catalogue is left out (the
    /// film keys are `RESTRICT`, so it cannot happen).
    async fn cards(&self, films: &[FilmId]) -> Result<Vec<FilmCard>, AppError> {
        let mut summaries = self.catalog.summaries(films).await?;
        // One more catalog call per page (BG-PROF-04); pages hold at most a few hundred films,
        // under catalog's bound of 1000.
        let dates = self.catalog.release_dates(films).await?;
        Ok(films
            .iter()
            .filter_map(|film| summaries.remove(film))
            .map(|summary| {
                let date = dates.get(&summary.id);
                FilmCard {
                    id: summary.id,
                    title: summary.title,
                    release_year: summary.release_year,
                    poster_path: summary.poster_path,
                    release_date: date.map(|date| date.date.to_string()),
                    turkish_date: date.is_some_and(|date| date.turkish),
                    directors: summary.directors,
                }
            })
            .collect())
    }

    /// One page of `owner`'s watchlist sorted by release or filtered to unreleased films
    /// (BG-PROF-05): the newest [`domain::MAX_WATCHLIST_SCAN`] films, their dates from catalog
    /// in chunks of its bound, then [`domain::watchlist_view`]. `total` counts the shown films
    /// among those.
    async fn dated_watchlist(
        &self,
        owner: UserId,
        sort: WatchlistSort,
        unreleased: bool,
        page: u32,
    ) -> Result<Page<FilmCard>, AppError> {
        let films = store::watchlist(&self.db, owner, Some(domain::MAX_WATCHLIST_SCAN), 0)
            .await
            .map_err(AppError::internal)?;
        let mut dates = HashMap::new();
        for chunk in films.chunks(CATALOG_DATES_BOUND) {
            dates.extend(
                self.catalog
                    .release_dates(chunk)
                    .await?
                    .into_iter()
                    .map(|(film, date)| (film, date.date)),
            );
        }
        let shown = domain::watchlist_view(
            &films,
            &dates,
            sort,
            unreleased,
            catalog::today_in_istanbul(),
        );
        let total = u32::try_from(shown.len()).unwrap_or(u32::MAX);
        let window: Vec<FilmId> = shown
            .into_iter()
            .skip(usize::try_from(domain::offset(page)).unwrap_or(usize::MAX))
            .take(domain::PAGE_SIZE as usize + 1)
            .collect();
        let (films, has_more) = domain::split_page(window);
        Ok(Page {
            items: self.cards(&films).await?,
            page,
            has_more,
            total,
        })
    }

    /// Display names of those of `users` whose profile (`Scope::Profile`) `viewer` may see and
    /// who set one (BG-PROF-19); everyone else is absent. Staff get no bypass. At most
    /// [`domain::MAX_LOOKUP_USERS`] distinct users (`Internal` above: a caller bug).
    pub async fn display_names(
        &self,
        viewer: Option<&Actor>,
        users: &[UserId],
    ) -> Result<HashMap<UserId, String>, AppError> {
        let cards = cards::visible_cards(
            &self.db,
            &self.identity.policy(),
            viewer,
            users,
            domain::MAX_LOOKUP_USERS,
        )
        .await?;
        Ok(cards
            .into_iter()
            .filter_map(|(user, card)| card.display_name.map(|name| (user, name)))
            .collect())
    }

    /// Photo versions (the lobby's `photo_version`) of those of `users` whose profile `viewer`
    /// may see and who have a photo (BG-PROF-19, for chat's `ChatPhotos`); everyone else is
    /// absent. Same rule and bound as [`Self::display_names`].
    pub async fn photo_versions(
        &self,
        viewer: Option<&Actor>,
        users: &[UserId],
    ) -> Result<HashMap<UserId, String>, AppError> {
        let cards = cards::visible_cards(
            &self.db,
            &self.identity.policy(),
            viewer,
            users,
            domain::MAX_LOOKUP_USERS,
        )
        .await?;
        Ok(cards
            .into_iter()
            .filter_map(|(user, card)| card.photo_version.map(|version| (user, version)))
            .collect())
    }

    /// The film of a review, removed or not (BG-PROF-19, for notification's subjects). No access
    /// check: a server-side lookup for the notice to the review's own author; it backs no HTTP
    /// answer.
    pub async fn review_film(&self, review: Uuid) -> Result<Option<FilmId>, AppError> {
        store::review_film(&self.db, review)
            .await
            .map_err(AppError::internal)
    }

    /// The title of a list, removed or not (BG-PROF-19). Same rule as [`Self::review_film`].
    pub async fn list_title(&self, list: Uuid) -> Result<Option<String>, AppError> {
        store::list_title(&self.db, list)
            .await
            .map_err(AppError::internal)
    }
}

/// A watch date must be well formed, a real day, and at most tomorrow in UTC, so a user east of
/// UTC (Turkey is UTC+3) can log a film on their local today.
/// Makes the rating of diary entry `id` the current rating of `film`, if it has one and no
/// newer viewing of the film has a rating. Returns whether the current rating was set.
async fn rate_if_newest(
    db: &mut PgConnection,
    user: UserId,
    film: FilmId,
    id: Uuid,
    half_stars: Option<i16>,
) -> Result<bool, AppError> {
    let Some(half_stars) = half_stars else {
        return Ok(false);
    };
    if store::newer_rated_viewing_exists(&mut *db, id)
        .await
        .map_err(AppError::internal)?
    {
        return Ok(false);
    }
    store::upsert_rating(&mut *db, user, film, half_stars)
        .await
        .map_err(AppError::internal)?;
    Ok(true)
}

fn entry(
    (id, film, watched_on, half_stars, rewatch, review_id, body, spoiler): store::EntryRow,
) -> DiaryEntry {
    DiaryEntry {
        id,
        film,
        watched_on,
        rating: half_stars.map(domain::stars_from_half),
        rewatch,
        review: review_id.zip(body).map(|(id, text)| Review {
            id,
            text,
            spoiler: spoiler.unwrap_or(false),
        }),
    }
}

fn list_state(removed: Option<bool>) -> Result<(), AppError> {
    match removed {
        None => Err(AppError::NotFound),
        Some(true) => Err(removed_list()),
        Some(false) => Ok(()),
    }
}

fn removed_list() -> AppError {
    AppError::Conflict("A moderator removed this list, so it cannot be changed.".to_owned())
}

/// How moderation reads and removes lists (moderation contract K5, FR-15.6). Like
/// [`ReviewSource`], it holds no `ProfileService`.
#[derive(Clone)]
pub struct ListSource {
    db: PgPool,
    policy: AccessPolicy,
}

impl ListSource {
    /// The owner and texts (title, a blank line, the description) of a list, as `viewer` may
    /// see it in moderation (a staff tool: staff see every list, others only what they may
    /// browse): `NotFound` when it does not exist, was removed, or is hidden from `viewer`.
    pub async fn snapshot(&self, viewer: &Actor, id: Uuid) -> Result<(UserId, String), AppError> {
        let (owner, title, description, _) = store::list_info(&self.db, id)
            .await
            .map_err(AppError::internal)?
            .ok_or(AppError::NotFound)?;
        self.policy
            .ensure_can_view_in_tools(viewer, owner, Scope::Lists)
            .await?;
        let text = match description {
            Some(description) => format!("{title}\n\n{description}"),
            None => title,
        };
        Ok((owner, text))
    }

    /// Hides the list from everyone (FR-15.6); twice, or an unknown id, is fine.
    pub async fn remove(&self, id: Uuid) -> Result<(), AppError> {
        store::remove_list(&self.db, id)
            .await
            .map_err(AppError::internal)
    }

    /// Shows a removed list again (SR-19, an Admin's restore); a list not removed is fine.
    pub async fn restore(&self, id: Uuid) -> Result<(), AppError> {
        store::restore_list(&self.db, id)
            .await
            .map_err(AppError::internal)
    }
}

/// How moderation reads and removes a profile: display name, bio and photo together
/// (moderation contract K5, `ContentKind::User`, FR-15.6). The content id is the `UserId`. Like
/// [`ReviewSource`], it holds no `ProfileService`.
#[derive(Clone)]
pub struct AboutSource {
    db: PgPool,
    policy: AccessPolicy,
    photos: Arc<dyn PhotoStore>,
}

impl AboutSource {
    /// The user and the text of their profile ([`domain::about_snapshot`]), as `viewer` may see
    /// the lobby (`Scope::Profile`) in moderation (a staff tool: staff see every profile):
    /// `NotFound` for an unknown or hidden user. A profile with
    /// nothing set still has a snapshot: a user can be reported for the account as a whole.
    pub async fn snapshot(&self, viewer: &Actor, id: Uuid) -> Result<(UserId, String), AppError> {
        let user = UserId(id);
        self.policy
            .ensure_can_view_in_tools(viewer, user, Scope::Profile)
            .await?;
        let about = store::about_of(&self.db, user)
            .await
            .map_err(AppError::internal)?;
        let has_photo = store::photo_of(&self.db, user)
            .await
            .map_err(AppError::internal)?
            .is_some();
        let (display_name, bio) = match &about {
            Some((name, bio)) => (name.as_deref(), bio.as_deref()),
            None => (None, None),
        };
        Ok((user, domain::about_snapshot(display_name, bio, has_photo)))
    }

    /// Clears the display name, bio and photo (FR-15.6); the lobby then shows the username and
    /// the default image. It does not hide the account: only identity's suspension does. The
    /// user may set new ones, which pass the filter again. The removed ones are kept for an
    /// Admin's [`Self::restore`] (SR-19), the photo file too. Twice, or an unknown id, is fine.
    pub async fn remove(&self, id: Uuid) -> Result<(), AppError> {
        let replaced = store::clear_profile(&self.db, UserId(id))
            .await
            .map_err(AppError::internal)?;
        self.forget_photo(replaced).await;
        Ok(())
    }

    /// Puts a removed display name, bio and photo back, each where the user has not set a new
    /// one (SR-19). `Conflict` when no copy is kept: restored already, or replaced by a later
    /// removal (#425 review), so the Admin is not told it worked.
    pub async fn restore(&self, id: Uuid) -> Result<(), AppError> {
        let orphan = store::restore_profile(&self.db, UserId(id))
            .await
            .map_err(AppError::internal)?
            .ok_or_else(|| {
                AppError::Conflict(
                    "Nothing of this profile is kept to restore: it was restored already or removed again since."
                        .into(),
                )
            })?;
        self.forget_photo(orphan).await;
        Ok(())
    }

    /// Deletes a photo file no row names any more; the hourly clean-up retries a failure.
    async fn forget_photo(&self, key: Option<String>) {
        if let Some(key) = key
            && let Err(error) = self.photos.delete(&key).await
        {
            tracing::warn!(%error, "profile: removing an unused photo failed; the clean-up retries");
        }
    }
}

fn removed_review() -> AppError {
    AppError::Conflict("A moderator removed this review, so it cannot be changed.".to_owned())
}

/// How moderation reads and removes reviews (moderation contract K5, FR-15.6). It holds only
/// the database and the access policy, not a `ProfileService`: that holds moderation's filter,
/// and moderation holds its sources, so the cycle would keep the whole state alive.
#[derive(Clone)]
pub struct ReviewSource {
    db: PgPool,
    policy: AccessPolicy,
    /// Film titles and years for [`Self::context`]; `CatalogService` holds no moderation, so no
    /// reference cycle.
    catalog: CatalogService,
}

impl ReviewSource {
    /// The author and text of a review, as `viewer` may see it in moderation (a staff tool:
    /// staff see every review): `NotFound` when it does not exist, was removed, or the author's
    /// reviews are hidden from `viewer`.
    pub async fn snapshot(&self, viewer: &Actor, id: Uuid) -> Result<(UserId, String), AppError> {
        let (author, text) = store::review_snapshot(&self.db, id)
            .await
            .map_err(AppError::internal)?
            .ok_or(AppError::NotFound)?;
        self.policy
            .ensure_can_view_in_tools(viewer, author, Scope::Reviews)
            .await?;
        Ok((author, text))
    }

    /// Hides the review from everyone (FR-15.6); twice, or an unknown id, is fine.
    pub async fn remove(&self, id: Uuid) -> Result<(), AppError> {
        store::remove_review(&self.db, id)
            .await
            .map_err(AppError::internal)
    }

    /// Shows a removed review again (SR-19, an Admin's restore); one not removed is fine.
    pub async fn restore(&self, id: Uuid) -> Result<(), AppError> {
        store::restore_review(&self.db, id)
            .await
            .map_err(AppError::internal)
    }

    /// The facts of a review for the moderation queue (BG-STAFF-05): removed reviews included;
    /// `None` for an unknown review. Staff tools only (no viewer).
    pub async fn context(&self, review: Uuid) -> Result<Option<ReviewFacts>, AppError> {
        let Some((entry, film, half_stars, watched_on, spoiler)) =
            store::review_facts(&self.db, review)
                .await
                .map_err(AppError::internal)?
        else {
            return Ok(None);
        };
        // No connection is held here (#174): the store call above has returned its own.
        let summary = self.catalog.summaries(&[film]).await?.remove(&film);
        let (film_title, film_year) = match summary {
            Some(summary) => (summary.title, summary.release_year),
            // `catalog.films` rows are never deleted while a diary entry names them (RESTRICT);
            // an empty title only guards against a catalogue answer without the film.
            None => (String::new(), None),
        };
        Ok(Some(ReviewFacts {
            entry,
            film,
            film_title,
            film_year,
            half_stars,
            spoiler,
            watched_on,
        }))
    }
}

/// Groups `(user, film, half stars)` rows into each user's ratings in stars.
fn group_by_user(rows: Vec<(UserId, FilmId, i16)>) -> HashMap<UserId, HashMap<FilmId, f32>> {
    let mut by_user: HashMap<UserId, HashMap<FilmId, f32>> = HashMap::new();
    for (user, film, half_stars) in rows {
        by_user
            .entry(user)
            .or_default()
            .insert(film, domain::stars_from_half(half_stars));
    }
    by_user
}

async fn check_watch_date(db: &mut PgConnection, date: &str) -> Result<(), AppError> {
    domain::check_date_format(date)?;
    match store::date_not_after_tomorrow(db, date).await {
        Ok(true) => Ok(()),
        Ok(false) => Err(domain::future_date()),
        Err(sqlx::Error::Database(error))
            if matches!(error.code().as_deref(), Some("22007" | "22008")) =>
        {
            Err(domain::invalid_date())
        }
        Err(error) => Err(AppError::internal(error)),
    }
}

/// A foreign key violation on `film_id` means the film is not in the catalogue.
fn unknown_film_is_not_found(error: sqlx::Error) -> AppError {
    match &error {
        sqlx::Error::Database(db_error) if db_error.is_foreign_key_violation() => {
            AppError::NotFound
        }
        _ => AppError::internal(error),
    }
}

/// The part of an object key that changes with every photo: its random name without the type.
pub(crate) fn photo_version(key: &str) -> &str {
    key.split('.').next().unwrap_or(key)
}
