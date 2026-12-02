//! Cinema profile (lobby, shelves, lists, photo) and the watch diary (logs, ratings, reviews, watchlist, yearly stats).
//!
//! Plan tasks: T-07, T-08. See `CLAUDE.md` in this crate for the rules.

mod domain;
mod http;
mod screen;
mod service;
mod store;

pub use domain::ShelfSort;
pub use http::{ApiDoc, router};
pub use screen::{ProfileText, TextScreen};
pub use service::{
    DiaryEntry, DiaryItem, EntryChange, FilmCard, FilmState, ListSource, ListSummary, ListTexts,
    ListView, Lobby, LogFilm, Page, ProfileService, Review, ReviewSource, ShelfFilm,
};
