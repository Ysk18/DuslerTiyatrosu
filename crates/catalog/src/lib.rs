//! Films, people, credits, watch providers and upcoming releases imported from TMDB.
//!
//! Plan tasks: T-05, T-06. See `CLAUDE.md` in this crate for the rules.

mod domain;
mod http;
mod jobs;
mod service;
mod store;
mod tmdb;

pub use domain::{
    ActedFilm, CastMember, Director, FilmCard, FilmCards, FilmDetails, FilmPage, FilmSort,
    FilmSummary, Genre, GenreMatch, OnDemandFetch, PersonCard, PersonPage, PersonRole, Platform,
    PlatformLink, ReleaseDate, UpcomingFilm, UpcomingFilms, UpcomingRelease, WatchKind,
};
pub use http::{ApiDoc, router};
pub use jobs::{
    CleanupReport, ImportError, ImportOptions, ImportReport, UpcomingReport, initial_import,
    today_in_istanbul, upcoming_cleanup, upcoming_sync,
};
pub use service::CatalogService;
pub use tmdb::{TmdbClient, TmdbConfig, TmdbError};
