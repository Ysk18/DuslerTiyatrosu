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
//! the k-dimensional space. The model computes it as `A·V`: a user's taste vector is the sum of
//! their normalized ratings times the films' rows of `V`. That needs only the user's own
//! ratings, so the vector of a user whose ratings changed, or who was not in the fit, is computed
//! the same way without refitting ("fold-in", [`TasteModel::fold_in`]). `U·√S` was tried first, but its dot products are `(A·Aᵀ)^½`, which
//! squeezed every score towards zero when k was close to the number of users. Film vectors
//! (`√S·Vᵀ`, as in the Python prototype) come from the same decomposition and drive predictions.

use std::collections::HashMap;

use kernel::{FilmId, UserId};
use nalgebra::DMatrix;

use super::Ratings;
use super::baseline::Baseline;
use super::matrix::RatingMatrix;
use super::recommend::AlsoLiked;
use super::rsvd::truncated_svd;
use super::thresholds::{
    FILM_BIAS_SHRINK, MIN_RATINGS, MIN_TWIN_SCORE, NEIGHBOR_SHRINK, NEIGHBORS_L, SVD_K,
    TWIN_LIST_LEN, USER_BIAS_SHRINK,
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

/// A user's position in taste space: the sum of their normalized ratings times the films'
/// rows of `V_k` (`k` numbers). Twin scores are cosines of these.
#[derive(Debug, Clone, PartialEq)]
pub struct TasteVector {
    pub user: UserId,
    /// Ratings of films the model knows; a user under `MIN_RATINGS` gets no vector.
    pub rating_count: usize,
    pub values: Vec<f64>,
}

/// A fitted model in the form it is stored (`store::save_model`): everything needed to fold in
/// users and list twins after a restart, without the ratings. Films and users keep the order of
/// the fit, so a fold-in from it adds up in the same order and gives the same numbers.
#[derive(Debug, Clone, PartialEq)]
pub struct SavedModel {
    pub mean: f64,
    pub user_bias_shrink: f64,
    /// `S_k`, largest first; with the directions it gives the film factors (`√S·Vᵀ`).
    pub singular_values: Vec<f64>,
    /// Ratings the model was fitted on.
    pub rating_count: usize,
    pub films: Vec<SavedFilm>,
    /// Taste vectors of the users with at least `MIN_RATINGS` ratings.
    pub users: Vec<TasteVector>,
    /// "Also liked" lists, counted from the ratings of the fit (`recommend::also_liked`). Empty
    /// from [`TasteModel::to_saved`]; the refit fills it.
    pub also_liked: AlsoLiked,
}

impl SavedModel {
    /// Dimensions kept.
    pub fn k(&self) -> usize {
        self.singular_values.len()
    }
}

/// One film of a [`SavedModel`].
#[derive(Debug, Clone, PartialEq)]
pub struct SavedFilm {
    pub film: FilmId,
    pub bias: f64,
    /// The film's column of `V_kᵀ` (`k` values).
    pub direction: Vec<f64>,
    /// Users who rated the film at the fit (`MIN_FILM_RATERS`).
    pub raters: u32,
}

/// The film side of a model: what a user's taste vector and predicted ratings are computed
/// from. Built from a [`SavedModel`], so it works after a restart without the rating matrix.
///
/// Predictions use the application's neighbor values (`NEIGHBORS_L`, `NEIGHBOR_SHRINK`); they
/// are not stored with the model.
#[derive(Debug, Clone)]
pub struct FilmSpace {
    films: HashMap<FilmId, usize>,
    /// Film id and rater count by film index, in the order of the fit.
    film_list: Vec<(FilmId, u32)>,
    baseline: Baseline,
    /// `V_kᵀ` (`k × films`).
    directions: DMatrix<f64>,
    /// `√S_k·V_kᵀ` (`k × films`), as in [`TasteModel`]; predictions compare films with it.
    factors: DMatrix<f64>,
    /// Length of each column of `factors`.
    norms: Vec<f64>,
}

impl FilmSpace {
    pub fn from_saved(saved: &SavedModel) -> Self {
        let k = saved.k();
        let films = saved
            .films
            .iter()
            .enumerate()
            .map(|(i, f)| (f.film, i))
            .collect();
        let baseline = Baseline::from_film_part(
            saved.mean,
            saved.films.iter().map(|f| f.bias).collect(),
            saved.user_bias_shrink,
        );
        let directions = DMatrix::from_fn(k, saved.films.len(), |c, j| saved.films[j].direction[c]);
        // The same product as in the fit, so predictions equal `TasteModel::predict`.
        let factors = DMatrix::from_fn(k, saved.films.len(), |c, j| {
            saved.singular_values[c].sqrt() * directions[(c, j)]
        });
        let norms = factors.column_iter().map(|c| c.norm()).collect();
        Self {
            films,
            film_list: saved.films.iter().map(|f| (f.film, f.raters)).collect(),
            baseline,
            directions,
            factors,
            norms,
        }
    }

    /// Every film of the model with its rater count, in the order of the fit.
    pub fn films(&self) -> &[(FilmId, u32)] {
        &self.film_list
    }

    /// Users who rated `film` at the fit; `None` when the model does not know it.
    pub fn raters(&self, film: FilmId) -> Option<u32> {
        Some(self.film_list[*self.films.get(&film)?].1)
    }

    /// Predicts ratings for one user from their current `ratings` (films the model does not know
    /// are skipped). Build it once and call [`UserPredictor::predict`] for each film.
    pub fn predictor(&self, ratings: &Ratings) -> UserPredictor<'_> {
        let mut known: Vec<(usize, f32)> = ratings
            .iter()
            .filter_map(|(film, &rating)| Some((*self.films.get(film)?, rating)))
            .collect();
        // Film order, as a row of the rating matrix, so sums match the fit.
        known.sort_unstable_by_key(|&(film, _)| film);
        let user_bias = self.baseline.user_bias_of(known.iter().copied());
        let known = known
            .into_iter()
            .map(|(film, rating)| (film, f64::from(rating) - self.expected(user_bias, film)))
            .collect();
        UserPredictor {
            space: self,
            user_bias,
            known,
        }
    }

    /// One predictor per user of `users`, in that order and without duplicates; a user missing
    /// from `ratings` gets a predictor with no known ratings.
    pub fn predictors(
        &self,
        ratings: &HashMap<UserId, Ratings>,
        users: &[UserId],
    ) -> Vec<UserPredictor<'_>> {
        let none = Ratings::new();
        let mut seen = std::collections::HashSet::new();
        users
            .iter()
            .filter(|user| seen.insert(**user))
            .map(|user| self.predictor(ratings.get(user).unwrap_or(&none)))
            .collect()
    }

    /// Predicted rating of `film` from `ratings` (see [`Self::predictor`]); `None` when the
    /// model does not know the film.
    pub fn predict(&self, ratings: &Ratings, film: FilmId) -> Option<f32> {
        self.predictor(ratings).predict(film)
    }

    /// `mean + user bias + film bias`, added in the order of [`Baseline::expected`].
    fn expected(&self, user_bias: f64, film: usize) -> f64 {
        self.baseline.mean() + user_bias + self.baseline.film_bias(film)
    }

    /// Dimensions kept.
    pub fn k(&self) -> usize {
        self.directions.nrows()
    }

    /// Taste vector of `user` from their current `ratings`, as [`TasteModel::fold_in`].
    pub fn fold_in(&self, user: UserId, ratings: &Ratings) -> Option<TasteVector> {
        fold_in(
            &self.baseline,
            &self.directions,
            user,
            ratings
                .iter()
                .filter_map(|(film, &rating)| Some((*self.films.get(film)?, rating)))
                .collect(),
        )
    }
}

/// Predicted ratings of one user, from a [`FilmSpace`] and the user's current ratings.
#[derive(Debug, Clone)]
pub struct UserPredictor<'a> {
    space: &'a FilmSpace,
    user_bias: f64,
    /// The user's known ratings as `(film index, rating − expected)`, by film index.
    known: Vec<(usize, f64)>,
}

impl UserPredictor<'_> {
    /// Ratings of films the model knows.
    pub fn known_count(&self) -> usize {
        self.known.len()
    }

    /// The predicted rating of `film`, as [`TasteModel::predict`] computes it (choice 33);
    /// `None` when the model does not know the film.
    pub fn predict(&self, film: FilmId) -> Option<f32> {
        let space = self.space;
        let j = *space.films.get(&film)?;
        Some(predict_rating(
            &space.factors,
            &space.norms,
            Tuning::default(),
            self.known.iter().copied(),
            j,
            space.expected(self.user_bias, j),
        ))
    }
}

/// Fold-in of `known` `(film index, rating)` ratings (see [`TasteModel::fold_in`]).
fn fold_in(
    baseline: &Baseline,
    directions: &DMatrix<f64>,
    user: UserId,
    mut known: Vec<(usize, f32)>,
) -> Option<TasteVector> {
    if known.len() < MIN_RATINGS {
        return None;
    }
    // Film order, so the sum is added up in the same order as in the fit.
    known.sort_unstable_by_key(|&(film, _)| film);

    let user_bias = baseline.user_bias_of(known.iter().copied());
    let mut values = vec![0.0; directions.nrows()];
    for &(film, rating) in &known {
        let residual = f64::from(rating) - baseline.mean() - user_bias - baseline.film_bias(film);
        for (value, direction) in values.iter_mut().zip(directions.column(film).iter()) {
            *value += residual * direction;
        }
    }
    Some(TasteVector {
        user,
        rating_count: known.len(),
        values,
    })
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
    /// `A·V_k` (= `U_k·S_k` for an exact SVD): one row per user (`users × k`); used only for
    /// user similarity.
    user_taste: DMatrix<f64>,
    /// `V_kᵀ`: one column per film (`k × films`); a user's taste vector is the sum of their
    /// normalized ratings times these columns.
    film_directions: DMatrix<f64>,
    /// `√S_k·V_kᵀ`: one column per film (`k × films`).
    film_factors: DMatrix<f64>,
    /// Length of each film's column of `film_factors`, kept so a prediction does not recompute it.
    film_norms: Vec<f64>,
    /// `S_k`, largest first; stored with the model (`SavedModel`).
    singular_values: Vec<f64>,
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
        // `A·V_k`, the same sum `fold_in` computes, so a fitted user's vector and the fold-in of
        // their unchanged ratings are equal. With the randomized SVD it differs slightly from
        // `U_k·S_k` (by what the sampled directions miss); with an exact SVD they are the same.
        let user_taste = matrix.residuals(&baseline).mul(&svd.v_t.transpose());
        let film_factors = DMatrix::from_fn(k, films, |c, j| s[c].sqrt() * svd.v_t[(c, j)]);
        let film_norms = film_factors.column_iter().map(|c| c.norm()).collect();
        let singular_values = s.to_vec();

        Self {
            matrix,
            tuning,
            baseline,
            user_factors,
            user_taste,
            film_directions: svd.v_t,
            film_factors,
            film_norms,
            singular_values,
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
    /// `user` itself, users with fewer than `MIN_RATINGS` ratings, or users with a score under
    /// `MIN_TWIN_SCORE` (shown as 0 %: no shared taste is no twin). Ties are ordered by user
    /// id so the list is stable between runs. Blocks and suspensions are applied by the service
    /// when the list is read (FR-09.6), not here.
    pub fn twins(&self, user: UserId) -> Vec<Twin> {
        self.taste_vector(user)
            .map(|me| self.twins_of(&me))
            .unwrap_or_default()
    }

    /// The fitted taste vector of `user`; `None` when unknown or under `MIN_RATINGS`.
    pub fn taste_vector(&self, user: UserId) -> Option<TasteVector> {
        let me = self.matrix.user_index(user)?;
        let rating_count = self.matrix.rating_count(me);
        (rating_count >= MIN_RATINGS).then(|| TasteVector {
            user,
            rating_count,
            values: self.user_taste.row(me).iter().copied().collect(),
        })
    }

    /// Taste vector of `user` from their current `ratings`, without refitting (fold-in).
    ///
    /// Each rating of a film the model knows is normalized with the model's baseline (the user's
    /// bias is recomputed from these ratings) and multiplied by the film's row of `V_k`; films
    /// the model has not seen are skipped. For a fitted user whose ratings did not change the
    /// result equals their fitted vector. `None` under `MIN_RATINGS` known films.
    pub fn fold_in(&self, user: UserId, ratings: &Ratings) -> Option<TasteVector> {
        fold_in(
            &self.baseline,
            &self.film_directions,
            user,
            ratings
                .iter()
                .filter_map(|(&film, &rating)| Some((self.matrix.film_index(film)?, rating)))
                .collect(),
        )
    }

    /// The model in the form it is stored: films with bias and direction, and the taste vector
    /// of every user with at least `MIN_RATINGS` ratings.
    pub fn to_saved(&self) -> SavedModel {
        let raters = self.matrix.film_raters();
        let films = self
            .matrix
            .films()
            .iter()
            .enumerate()
            .map(|(j, &film)| SavedFilm {
                film,
                bias: self.baseline.film_bias(j),
                direction: self.film_directions.column(j).iter().copied().collect(),
                raters: raters[j],
            })
            .collect();
        SavedModel {
            mean: self.baseline.mean(),
            user_bias_shrink: self.baseline.user_shrink(),
            singular_values: self.singular_values.clone(),
            rating_count: self.matrix.len(),
            films,
            users: self
                .matrix
                .users()
                .iter()
                .filter_map(|&user| self.taste_vector(user))
                .collect(),
            also_liked: AlsoLiked::new(),
        }
    }

    /// The fitted users most similar to `me` (which need not be a fitted vector), with the same
    /// rules as [`Self::twins`]. When `me.user` was fitted, their fitted row is skipped.
    pub fn twins_of(&self, me: &TasteVector) -> Vec<Twin> {
        let mine = nalgebra::DVector::from_column_slice(&me.values);
        let my_norm = mine.norm();
        let mut twins: Vec<Twin> = (0..self.matrix.users().len())
            .filter(|&other| {
                self.matrix.users()[other] != me.user
                    && self.matrix.rating_count(other) >= MIN_RATINGS
            })
            .map(|other| {
                let theirs = self.user_taste.row(other);
                let norms = my_norm * theirs.norm();
                let score = if norms == 0.0 {
                    0.0
                } else {
                    (theirs.transpose().dot(&mine) / norms).clamp(-1.0, 1.0) as f32
                };
                Twin {
                    user: self.matrix.users()[other],
                    score,
                }
            })
            // Shown as 0 % or less: no shared taste is no twin (#56: match % is 1–100).
            .filter(|twin| twin.score >= MIN_TWIN_SCORE)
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
        let known = self
            .matrix
            .row(u)
            .map(|(f, rating)| (f, f64::from(rating) - self.baseline.expected(u, f)));
        Some(predict_rating(
            &self.film_factors,
            &self.film_norms,
            self.tuning,
            known,
            j,
            self.baseline.expected(u, j),
        ))
    }
}

/// Baseline plus the item-based correction (choice 33), shared by [`TasteModel::predict`] and
/// [`UserPredictor::predict`] so both give the same number.
///
/// `known`: the user's ratings as `(film index, rating − expected)`; `factors`/`norms`: the film
/// factors `√S·Vᵀ` and their lengths; `expected`: the baseline of `film` for this user.
fn predict_rating(
    factors: &DMatrix<f64>,
    norms: &[f64],
    tuning: Tuning,
    known: impl Iterator<Item = (usize, f64)>,
    film: usize,
    expected: f64,
) -> f32 {
    let target = factors.column(film);
    let mut neighbors: Vec<(usize, f64, f64)> = known
        .filter(|&(f, _)| f != film)
        .filter_map(|(f, above_expected)| {
            let product = norms[film] * norms[f];
            if product == 0.0 {
                return None;
            }
            let sim = target.dot(&factors.column(f)) / product;
            (sim > 0.0).then_some((f, sim, above_expected))
        })
        .collect();
    neighbors.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    neighbors.truncate(tuning.neighbors);

    let (weighted, weights) = neighbors
        .iter()
        .fold((0.0, 0.0), |(sum, weights), &(_, sim, above_expected)| {
            (sum + sim * above_expected, weights + sim)
        });
    let divisor = weights + tuning.neighbor_shrink;
    let correction = if divisor == 0.0 {
        0.0
    } else {
        weighted / divisor
    };
    ((expected + correction) as f32).clamp(MIN_STARS, MAX_STARS)
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::domain::thresholds::{MIN_RATINGS, MIN_TWIN_SCORE, SVD_K, TWIN_LIST_LEN};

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
        // User 3's opposite taste is no twin; user 2 is.
        assert_eq!(twins.len(), 1);
        for twin in twins {
            let other = model.matrix().user_index(twin.user).expect("in the club");
            assert!((f64::from(twin.score) - cosine(me, other)).abs() < 1e-6);
        }
    }

    /// Fold-in of a fitted user's unchanged ratings gives back their fitted vector, so the
    /// fold-in of a changed user lands in the same space as everyone else.
    #[test]
    fn fold_in_of_unchanged_ratings_equals_the_fitted_vector() {
        let club = club();
        let model = TasteModel::fit(&club);
        for n in [1, 2, 3] {
            let fitted = model.taste_vector(user(n)).expect("enough ratings");
            let folded = model
                .fold_in(user(n), &club[&user(n)])
                .expect("enough ratings");
            assert_eq!(folded.rating_count, fitted.rating_count);
            for (a, b) in folded.values.iter().zip(&fitted.values) {
                assert!((a - b).abs() < 1e-9, "{folded:?} vs {fitted:?}");
            }
        }
    }

    /// A user who joined after the fit and rates like user 1 gets users 1 and 2 first.
    #[test]
    fn a_new_user_gets_twins_from_their_own_taste_group() {
        let model = TasteModel::fit(&club());
        let newcomer = ratings(&[5.0, 4.5, 4.0, 5.0, 5.0, 4.5, 1.0, 1.5, 2.0, 1.0, 1.0, 1.5]);
        let me = model.fold_in(user(50), &newcomer).expect("enough ratings");

        let ids: Vec<_> = model.twins_of(&me).iter().map(|t| t.user).collect();
        assert_eq!(
            ids,
            [user(1), user(2)],
            "user 3's opposite taste is no twin"
        );
    }

    /// Films the model has never seen carry no direction and are ignored; they do not count
    /// towards `MIN_RATINGS` either.
    #[test]
    fn films_unknown_to_the_model_are_ignored() {
        let club = club();
        let model = TasteModel::fit(&club);
        let mut with_new_films = club[&user(1)].clone();
        with_new_films.insert(FilmId(900), 1.0);
        with_new_films.insert(FilmId(901), 5.0);

        let plain = model.fold_in(user(1), &club[&user(1)]).expect("enough");
        let extended = model.fold_in(user(1), &with_new_films).expect("enough");
        assert_eq!(plain, extended);

        let only_new: Ratings = (900..900 + MIN_RATINGS as i64)
            .map(|film| (FilmId(film), 4.0))
            .collect();
        assert!(model.fold_in(user(60), &only_new).is_none());
    }

    #[test]
    fn a_user_under_the_rating_threshold_gets_no_vector() {
        let model = TasteModel::fit(&club());
        assert!(model.taste_vector(user(4)).is_none());
        assert!(model.fold_in(user(4), &club()[&user(4)]).is_none());
    }

    /// A new rating moves the user's vector at once: rating the other half of the films like
    /// user 3 does turns user 1's nearest twin from user 2 into user 3.
    #[test]
    fn new_ratings_move_the_vector_without_a_refit() {
        let club = club();
        let model = TasteModel::fit(&club);
        assert_eq!(model.twins(user(1))[0].user, user(2));

        let changed: Ratings = club[&user(3)].clone();
        let me = model.fold_in(user(1), &changed).expect("enough ratings");
        assert_eq!(model.twins_of(&me)[0].user, user(3));
    }

    /// Opposite taste gives a negative score, which is no twin (#56: match % is 1–100).
    #[test]
    fn opposite_taste_is_not_a_twin() {
        let twins = TasteModel::fit(&club()).twins(user(1));
        let ids: Vec<_> = twins.iter().map(|t| t.user).collect();
        assert_eq!(ids, vec![user(2)]);
        assert!(
            twins
                .iter()
                .all(|t| (MIN_TWIN_SCORE..=1.0).contains(&t.score))
        );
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

    /// The stored form is enough to fold users in after a restart: same vectors, same numbers.
    #[test]
    fn a_film_space_from_the_saved_model_folds_in_like_the_model() {
        let model = TasteModel::fit(&club());
        let saved = model.to_saved();
        assert_eq!(saved.k(), model.k());
        assert_eq!(saved.films.len(), CLUB_FILMS);
        assert_eq!(saved.users.len(), 3, "user 4 is under MIN_RATINGS");
        assert_eq!(saved.rating_count, model.matrix().len());
        assert!(saved.singular_values.windows(2).all(|w| w[0] >= w[1]));

        let space = FilmSpace::from_saved(&saved);
        let mut changed = club();
        changed.get_mut(&user(1)).unwrap().insert(FilmId(3), 1.0);
        changed.insert(user(9), ratings(&[4.0; CLUB_FILMS]));
        for (u, r) in &changed {
            assert_eq!(space.fold_in(*u, r), model.fold_in(*u, r), "user {u:?}");
        }
        for vector in &saved.users {
            assert_eq!(model.taste_vector(vector.user).as_ref(), Some(vector));
        }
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

    /// 40 users, 30 films, about 60% of the cells rated with whole and half stars.
    fn varied() -> HashMap<UserId, Ratings> {
        let mut seed = 11_u64;
        let mut next = move || {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (seed >> 33) as u32
        };
        (1..=40)
            .map(|u| {
                let ratings = (1..=30)
                    .filter_map(|f| {
                        let roll = next();
                        (roll % 10 < 6).then(|| (FilmId(f), 0.5 * (1 + next() % 10) as f32))
                    })
                    .collect();
                (user(u), ratings)
            })
            .collect()
    }

    /// A restarted service predicts from the stored model exactly what the fitted model predicts.
    #[test]
    fn a_film_space_from_the_saved_model_predicts_like_the_model() {
        let all = varied();
        let model = TasteModel::fit(&all);
        let space = FilmSpace::from_saved(&model.to_saved());
        let mut compared = 0;
        for (u, r) in &all {
            let predictor = space.predictor(r);
            assert_eq!(predictor.known_count(), r.len());
            for &film in model.matrix().films() {
                assert_eq!(
                    predictor.predict(film),
                    model.predict(*u, film),
                    "{u:?} {film:?}"
                );
                compared += 1;
            }
        }
        assert_eq!(compared, 40 * 30);
    }

    #[test]
    fn the_saved_model_keeps_each_films_rater_count() {
        let all = varied();
        let space = FilmSpace::from_saved(&TasteModel::fit(&all).to_saved());
        for &(film, raters) in space.films() {
            let expected = all.values().filter(|r| r.contains_key(&film)).count();
            assert_eq!(raters as usize, expected, "{film:?}");
            assert_eq!(space.raters(film), Some(raters));
        }
        assert_eq!(space.raters(FilmId(999)), None);
    }

    #[test]
    fn a_prediction_from_new_ratings_needs_no_refit() {
        let all = varied();
        let space = FilmSpace::from_saved(&TasteModel::fit(&all).to_saved());
        assert_eq!(
            space.predict(&ratings(&[5.0; 5]), FilmId(999)),
            None,
            "unknown film"
        );

        // A user the fit never saw, with no ratings: the film's baseline, inside the scale.
        let none = space.predict(&Ratings::new(), FilmId(1)).unwrap();
        assert!((MIN_STARS..=MAX_STARS).contains(&none));

        // Ratings given after the fit move the prediction: a user who loved every other film is
        // predicted to like film 1 more than one who disliked them all.
        let mut fan = Ratings::new();
        for f in 2..=30 {
            fan.insert(FilmId(f), 5.0);
        }
        let mut critic = fan.clone();
        critic.values_mut().for_each(|r| *r = 0.5);
        let (fan, critic) = (
            space.predict(&fan, FilmId(1)).unwrap(),
            space.predict(&critic, FilmId(1)).unwrap(),
        );
        assert!(fan > critic, "fan {fan} critic {critic}");
    }
}
