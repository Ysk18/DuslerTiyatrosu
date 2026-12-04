//! The port of the admin statistics (FR-04.7, UC-04.4; ADR 0026). Identity counts the users;
//! every other count belongs to the area that owns the records, which implements
//! [`StatsSource`] over its own schema. `services/api/src/state.rs` registers each source with
//! `AdminService::with_stats_source`.

use async_trait::async_trait;
use kernel::AppError;

/// A count an area other than identity gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlatformCount {
    /// profile: diary entries (every log, rewatches included).
    LoggedFilms,
    /// profile: reviews moderation has not removed.
    Reviews,
    /// chat: open public and private rooms, not closed by their last member or by moderation
    /// (conversations are not rooms).
    Rooms,
    /// screenings: Movie Nights moderation has not removed.
    MovieNights,
    /// screenings: Film Events moderation has not removed.
    FilmEvents,
    /// moderation: users' reports.
    Reports,
}

impl PlatformCount {
    pub const ALL: [Self; 6] = [
        Self::LoggedFilms,
        Self::Reviews,
        Self::Rooms,
        Self::MovieNights,
        Self::FilmEvents,
        Self::Reports,
    ];
}

/// One area's counts for the admin statistics. The implementation reads only its own schema
/// and holds only the pool (never a service that holds `IdentityService`: the reference cycle
/// would keep the state alive, `services/api/tests/state_drop.rs`).
#[async_trait]
pub trait StatsSource: Send + Sync {
    /// The counts this area owns, each once.
    async fn counts(&self) -> Result<Vec<(PlatformCount, u64)>, AppError>;
}
