//! Films, people, credits, watch providers and upcoming releases imported from TMDB.
//!
//! Plan tasks: T-05, T-06. See `CLAUDE.md` in this crate for the rules.

mod domain;
mod http;
mod service;
mod store;

pub use http::{ApiDoc, router};
pub use service::CatalogService;
