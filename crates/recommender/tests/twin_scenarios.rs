//! Film twins and recommendations on a catalog the size of a real user's diary: four taste
//! groups of ten users, 160 films, and well over 100 ratings per user. The demo seed has 10–17
//! ratings per user, so these scenarios check that the twin percents and lists stay right when
//! people have rated a lot (FR-09.1, FR-09.2, FR-10.1, FR-10.3).
//!
//! Everything goes through the production path: `TasteModel::fit` for the model, `TwinIndex`
//! for twin lists and pair percents, `fold_in` for a user whose ratings changed, and
//! `FilmSpace` for predictions.

use std::collections::{HashMap, HashSet};

use kernel::{FilmId, UserId};
use recommender::Ratings;
use recommender::evaluation::{HeldOut, model_mae, user_mean_mae};
use recommender::recommend::{for_you, group_ranking};
use recommender::taste::{FilmSpace, TasteModel};
use recommender::thresholds::{MIN_RATINGS, MIN_TWIN_SCORE, MISERY_FLOOR, TWIN_LIST_LEN};
use recommender::twin_index::TwinIndex;
use uuid::Uuid;

const GROUPS: usize = 4;
const USERS_PER_GROUP: usize = 10;
const FILMS_PER_GROUP: usize = 40;
const FILMS: usize = GROUPS * FILMS_PER_GROUP;
/// Share of the catalog each user rates: about 128 of the 160 films.
const RATED_SHARE: f32 = 0.8;

/// Small deterministic generator, so the data is the same on every run and every machine.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    /// Uniform in `[0, 1)`.
    fn unit(&mut self) -> f32 {
        (self.next() % 10_000) as f32 / 10_000.0
    }
}

fn user(n: usize) -> UserId {
    UserId(Uuid::from_u128(n as u128 + 1))
}

fn film(n: usize) -> FilmId {
    FilmId(n as i64 + 1)
}

/// The group whose films `film` belongs to: films `0..40` are group 0's, and so on.
fn group_of_film(f: usize) -> usize {
    f / FILMS_PER_GROUP
}

/// What a member of `group` thinks of a film of `film_group`, before noise: they love their own
/// films, like the next group's (an "adjacent" taste) and dislike the other two.
fn base_rating(group: usize, film_group: usize) -> f32 {
    if film_group == group {
        4.5
    } else if film_group == (group + 1) % GROUPS {
        3.0
    } else {
        1.5
    }
}

/// A half-star rating in 0.5–5.
fn half_stars(rating: f32) -> f32 {
    ((rating * 2.0).round() / 2.0).clamp(0.5, 5.0)
}

struct World {
    ratings: HashMap<UserId, Ratings>,
    group: HashMap<UserId, usize>,
}

impl World {
    /// Forty users in four groups. Each rates about 80% of the films with up to ±0.75 stars of
    /// noise.
    fn new() -> Self {
        let mut rng = Lcg(2026);
        let mut ratings = HashMap::new();
        let mut group = HashMap::new();
        for u in 0..GROUPS * USERS_PER_GROUP {
            let g = u % GROUPS;
            let mut mine = Ratings::new();
            for f in 0..FILMS {
                if rng.unit() >= RATED_SHARE {
                    continue;
                }
                let noise = (rng.unit() - 0.5) * 1.5;
                mine.insert(
                    film(f),
                    half_stars(base_rating(g, group_of_film(f)) + noise),
                );
            }
            ratings.insert(user(u), mine);
            group.insert(user(u), g);
        }
        Self { ratings, group }
    }

    fn members(&self, g: usize) -> Vec<UserId> {
        let mut members: Vec<UserId> = self
            .group
            .iter()
            .filter(|&(_, &of)| of == g)
            .map(|(&u, _)| u)
            .collect();
        members.sort();
        members
    }

    fn users(&self) -> Vec<UserId> {
        let mut users: Vec<UserId> = self.ratings.keys().copied().collect();
        users.sort();
        users
    }

    /// Adds `who` with `ratings`, outside the four groups.
    fn add(&mut self, who: UserId, ratings: Ratings) {
        self.ratings.insert(who, ratings);
    }
}

/// The model and twin index the service builds from these ratings.
fn fit(ratings: &HashMap<UserId, Ratings>) -> (TasteModel, TwinIndex) {
    let model = TasteModel::fit(ratings);
    let index = TwinIndex::from_model(&model);
    (model, index)
}

fn twins(index: &TwinIndex, who: UserId) -> Vec<(UserId, f32)> {
    index
        .twins(who, |_| false)
        .into_iter()
        .map(|t| (t.user, t.score))
        .collect()
}

/// The same films rated the other way round: 5 stars become 0.5, 4 become 1.5, and so on.
fn inverted(ratings: &Ratings) -> Ratings {
    ratings
        .iter()
        .map(|(&f, &r)| (f, half_stars(5.5 - r)))
        .collect()
}

// ---------------------------------------------------------------------------------------------
// A1: twin lists on 100+ ratings per user (FR-09.1, FR-09.2)
// ---------------------------------------------------------------------------------------------

#[test]
fn every_user_of_the_scenario_has_rated_over_a_hundred_films() {
    let world = World::new();
    for (who, ratings) in &world.ratings {
        assert!(ratings.len() > 100, "{who:?}: {}", ratings.len());
    }
}

/// The nine other members of a user's group are the people closest to them: the first twin
/// is always one of them, and at least eight of the first nine are.
#[test]
fn a_users_first_twins_are_the_members_of_their_own_taste_group() {
    let world = World::new();
    let (_, index) = fit(&world.ratings);
    for who in world.users() {
        let g = world.group[&who];
        let list = twins(&index, who);
        assert!(!list.is_empty(), "{who:?} has no twins");
        assert_eq!(world.group[&list[0].0], g, "{who:?}: first twin {list:?}");
        let same = list
            .iter()
            .take(USERS_PER_GROUP - 1)
            .filter(|(t, _)| world.group[t] == g)
            .count();
        assert!(
            same >= USERS_PER_GROUP - 2,
            "{who:?}: {same} of 9 from group {g}"
        );
    }
}

/// The list is ordered by score, shows only percents of 10 or more and at most 20 users, and
/// never the user themselves (FR-09.2, choice 83).
#[test]
fn a_twin_list_is_ordered_by_score_within_the_shown_range() {
    let world = World::new();
    let (_, index) = fit(&world.ratings);
    for who in world.users() {
        let list = twins(&index, who);
        assert!(list.len() <= TWIN_LIST_LEN);
        assert!(list.iter().all(|&(t, _)| t != who));
        assert!(
            list.iter()
                .all(|&(_, s)| (MIN_TWIN_SCORE..=1.0).contains(&s)),
            "{who:?}: {list:?}"
        );
        assert!(
            list.windows(2).all(|w| w[0].1 >= w[1].1),
            "{who:?} is not ordered: {list:?}"
        );
    }
}

/// A's percent for B is B's percent for A, and it is the percent the list shows (BG-SOC-04:
/// request and match rows use `pair_score`).
#[test]
fn the_percent_of_a_pair_is_the_same_from_both_sides_and_on_the_list() {
    let world = World::new();
    let (_, index) = fit(&world.ratings);
    for who in world.users() {
        for (twin, score) in twins(&index, who) {
            assert_eq!(index.pair_score(who, twin), Some(score));
            assert_eq!(index.pair_score(twin, who), Some(score));
        }
    }
}

/// Someone who rated every film exactly as another user did is that user's first twin, at
/// 99–100 %.
#[test]
fn a_user_with_the_same_ratings_is_the_first_twin_at_full_match() {
    let mut world = World::new();
    let original = world.members(2)[3];
    let copy = user(1_000);
    world.add(copy, world.ratings[&original].clone());
    let (_, index) = fit(&world.ratings);

    let list = twins(&index, original);
    assert_eq!(list[0].0, copy, "{list:?}");
    assert!(list[0].1 >= 0.99, "{}", list[0].1);
}

/// Someone who rated the same films the other way round is no twin, from either side.
#[test]
fn a_user_with_the_opposite_ratings_is_no_twin() {
    let mut world = World::new();
    let original = world.members(0)[0];
    let opposite = user(1_001);
    world.add(opposite, inverted(&world.ratings[&original]));
    let (_, index) = fit(&world.ratings);

    assert!(twins(&index, original).iter().all(|&(t, _)| t != opposite));
    assert!(twins(&index, opposite).iter().all(|&(t, _)| t != original));
    assert_eq!(index.pair_score(original, opposite), None);
}

/// Group 2 loves what group 0 dislikes and dislikes what group 0 loves: nobody of one is on a
/// list of the other.
#[test]
fn the_group_with_the_opposite_taste_is_on_no_list() {
    let world = World::new();
    let (_, index) = fit(&world.ratings);
    for (g, opposite) in [(0, 2), (2, 0), (1, 3), (3, 1)] {
        for who in world.members(g) {
            let list = twins(&index, who);
            assert!(
                list.iter().all(|(t, _)| world.group[t] != opposite),
                "{who:?} of group {g}: {list:?}"
            );
        }
    }
}

// ---------------------------------------------------------------------------------------------
// A2: new ratings change the twins (FR-09.1: "the scores change after new ratings are taken
// into account")
// ---------------------------------------------------------------------------------------------

/// Ratings of a member of `group` for every film, without noise.
fn taste_of(group: usize) -> Ratings {
    (0..FILMS)
        .map(|f| (film(f), base_rating(group, group_of_film(f))))
        .collect()
}

/// A member of group 0 changes their mind and rates every film as group 2 does. After the next
/// refit their twins come from group 2, and they leave group 0's lists.
#[test]
fn after_a_refit_a_user_whose_taste_changed_gets_twins_of_the_new_taste() {
    let mut world = World::new();
    let mover = world.members(0)[0];
    let (_, before) = fit(&world.ratings);
    assert_eq!(world.group[&twins(&before, mover)[0].0], 0);

    world.ratings.insert(mover, taste_of(2));
    let (_, after) = fit(&world.ratings);

    let list = twins(&after, mover);
    assert!(
        list.iter().take(5).all(|(t, _)| world.group[t] == 2),
        "{list:?}"
    );
    for member in world.members(0).into_iter().filter(|&m| m != mover) {
        assert!(
            twins(&after, member).iter().all(|&(t, _)| t != mover),
            "{member:?} still lists the mover"
        );
    }
}

/// The same change seen at once, before any refit: the service folds the user's new ratings in
/// (`RatingLogged`) and updates the index, and the twins follow.
#[test]
fn a_fold_in_moves_a_user_to_the_twins_of_their_new_taste_before_any_refit() {
    let world = World::new();
    let mover = world.members(0)[0];
    let (model, mut index) = fit(&world.ratings);

    let vector = model
        .fold_in(mover, &taste_of(2))
        .expect("over MIN_RATINGS known films");
    index.upsert(&vector);

    let list = twins(&index, mover);
    assert!(
        list.iter().take(5).all(|(t, _)| world.group[t] == 2),
        "{list:?}"
    );
    // Both sides see the new percent at once.
    let new_twin = list[0].0;
    assert_eq!(index.pair_score(new_twin, mover), Some(list[0].1));
}

/// A user who keeps fewer than `MIN_RATINGS` ratings has no twins and is on nobody's list.
#[test]
fn a_user_with_too_few_ratings_left_has_no_twins_and_is_on_no_list() {
    let mut world = World::new();
    let leaver = world.members(1)[0];
    let kept: Ratings = world.ratings[&leaver]
        .iter()
        .take(MIN_RATINGS - 1)
        .map(|(&f, &r)| (f, r))
        .collect();
    world.ratings.insert(leaver, kept);
    let (_, index) = fit(&world.ratings);

    assert!(twins(&index, leaver).is_empty());
    for who in world.users().into_iter().filter(|&u| u != leaver) {
        assert!(twins(&index, who).iter().all(|&(t, _)| t != leaver));
    }
}

// ---------------------------------------------------------------------------------------------
// A3: more agreement, higher percent (FR-09.1)
// ---------------------------------------------------------------------------------------------

/// Eleven probes rate the same films as one user: probe `k` agrees on the first `k`·10 % of
/// them and rates the rest the other way round, so each probe agrees on everything the one
/// before agreed on, and more. Their percents for that user never go down, and the probe that
/// agrees on everything is the user's first twin.
#[test]
fn the_more_two_users_agree_the_higher_their_percent() {
    let mut world = World::new();
    let anchor = world.members(1)[2];
    let mut films: Vec<(FilmId, f32)> = world.ratings[&anchor]
        .iter()
        .map(|(&f, &r)| (f, r))
        .collect();
    films.sort_by_key(|&(f, _)| f);
    let mut rng = Lcg(7);
    // A fixed shuffle, so the agreeing films are spread over every group.
    for i in (1..films.len()).rev() {
        films.swap(i, (rng.next() as usize) % (i + 1));
    }

    let probes: Vec<UserId> = (0..=10).map(|k| user(2_000 + k)).collect();
    for (k, &probe) in probes.iter().enumerate() {
        let agreeing = films.len() * k / 10;
        let ratings = films
            .iter()
            .enumerate()
            .map(|(i, &(f, r))| (f, if i < agreeing { r } else { half_stars(5.5 - r) }))
            .collect();
        world.add(probe, ratings);
    }
    let (_, index) = fit(&world.ratings);

    let percents: Vec<f32> = probes
        .iter()
        .map(|&p| index.pair_score(anchor, p).unwrap_or(0.0))
        .collect();
    assert!(
        percents.windows(2).all(|w| w[0] <= w[1]),
        "not rising: {percents:?}"
    );
    assert_eq!(
        percents[0], 0.0,
        "the probe that disagrees on everything is listed"
    );
    assert_eq!(twins(&index, anchor)[0].0, probes[10]);
}

// ---------------------------------------------------------------------------------------------
// A4: For you and Movie Night suggestions on the same catalog (FR-10.1, FR-10.3)
// ---------------------------------------------------------------------------------------------

/// Every user's For you list leaves out what they rated, and its first five films are films
/// their group loves.
#[test]
fn for_you_suggests_unwatched_films_the_users_group_loves() {
    let world = World::new();
    let (model, _) = fit(&world.ratings);
    let space = FilmSpace::from_saved(&model.to_saved());
    for who in world.users() {
        let mine = &world.ratings[&who];
        let watched: HashSet<FilmId> = mine.keys().copied().collect();
        let list = for_you(&space, mine, &watched, 10);
        assert!(list.iter().all(|f| !watched.contains(f)), "{who:?}");
        let g = world.group[&who];
        let loved = list
            .iter()
            .take(5)
            .filter(|f| group_of_film(f.0 as usize - 1) == g)
            .count();
        assert!(loved >= 4, "{who:?} of group {g}: {list:?}");
    }
}

/// With every fifth rating held out, the model predicts them better than each user's own mean
/// rating does.
#[test]
fn the_model_predicts_held_out_ratings_better_than_the_users_mean() {
    let world = World::new();
    let mut train = HashMap::new();
    let mut held_out: Vec<HeldOut> = Vec::new();
    for who in world.users() {
        let mut films: Vec<(FilmId, f32)> =
            world.ratings[&who].iter().map(|(&f, &r)| (f, r)).collect();
        films.sort_by_key(|&(f, _)| f);
        let mut kept = Ratings::new();
        for (i, (f, r)) in films.into_iter().enumerate() {
            if i % 5 == 4 {
                held_out.push((who, f, r));
            } else {
                kept.insert(f, r);
            }
        }
        train.insert(who, kept);
    }
    let model = TasteModel::fit(&train);

    let engine = model_mae(&model, &held_out);
    let baseline = user_mean_mae(&train, &held_out);
    assert!(
        engine < baseline * 0.8,
        "engine {engine:.3}, user mean {baseline:.3}"
    );
}

/// A Movie Night of two group 0 and two group 1 members: group 0 likes group 1's films and
/// group 1 loves them, while group 1 dislikes group 0's own favourites. The suggestions start
/// with group 1's films, which nobody in the group minds (MISERY_FLOOR), not with the films only
/// one half loves.
#[test]
fn a_mixed_movie_night_gets_the_films_nobody_minds_first() {
    let world = World::new();
    let (model, _) = fit(&world.ratings);
    let space = FilmSpace::from_saved(&model.to_saved());
    let participants: Vec<UserId> = world.members(0)[..2]
        .iter()
        .chain(&world.members(1)[..2])
        .copied()
        .collect();
    let predictors = space.predictors(&world.ratings, &participants);

    let ranking = group_ranking(&space, &predictors, &HashSet::new(), 10);
    assert!(
        ranking.iter().all(|f| group_of_film(f.0 as usize - 1) == 1),
        "{ranking:?}"
    );
    for f in &ranking {
        for p in &predictors {
            assert!(p.predict(*f).expect("known") >= MISERY_FLOOR);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// A5: the same ratings give the same twins (FR-09.2)
// ---------------------------------------------------------------------------------------------

/// Two refits on the same ratings give the same lists and percents, so a twin list does not
/// change by itself between two recomputations.
#[test]
fn two_refits_on_the_same_ratings_give_the_same_twins() {
    let world = World::new();
    let (_, first) = fit(&world.ratings);
    // The same ratings, inserted in another order.
    let reordered: HashMap<UserId, Ratings> = world
        .users()
        .into_iter()
        .rev()
        .map(|u| (u, world.ratings[&u].clone()))
        .collect();
    let (_, second) = fit(&reordered);

    for who in world.users() {
        let (a, b) = (twins(&first, who), twins(&second, who));
        assert_eq!(
            a.iter().map(|t| t.0).collect::<Vec<_>>(),
            b.iter().map(|t| t.0).collect::<Vec<_>>(),
            "{who:?}"
        );
        for ((_, x), (_, y)) in a.iter().zip(&b) {
            assert!((x - y).abs() < 1e-5, "{who:?}: {x} vs {y}");
            assert_eq!((x * 100.0).round(), (y * 100.0).round());
        }
    }
}
