//! Dense user × film rating matrix and its normalization (FR-09.1).
//!
//! Normalization follows Sarwar et al. ("Applying SVD on item-based filtering"): an empty cell
//! gets the film's mean rating, then the user's mean rating is subtracted from the whole row.
//! Both means are taken over **rated cells only** (the Python prototype divided by the number of
//! all cells, which pushed every mean towards zero).

use std::collections::HashMap;

use kernel::{FilmId, UserId};

use super::Ratings;

/// Ratings of many users laid out as a matrix. Users and films are sorted by id, so the same
/// input always gives the same layout.
#[derive(Debug, Clone)]
pub struct RatingMatrix {
    users: Vec<UserId>,
    films: Vec<FilmId>,
    /// Row-major, `users.len() × films.len()`; `None` where the user did not rate the film.
    cells: Vec<Option<f32>>,
}

impl RatingMatrix {
    /// Builds the matrix from every user's ratings.
    pub fn new(_ratings: &HashMap<UserId, Ratings>) -> Self {
        todo!("WBS-9.1 A2")
    }

    pub fn users(&self) -> &[UserId] {
        &self.users
    }

    pub fn films(&self) -> &[FilmId] {
        &self.films
    }

    pub fn user_index(&self, _user: UserId) -> Option<usize> {
        todo!("WBS-9.1 A2")
    }

    pub fn film_index(&self, _film: FilmId) -> Option<usize> {
        todo!("WBS-9.1 A2")
    }

    pub fn get(&self, _user: usize, _film: usize) -> Option<f32> {
        let _ = &self.cells;
        todo!("WBS-9.1 A2")
    }

    /// Number of films the user rated.
    pub fn rating_count(&self, _user: usize) -> usize {
        todo!("WBS-9.1 A2")
    }

    /// Mean of the user's ratings, over the films they rated.
    pub fn user_mean(&self, _user: usize) -> f64 {
        todo!("WBS-9.1 A2")
    }

    /// Mean rating of the film, over the users who rated it.
    pub fn film_mean(&self, _film: usize) -> f64 {
        todo!("WBS-9.1 A2")
    }

    /// Row-major normalized matrix: empty cells take the film mean, then the user mean is
    /// subtracted.
    pub fn normalized(&self) -> Vec<Vec<f64>> {
        todo!("WBS-9.1 A2")
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    fn user(n: u128) -> UserId {
        UserId(Uuid::from_u128(n))
    }

    fn ratings(pairs: &[(i64, f32)]) -> Ratings {
        pairs
            .iter()
            .map(|&(film, rating)| (FilmId(film), rating))
            .collect()
    }

    /// u1: f1 = 4, f2 = 2 · u2: f1 = 2, f3 = 4.
    fn two_users() -> RatingMatrix {
        let mut all = HashMap::new();
        all.insert(user(1), ratings(&[(1, 4.0), (2, 2.0)]));
        all.insert(user(2), ratings(&[(1, 2.0), (3, 4.0)]));
        RatingMatrix::new(&all)
    }

    #[test]
    fn layout_is_sorted_by_id() {
        let m = two_users();
        assert_eq!(m.users(), &[user(1), user(2)]);
        assert_eq!(m.films(), &[FilmId(1), FilmId(2), FilmId(3)]);
        assert_eq!(m.user_index(user(2)), Some(1));
        assert_eq!(m.film_index(FilmId(3)), Some(2));
        assert_eq!(m.film_index(FilmId(99)), None);
    }

    #[test]
    fn empty_cells_stay_empty() {
        let m = two_users();
        assert_eq!(m.get(0, 0), Some(4.0));
        assert_eq!(m.get(0, 2), None);
        assert_eq!(m.rating_count(0), 2);
    }

    #[test]
    fn means_use_rated_cells_only() {
        let m = two_users();
        assert!((m.user_mean(0) - 3.0).abs() < 1e-9);
        assert!((m.user_mean(1) - 3.0).abs() < 1e-9);
        assert!((m.film_mean(0) - 3.0).abs() < 1e-9);
        assert!((m.film_mean(1) - 2.0).abs() < 1e-9);
        assert!((m.film_mean(2) - 4.0).abs() < 1e-9);
    }

    #[test]
    fn normalization_fills_with_film_mean_then_centres_on_user_mean() {
        let n = two_users().normalized();
        let expected = [[1.0, -1.0, 1.0], [-1.0, -1.0, 1.0]];
        for (row, want) in n.iter().zip(expected) {
            for (got, want) in row.iter().zip(want) {
                assert!((got - want).abs() < 1e-9, "{n:?}");
            }
        }
    }
}
