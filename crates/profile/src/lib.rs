//! Cinema profile (lobby, shelves, lists, photo) and the watch diary (logs, ratings, reviews, watchlist, yearly stats).
//!
//! Plan tasks: T-07, T-08. See `CLAUDE.md` in this crate for the rules.

mod counts;
mod domain;
mod http;
mod photos;
mod screen;
mod service;
mod store;

pub use counts::ProfileCounts;
pub use domain::ShelfSort;
pub use domain::photo::{PHOTO_MAX_BYTES, samples as photo_samples};
pub use domain::stats::{DirectorCount, GenreCount, YearStats};
pub use http::{ApiDoc, router};
pub use photos::{MemoryPhotoStore, PhotoStore, S3PhotoStore, S3Settings};
pub use screen::{ProfileText, TextScreen};
pub use service::{
    About, AboutSource, DiaryEntry, DiaryItem, EntryChange, FilmCard, FilmReview, FilmReviews,
    FilmState, ListSource, ListSummary, ListTexts, ListView, Lobby, LogFilm, Page, Photo,
    ProfileService, Review, ReviewSource, ShelfFilm,
};
