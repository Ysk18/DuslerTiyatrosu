//! Twin lists at request time (FR-09.1, FR-09.2).
//!
//! Every listed user's taste vector, scaled to length 1, sits in one flat `Vec<f32>`
//! (`users × k`). A user's list is their dot product (= cosine) with every row, keeping the best
//! `n` in a small heap. At `k = 20` that is 80 bytes per user (80 MB for a million users), and
//! one list costs a single pass over that memory, so nothing has to be precomputed for all pairs.
//! A changed user is updated in place with [`TwinIndex::upsert`] (from `TasteModel::fold_in`),
//! so their own list and their place in other users' lists change at once.
//!
//! The rules are those of `TasteModel::twins`: users under `MIN_RATINGS` are neither listed nor
//! served, a user is never their own twin, a score under `MIN_TWIN_SCORE` is no twin, ties are
//! ordered by user id, and the score of a pair is the same from both sides. The `skip` argument
//! is where the service leaves out blocked and suspended users (FR-09.6) when the list is read;
//! it is called only for users that would enter the list.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

use kernel::UserId;

use super::taste::{TasteModel, TasteVector, Twin};
use super::thresholds::{CONFIDENCE_SHRINK, MIN_RATINGS, MIN_TWIN_SCORE, TWIN_LIST_LEN};

/// The listed users' unit taste vectors, searchable for twins.
#[derive(Debug, Clone)]
pub struct TwinIndex {
    k: usize,
    confidence_shrink: f32,
    users: Vec<UserId>,
    slots: HashMap<UserId, usize>,
    /// Row `i` (`k` values) belongs to `users[i]`.
    vectors: Vec<f32>,
    counts: Vec<u32>,
}

impl TwinIndex {
    /// An empty index for vectors of `k` values.
    pub fn new(k: usize) -> Self {
        Self {
            k,
            confidence_shrink: CONFIDENCE_SHRINK as f32,
            users: Vec::new(),
            slots: HashMap::new(),
            vectors: Vec::new(),
            counts: Vec::new(),
        }
    }

    /// Every user of `model` with at least `MIN_RATINGS` ratings.
    pub fn from_model(model: &TasteModel) -> Self {
        let mut index = Self::new(model.k());
        for &user in model.matrix().users() {
            if let Some(vector) = model.taste_vector(user) {
                index.upsert(&vector);
            }
        }
        index
    }

    /// The same index with another confidence shrink (`0.0` turns it off). For offline
    /// evaluation; the application uses `CONFIDENCE_SHRINK`.
    pub fn with_confidence_shrink(mut self, shrink: f64) -> Self {
        self.confidence_shrink = shrink as f32;
        self
    }

    pub fn k(&self) -> usize {
        self.k
    }

    /// Listed users.
    pub fn len(&self) -> usize {
        self.users.len()
    }

    pub fn is_empty(&self) -> bool {
        self.users.is_empty()
    }

    pub fn contains(&self, user: UserId) -> bool {
        self.slots.contains_key(&user)
    }

    /// Bytes held by the vectors, ids and counts (without the hash map's overhead).
    pub fn memory_bytes(&self) -> usize {
        self.vectors.len() * size_of::<f32>()
            + self.users.len() * (size_of::<UserId>() + size_of::<u32>())
    }

    /// Adds or replaces `vector.user`. A vector under `MIN_RATINGS` ratings removes the user,
    /// since they may no longer be listed.
    ///
    /// # Panics
    /// When the vector does not have `k` values (it comes from another model).
    pub fn upsert(&mut self, vector: &TasteVector) {
        assert_eq!(vector.values.len(), self.k, "taste vector of another model");
        if vector.rating_count < MIN_RATINGS {
            self.remove(vector.user);
            return;
        }
        let unit = unit(&vector.values);
        let count = u32::try_from(vector.rating_count).unwrap_or(u32::MAX);
        match self.slots.get(&vector.user) {
            Some(&slot) => {
                self.row_mut(slot).copy_from_slice(&unit);
                self.counts[slot] = count;
            }
            None => {
                self.slots.insert(vector.user, self.users.len());
                self.users.push(vector.user);
                self.vectors.extend_from_slice(&unit);
                self.counts.push(count);
            }
        }
    }

    /// Takes `user` out of the index; `false` when they were not in it.
    pub fn remove(&mut self, user: UserId) -> bool {
        let Some(slot) = self.slots.remove(&user) else {
            return false;
        };
        let last = self.users.len() - 1;
        if slot != last {
            // The last row moves into the freed slot.
            let moved = self.users[last];
            self.vectors
                .copy_within(last * self.k..(last + 1) * self.k, slot * self.k);
            self.slots.insert(moved, slot);
        }
        self.users.swap_remove(slot);
        self.counts.swap_remove(slot);
        self.vectors.truncate(last * self.k);
        true
    }

    /// The `TWIN_LIST_LEN` users most similar to `user`, best first, leaving out every user
    /// for whom `skip` is true. Empty when `user` is not listed (unknown or under `MIN_RATINGS`).
    pub fn twins(&self, user: UserId, skip: impl Fn(UserId) -> bool) -> Vec<Twin> {
        self.top(user, TWIN_LIST_LEN, skip)
    }

    /// As [`Self::twins`] with a list of at most `n` users.
    pub fn top(&self, user: UserId, n: usize, skip: impl Fn(UserId) -> bool) -> Vec<Twin> {
        match self.slots.get(&user) {
            Some(&slot) => self.scan(self.row(slot), self.counts[slot], user, n, skip),
            None => Vec::new(),
        }
    }

    /// The score of the pair `a`, `b` by the rule of the twin lists (BG-SOC-04): `None` unless
    /// both are listed, they are two users, and the score reaches `MIN_TWIN_SCORE`. The same
    /// value a twin list shows for that pair, from either side.
    pub fn pair_score(&self, a: UserId, b: UserId) -> Option<f32> {
        if a == b {
            return None;
        }
        let (&slot_a, &slot_b) = (self.slots.get(&a)?, self.slots.get(&b)?);
        let cosine = dot(self.row(slot_a), self.row(slot_b)).clamp(-1.0, 1.0);
        let score = cosine * self.confidence(self.counts[slot_a], self.counts[slot_b]);
        (score >= MIN_TWIN_SCORE).then_some(score)
    }

    /// The `TWIN_LIST_LEN` listed users most similar to `me`, which need not be in the index
    /// (e.g. a fold-in vector not yet upserted). `me.user` itself is never listed. Empty under
    /// `MIN_RATINGS`.
    pub fn twins_of(&self, me: &TasteVector, skip: impl Fn(UserId) -> bool) -> Vec<Twin> {
        assert_eq!(me.values.len(), self.k, "taste vector of another model");
        if me.rating_count < MIN_RATINGS {
            return Vec::new();
        }
        let count = u32::try_from(me.rating_count).unwrap_or(u32::MAX);
        self.scan(&unit(&me.values), count, me.user, TWIN_LIST_LEN, skip)
    }

    fn scan(
        &self,
        query: &[f32],
        my_count: u32,
        me: UserId,
        n: usize,
        skip: impl Fn(UserId) -> bool,
    ) -> Vec<Twin> {
        if n == 0 {
            return Vec::new();
        }
        // A min-heap of the best `n` so far: its top is the worst entry kept.
        let mut best: BinaryHeap<Worst> = BinaryHeap::with_capacity(n + 1);
        for (slot, row) in self.vectors.chunks_exact(self.k).enumerate() {
            let user = self.users[slot];
            if user == me {
                continue;
            }
            let cosine = dot(query, row).clamp(-1.0, 1.0);
            let score = cosine * self.confidence(my_count, self.counts[slot]);
            // Shown as 0 % or less: no shared taste is no twin (#56: match % is 1–100).
            if score < MIN_TWIN_SCORE {
                continue;
            }
            let candidate = Twin { user, score };
            if best.len() == n
                && better(&candidate, &best.peek().expect("n > 0").0) != Ordering::Less
            {
                continue;
            }
            if skip(user) {
                continue;
            }
            best.push(Worst(candidate));
            if best.len() > n {
                best.pop();
            }
        }
        let mut twins: Vec<Twin> = best.into_iter().map(|w| w.0).collect();
        twins.sort_by(better);
        twins
    }

    /// `n / (n + CONFIDENCE_SHRINK)` with `n` the smaller rating count of the two users (D4);
    /// `1` when the shrink is off. Symmetric, so a pair's score is the same from both sides.
    fn confidence(&self, a: u32, b: u32) -> f32 {
        if self.confidence_shrink <= 0.0 {
            return 1.0;
        }
        let n = a.min(b) as f32;
        n / (n + self.confidence_shrink)
    }

    fn row(&self, slot: usize) -> &[f32] {
        &self.vectors[slot * self.k..(slot + 1) * self.k]
    }

    fn row_mut(&mut self, slot: usize) -> &mut [f32] {
        &mut self.vectors[slot * self.k..(slot + 1) * self.k]
    }
}

/// `values` scaled to length 1 (computed in f64); all zeros stay zeros, so their cosine is 0
/// as in `TasteModel`.
fn unit(values: &[f64]) -> Vec<f32> {
    let norm = values.iter().map(|x| x * x).sum::<f64>().sqrt();
    values
        .iter()
        .map(|x| if norm == 0.0 { 0.0 } else { (x / norm) as f32 })
        .collect()
}

fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// List order: higher score first, then the lower user id. `Less` means `a` comes first.
fn better(a: &Twin, b: &Twin) -> Ordering {
    b.score.total_cmp(&a.score).then(a.user.cmp(&b.user))
}

/// Heap entry ordered so that the worst twin is the heap's maximum.
struct Worst(Twin);

impl PartialEq for Worst {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Worst {}

impl PartialOrd for Worst {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Worst {
    fn cmp(&self, other: &Self) -> Ordering {
        better(&self.0, &other.0)
    }
}

#[cfg(test)]
mod tests {
    use kernel::FilmId;
    use uuid::Uuid;

    use super::*;
    use crate::domain::Ratings;

    fn user(n: u128) -> UserId {
        UserId(Uuid::from_u128(n))
    }

    /// 60 users in 3 taste groups with noise, 30 films; users 58–60 rated too few films.
    fn community() -> HashMap<UserId, Ratings> {
        let mut seed = 0x2545_f491_4f6c_dd1d_u64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % 1000) as f32 / 1000.0
        };
        (1..=60_u128)
            .map(|n| {
                let group = (n % 3) as usize;
                let films = if n > 57 { 6 } else { 30 };
                let ratings = (0..films)
                    .map(|film| {
                        let liked = film % 3 == group;
                        let base = if liked { 4.0 } else { 2.0 };
                        let stars = (base + next() * 2.0 - 1.0).clamp(0.5, 5.0);
                        (FilmId(film as i64 + 1), (stars * 2.0).round() / 2.0)
                    })
                    .collect();
                (user(n), ratings)
            })
            .collect()
    }

    fn model() -> TasteModel {
        TasteModel::fit(&community())
    }

    fn off(model: &TasteModel) -> TwinIndex {
        TwinIndex::from_model(model).with_confidence_shrink(0.0)
    }

    fn ids(twins: &[Twin]) -> Vec<UserId> {
        twins.iter().map(|t| t.user).collect()
    }

    fn vector(n: u128, values: [f64; 2]) -> TasteVector {
        TasteVector {
            user: user(n),
            rating_count: MIN_RATINGS,
            values: values.to_vec(),
        }
    }

    #[test]
    fn no_shared_or_opposite_taste_is_not_a_twin() {
        let mut index = TwinIndex::new(2).with_confidence_shrink(0.0);
        for v in [
            vector(1, [1.0, 0.0]),
            vector(2, [1.0, 0.1]),   // same taste
            vector(3, [-1.0, 0.0]),  // opposite taste: cosine −1
            vector(4, [0.0, 1.0]),   // nothing in common: cosine 0
            vector(5, [0.004, 1.0]), // shown as 0 %
        ] {
            index.upsert(&v);
        }

        assert_eq!(ids(&index.twins(user(1), |_| false)), vec![user(2)]);
        assert_eq!(
            ids(&index.twins_of(&vector(9, [1.0, 0.0]), |_| false)),
            vec![user(1), user(2)]
        );
    }

    /// UI-168: a 1–9 % match is listed as prominently as a real twin. Under 10 % shared taste
    /// is no twin.
    #[test]
    fn a_match_under_ten_percent_is_not_a_twin() {
        let mut index = TwinIndex::new(2).with_confidence_shrink(0.0);
        for v in [
            vector(1, [1.0, 0.0]),
            vector(2, [0.05, 1.0]), // cosine 0.05: shown as 5 %
            vector(3, [0.12, 1.0]), // cosine 0.12: shown as 12 %
        ] {
            index.upsert(&v);
        }

        assert_eq!(ids(&index.twins(user(1), |_| false)), vec![user(3)]);
    }

    #[test]
    fn every_listed_score_shows_as_at_least_ten_percent() {
        let model = model();
        let index = TwinIndex::from_model(&model);
        for n in 1..=60 {
            for twin in index.twins(user(n), |_| false) {
                assert!(twin.score >= MIN_TWIN_SCORE, "user {n}: {}", twin.score);
                assert!((twin.score * 100.0).round() >= 10.0);
            }
        }
    }

    #[test]
    fn lists_equal_the_models_lists() {
        let model = model();
        let index = off(&model);
        for n in 1..=60 {
            let expected = model.twins(user(n));
            let got = index.twins(user(n), |_| false);
            assert_eq!(ids(&got), ids(&expected), "user {n}");
            for (a, b) in got.iter().zip(&expected) {
                assert!((a.score - b.score).abs() < 1e-5, "user {n}");
            }
        }
    }

    #[test]
    fn a_score_is_the_same_from_both_sides() {
        let index = TwinIndex::from_model(&model()).with_confidence_shrink(5.0);
        for n in 1..=57 {
            for twin in index.top(user(n), 60, |_| false) {
                let back = index.top(twin.user, 60, |_| false);
                let mine = back.iter().find(|t| t.user == user(n)).unwrap();
                assert_eq!(mine.score, twin.score);
            }
        }
    }

    #[test]
    fn pair_score_is_symmetric_and_equals_the_list_score() {
        let index = TwinIndex::from_model(&model()).with_confidence_shrink(5.0);
        let mut pairs = 0;
        for n in 1..=57 {
            for twin in index.top(user(n), 60, |_| false) {
                assert_eq!(index.pair_score(user(n), twin.user), Some(twin.score));
                assert_eq!(index.pair_score(twin.user, user(n)), Some(twin.score));
                pairs += 1;
            }
        }
        assert!(pairs > 0);
    }

    #[test]
    fn pair_score_is_none_for_unlisted_users() {
        let index = off(&model());
        // Under MIN_RATINGS, unknown, or the same user twice.
        assert_eq!(index.pair_score(user(1), user(59)), None);
        assert_eq!(index.pair_score(user(59), user(1)), None);
        assert_eq!(index.pair_score(user(1), user(999)), None);
        assert_eq!(index.pair_score(user(1), user(1)), None);

        // Opposite or no shared taste is no score, as it is no twin.
        let mut index = TwinIndex::new(2).with_confidence_shrink(0.0);
        for v in [
            vector(1, [1.0, 0.0]),
            vector(3, [-1.0, 0.0]),
            vector(4, [0.0, 1.0]),
        ] {
            index.upsert(&v);
        }
        assert_eq!(index.pair_score(user(1), user(3)), None);
        assert_eq!(index.pair_score(user(1), user(4)), None);
    }

    #[test]
    fn a_user_under_the_rating_threshold_is_neither_listed_nor_served() {
        let model = model();
        let index = off(&model);
        assert_eq!(index.len(), 57);
        assert!(index.twins(user(59), |_| false).is_empty());
        for n in 1..=57 {
            let listed = ids(&index.top(user(n), 60, |_| false));
            assert!(!listed.iter().any(|u| *u >= user(58)), "user {n}");
            assert!(!listed.contains(&user(n)), "own twin");
        }
    }

    #[test]
    fn skipped_users_are_left_out_and_the_list_is_filled_from_the_next_best() {
        // 10 of the 18 others in user 1's taste group, so the next best fills the gap.
        let index = off(&model());
        let full = index.top(user(1), 10, |_| false);
        let hidden = full[0].user;
        let got = index.top(user(1), 10, |u| u == hidden);
        assert!(!ids(&got).contains(&hidden));
        assert_eq!(got.len(), 10);
        assert_eq!(ids(&got[..9]), ids(&full[1..]));
    }

    #[test]
    fn upsert_moves_a_user_and_remove_takes_them_out() {
        let model = model();
        let mut index = off(&model);
        // User 1 takes over user 2's taste: user 2 becomes their best twin with score 1.
        let mut copy = model.taste_vector(user(2)).unwrap();
        copy.user = user(1);
        index.upsert(&copy);
        let first = index.twins(user(1), |_| false)[0];
        assert_eq!(first.user, user(2));
        assert!((first.score - 1.0).abs() < 1e-5);

        // Removing a user in the middle keeps every other list right.
        assert!(index.remove(user(2)));
        assert!(!index.remove(user(2)));
        assert!(!index.contains(user(2)));
        assert_eq!(index.len(), 56);
        let mut fresh = off(&model);
        fresh.upsert(&copy);
        fresh.remove(user(2));
        for n in [1, 3, 30, 57] {
            assert_eq!(
                index.twins(user(n), |_| false),
                fresh.twins(user(n), |_| false)
            );
        }
    }

    #[test]
    fn falling_under_the_threshold_removes_the_user() {
        let model = model();
        let mut index = off(&model);
        let mut few = model.taste_vector(user(5)).unwrap();
        few.rating_count = MIN_RATINGS - 1;
        index.upsert(&few);
        assert!(!index.contains(user(5)));
    }

    #[test]
    fn a_vector_from_outside_the_index_finds_the_same_twins() {
        let model = model();
        let index = off(&model);
        let mut stranger = model.taste_vector(user(4)).unwrap();
        stranger.user = user(999);
        let got = index.twins_of(&stranger, |_| false);
        // user 4 is now a twin with score 1; the rest are user 4's own list.
        assert_eq!(got[0].user, user(4));
        assert_eq!(
            ids(&got[1..]),
            ids(&index.twins(user(4), |_| false)[..got.len() - 1])
        );
    }

    #[test]
    fn confidence_lowers_scores_of_users_with_few_ratings() {
        let model = model();
        let plain = off(&model);
        let weighted = TwinIndex::from_model(&model).with_confidence_shrink(10.0);
        let a = plain.top(user(1), 60, |_| false);
        let b = weighted.top(user(1), 60, |_| false);
        for twin in &b {
            let raw = a.iter().find(|t| t.user == twin.user).unwrap().score;
            // Everyone here has 30 ratings: 30 / (30 + 10).
            assert!((twin.score - raw * 0.75).abs() < 1e-6);
        }
    }
}
