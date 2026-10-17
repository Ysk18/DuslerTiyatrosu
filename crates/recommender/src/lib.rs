//! Recommendation and taste matching engine.
//!
//! Pure computation on ratings: no database or HTTP code lives here. The API loads ratings,
//! calls into this crate from a background job and stores the results.

pub mod similarity;

/// Film identifier as stored in the database.
pub type FilmId = i64;

/// One user's ratings, keyed by film.
pub type Ratings = std::collections::HashMap<FilmId, f32>;
