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
mod service;
mod store;

pub use counts::ScreeningsCounts;
pub use domain::{NightState, Source as CandidateSource};
pub use http::{ApiDoc, router};
pub use service::ScreeningsService;
pub use service::events::{
    EventCancelReason, FilmEvent, FilmEventChange, MyAttendance, NewFilmEvent,
};
pub use service::films::{GroupFilms, PopularFilms};
pub use service::nights::{
    Candidate, MovieNight, MyNightPart, NewMovieNight, NightCancelReason, NightTimeChange,
};
