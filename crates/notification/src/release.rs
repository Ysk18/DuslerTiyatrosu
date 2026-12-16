//! The port for release-day reminders (FR-06.7): who is waiting for a film and what it is
//! called. Watchlists belong to `profile` and titles to `catalog`; `notification` does not
//! depend on either, so `services/api` implements this trait with their services
//! (`adapters.rs`) and hands it over with [`crate::NotificationService::with_release_watchers`].

use async_trait::async_trait;
use kernel::{AppError, FilmId, UserId};
use uuid::Uuid;

/// A film released today and the users with it on their watchlist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleasedFilm {
    pub title: String,
    /// TMDB image path of the poster, stored with the reminder (BG-SOC-08).
    pub poster_path: Option<String>,
    pub watchers: Vec<UserId>,
}

#[async_trait]
pub trait ReleaseWatchers: Send + Sync {
    /// `None` when the film is not in the catalogue.
    async fn released(&self, film: FilmId) -> Result<Option<ReleasedFilm>, AppError>;
}

/// The film of a `release_reminder` in the `target_id` column, which holds ids as UUIDs: the
/// film's TMDB id in the low 64 bits. The API gives the number itself (`NotificationView::film`).
pub(crate) fn film_target(film: FilmId) -> Uuid {
    Uuid::from_u64_pair(0, film.0 as u64)
}

/// The film id back from [`film_target`].
pub(crate) fn film_of(target: Uuid) -> i64 {
    target.as_u64_pair().1 as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_film_id_goes_through_the_target_column_unchanged() {
        for id in [1, 27205, 1_234_567, i64::from(i32::MAX)] {
            assert_eq!(film_of(film_target(FilmId(id))), id);
        }
        assert_eq!(
            film_target(FilmId(27205)).to_string(),
            "00000000-0000-0000-0000-000000006a45"
        );
    }
}
