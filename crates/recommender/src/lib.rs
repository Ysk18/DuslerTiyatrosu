//! Taste matching and recommendations: rating matrix, user similarity, film twins, personal,
//! "also liked" and group (Movie Night) recommendations.
//!
//! Plan tasks: T-09, T-10. See `CLAUDE.md` in this crate for the rules.

mod domain;
mod http;
mod jobs;
mod service;
mod store;

pub use domain::{
    Ratings, baseline, evaluation, favorites, matrix, relation, rsvd, similarity, sparse, taste,
    thresholds, twin_index,
};
pub use http::{ApiDoc, router};
pub use jobs::RECOMPUTE_EVERY;
pub use service::{MatchRequestOutcome, RatingsSource, RecommenderService};
