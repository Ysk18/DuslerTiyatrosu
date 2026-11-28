use kernel::{AppError, FilmId, UserId};
use sqlx::PgPool;

use crate::{domain, store};

/// Use cases of the profile area. Other crates reach profile data only through this type.
#[derive(Clone)]
pub struct ProfileService {
    db: PgPool,
}

impl ProfileService {
    pub fn new(db: PgPool) -> Self {
        Self { db }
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
