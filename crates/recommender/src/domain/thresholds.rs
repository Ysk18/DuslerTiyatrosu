//! Tuning values of the taste-matching engine (WBS-9.1) and the recommendations (WBS-10.1).
//!
//! **Provisional — to be reconsidered later.** These values were accepted for the first version
//! and will be revisited once real diary data is available. Mention any change to them in the
//! commit message and the pull request.

/// Fewest ratings a user needs to get, and to appear in, a "Find your film twin" list.
///
/// Changeable design decision (raised from 5): on synthetic data with 4 taste groups, the twin
/// lists of users with 5–9 ratings were right for only 65–73% of their entries, and keeping
/// those users out raised the precision of everyone else's list from 86–90% to 89–92%.
///
/// Provisional — to be reconsidered later.
pub const MIN_RATINGS: usize = 10;

/// Longest "Find your film twin" list returned to a user (FR-09.2).
///
/// Provisional — to be reconsidered later.
pub const TWIN_LIST_LEN: usize = 20;

/// Lowest twin score that is listed: the smallest that clients show as 10 % (`round(score ×
/// 100)`). Below it the shared taste is too small to call someone a film twin: a 1–9 % match was
/// listed with the same Send request as the best twins (UI-168). Scores in [−1, 1] under 0 mean
/// opposite taste, which was never a twin (#56, question 4: the match % is a whole number 1–100).
///
/// Provisional (choice 83): 10 % keeps a twin for every demo user (the lowest kept demo pair is
/// 29 %); raise or lower it when real lists are seen.
///
/// As an `f32`, 0.095 is 0.0949999988: a score exactly at the floor still shows as 10 % because
/// `score * 100.0` rounds to 9.5 in `f32` before `.round()`. A switch to `f64` would show it as
/// 9 %; `match_views::tests::the_floor_shows_as_ten_percent` fails then (review of #373).
pub const MIN_TWIN_SCORE: f32 = 0.095;

/// Lowest rating (0.5–5 stars) that counts as "rated highly" (FR-09.3).
///
/// Provisional — to be reconsidered later.
pub const HIGH_RATING: f32 = 4.0;

/// Two ratings of a film "agree" when they are at most this many stars apart (BG-SOC-03, decided
/// by the backend-gaps plan; choice 79).
pub const AGREE_WITHIN_STARS: f32 = 1.0;

/// Number of SVD dimensions kept; the engine uses `min(SVD_K, users, films)`.
///
/// Provisional — to be reconsidered later.
pub const SVD_K: usize = 20;

/// Most similar films used to predict a rating (item-based step). 20 gave the lowest MAE in
/// the Python prototype (Film_Recommender).
///
/// Provisional — to be reconsidered later.
pub const NEIGHBORS_L: usize = 20;

/// Days after which a user may send a new match request to someone who declined their last
/// one. Until then they keep seeing "request sent" (the decline is not shown to them).
///
/// Design decision (replaces "never again"): approved by the product owner on 2026-11-14.
///
/// Provisional — to be reconsidered later.
pub const DECLINED_REQUEST_RETRY_DAYS: i32 = 30;

/// Most new match requests one user may send per day (abuse rule; spec 2026-11-25). A request
/// over the limit is `429` with `Retry-After`.
///
/// Provisional — to be reconsidered later.
pub const MATCH_REQUESTS_PER_DAY: u32 = 30;

/// Shortest time between two refits of the taste model (D6). The job refits only when ratings
/// changed since the last fit; in between, changed users are folded in at once.
///
/// Decided by the product owner on 2026-11-14: a film takes longer than an hour to watch, so
/// hardly any film the model has not seen gets ratings within an hour.
///
/// Provisional — to be reconsidered later.
pub const REFIT_EVERY: std::time::Duration = std::time::Duration::from_secs(60 * 60);

/// Shrinkage of a film's bias: the sum of its ratings' distances from the mean is divided by
/// `FILM_BIAS_SHRINK + raters`, so a film with few ratings stays close to the mean.
///
/// Provisional — to be reconsidered later.
pub const FILM_BIAS_SHRINK: f64 = 50.0;

/// Shrinkage of a user's bias, as for films: divided by `USER_BIAS_SHRINK + ratings`.
///
/// Provisional — to be reconsidered later.
pub const USER_BIAS_SHRINK: f64 = 10.0;

/// Shrinkage of the item-based correction of a prediction: added to the sum of the neighbor
/// films' similarities, so a correction that rests on little similarity stays small.
///
/// Provisional — to be reconsidered later.
pub const NEIGHBOR_SHRINK: f64 = 2.0;

/// Confidence weight of a twin score (D4): the cosine is multiplied by `n / (n + CONFIDENCE_SHRINK)`,
/// `n` being the smaller rating count of the two users, so users with few ratings rank lower.
/// `0.0` turns it off.
///
/// Provisional — to be reconsidered later.
pub const CONFIDENCE_SHRINK: f64 = 0.0;

/// Fewest users who must have rated a film (at the last fit) before it is recommended (T-10,
/// D2). A film nobody similar has rated gets a prediction close to the user's own mean, so
/// without this, films almost nobody knows would fill the "For you" list.
///
/// Provisional — to be reconsidered later.
pub const MIN_FILM_RATERS: u32 = 3;

/// Longest "For you" list (FR-10.1).
///
/// Provisional — to be reconsidered later.
pub const FOR_YOU_LEN: usize = 20;

/// Longest "People who liked this also liked" list (FR-10.2).
///
/// Provisional — to be reconsidered later.
pub const ALSO_LIKED_LEN: usize = 20;

/// Lowest predicted rating (stars) a film may have for every counted participant of a Movie
/// Night before it ranks after the films that suit everyone (D3, a soft "least misery").
///
/// Provisional — to be reconsidered later.
pub const MISERY_FLOOR: f32 = 2.5;
