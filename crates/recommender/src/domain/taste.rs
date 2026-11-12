//! Taste model: truncated SVD of the normalized rating matrix and the "Find your film twin"
//! list (FR-09.1, FR-09.2).
//!
//! User similarity is the cosine of the users' rows of `U·√S` (approved for WBS-9.1). Film
//! vectors (`√S·Vᵀ`) come from the same decomposition and are used by recommendations (T-10).

use std::collections::HashMap;

use kernel::UserId;

use super::Ratings;
use super::matrix::RatingMatrix;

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
}

impl TasteModel {
    /// Fits the model with `k = min(SVD_K, users, films)` dimensions.
    pub fn fit(_ratings: &HashMap<UserId, Ratings>) -> Self {
        todo!("WBS-9.1 A2")
    }

    /// Fits the model with exactly `k` dimensions (clamped to the matrix size).
    pub fn fit_with_k(_ratings: &HashMap<UserId, Ratings>, _k: usize) -> Self {
        todo!("WBS-9.1 A2")
    }

    /// Dimensions actually kept.
    pub fn k(&self) -> usize {
        let _ = &self.matrix;
        todo!("WBS-9.1 A2")
    }

    pub fn matrix(&self) -> &RatingMatrix {
        &self.matrix
    }

    /// `U_k · S_k · V_kᵀ`, row-major; equals the normalized matrix when nothing is cut.
    pub fn reconstruct(&self) -> Vec<Vec<f64>> {
        todo!("WBS-9.1 A2")
    }

    /// The users most similar to `user`, best first, at most `TWIN_LIST_LEN` of them.
    ///
    /// Empty when `user` has fewer than `MIN_RATINGS` ratings or is unknown. Never contains
    /// `user` itself or users with fewer than `MIN_RATINGS` ratings. Ties are ordered by user
    /// id so the list is stable between runs. Blocks and suspensions are applied by the service
    /// when the list is read (FR-09.6), not here.
    pub fn twins(&self, _user: UserId) -> Vec<Twin> {
        todo!("WBS-9.1 A2")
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
