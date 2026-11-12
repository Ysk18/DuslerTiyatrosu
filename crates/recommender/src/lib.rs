//! Taste matching and recommendations: rating matrix, user similarity, film twins, personal,
//! "also liked" and group (Movie Night) recommendations.
//!
//! Plan tasks: T-09, T-10. See `CLAUDE.md` in this crate for the rules.

mod domain;
mod http;
mod service;
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "used by the recompute job (WBS-9.1, next part) and the match use cases"
    )
)]
mod store;

pub use domain::{Ratings, evaluation, favorites, matrix, similarity, taste, thresholds};
pub use http::{ApiDoc, router};
pub use service::{RatingsSource, RecommenderService};
