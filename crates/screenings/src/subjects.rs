//! Night and event subjects for notification's texts (BG-SCR-08, social.md BG-SOC-07).

use kernel::{AppError, FilmEventId, FilmId, MovieNightId, RoomId};
use sqlx::PgPool;

use crate::store;

/// What a notice about a Movie Night names (notification subjects, BG-SOC-07).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NightSubject {
    pub room: RoomId,
    /// The night's own title, if it has one.
    pub title: Option<String>,
    /// The winner once decided.
    pub winner: Option<FilmId>,
}

/// What a notice about a Film Event names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventSubject {
    pub room: RoomId,
    pub film: FilmId,
    pub venue_name: String,
}

/// Night and event subjects for notification (BG-SOC-07). Holds only the pool, like
/// [`crate::ScreeningsCounts`], so the notification adapter can hold it without a reference cycle
/// and before screenings exists.
#[derive(Clone)]
pub struct ScreeningSubjects {
    db: PgPool,
}

impl ScreeningSubjects {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    /// The subject of `night` in any state, removed and cancelled included; `None` for an
    /// unknown id. No actor check: a server-side lookup for notification's subjects only. It
    /// must never back an HTTP answer, and never widens who a notice goes to.
    pub async fn night_subject(
        &self,
        night: MovieNightId,
    ) -> Result<Option<NightSubject>, AppError> {
        Ok(store::nights::subject(&self.db, night.0)
            .await?
            .map(|(room, title, winner)| NightSubject {
                room: RoomId(room),
                title,
                winner: winner.map(FilmId),
            }))
    }

    /// The same for a Film Event.
    pub async fn event_subject(
        &self,
        event: FilmEventId,
    ) -> Result<Option<EventSubject>, AppError> {
        Ok(store::events::subject(&self.db, event.0)
            .await?
            .map(|(room, film, venue_name)| EventSubject {
                room: RoomId(room),
                film: FilmId(film),
                venue_name,
            }))
    }
}
