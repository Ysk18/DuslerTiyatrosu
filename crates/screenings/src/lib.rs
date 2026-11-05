//! Online Movie Nights (candidates, swipe voting, countdown) and in-person Film Events (screenings, tickets).
//!
//! Plan tasks: T-13, T-14. See `CLAUDE.md` in this crate for the rules.

mod domain;
mod http;
mod service;
mod store;

pub use http::{ApiDoc, router};
pub use service::ScreeningsService;
