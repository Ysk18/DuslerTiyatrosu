//! Taste model: truncated SVD of the normalized rating matrix and the "Find your film twin"
//! list (FR-09.1, FR-09.2).
//!
//! User similarity is the cosine of the users' rows of `U·√S` (approved for WBS-9.1). Film
//! vectors (`√S·Vᵀ`) come from the same decomposition and are used by recommendations (T-10).

use std::collections::HashMap;

use kernel::UserId;
use nalgebra::{DMatrix, SVD};

use super::Ratings;
use super::matrix::RatingMatrix;
use super::thresholds::{MIN_RATINGS, SVD_K, TWIN_LIST_LEN};

/// One entry of a "Find your film twin" list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Twin {
    pub user: UserId,
    /// Cosine similarity in `[-1.0, 1.0]`.
    pub score: f32,
}

/// Result of one run of the engine over all ratings.
#[derive(Debug, Clone)]
pub struct TasteModel {
    matrix: RatingMatrix,
    /// `U_k·√S_k`: one row per user (`users × k`).
    user_factors: DMatrix<f64>,
    /// `√S_k·V_kᵀ`: one column per film (`k × films`).
    film_factors: DMatrix<f64>,
}

impl TasteModel {
    /// Fits the model with `k = min(SVD_K, users, films)` dimensions.
    pub fn fit(ratings: &HashMap<UserId, Ratings>) -> Self {
        Self::fit_with_k(ratings, SVD_K)
    }

    /// Fits the model with exactly `k` dimensions (clamped to the matrix size).
    pub fn fit_with_k(ratings: &HashMap<UserId, Ratings>, k: usize) -> Self {
        let matrix = RatingMatrix::new(ratings);
        let (users, films) = (matrix.users().len(), matrix.films().len());
        let k = k.min(users).min(films);

        let empty = |matrix| Self {
            matrix,
            user_factors: DMatrix::zeros(users, 0),
            film_factors: DMatrix::zeros(0, films),
        };
        if k == 0 {
            return empty(matrix);
        }

        let normalized = matrix.normalized();
        let a = DMatrix::from_fn(users, films, |i, j| normalized[i][j]);
        let SVD {
            u,
            v_t,
            singular_values: s,
        } = a.svd(true, true);
        let (Some(u), Some(v_t)) = (u, v_t) else {
            // Both factors were requested above, so nalgebra always returns them.
            return empty(matrix);
        };

        // Keep the k largest singular values, whatever order the decomposition returns.
        let mut order: Vec<usize> = (0..s.len()).collect();
        order.sort_by(|&x, &y| s[y].total_cmp(&s[x]));
        order.truncate(k);

        let user_factors = DMatrix::from_fn(users, k, |i, c| u[(i, order[c])] * s[order[c]].sqrt());
        let film_factors =
            DMatrix::from_fn(k, films, |c, j| s[order[c]].sqrt() * v_t[(order[c], j)]);

        Self {
            matrix,
            user_factors,
            film_factors,
        }
    }

    /// Dimensions actually kept.
    pub fn k(&self) -> usize {
        self.user_factors.ncols()
    }

    pub fn matrix(&self) -> &RatingMatrix {
        &self.matrix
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

    /// Cosine of two users' rows of `U·√S`; `0.0` when either row is zero.
    fn user_similarity(&self, a: usize, b: usize) -> f32 {
        let (a, b) = (self.user_factors.row(a), self.user_factors.row(b));
        let norms = a.norm() * b.norm();
        if norms == 0.0 {
            return 0.0;
        }
        (a.dot(&b) / norms).clamp(-1.0, 1.0) as f32
    }
}

#[cfg(test)]
mod tests {
    use kernel::FilmId;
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

    /// A and B like the first three films, C likes the last three, D rated too few films.
    fn club() -> HashMap<UserId, Ratings> {
        HashMap::from([
            (user(1), ratings(&[5.0, 5.0, 4.0, 1.0, 1.0, 2.0])),
            (user(2), ratings(&[5.0, 4.0, 5.0, 1.0, 2.0, 1.0])),
            (user(3), ratings(&[1.0, 1.0, 2.0, 5.0, 5.0, 4.0])),
            (user(4), ratings(&[5.0, 5.0, 4.0])),
        ])
    }

    #[test]
    fn k_is_clamped_to_the_matrix_size() {
        let model = TasteModel::fit(&club());
        assert_eq!(model.k(), SVD_K.min(4).min(6));
    }

    #[test]
    fn full_rank_reconstruction_gives_back_the_normalized_matrix() {
        let model = TasteModel::fit_with_k(&club(), 6);
        let original = model.matrix().normalized();
        for (row, want) in model.reconstruct().iter().zip(&original) {
            for (got, want) in row.iter().zip(want) {
                assert!((got - want).abs() < 1e-6);
            }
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
        assert!(club()[&user(4)].len() < MIN_RATINGS);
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
            all.insert(
                user(n),
                ratings(&[5.0, 4.5 - shift, 4.0, 1.0 + shift, 1.5, 2.0]),
            );
        }
        let twins = TasteModel::fit(&all).twins(user(1));
        assert_eq!(twins.len(), TWIN_LIST_LEN);
        assert!(twins.windows(2).all(|w| w[0].score >= w[1].score));
    }
}
