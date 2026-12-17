//! What two users have in common, shown on a suggested film twin (FR-09.3).

use std::collections::HashSet;

use kernel::FilmId;

use super::Ratings;
use super::thresholds::{AGREE_WITHIN_STARS, HIGH_RATING};

/// Films both users rated at least `HIGH_RATING`, highest combined rating first, then by film id.
pub fn shared_favorites(a: &Ratings, b: &Ratings) -> Vec<FilmId> {
    let scored = a.iter().filter_map(|(&film, &rating_a)| {
        let rating_b = *b.get(&film)?;
        (rating_a >= HIGH_RATING && rating_b >= HIGH_RATING).then_some((film, rating_a + rating_b))
    });
    best_first(scored)
}

/// Films `other` rated at least `HIGH_RATING` that the viewer has not watched, highest rating
/// first, then by film id. `viewer_watched` comes from the viewer's diary, so a film they watched
/// without rating it is left out too.
pub fn their_loved_unseen(viewer_watched: &HashSet<FilmId>, other: &Ratings) -> Vec<FilmId> {
    let scored = other
        .iter()
        .filter(|&(film, &rating)| rating >= HIGH_RATING && !viewer_watched.contains(film))
        .map(|(&film, &rating)| (film, rating));
    best_first(scored)
}

/// `(both, agreed)`: the films both users rated, and those of them whose two ratings are at most
/// `AGREE_WITHIN_STARS` apart (BG-SOC-03, choice 79). Twin detail's "You both rated 23 films;
/// you agree on most of them".
pub fn agreement(mine: &Ratings, theirs: &Ratings) -> (u32, u32) {
    let mut both = 0u32;
    let mut agreed = 0u32;
    for (film, &a) in mine {
        if let Some(&b) = theirs.get(film) {
            both += 1;
            if (a - b).abs() <= AGREE_WITHIN_STARS {
                agreed += 1;
            }
        }
    }
    (both, agreed)
}

/// Highest score first; equal scores by film id, so the order does not depend on hashing.
fn best_first(scored: impl Iterator<Item = (FilmId, f32)>) -> Vec<FilmId> {
    let mut scored: Vec<_> = scored.collect();
    scored.sort_by(|(film_a, a), (film_b, b)| b.total_cmp(a).then(film_a.cmp(film_b)));
    scored.into_iter().map(|(film, _)| film).collect()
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
    fn agreement_counts_films_within_one_star() {
        let mine = ratings(&[(1, 5.0), (2, 4.0), (3, 1.0), (4, 3.5), (5, 2.0)]);
        let theirs = ratings(&[(1, 4.0), (2, 2.5), (3, 1.5), (4, 4.5), (9, 5.0)]);
        // Film 1: 1 star apart (agrees), 2: 1.5 (no), 3: 0.5 (agrees), 4: 1 (agrees); 5 and 9
        // are rated by one user only.
        assert_eq!(agreement(&mine, &theirs), (4, 3));
        assert_eq!(agreement(&theirs, &mine), (4, 3), "symmetric");
        assert_eq!(agreement(&mine, &Ratings::new()), (0, 0));
    }

    #[test]
    fn loved_unseen_is_empty_when_nothing_qualifies() {
        let other = ratings(&[(1, 3.0)]);
        assert!(their_loved_unseen(&HashSet::new(), &other).is_empty());
    }
}
