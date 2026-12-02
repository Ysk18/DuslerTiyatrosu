//! User × film rating matrix and its normalization (FR-09.1). Only the ratings that exist are
//! stored (one row of film indexes and ratings per user), so its size grows with the number of
//! ratings, not with `users × films`.
//!
//! Normalization: the baseline (`mean + user bias + film bias`, see `baseline`) is subtracted from
//! each rating, and an empty cell is set to 0: "as expected for this user and this film, no
//! information". Means are taken over **rated cells only** (the Python prototype divided by the
//! number of all cells, which pushed every mean towards zero).
//!
//! The Python prototype, following Sarwar et al. ("Applying SVD on item-based filtering"), filled
//! an empty cell with the film's mean instead. On sparse data that copies the few ratings of a
//! niche film into every other user's row: on the demo data three horror films rated only by
//! firat made everyone look like firat, put horror films first in an action fan's "For you" list
//! and listed them as "also liked" for Parasite. Filling with 0 removed all of that and also
//! lowered the prediction error (MAE 0.910 → 0.893 on the synthetic test data).

use std::collections::HashMap;

use kernel::{FilmId, UserId};

use super::Ratings;
use super::baseline::Baseline;
use super::sparse::SparseMatrix;

/// Ratings of many users laid out as a matrix. Users and films are sorted by id, so the same
/// input always gives the same layout.
#[derive(Debug, Clone)]
pub struct RatingMatrix {
    users: Vec<UserId>,
    films: Vec<FilmId>,
    /// Row `u` is `columns[offsets[u]..offsets[u + 1]]`: the indexes of the films the user rated,
    /// ascending, with the ratings at the same positions of `ratings`.
    offsets: Vec<usize>,
    columns: Vec<usize>,
    ratings: Vec<f32>,
}

impl RatingMatrix {
    /// Builds the matrix from every user's ratings.
    pub fn new(ratings: &HashMap<UserId, Ratings>) -> Self {
        let mut users: Vec<UserId> = ratings.keys().copied().collect();
        users.sort_unstable();

        let mut films: Vec<FilmId> = ratings.values().flat_map(|r| r.keys().copied()).collect();
        films.sort_unstable();
        films.dedup();

        let total = ratings.values().map(HashMap::len).sum();
        let mut matrix = Self {
            offsets: Vec::with_capacity(users.len() + 1),
            columns: Vec::with_capacity(total),
            ratings: Vec::with_capacity(total),
            users,
            films,
        };
        matrix.offsets.push(0);
        let mut row: Vec<(usize, f32)> = Vec::new();
        for user in &matrix.users {
            row.clear();
            // Every film in a user's ratings is in `films`, so the search always succeeds.
            row.extend(ratings[user].iter().filter_map(|(film, &rating)| {
                Some((matrix.films.binary_search(film).ok()?, rating))
            }));
            row.sort_unstable_by_key(|&(film, _)| film);
            for &(film, rating) in &row {
                matrix.columns.push(film);
                matrix.ratings.push(rating);
            }
            matrix.offsets.push(matrix.columns.len());
        }
        matrix
    }

    pub fn users(&self) -> &[UserId] {
        &self.users
    }

    pub fn films(&self) -> &[FilmId] {
        &self.films
    }

    pub fn user_index(&self, user: UserId) -> Option<usize> {
        self.users.binary_search(&user).ok()
    }

    pub fn film_index(&self, film: FilmId) -> Option<usize> {
        self.films.binary_search(&film).ok()
    }

    /// The user's ratings as `(film index, rating)`, by ascending film index.
    pub fn row(&self, user: usize) -> impl Iterator<Item = (usize, f32)> + '_ {
        let cells = self.offsets[user]..self.offsets[user + 1];
        self.columns[cells.clone()]
            .iter()
            .copied()
            .zip(self.ratings[cells].iter().copied())
    }

    pub fn get(&self, user: usize, film: usize) -> Option<f32> {
        let cells = self.offsets[user]..self.offsets[user + 1];
        let position = self.columns[cells.clone()].binary_search(&film).ok()?;
        Some(self.ratings[cells.start + position])
    }

    /// Number of films the user rated.
    pub fn rating_count(&self, user: usize) -> usize {
        self.offsets[user + 1] - self.offsets[user]
    }

    /// Number of users who rated each film, by film index.
    pub fn film_raters(&self) -> Vec<u32> {
        let mut raters = vec![0_u32; self.films.len()];
        for &film in &self.columns {
            raters[film] += 1;
        }
        raters
    }

    /// Number of ratings of all users.
    pub fn len(&self) -> usize {
        self.ratings.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ratings.is_empty()
    }

    /// Mean of the user's ratings, over the films they rated.
    pub fn user_mean(&self, user: usize) -> f64 {
        mean(self.row(user).map(|(_, rating)| Some(rating)))
    }

    /// Mean rating of the film, over the users who rated it.
    pub fn film_mean(&self, film: usize) -> f64 {
        mean((0..self.users.len()).map(|user| self.get(user, film)))
    }

    /// The normalized matrix: each rating minus its baseline (which must be this matrix's own).
    /// An unrated cell is 0 and is not stored.
    pub fn residuals(&self, baseline: &Baseline) -> SparseMatrix {
        SparseMatrix::from_rows(
            self.films.len(),
            (0..self.users.len()).map(|user| {
                self.row(user).map(move |(film, rating)| {
                    (film, f64::from(rating) - baseline.expected(user, film))
                })
            }),
        )
    }

    /// [`Self::residuals`] with every cell written out, row-major: for tests and small
    /// measurements only (`users × films` numbers).
    pub fn normalized(&self, baseline: &Baseline) -> Vec<Vec<f64>> {
        let dense = self.residuals(baseline).to_dense();
        dense
            .row_iter()
            .map(|row| row.iter().copied().collect())
            .collect()
    }
}

/// Mean of the present values; `0.0` when there are none.
fn mean(values: impl Iterator<Item = Option<f32>>) -> f64 {
    let (sum, count) = values.flatten().fold((0.0, 0_u32), |(sum, count), v| {
        (sum + f64::from(v), count + 1)
    });
    if count == 0 {
        0.0
    } else {
        sum / f64::from(count)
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
        assert_eq!(m.len(), 4);
        assert_eq!(m.row(1).collect::<Vec<_>>(), [(0, 2.0), (2, 4.0)]);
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

    /// An unrated film carries no information about the user, so it ends up at 0 (what the
    /// baseline expects). Filling it with the film mean, as the Python prototype did, would copy
    /// f3's only rating (u2's 4) into u1's row.
    ///
    /// Without shrinking: mean 3; film biases 0, -1, +1; user biases +0.5 and -0.5.
    #[test]
    fn normalization_subtracts_the_baseline_and_leaves_unrated_films_at_zero() {
        let matrix = two_users();
        let n = matrix.normalized(&Baseline::fit_with_shrink(&matrix, 0.0, 0.0));
        let expected = [[0.5, -0.5, 0.0], [-0.5, 0.0, 0.5]];
        for (row, want) in n.iter().zip(expected) {
            for (got, want) in row.iter().zip(want) {
                assert!((got - want).abs() < 1e-9, "{n:?}");
            }
        }
    }
}
