//! The expected rating of a film by a user before any taste is considered:
//! `mean + user bias + film bias`.
//!
//! - `mean`: the mean of all ratings.
//! - film bias: how far the film's ratings are from `mean` ("everyone likes this film").
//! - user bias: how far the user's ratings are from what `mean` and the film biases expect
//!   ("this user rates high").
//!
//! Both biases are shrunk towards 0 when they rest on few ratings: a sum is divided by
//! `shrink + count` instead of `count`, so one 5-star rating does not make a film "loved by all".
//!
//! The engine factorizes what is left after the baseline (`rating - expected`). Before, only the
//! user's mean was subtracted, so a film liked by everyone stayed positive in every row: taste
//! vectors then partly measured "likes popular films", and a formula without SVD predicted
//! ratings better than the engine (MovieLens 100k: MAE 0.756 against 0.800).

use super::matrix::RatingMatrix;
use super::thresholds::{FILM_BIAS_SHRINK, USER_BIAS_SHRINK};

/// Baseline of one rating matrix; users and films are indexed as in the matrix.
#[derive(Debug, Clone, PartialEq)]
pub struct Baseline {
    mean: f64,
    film_bias: Vec<f64>,
    user_bias: Vec<f64>,
    /// Kept so the bias of a user who was not in the fit is computed the same way (fold-in).
    user_shrink: f64,
}

impl Baseline {
    /// Computes the baseline of `matrix` with the provisional shrink values.
    pub fn fit(matrix: &RatingMatrix) -> Self {
        Self::fit_with_shrink(matrix, FILM_BIAS_SHRINK, USER_BIAS_SHRINK)
    }

    /// [`Self::fit`] with chosen shrink values, for offline evaluation.
    pub fn fit_with_shrink(matrix: &RatingMatrix, film_shrink: f64, user_shrink: f64) -> Self {
        let (users, films) = (matrix.users().len(), matrix.films().len());
        let ratings = || (0..users).flat_map(|user| matrix.row(user).map(move |cell| (user, cell)));

        let sum: f64 = ratings().map(|(_, (_, rating))| f64::from(rating)).sum();
        let mean = if matrix.is_empty() {
            0.0
        } else {
            sum / matrix.len() as f64
        };

        // Per film: summed distance of its ratings from the mean, and how many there are.
        let mut per_film = vec![(0.0, 0.0); films];
        for (_, (film, rating)) in ratings() {
            per_film[film].0 += f64::from(rating) - mean;
            per_film[film].1 += 1.0;
        }
        let film_bias: Vec<f64> = per_film
            .into_iter()
            .map(|(sum, count)| shrunk(sum, count, film_shrink))
            .collect();

        let mut baseline = Self {
            mean,
            film_bias,
            user_bias: Vec::with_capacity(users),
            user_shrink,
        };
        baseline.user_bias = (0..users)
            .map(|user| baseline.user_bias_of(matrix.row(user)))
            .collect();
        baseline
    }

    /// Bias of a user with these `(film index, rating)` ratings, computed as in the fit. Used for
    /// the fitted users and, at fold-in, for a user whose ratings changed since.
    pub fn user_bias_of(&self, ratings: impl Iterator<Item = (usize, f32)>) -> f64 {
        let (sum, count) = ratings.fold((0.0, 0.0), |(sum, count), (film, rating)| {
            (
                sum + f64::from(rating) - self.mean - self.film_bias[film],
                count + 1.0,
            )
        });
        shrunk(sum, count, self.user_shrink)
    }

    /// The film part of a stored baseline (`SavedModel`): enough for [`Self::user_bias_of`]
    /// and the film biases. It has no user biases, so [`Self::user_bias`] and
    /// [`Self::expected`] must not be called on it.
    pub fn from_film_part(mean: f64, film_bias: Vec<f64>, user_shrink: f64) -> Self {
        Self {
            mean,
            film_bias,
            user_bias: Vec::new(),
            user_shrink,
        }
    }

    /// The shrink of user biases this baseline was fitted with.
    pub fn user_shrink(&self) -> f64 {
        self.user_shrink
    }

    /// Mean of all ratings.
    pub fn mean(&self) -> f64 {
        self.mean
    }

    pub fn film_bias(&self, film: usize) -> f64 {
        self.film_bias[film]
    }

    pub fn user_bias(&self, user: usize) -> f64 {
        self.user_bias[user]
    }

    /// `mean + user bias + film bias`: the rating expected without knowing the user's taste.
    pub fn expected(&self, user: usize, film: usize) -> f64 {
        self.mean + self.user_bias[user] + self.film_bias[film]
    }
}

/// `sum / (shrink + count)`; `0.0` when there is nothing to divide.
fn shrunk(sum: f64, count: f64, shrink: f64) -> f64 {
    let divisor = shrink + count;
    if divisor == 0.0 { 0.0 } else { sum / divisor }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use kernel::{FilmId, UserId};
    use uuid::Uuid;

    use super::*;
    use crate::Ratings;

    fn user(n: u128) -> UserId {
        UserId(Uuid::from_u128(n))
    }

    fn ratings(pairs: &[(i64, f32)]) -> Ratings {
        pairs
            .iter()
            .map(|&(film, rating)| (FilmId(film), rating))
            .collect()
    }

    /// Film 1 is rated 5 by all ten users, film 2 is rated 1 by all of them, and only user 1
    /// rated film 3 (5 stars).
    fn club() -> RatingMatrix {
        let mut all = HashMap::new();
        for n in 1..=10 {
            let mut mine = ratings(&[(1, 5.0), (2, 1.0)]);
            if n == 1 {
                mine.insert(FilmId(3), 5.0);
            }
            all.insert(user(n), mine);
        }
        RatingMatrix::new(&all)
    }

    #[test]
    fn without_shrinking_the_film_bias_is_the_distance_from_the_mean() {
        let matrix = club();
        let baseline = Baseline::fit_with_shrink(&matrix, 0.0, 0.0);
        let mean = (10.0 * 5.0 + 10.0 * 1.0 + 5.0) / 21.0;
        assert!((baseline.mean() - mean).abs() < 1e-9);
        assert!((baseline.film_bias(0) - (5.0 - mean)).abs() < 1e-9);
        assert!((baseline.film_bias(1) - (1.0 - mean)).abs() < 1e-9);
        // Users who rated only films 1 and 2 are fully explained by the film biases.
        assert!(baseline.user_bias(1).abs() < 1e-9);
        assert!((baseline.expected(1, 0) - 5.0).abs() < 1e-9);
    }

    #[test]
    fn a_film_everyone_rates_high_gets_a_positive_bias_and_a_low_one_a_negative_bias() {
        let baseline = Baseline::fit(&club());
        assert!(baseline.film_bias(0) > 0.0);
        assert!(baseline.film_bias(1) < 0.0);
    }

    /// One 5-star rating says little about a film: its bias stays far below that of a film ten
    /// users rated 5.
    #[test]
    fn a_film_with_one_rating_is_shrunk_towards_zero() {
        let matrix = club();
        let baseline = Baseline::fit(&matrix);
        assert!(baseline.film_bias(2) > 0.0);
        assert!(baseline.film_bias(2) < baseline.film_bias(0) / 2.0);

        let unshrunk = Baseline::fit_with_shrink(&matrix, 0.0, 0.0);
        assert!(baseline.film_bias(2) < unshrunk.film_bias(2));
    }

    /// A user who rates everything one star above the others gets a positive bias, smaller
    /// than one star because it rests on two ratings.
    #[test]
    fn a_generous_user_gets_a_positive_bias_shrunk_by_their_few_ratings() {
        let mut all = HashMap::new();
        for n in 1..=10 {
            all.insert(user(n), ratings(&[(1, 4.0), (2, 2.0)]));
        }
        all.insert(user(11), ratings(&[(1, 5.0), (2, 3.0)]));
        let baseline = Baseline::fit(&RatingMatrix::new(&all));
        let generous = baseline.user_bias(10);
        assert!(generous > 0.0 && generous < 1.0, "{generous}");
        assert!(
            baseline.user_bias(0) < 0.0,
            "the others sit just under the mean"
        );
        assert!(generous > baseline.user_bias(0));
    }

    #[test]
    fn an_empty_matrix_has_a_zero_baseline() {
        let baseline = Baseline::fit(&RatingMatrix::new(&HashMap::new()));
        assert_eq!(baseline.mean(), 0.0);
    }
}
