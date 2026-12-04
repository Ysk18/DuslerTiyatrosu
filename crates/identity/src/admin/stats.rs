//! The platform statistics (FR-04.7, UC-04.4; ADR 0026).

use std::collections::HashMap;

use kernel::{Actor, AppError};
use serde::Serialize;
use utoipa::ToSchema;

use super::{AdminService, require_admin};
use crate::{stats::PlatformCount, store::users};

/// The admin home's counts (W-ADMIN-01). Every count is of records that exist now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
pub struct PlatformStatistics {
    /// Verified accounts, any role, suspended ones included.
    pub users: u64,
    /// Diary entries (every log of a film, rewatches included).
    pub logged_films: u64,
    /// Reviews moderation has not removed.
    pub reviews: u64,
    /// Open public and private rooms, not closed by their last member or by moderation (not
    /// private conversations).
    pub rooms: u64,
    /// Movie Nights moderation has not removed, cancelled and ended ones included.
    pub movie_nights: u64,
    /// Film Events moderation has not removed, cancelled and past ones included.
    pub film_events: u64,
    /// Users' reports, open and reviewed.
    pub reports: u64,
}

impl AdminService {
    /// Counts the users here and asks every registered source for the rest (UC-04.4). Any
    /// failure fails the whole answer (E1: no partial numbers): a source's error, a count no
    /// source gives, or one two sources give (both wiring mistakes, logged).
    pub async fn statistics(&self, actor: &Actor) -> Result<PlatformStatistics, AppError> {
        require_admin(actor)?;
        let mut counts: HashMap<PlatformCount, u64> = HashMap::new();
        for source in &self.stats_sources {
            for (count, value) in source.counts().await? {
                if counts.insert(count, value).is_some() {
                    return Err(AppError::internal(format!(
                        "two statistics sources give {count:?}"
                    )));
                }
            }
        }
        let get = |count: PlatformCount| {
            counts
                .get(&count)
                .copied()
                .ok_or_else(|| AppError::internal(format!("no statistics source gives {count:?}")))
        };
        let mut conn = self.db().acquire().await?;
        let users = users::count_verified(&mut conn).await?;
        Ok(PlatformStatistics {
            users: u64::try_from(users).unwrap_or_default(),
            logged_films: get(PlatformCount::LoggedFilms)?,
            reviews: get(PlatformCount::Reviews)?,
            rooms: get(PlatformCount::Rooms)?,
            movie_nights: get(PlatformCount::MovieNights)?,
            film_events: get(PlatformCount::FilmEvents)?,
            reports: get(PlatformCount::Reports)?,
        })
    }
}
