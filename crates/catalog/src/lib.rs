//! Films, people, credits, watch providers and upcoming releases imported from TMDB.
//!
//! Plan tasks: T-05, T-06. See `CLAUDE.md` in this crate for the rules.

mod domain;
mod http;
mod jobs;
mod screen;
mod service;
mod store;
mod tmdb;

pub use domain::{
    ActedFilm, CastMember, Director, FetchClient, FilmCard, FilmCards, FilmDetails, FilmPage,
    FilmSort, FilmSummary, Genre, GenreMatch, OnDemandFetch, PersonCard, PersonPage, PersonRole,
    Platform, PlatformLink, ReleaseDate, UpcomingFilm, UpcomingFilms, UpcomingRelease, WatchKind,
};
pub use http::{ApiDoc, router};
pub use jobs::{
    CleanupReport, EvictionReport, ImportError, ImportOptions, ImportReport, UpcomingReport,
    evict_unviewed_details, initial_import, today_in_istanbul, upcoming_cleanup, upcoming_sync,
};
pub use screen::{AnyText, FilmTextScreen};
pub use service::CatalogService;
pub use tmdb::{TmdbClient, TmdbConfig, TmdbError};
