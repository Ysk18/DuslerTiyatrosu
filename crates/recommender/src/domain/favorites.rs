//! What two users have in common, shown on a suggested film twin (FR-09.3).

use std::collections::HashSet;

use kernel::FilmId;

use super::Ratings;

/// Films both users rated at least `HIGH_RATING`, highest combined rating first, then by film id.
pub fn shared_favorites(_a: &Ratings, _b: &Ratings) -> Vec<FilmId> {
    todo!("WBS-9.1 A2")
}

/// Films `other` rated at least `HIGH_RATING` that the viewer has not watched, highest rating
/// first, then by film id. `viewer_watched` comes from the viewer's diary, so a film they watched
/// without rating it is left out too.
pub fn their_loved_unseen(_viewer_watched: &HashSet<FilmId>, _other: &Ratings) -> Vec<FilmId> {
    todo!("WBS-9.1 A2")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ratings(pairs: &[(i64, f32)]) -> Ratings {
        pairs
            .iter()
            .map(|&(film, rating)| (FilmId(film), rating))
            .collect()
    }

    fn films(ids: &[i64]) -> Vec<FilmId> {
        ids.iter().copied().map(FilmId).collect()
    }

    #[test]
    fn shared_favorites_need_a_high_rating_from_both() {
        let a = ratings(&[(1, 5.0), (2, 4.0), (3, 4.5), (4, 3.5)]);
        let b = ratings(&[(1, 4.5), (2, 2.0), (3, 4.0), (4, 5.0), (5, 5.0)]);
        // 1: 9.5, 3: 8.5; 2 and 4 are below HIGH_RATING for one of them; 5 only b rated.
        assert_eq!(shared_favorites(&a, &b), films(&[1, 3]));
    }

    #[test]
    fn shared_favorites_ties_are_ordered_by_film_id() {
        let a = ratings(&[(7, 4.0), (3, 4.0)]);
        assert_eq!(shared_favorites(&a, &a), films(&[3, 7]));
    }

    #[test]
    fn loved_unseen_skips_watched_and_low_rated_films() {
        let watched: HashSet<_> = films(&[1, 4]).into_iter().collect();
        let other = ratings(&[(1, 5.0), (2, 4.5), (3, 3.5), (4, 5.0), (5, 5.0), (6, 4.0)]);
        assert_eq!(their_loved_unseen(&watched, &other), films(&[5, 2, 6]));
    }

    #[test]
    fn loved_unseen_is_empty_when_nothing_qualifies() {
        let other = ratings(&[(1, 3.0)]);
        assert!(their_loved_unseen(&HashSet::new(), &other).is_empty());
    }
}
