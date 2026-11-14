use std::collections::HashMap;

use kernel::{AppError, DomainEvent, EventBus, FilmId, UserId};
use sqlx::PgPool;

use crate::{domain, domain::Stars, store};

/// Use cases of the profile area. Other crates reach profile data only through this type.
#[derive(Clone)]
pub struct ProfileService {
    db: PgPool,
    events: EventBus,
}

impl ProfileService {
    pub fn new(db: PgPool, events: EventBus) -> Self {
        Self { db, events }
    }

    /// Sets `user`'s current rating of `film`, replacing an older one (FR-08.2), and publishes
    /// `RatingLogged`.
    ///
    /// - `Validation`: not 0.5–5 stars in half-star steps; an older rating is kept.
    /// - `NotFound`: the film is not in the catalogue.
    pub async fn rate(&self, user: UserId, film: FilmId, stars: f32) -> Result<(), AppError> {
        let stars = Stars::new(stars)?;
        store::upsert_rating(&self.db, user, film, stars.half_stars())
            .await
            .map_err(unknown_film_is_not_found)?;
        self.events
            .publish(DomainEvent::RatingLogged { user, film });
        Ok(())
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
        let mut by_user: HashMap<UserId, HashMap<FilmId, f32>> = HashMap::new();
        for (user, film, half_stars) in rows {
            by_user
                .entry(user)
                .or_default()
                .insert(film, domain::stars_from_half(half_stars));
        }
        Ok(by_user)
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
        store::watchlist(&self.db, user)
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
