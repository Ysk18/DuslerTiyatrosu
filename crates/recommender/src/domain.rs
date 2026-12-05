//! Pure recommendation engine: plain Rust on ratings, no database, HTTP or async.

pub mod baseline;
pub mod evaluation;
pub mod favorites;
pub mod matrix;
pub mod recommend;
pub mod relation;
pub mod rsvd;
pub mod similarity;
pub mod sparse;
pub mod taste;
pub mod thresholds;
pub mod twin_index;
pub mod visibility;

use kernel::FilmId;

/// One user's ratings, keyed by film.
pub type Ratings = std::collections::HashMap<FilmId, f32>;
