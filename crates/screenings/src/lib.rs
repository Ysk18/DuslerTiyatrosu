//! Online Movie Nights (candidates, swipe voting, countdown) and in-person Film Events (screenings, tickets).
//!
//! Plan tasks: T-13, T-14. See `CLAUDE.md` in this crate for the rules.

mod counts;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "used by the service part (WBS-13.1, WBS-14.1)")
)]
mod domain;
mod http;
pub mod jobs;
mod photos;
mod service;
mod store;
mod subjects;

pub use counts::ScreeningsCounts;
pub use domain::{MAX_PAGE, NightState, ROOM_LIST_PAGE, Source as CandidateSource, TieScore};
pub use http::{ApiDoc, router};
pub use photos::ScreeningPhotos;
pub use service::due::DueReport;
pub use service::events::{
    EventCancelReason, FilmEvent, FilmEventChange, FilmEventPage, MyAttendance, NewFilmEvent,
};
pub use service::films::{
    GroupFilms, RecommendedFilms, ScreeningFilm, ScreeningPerson, ScreeningPlatform,
};
pub use service::nights::{
    CancelInput, Candidate, MovieNight, MovieNightPage, MyNightPart, NewMovieNight,
    NightCancelReason, NightDecision, NightTimeChange,
};
pub use service::people::ScreeningUser;
pub use service::sources::{FilmEventSource, MovieNightSource};
pub use service::{
    CREATES_PER_HOUR, OPEN_NIGHTS_PER_ROOM, ScreeningsService, UPCOMING_EVENTS_PER_ROOM,
    WRITES_PER_MINUTE,
};
pub use subjects::{EventSubject, NightSubject, ScreeningSubjects};
