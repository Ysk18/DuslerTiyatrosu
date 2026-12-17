//! Recommendation lists computed from the model (T-10): pure and deterministic, ties by film id.

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, HashSet};

use kernel::{FilmId, UserId};

use crate::Ratings;
use crate::taste::FilmSpace;
use crate::taste::UserPredictor;
use crate::thresholds::{HIGH_RATING, MIN_FILM_RATERS, MISERY_FLOOR};

/// "Also liked" lists of every film: film → `(other film, users who liked both)`, most liked
/// first. Kept with the model (`SavedModel::also_liked`).
pub type AlsoLiked = BTreeMap<FilmId, Vec<(FilmId, u32)>>;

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
    for_you_scored(space, ratings, watched, len)
        .into_iter()
        .map(|(film, _)| film)
        .collect()
}

/// [`for_you`] with each film's predicted rating (0.5–5 stars), best first.
pub fn for_you_scored(
    space: &FilmSpace,
    ratings: &Ratings,
    watched: &HashSet<FilmId>,
    len: usize,
) -> Vec<(FilmId, f32)> {
    let predictor = space.predictor(ratings);
    let mut scored: Vec<(FilmId, f32)> = space
        .films()
        .iter()
        .filter(|&&(film, raters)| raters >= MIN_FILM_RATERS && !watched.contains(&film))
        .filter_map(|&(film, _)| Some((film, predictor.predict(film)?)))
        .collect();
    scored.sort_unstable_by(|a, b| by_score_then_id(*a, *b));
    scored.truncate(len);
    scored
}

/// "People who liked this also liked" (FR-10.2, D5): for each film X, the films Y ≠ X most often
/// rated at least `HIGH_RATING` by the users who rated X at least `HIGH_RATING`. Y needs at least
/// `MIN_FILM_RATERS` such users. At most `len` films per list, ties by film id; a film nobody
/// liked with others has no list.
///
/// The caller decides whose ratings count: the service passes only users whose diary anyone may
/// see (choice 78, SR-39). The minimum alone does not hide one user, because two accounts of one
/// person can supply the other likers. A list shows counts, never users.
/// Cost: Σ (films each user liked)², computed at each refit, off the request path.
pub fn also_liked(ratings: &HashMap<UserId, Ratings>, len: usize) -> AlsoLiked {
    let mut together: HashMap<FilmId, HashMap<FilmId, u32>> = HashMap::new();
    for mine in ratings.values() {
        let liked: Vec<FilmId> = mine
            .iter()
            .filter(|&(_, &rating)| rating >= HIGH_RATING)
            .map(|(&film, _)| film)
            .collect();
        for &x in &liked {
            let counts = together.entry(x).or_default();
            for &y in &liked {
                if x != y {
                    *counts.entry(y).or_default() += 1;
                }
            }
        }
    }
    together
        .into_iter()
        .filter_map(|(film, counts)| {
            let mut list: Vec<(FilmId, u32)> = counts
                .into_iter()
                .filter(|&(_, likers)| likers >= MIN_FILM_RATERS)
                .collect();
            list.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            list.truncate(len);
            (!list.is_empty()).then_some((film, list))
        })
        .collect()
}

/// How well a film suits a Movie Night group (FR-10.3, D3). Better is greater: a film that
/// passes the floor for everyone beats every film that does not, then the higher mean wins.
#[derive(Debug, Clone, Copy)]
pub struct GroupScore {
    /// No counted participant's predicted rating is below `MISERY_FLOOR`.
    pub passes_floor: bool,
    /// Mean of the counted participants' predicted ratings (0.5–5 stars).
    pub mean: f32,
}

impl Ord for GroupScore {
    fn cmp(&self, other: &Self) -> Ordering {
        self.passes_floor
            .cmp(&other.passes_floor)
            .then(self.mean.total_cmp(&other.mean))
    }
}

impl PartialOrd for GroupScore {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for GroupScore {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for GroupScore {}

/// The group score of one film from the counted participants' predicted ratings; `None` without
/// predictions.
pub fn group_score(predictions: &[f32]) -> Option<GroupScore> {
    if predictions.is_empty() {
        return None;
    }
    let sum: f32 = predictions.iter().sum();
    Some(GroupScore {
        passes_floor: predictions.iter().all(|&p| p >= MISERY_FLOOR),
        mean: sum / predictions.len() as f32,
    })
}

/// The group score of `film` for `members` (the counted participants' predictors); `None` when
/// the model does not know the film or there is no member.
fn score_of(members: &[UserPredictor<'_>], film: FilmId) -> Option<GroupScore> {
    let predictions: Option<Vec<f32>> = members.iter().map(|m| m.predict(film)).collect();
    group_score(&predictions?)
}

/// Movie Night candidates (FR-10.3, D3, D4): films of the model with at least `MIN_FILM_RATERS`
/// raters, not in `skip` (films any participant watched, and films already on the night), by
/// [`GroupScore`] best first, ties by film id, at most `len`.
///
/// `members` are the counted participants (at least `MIN_RATINGS` ratings the model knows).
pub fn group_ranking(
    space: &FilmSpace,
    members: &[UserPredictor<'_>],
    skip: &HashSet<FilmId>,
    len: usize,
) -> Vec<FilmId> {
    let mut scored: Vec<(FilmId, GroupScore)> = space
        .films()
        .iter()
        .filter(|&&(film, raters)| raters >= MIN_FILM_RATERS && !skip.contains(&film))
        .filter_map(|&(film, _)| Some((film, score_of(members, film)?)))
        .collect();
    sort_best_first(&mut scored);
    scored.truncate(len);
    scored.into_iter().map(|(film, _)| film).collect()
}

/// The group score of each of `films` the model knows, best first in the order of
/// [`group_ranking`] (FR-13.7 tie-break). Films the model does not know are left out.
pub fn group_scores(members: &[UserPredictor<'_>], films: &[FilmId]) -> Vec<(FilmId, GroupScore)> {
    let unique: HashSet<FilmId> = films.iter().copied().collect();
    let mut scored: Vec<(FilmId, GroupScore)> = unique
        .into_iter()
        .filter_map(|film| Some((film, score_of(members, film)?)))
        .collect();
    sort_best_first(&mut scored);
    scored
}

/// Best group score first, then lower film id.
fn sort_best_first(scored: &mut [(FilmId, GroupScore)]) {
    scored.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
}

/// The film of `candidates` for `day` (days since 1970-01-01, UTC): each day the next one in
/// film-id order, so Home's "People who liked X also liked" changes daily, the same all day
/// (product owner, 2026-12-01). `None` without a candidate.
pub fn anchor_of_day(candidates: &[FilmId], day: i64) -> Option<FilmId> {
    let mut sorted = candidates.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    let len = i64::try_from(sorted.len()).ok().filter(|len| *len > 0)?;
    let index = usize::try_from(day.rem_euclid(len)).ok()?;
    sorted.get(index).copied()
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

    /// `n` users who rated each of `films` with `stars`.
    fn raters(all: &mut HashMap<UserId, Ratings>, first: u128, n: u128, films: &[i64], stars: f32) {
        for u in first..first + n {
            let mine = all.entry(user(u)).or_default();
            for &f in films {
                mine.insert(FilmId(f), stars);
            }
        }
    }

    #[test]
    fn also_liked_counts_users_who_liked_both() {
        let mut all = HashMap::new();
        // 5 users liked films 1, 2 and 3; 3 more liked films 1 and 4.
        raters(&mut all, 0, 5, &[1, 2, 3], 4.5);
        raters(&mut all, 5, 3, &[1, 4], 4.0);

        let lists = also_liked(&all, 20);

        assert_eq!(
            lists[&FilmId(1)],
            vec![(FilmId(2), 5), (FilmId(3), 5), (FilmId(4), 3)]
        );
        assert_eq!(lists[&FilmId(4)], vec![(FilmId(1), 3)]);
    }

    #[test]
    fn also_liked_ignores_low_ratings() {
        let mut all = HashMap::new();
        raters(&mut all, 0, 5, &[1, 2], 4.5);
        // They rated film 3 below HIGH_RATING: it is not "liked".
        raters(&mut all, 0, 5, &[3], 3.5);

        let lists = also_liked(&all, 20);

        assert_eq!(lists[&FilmId(1)], vec![(FilmId(2), 5)]);
        assert!(!lists.contains_key(&FilmId(3)));
    }

    #[test]
    fn also_liked_needs_min_film_raters_users() {
        let mut all = HashMap::new();
        // Only 2 users liked films 1 and 2 together.
        raters(&mut all, 0, 2, &[1, 2], 5.0);
        raters(&mut all, 2, 4, &[1, 3], 5.0);

        let lists = also_liked(&all, 20);

        assert_eq!(lists[&FilmId(1)], vec![(FilmId(3), 4)]);
        assert!(
            !lists.contains_key(&FilmId(2)),
            "film 2 has no film liked by 3 users with it"
        );
    }

    #[test]
    fn also_liked_stops_at_the_length_and_breaks_ties_by_id() {
        let mut all = HashMap::new();
        raters(&mut all, 0, 3, &[1, 9, 8, 7], 4.0);

        let lists = also_liked(&all, 2);

        assert_eq!(lists[&FilmId(1)], vec![(FilmId(7), 3), (FilmId(8), 3)]);
    }

    #[test]
    fn also_liked_is_empty_without_ratings() {
        assert!(also_liked(&HashMap::new(), 20).is_empty());
    }

    #[test]
    fn group_score_puts_the_floor_before_the_mean() {
        let suits_all = group_score(&[3.0, 3.0]).unwrap();
        let bores_one = group_score(&[5.0, 2.0]).unwrap();
        assert!(suits_all.passes_floor);
        assert!(!bores_one.passes_floor);
        assert!(bores_one.mean > suits_all.mean);
        assert!(suits_all > bores_one, "the floor comes first");
        assert!(
            group_score(&[4.0, 4.0]).unwrap() > suits_all,
            "then the mean"
        );
        assert!(
            group_score(&[2.5]).unwrap().passes_floor,
            "the floor itself passes"
        );
        assert_eq!(group_score(&[]), None);
    }

    #[test]
    fn a_group_of_one_taste_gets_its_films_first() {
        let all = data();
        let space = space(&all);
        // Users 0 and 1 both like films 1–6 (group A).
        let members = [
            space.predictor(&all[&user(0)]),
            space.predictor(&all[&user(1)]),
        ];

        let ranking = group_ranking(&space, &members, &HashSet::new(), 20);

        assert_eq!(ranking.len(), 12, "film 13 has only two raters");
        let mut first: Vec<i64> = ranking[..6].iter().map(|f| f.0).collect();
        first.sort_unstable();
        assert_eq!(first, vec![1, 2, 3, 4, 5, 6]);
        let scores = group_scores(&members, &ranking);
        assert!(scores[..6].iter().all(|(_, s)| s.passes_floor));
        assert!(scores[6..].iter().all(|(_, s)| !s.passes_floor));
    }

    #[test]
    fn group_ranking_leaves_out_skipped_films_and_stops_at_the_length() {
        let all = data();
        let space = space(&all);
        let members = [space.predictor(&all[&user(0)])];
        let skip: HashSet<FilmId> = [1, 2, 3].map(FilmId).into();

        let ranking = group_ranking(&space, &members, &skip, 4);

        assert_eq!(ranking.len(), 4);
        assert!(ranking.iter().all(|f| !skip.contains(f)));
    }

    #[test]
    fn group_scores_follow_the_ranking_and_skip_unknown_films() {
        let all = data();
        let space = space(&all);
        let members = [
            space.predictor(&all[&user(0)]),
            space.predictor(&all[&user(7)]),
        ];
        let ranking = group_ranking(&space, &members, &HashSet::new(), 20);

        // Given in another order, with a film the model does not know and a duplicate.
        let mut given: Vec<FilmId> = ranking.iter().rev().copied().collect();
        given.push(FilmId(999));
        given.push(ranking[0]);
        let scores = group_scores(&members, &given);

        let order: Vec<FilmId> = scores.iter().map(|&(f, _)| f).collect();
        assert_eq!(order, ranking);
        assert!(
            group_scores(&[], &ranking).is_empty(),
            "no member, no score"
        );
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

    #[test]
    fn the_anchor_of_the_day_turns_through_every_candidate() {
        let candidates = [FilmId(3), FilmId(7), FilmId(9)];
        let mut shown: Vec<FilmId> = (0..3)
            .map(|day| anchor_of_day(&candidates, day).unwrap())
            .collect();
        shown.sort_unstable();
        assert_eq!(shown, candidates.to_vec(), "three days show three films");
        assert_eq!(
            anchor_of_day(&candidates, 0),
            anchor_of_day(&candidates, 3),
            "then it starts over"
        );
    }

    #[test]
    fn the_anchor_does_not_depend_on_the_order_of_the_candidates() {
        for day in [-1, 0, 5, 20_000] {
            assert_eq!(
                anchor_of_day(&[FilmId(9), FilmId(3), FilmId(3)], day),
                anchor_of_day(&[FilmId(3), FilmId(9)], day),
                "day {day}"
            );
        }
    }

    #[test]
    fn without_a_candidate_there_is_no_anchor() {
        assert_eq!(anchor_of_day(&[], 4), None);
    }
}
