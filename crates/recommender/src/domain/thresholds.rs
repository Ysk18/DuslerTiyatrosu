//! Tuning values of the taste-matching engine (WBS-9.1).
//!
//! **Provisional — to be reconsidered later.** These values were accepted for the first version
//! and will be revisited once real diary data is available. Mention any change to them in the
//! commit message and the pull request.

/// Fewest ratings a user needs to get, and to appear in, a "Find your film twin" list.
///
/// Provisional — to be reconsidered later.
pub const MIN_RATINGS: usize = 5;

/// Longest "Find your film twin" list returned to a user (FR-09.2).
///
/// Provisional — to be reconsidered later.
pub const TWIN_LIST_LEN: usize = 20;

/// Lowest rating (0.5–5 stars) that counts as "rated highly" (FR-09.3).
///
/// Provisional — to be reconsidered later.
pub const HIGH_RATING: f32 = 4.0;

/// Number of SVD dimensions kept; the engine uses `min(SVD_K, users, films)`.
///
/// Provisional — to be reconsidered later.
pub const SVD_K: usize = 20;

/// Most similar films used to predict a rating (item-based step). 20 gave the lowest MAE in
/// the Python prototype (Film_Recommender).
///
/// Provisional — to be reconsidered later.
pub const NEIGHBORS_L: usize = 20;
