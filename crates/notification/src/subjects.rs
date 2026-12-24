//! The port for notice subjects (BG-SOC-07): what a room, Movie Night, Film Event, review or
//! list is called when a notice about it is made. Those belong to `chat`, `screenings` and
//! `profile`, which sit above or beside `notification`, so `services/api` implements this trait
//! (`NoticeSubjectsAdapter` in `adapters.rs`) and hands it over with
//! [`crate::NotificationService::with_subjects`].

use async_trait::async_trait;
use kernel::{AppError, FilmEventId, FilmId, MovieNightId, RoomId};
use uuid::Uuid;

/// What a notice is about, as the lookups know it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubjectOf {
    Room(RoomId),
    MovieNight(MovieNightId),
    FilmEvent(FilmEventId),
    /// A review, by its id (removed or not).
    Review(Uuid),
    /// A list, by its id (removed or not).
    List(Uuid),
}

/// The names of a notice's subject, as they are now.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Subject {
    /// The room's name; `None` for a private conversation.
    pub room: Option<String>,
    /// A Movie Night's own title, if it has one.
    pub night_title: Option<String>,
    /// The film it is about (a night's winner, an event's film, a review's film).
    pub film: Option<SubjectFilm>,
    /// A Film Event's venue.
    pub venue: Option<String>,
    /// A list's title.
    pub list_title: Option<String>,
}

/// The film a notice names, with its poster (BG-SOC-08).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubjectFilm {
    pub id: FilmId,
    pub title: String,
    pub poster_path: Option<String>,
}

#[async_trait]
pub trait NoticeSubjects: Send + Sync {
    /// What `of` is called now; `Subject::default()` when it is unknown.
    async fn subject(&self, of: SubjectOf) -> Result<Subject, AppError>;
}
