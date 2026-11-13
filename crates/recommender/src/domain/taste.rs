//! Taste model: truncated SVD of the normalized rating matrix and the "Find your film twin"
//! list (FR-09.1, FR-09.2).
//!
//! The matrix is kept sparse and only the `k` largest singular values are computed (`rsvd`), so
//! a fit costs time and memory in proportion to the number of ratings.
//!
//! The matrix holds each rating minus its baseline (`mean + user bias + film bias`, see
//! `baseline`), so the SVD sees only taste: what a user thinks of a film beyond "this user rates
//! high" and "everyone likes this film".
//!
//! User similarity is the cosine of the users' rows of `U·S` (approved for WBS-9.1). Because
//! `U·S = A·V` and `V` only rotates, this is the cosine of the users' normalized rating rows in
//! the k-dimensional space. `U·√S` was tried first, but its dot products are `(A·Aᵀ)^½`, which
//! squeezed every score towards zero when k was close to the number of users. Film vectors
//! (`√S·Vᵀ`, as in the Python prototype) come from the same decomposition and drive predictions.

use std::collections::HashMap;

use kernel::{FilmId, UserId};
use nalgebra::DMatrix;

use super::Ratings;
use super::baseline::Baseline;
use super::matrix::RatingMatrix;
use super::rsvd::truncated_svd;
use super::thresholds::{
    FILM_BIAS_SHRINK, MIN_RATINGS, NEIGHBOR_SHRINK, NEIGHBORS_L, SVD_K, TWIN_LIST_LEN,
    USER_BIAS_SHRINK,
};

/// Rating scale of Solaris (FR-08.2); predictions are kept inside it.
const MIN_STARS: f32 = 0.5;
const MAX_STARS: f32 = 5.0;

/// One entry of a "Find your film twin" list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Twin {
    pub user: UserId,
    /// Cosine similarity in `[-1.0, 1.0]`.
    pub score: f32,
}

/// The tuning values one model is fitted and read with. [`Tuning::default`] is what the
/// application uses (`thresholds`); other values are for offline evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tuning {
    /// SVD dimensions kept (clamped to the matrix size).
    pub k: usize,
    pub film_bias_shrink: f64,
    pub user_bias_shrink: f64,
    /// Most similar rated films used to predict a rating.
    pub neighbors: usize,
    pub neighbor_shrink: f64,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            k: SVD_K,
            film_bias_shrink: FILM_BIAS_SHRINK,
            user_bias_shrink: USER_BIAS_SHRINK,
            neighbors: NEIGHBORS_L,
            neighbor_shrink: NEIGHBOR_SHRINK,
        }
    }
}

/// Result of one run of the engine over all ratings.
#[derive(Debug, Clone)]
pub struct TasteModel {
    matrix: RatingMatrix,
    tuning: Tuning,
    /// What every rating is expected to be before taste; the SVD factorizes the rest.
    baseline: Baseline,
    /// `U_k·√S_k`: one row per user (`users × k`); with `film_factors` it rebuilds `U·S·Vᵀ`.
    user_factors: DMatrix<f64>,
    /// `U_k·S_k`: one row per user (`users × k`); used only for user similarity.
    user_taste: DMatrix<f64>,
    /// `√S_k·V_kᵀ`: one column per film (`k × films`).
    film_factors: DMatrix<f64>,
    /// Length of each film's column of `film_factors`, kept so a prediction does not recompute it.
    film_norms: Vec<f64>,
}

impl TasteModel {
    /// Fits the model with the application's tuning values.
    pub fn fit(ratings: &HashMap<UserId, Ratings>) -> Self {
        Self::fit_tuned(ratings, Tuning::default())
    }

    /// Fits the model with exactly `k` dimensions (clamped to the matrix size).
    pub fn fit_with_k(ratings: &HashMap<UserId, Ratings>, k: usize) -> Self {
        Self::fit_tuned(
            ratings,
            Tuning {
                k,
                ..Tuning::default()
            },
        )
    }

    /// Fits the model with chosen tuning values, for offline evaluation.
    pub fn fit_tuned(ratings: &HashMap<UserId, Ratings>, tuning: Tuning) -> Self {
        let matrix = RatingMatrix::new(ratings);
        let baseline =
            Baseline::fit_with_shrink(&matrix, tuning.film_bias_shrink, tuning.user_bias_shrink);
        let (users, films) = (matrix.users().len(), matrix.films().len());
        let svd = truncated_svd(&matrix.residuals(&baseline), tuning.k);
        let s = &svd.singular_values;
        let k = s.len();
        debug_assert_eq!(k, tuning.k.min(users).min(films));

        let user_factors = DMatrix::from_fn(users, k, |i, c| svd.u[(i, c)] * s[c].sqrt());
        let user_taste = DMatrix::from_fn(users, k, |i, c| svd.u[(i, c)] * s[c]);
        let film_factors = DMatrix::from_fn(k, films, |c, j| s[c].sqrt() * svd.v_t[(c, j)]);
        let film_norms = film_factors.column_iter().map(|c| c.norm()).collect();

        Self {
            matrix,
            tuning,
            baseline,
            user_factors,
            user_taste,
            film_factors,
            film_norms,
        }
    }

    /// Dimensions actually kept.
    pub fn k(&self) -> usize {
        self.user_factors.ncols()
    }

    pub fn matrix(&self) -> &RatingMatrix {
        &self.matrix
    }

    pub fn baseline(&self) -> &Baseline {
        &self.baseline
    }

    /// `U_k · S_k · V_kᵀ`, row-major; equals the normalized matrix when nothing is cut.
    pub fn reconstruct(&self) -> Vec<Vec<f64>> {
        let product = &self.user_factors * &self.film_factors;
        product
            .row_iter()
            .map(|row| row.iter().copied().collect())
            .collect()
    }

    /// The users most similar to `user`, best first, at most `TWIN_LIST_LEN` of them.
    ///
    /// Empty when `user` has fewer than `MIN_RATINGS` ratings or is unknown. Never contains
    /// `user` itself or users with fewer than `MIN_RATINGS` ratings. Ties are ordered by user
    /// id so the list is stable between runs. Blocks and suspensions are applied by the service
    /// when the list is read (FR-09.6), not here.
    pub fn twins(&self, user: UserId) -> Vec<Twin> {
        let Some(me) = self.matrix.user_index(user) else {
            return Vec::new();
        };
        if self.matrix.rating_count(me) < MIN_RATINGS {
            return Vec::new();
        }

        let mut twins: Vec<Twin> = (0..self.matrix.users().len())
            .filter(|&other| other != me && self.matrix.rating_count(other) >= MIN_RATINGS)
            .map(|other| Twin {
                user: self.matrix.users()[other],
                score: self.user_similarity(me, other),
            })
            .collect();

        twins.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.user.cmp(&b.user)));
        twins.truncate(TWIN_LIST_LEN);
        twins
    }

    /// Predicted rating of `film` by `user` on the 0.5–5 scale (item-based step on the SVD).
    ///
    /// Starts from the baseline (`mean + user bias + film bias`) and corrects it with the user's
    /// own ratings: among the films the user rated, the `NEIGHBORS_L` whose `√S·Vᵀ` columns are
    /// most similar to `film` say how far above or below their baselines the user rated them,
    /// averaged with the similarity as weight. `NEIGHBOR_SHRINK` is added to the sum of the
    /// weights, so a correction resting on little similarity stays small.
    ///
    /// Only films with a positive similarity count as neighbors: in the Python prototype
    /// negative weights shrank the sum while `|sim|` grew the divisor, which broke predictions on
    /// small catalogs. The prototype also averaged ratings rebuilt from the SVD instead of the
    /// ratings the user gave. Falls back to the baseline when no rated film is similar. `None`
    /// when the user or the film is unknown.
    pub fn predict(&self, user: UserId, film: FilmId) -> Option<f32> {
        let u = self.matrix.user_index(user)?;
        let j = self.matrix.film_index(film)?;

        let target = self.film_factors.column(j);
        let mut neighbors: Vec<(usize, f64, f64)> = self
            .matrix
            .row(u)
            .filter(|&(f, _)| f != j)
            .filter_map(|(f, rating)| {
                let norms = self.film_norms[j] * self.film_norms[f];
                if norms == 0.0 {
                    return None;
                }
                let sim = target.dot(&self.film_factors.column(f)) / norms;
                let above_expected = f64::from(rating) - self.baseline.expected(u, f);
                (sim > 0.0).then_some((f, sim, above_expected))
            })
            .collect();
        neighbors.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        neighbors.truncate(self.tuning.neighbors);

        let (weighted, weights) = neighbors
            .iter()
            .fold((0.0, 0.0), |(sum, weights), &(_, sim, above_expected)| {
                (sum + sim * above_expected, weights + sim)
            });
        let divisor = weights + self.tuning.neighbor_shrink;
        let correction = if divisor == 0.0 {
            0.0
        } else {
            weighted / divisor
        };
        let prediction = self.baseline.expected(u, j) + correction;

        Some((prediction as f32).clamp(MIN_STARS, MAX_STARS))
    }

    /// Cosine of two users' rows of `U·S`; `0.0` when either row is zero.
    fn user_similarity(&self, a: usize, b: usize) -> f32 {
        let (a, b) = (self.user_taste.row(a), self.user_taste.row(b));
        let norms = a.norm() * b.norm();
        if norms == 0.0 {
            return 0.0;
        }
        (a.dot(&b) / norms).clamp(-1.0, 1.0) as f32
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::domain::thresholds::{MIN_RATINGS, SVD_K, TWIN_LIST_LEN};

    fn user(n: u128) -> UserId {
        UserId(Uuid::from_u128(n))
    }

    fn ratings(values: &[f32]) -> Ratings {
        values
            .iter()
            .enumerate()
            .map(|(film, &rating)| (FilmId(film as i64 + 1), rating))
            .collect()
    }

    /// Films in the test club; enough for every full user to pass `MIN_RATINGS`.
    const CLUB_FILMS: usize = 12;

    /// A and B like the first half of the films, C likes the second half, D rated too few.
    fn club() -> HashMap<UserId, Ratings> {
        let half = |liked: [f32; 3], disliked: [f32; 3]| -> Vec<f32> {
            let mut v = Vec::new();
            for _ in 0..CLUB_FILMS / 6 {
                v.extend(liked);
            }
            for _ in 0..CLUB_FILMS / 6 {
                v.extend(disliked);
            }
            v
        };
        let c: Vec<f32> = half([1.0, 1.0, 2.0], [5.0, 5.0, 4.0]);
        HashMap::from([
            (user(1), ratings(&half([5.0, 5.0, 4.0], [1.0, 1.0, 2.0]))),
            (user(2), ratings(&half([5.0, 4.0, 5.0], [1.0, 2.0, 1.0]))),
            (user(3), ratings(&c)),
            (user(4), ratings(&[5.0, 5.0, 4.0])),
        ])
    }

    #[test]
    fn the_test_club_fits_the_rating_threshold() {
        let club = club();
        assert!(club[&user(1)].len() >= MIN_RATINGS);
        assert!(club[&user(3)].len() >= MIN_RATINGS);
        assert!(club[&user(4)].len() < MIN_RATINGS);
    }

    #[test]
    fn k_is_clamped_to_the_matrix_size() {
        let model = TasteModel::fit(&club());
        assert_eq!(model.k(), SVD_K.min(4).min(CLUB_FILMS));
    }

    #[test]
    fn full_rank_reconstruction_gives_back_the_normalized_matrix() {
        let model = TasteModel::fit_with_k(&club(), CLUB_FILMS);
        let original = model.matrix().normalized(model.baseline());
        for (row, want) in model.reconstruct().iter().zip(&original) {
            for (got, want) in row.iter().zip(want) {
                assert!((got - want).abs() < 1e-6);
            }
        }
    }

    /// The club is smaller than the randomized SVD's sample, so nothing is approximated: the
    /// twin scores equal the cosines of the `U·S` rows of a full SVD of the dense matrix.
    #[test]
    fn twin_scores_match_a_full_svd_on_a_small_matrix() {
        let model = TasteModel::fit(&club());
        let dense = model.matrix().residuals(model.baseline()).to_dense();
        let svd = dense.svd(true, false);
        let (u, s) = (svd.u.expect("requested"), svd.singular_values);
        let taste = DMatrix::from_fn(u.nrows(), s.len(), |i, c| u[(i, c)] * s[c]);
        let cosine = |a: usize, b: usize| {
            taste.row(a).dot(&taste.row(b)) / (taste.row(a).norm() * taste.row(b).norm())
        };

        let me = model.matrix().user_index(user(1)).expect("in the club");
        let twins = model.twins(user(1));
        assert_eq!(twins.len(), 2);
        for twin in twins {
            let other = model.matrix().user_index(twin.user).expect("in the club");
            assert!((f64::from(twin.score) - cosine(me, other)).abs() < 1e-6);
        }
    }

    #[test]
    fn similar_taste_ranks_above_opposite_taste() {
        let twins = TasteModel::fit(&club()).twins(user(1));
        let ids: Vec<_> = twins.iter().map(|t| t.user).collect();
        assert_eq!(ids, vec![user(2), user(3)]);
        assert!(twins[0].score > twins[1].score);
        assert!(twins.iter().all(|t| (-1.0..=1.0).contains(&t.score)));
    }

    #[test]
    fn a_user_is_never_their_own_twin() {
        let twins = TasteModel::fit(&club()).twins(user(2));
        assert!(twins.iter().all(|t| t.user != user(2)));
    }

    #[test]
    fn users_with_too_few_ratings_are_not_listed() {
        let twins = TasteModel::fit(&club()).twins(user(1));
        assert!(twins.iter().all(|t| t.user != user(4)));
    }

    #[test]
    fn a_user_with_too_few_ratings_gets_no_list() {
        assert!(TasteModel::fit(&club()).twins(user(4)).is_empty());
    }

    #[test]
    fn an_unknown_user_gets_no_list() {
        assert!(TasteModel::fit(&club()).twins(user(99)).is_empty());
    }

    #[test]
    fn the_list_is_cut_at_its_maximum_length() {
        let mut all = HashMap::new();
        for n in 1..=(TWIN_LIST_LEN as u128 + 5) {
            let shift = (n % 3) as f32 * 0.5;
            let pattern = [5.0, 4.5 - shift, 4.0, 1.0 + shift, 1.5, 2.0];
            all.insert(user(n), ratings(&pattern.repeat(CLUB_FILMS / 6)));
        }
        let twins = TasteModel::fit(&all).twins(user(1));
        assert_eq!(twins.len(), TWIN_LIST_LEN);
        assert!(twins.windows(2).all(|w| w[0].score >= w[1].score));
    }
}
