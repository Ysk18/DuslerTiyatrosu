//! Recommendation lists computed from the model (T-10): pure and deterministic, ties by film id.

use std::cmp::Ordering;
use std::collections::HashSet;

use kernel::FilmId;

use crate::Ratings;
use crate::taste::FilmSpace;
use crate::thresholds::MIN_FILM_RATERS;

/// The "For you" list (FR-10.1, D1, D2): every film of the model rated by at least
/// `MIN_FILM_RATERS` users at the fit, minus `watched`, by the user's predicted rating (best
/// first, ties by film id), at most `len` films.
///
/// `ratings` are the user's current ratings; films the model does not know are ignored.
pub fn for_you(
    space: &FilmSpace,
    ratings: &Ratings,
    watched: &HashSet<FilmId>,
    len: usize,
) -> Vec<FilmId> {
    let predictor = space.predictor(ratings);
    let mut scored: Vec<(FilmId, f32)> = space
        .films()
        .iter()
        .filter(|&&(film, raters)| raters >= MIN_FILM_RATERS && !watched.contains(&film))
        .filter_map(|&(film, _)| Some((film, predictor.predict(film)?)))
        .collect();
    scored.sort_unstable_by(|a, b| by_score_then_id(*a, *b));
    scored.truncate(len);
    scored.into_iter().map(|(film, _)| film).collect()
}

/// Higher score first, then lower film id.
fn by_score_then_id((a_film, a): (FilmId, f32), (b_film, b): (FilmId, f32)) -> Ordering {
    b.total_cmp(&a).then(a_film.cmp(&b_film))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use kernel::UserId;
    use uuid::Uuid;

    use super::*;
    use crate::taste::TasteModel;

    fn user(n: u128) -> UserId {
        UserId(Uuid::from_u128(n))
    }

    /// Two taste groups of 6 users over films 1–12: group A likes films 1–6, group B films 7–12.
    /// Film 13 is rated by two users only. Every user rates 10 films of the 12, so each has films
    /// left to be recommended.
    fn data() -> HashMap<UserId, Ratings> {
        let mut all = HashMap::new();
        for u in 0..12u128 {
            let group_a = u < 6;
            let mut ratings = Ratings::new();
            for f in 1..=12i64 {
                // Leave out two films per user, a different pair for each user.
                if f == (u as i64 % 6) + 1 || f == (u as i64 % 6) + 7 {
                    continue;
                }
                let liked = (f <= 6) == group_a;
                ratings.insert(FilmId(f), if liked { 4.5 } else { 1.5 });
            }
            if u < 2 {
                ratings.insert(FilmId(13), 5.0);
            }
            all.insert(user(u), ratings);
        }
        all
    }

    fn space(all: &HashMap<UserId, Ratings>) -> FilmSpace {
        FilmSpace::from_saved(&TasteModel::fit(all).to_saved())
    }

    #[test]
    fn lists_unwatched_films_by_predicted_rating() {
        let all = data();
        let space = space(&all);
        let mine = &all[&user(0)];
        let watched: HashSet<FilmId> = mine.keys().copied().collect();

        let list = for_you(&space, mine, &watched, 20);

        assert!(!list.is_empty());
        assert!(list.iter().all(|film| !watched.contains(film)));
        let predictor = space.predictor(mine);
        let predicted: Vec<f32> = list
            .iter()
            .map(|&f| predictor.predict(f).unwrap())
            .collect();
        assert!(predicted.windows(2).all(|w| w[0] >= w[1]), "{predicted:?}");
        // User 0 (group A) has not rated films 1 and 7: the film of their own group comes first.
        assert_eq!(list, vec![FilmId(1), FilmId(7)]);
    }

    #[test]
    fn leaves_out_films_with_too_few_raters() {
        let all = data();
        let space = space(&all);
        assert_eq!(space.raters(FilmId(13)), Some(2));
        let mine = &all[&user(5)];
        let watched: HashSet<FilmId> = mine.keys().copied().collect();

        assert!(!for_you(&space, mine, &watched, 20).contains(&FilmId(13)));
    }

    #[test]
    fn leaves_out_watched_films_the_user_did_not_rate() {
        let all = data();
        let space = space(&all);
        let mine = &all[&user(0)];
        let mut watched: HashSet<FilmId> = mine.keys().copied().collect();
        watched.insert(FilmId(1));

        assert_eq!(for_you(&space, mine, &watched, 20), vec![FilmId(7)]);
    }

    #[test]
    fn stops_at_the_length() {
        let all = data();
        let space = space(&all);
        let none = HashSet::new();

        assert_eq!(for_you(&space, &all[&user(0)], &none, 3).len(), 3);
        assert!(for_you(&space, &all[&user(0)], &none, 0).is_empty());
    }

    #[test]
    fn ties_go_to_the_lower_film_id() {
        assert_eq!(
            by_score_then_id((FilmId(2), 4.0), (FilmId(1), 4.0)),
            Ordering::Greater
        );
        assert_eq!(
            by_score_then_id((FilmId(2), 4.5), (FilmId(1), 4.0)),
            Ordering::Less
        );
    }
}
