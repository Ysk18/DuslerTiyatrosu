//! Accuracy check of the taste-matching engine on real ratings (MovieLens 100k). Measurement
//! only: it changes no engine code. Before/after numbers of every engine change come from here
//! (plan: docs/superpowers/plans/2026-11-13-recommender-scalable-engine.md).
//!
//! The data set is not in the repository (its license allows research use, not redistribution).
//! Download it once into the git-ignored `target/` folder, then run:
//!
//!     mkdir -p target/movielens && cd target/movielens
//!     curl -fsSLO https://files.grouplens.org/datasets/movielens/ml-100k.zip && unzip -o ml-100k.zip
//!     cd ../.. && cargo run --release -p recommender --example quality_check
//!
//! A path to another `u.data` file can be given as the first argument. To try other tuning
//! values without changing `thresholds`, set any of `QC_K`, `QC_FILM_SHRINK`, `QC_USER_SHRINK`,
//! `QC_NEIGHBORS`, `QC_NEIGHBOR_SHRINK`.
//!
//! - A. Rating prediction: 20% of each user's ratings are held out; mean absolute error (MAE) of
//!   the engine's predictions against two baselines that need no model.
//! - B. Recommendation: the 10 unseen films with the best predicted rating; precision@10 is the
//!   share of them the user rated `HIGH_RATING` or more in the held-out part. Also for the 10
//!   films with the best taste score (the SVD's own value for the cell, without the baseline)
//!   and, as the baseline, the 10 films rated by the most users. A film the user did not rate
//!   counts as a miss, so this number favors lists of well-known films: read it together with
//!   the raters per listed film.
//! - C. Twins: each user's ratings are split in two halves. Twins are found from the first half
//!   only; the second half checks them: Pearson correlation of the two users' ratings on films
//!   both rated there. Compared with random users and with twins found by plain Pearson
//!   correlation on the first half (user-based filtering without SVD). The same twins are also
//!   found with an exact (full, dense) SVD, to see what the randomized SVD of the engine costs.
//!   The engine lists come from `TwinIndex`, as in the application; the last lines repeat them
//!   with the confidence weight (`CONFIDENCE_SHRINK`, D4) at other values.
//!
//! - D. The protocol of the Surprise library's benchmark, so the numbers can be put next to
//!   published ones: all ratings shuffled into 5 folds, each fold predicted by a model fitted on
//!   the other four; RMSE, MAE, fit and test time. The folds are written next to `u.data`
//!   (`folds/u1.base` … `u5.test`), and `examples/surprise_compare.py` runs Surprise's
//!   algorithms on exactly the same folds on the same machine.
//!
//! The split uses a fixed seed, so every run measures the same data.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::time::Instant;

use kernel::{FilmId, UserId};
use nalgebra::DMatrix;
use recommender::Ratings;
use recommender::taste::{TasteModel, Tuning};
use recommender::thresholds::{CONFIDENCE_SHRINK, HIGH_RATING, MIN_RATINGS, TWIN_LIST_LEN};
use recommender::twin_index::TwinIndex;
use uuid::Uuid;

/// Share of each user's ratings held out in parts A and B.
const HELD_OUT: f64 = 0.2;
/// Length of the recommendation list in part B.
const TOP_N: usize = 10;
/// Fewest films two users must have both rated in the second half for their pair to be checked.
const MIN_COMMON: usize = 5;
/// Shrinkage of the bias baseline in part A (the values the plan starts part 1 with).
const FILM_BIAS_SHRINK: f64 = 25.0;
const USER_BIAS_SHRINK: f64 = 10.0;

/// Ratings per user, ordered by user id so that every loop runs in the same order.
type Data = BTreeMap<UserId, Vec<(FilmId, f32)>>;

/// Small deterministic generator, so every run splits the data the same way.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    /// Fisher–Yates shuffle.
    fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = (self.next() % (i as u64 + 1)) as usize;
            items.swap(i, j);
        }
    }
}

fn main() {
    let path = std::env::args().nth(1).map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/movielens/ml-100k/u.data"),
        PathBuf::from,
    );
    let Ok(text) = std::fs::read_to_string(&path) else {
        eprintln!(
            "{} not found: download MovieLens 100k first (see the top of this file)",
            path.display()
        );
        std::process::exit(1);
    };
    let data = parse(&text);
    let ratings: usize = data.values().map(Vec::len).sum();
    let films = data
        .values()
        .flatten()
        .map(|(film, _)| *film)
        .collect::<std::collections::HashSet<_>>()
        .len();
    println!(
        "MovieLens: {} users, {films} films, {ratings} ratings; MIN_RATINGS = {MIN_RATINGS}, list length {TWIN_LIST_LEN}",
        data.len()
    );

    let tuning = tuning();
    println!("{tuning:?}");

    let (train, held_out) = split(&data, HELD_OUT, 1);
    let started = Instant::now();
    let model = TasteModel::fit_tuned(&train, tuning);
    println!(
        "fit on {:.0}% of the ratings: {:.2} s (k = {})",
        (1.0 - HELD_OUT) * 100.0,
        started.elapsed().as_secs_f64(),
        model.k()
    );

    println!();
    prediction(&model, &train, &held_out);
    println!();
    recommendation(&model, &train, &held_out);
    println!();
    twins(&data, tuning);
    println!();
    surprise_protocol(&data, tuning, &path.with_file_name("folds"));
}

/// The application's tuning values, each replaceable by an environment variable.
fn tuning() -> Tuning {
    fn var<T: std::str::FromStr>(name: &str, default: T) -> T {
        std::env::var(name)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    }
    let d = Tuning::default();
    Tuning {
        k: var("QC_K", d.k),
        film_bias_shrink: var("QC_FILM_SHRINK", d.film_bias_shrink),
        user_bias_shrink: var("QC_USER_SHRINK", d.user_bias_shrink),
        neighbors: var("QC_NEIGHBORS", d.neighbors),
        neighbor_shrink: var("QC_NEIGHBOR_SHRINK", d.neighbor_shrink),
    }
}

/// `u.data`: user id, film id, rating (1–5), timestamp; separated by tabs.
fn parse(text: &str) -> Data {
    let mut data = Data::new();
    for line in text.lines() {
        let mut fields = line.split('\t');
        let (Some(user), Some(film), Some(rating)) = (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        let (Ok(user), Ok(film), Ok(rating)) = (
            user.parse::<u128>(),
            film.parse::<i64>(),
            rating.parse::<f32>(),
        ) else {
            continue;
        };
        data.entry(UserId(Uuid::from_u128(user)))
            .or_default()
            .push((FilmId(film), rating));
    }
    for ratings in data.values_mut() {
        ratings.sort_by_key(|(film, _)| *film);
    }
    data
}

/// Splits every user's ratings: a `share` of them (at least one) goes to the second part.
fn split(
    data: &Data,
    share: f64,
    seed: u64,
) -> (HashMap<UserId, Ratings>, BTreeMap<UserId, Ratings>) {
    let mut rng = Lcg(seed);
    let mut first = HashMap::new();
    let mut second = BTreeMap::new();
    for (&user, ratings) in data {
        let mut shuffled = ratings.clone();
        rng.shuffle(&mut shuffled);
        let cut = ((shuffled.len() as f64 * share).round() as usize).max(1);
        second.insert(user, shuffled[..cut].iter().copied().collect());
        first.insert(user, shuffled[cut..].iter().copied().collect());
    }
    (first, second)
}

// ---------------------------------------------------------------------------------------------
// A. Rating prediction

fn prediction(
    model: &TasteModel,
    train: &HashMap<UserId, Ratings>,
    held_out: &BTreeMap<UserId, Ratings>,
) {
    let bias = Bias::fit(train);
    let (mut engine, mut user_mean, mut biased, mut count) = (0.0, 0.0, 0.0, 0_u32);
    let mut squared = 0.0;
    let mut skipped = 0;
    let started = Instant::now();
    for (&user, ratings) in held_out {
        let mean = mean(train[&user].values().copied());
        for (&film, &actual) in ratings {
            let Some(predicted) = model.predict(user, film) else {
                skipped += 1;
                continue;
            };
            let actual = f64::from(actual);
            engine += (f64::from(predicted) - actual).abs();
            squared += (f64::from(predicted) - actual).powi(2);
            user_mean += (mean - actual).abs();
            biased += (bias.predict(user, film) - actual).abs();
            count += 1;
        }
    }
    let per_call = started.elapsed().as_secs_f64() / f64::from(count) * 1e6;
    let n = f64::from(count);
    println!("A. Rating prediction on {count} held-out ratings (MAE, lower is better)");
    println!(
        "   engine (SVD + item-based):        {:.3}   (RMSE {:.3})",
        engine / n,
        (squared / n).sqrt()
    );
    println!("   user's mean (baseline):           {:.3}", user_mean / n);
    println!(
        "   mean + user and film bias (no SVD, shrink {FILM_BIAS_SHRINK}/{USER_BIAS_SHRINK}): {:.3}",
        biased / n
    );
    println!(
        "   skipped (film unknown to the model): {skipped}; engine predict: {per_call:.0} µs per call"
    );
}

/// The prediction `mean + b(u) + b(i)` with shrunk biases: the baseline of plan part 1.
struct Bias {
    mean: f64,
    film: HashMap<FilmId, f64>,
    user: HashMap<UserId, f64>,
}

impl Bias {
    fn fit(train: &HashMap<UserId, Ratings>) -> Self {
        let all = train.values().flat_map(|r| r.values().copied());
        let mean = mean(all);
        let mut sums: HashMap<FilmId, (f64, f64)> = HashMap::new();
        for ratings in train.values() {
            for (&film, &rating) in ratings {
                let entry = sums.entry(film).or_default();
                entry.0 += f64::from(rating) - mean;
                entry.1 += 1.0;
            }
        }
        let film: HashMap<FilmId, f64> = sums
            .into_iter()
            .map(|(id, (sum, n))| (id, sum / (FILM_BIAS_SHRINK + n)))
            .collect();
        let user = train
            .iter()
            .map(|(&id, ratings)| {
                let sum: f64 = ratings
                    .iter()
                    .map(|(f, &r)| f64::from(r) - mean - film[f])
                    .sum();
                (id, sum / (USER_BIAS_SHRINK + ratings.len() as f64))
            })
            .collect();
        Self { mean, film, user }
    }

    fn predict(&self, user: UserId, film: FilmId) -> f64 {
        let value = self.mean
            + self.user.get(&user).copied().unwrap_or(0.0)
            + self.film.get(&film).copied().unwrap_or(0.0);
        value.clamp(0.5, 5.0)
    }
}

// ---------------------------------------------------------------------------------------------
// B. Recommendation

fn recommendation(
    model: &TasteModel,
    train: &HashMap<UserId, Ratings>,
    held_out: &BTreeMap<UserId, Ratings>,
) {
    let films = model.matrix().films().to_vec();
    let mut raters: HashMap<FilmId, usize> = HashMap::new();
    for ratings in train.values() {
        for film in ratings.keys() {
            *raters.entry(*film).or_default() += 1;
        }
    }
    let taste = model.reconstruct();

    // Users with at least one held-out film they liked; others cannot score a hit.
    let users: Vec<UserId> = held_out
        .iter()
        .filter(|(_, r)| r.values().any(|&x| x >= HIGH_RATING))
        .map(|(&u, _)| u)
        .collect();

    let started = Instant::now();
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let chunk = users.len().div_ceil(threads);
    // Per user and per ranking: (share of the list the user liked, mean raters of a listed film).
    let results: Vec<[(f64, f64); 3]> = std::thread::scope(|scope| {
        let handles: Vec<_> = users
            .chunks(chunk)
            .map(|part| {
                let (films, raters, taste) = (&films, &raters, &taste);
                scope.spawn(move || {
                    part.iter()
                        .map(|&user| {
                            let seen = &train[&user];
                            let row = model.matrix().user_index(user);
                            let unseen: Vec<(usize, FilmId)> = films
                                .iter()
                                .copied()
                                .enumerate()
                                .filter(|(_, f)| !seen.contains_key(f))
                                .collect();
                            // Best `TOP_N` unseen films by `score`; ties by film id.
                            let top = |score: &dyn Fn(usize, FilmId) -> f64| {
                                let mut scored: Vec<(FilmId, f64)> =
                                    unseen.iter().map(|&(j, f)| (f, score(j, f))).collect();
                                scored.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
                                scored.truncate(TOP_N);
                                let hits = scored
                                    .iter()
                                    .filter(|(f, _)| {
                                        held_out[&user].get(f).is_some_and(|&r| r >= HIGH_RATING)
                                    })
                                    .count();
                                let known = scored.iter().map(|(f, _)| raters[f] as f64);
                                (
                                    hits as f64 / TOP_N as f64,
                                    known.sum::<f64>() / scored.len().max(1) as f64,
                                )
                            };
                            [
                                top(&|_, f| model.predict(user, f).map_or(0.0, f64::from)),
                                top(&|j, _| row.map_or(0.0, |u| taste[u][j])),
                                top(&|_, f| raters[&f] as f64),
                            ]
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().expect("worker panicked"))
            .collect()
    });
    let n = results.len() as f64;
    println!(
        "B. Recommendation: precision@{TOP_N} over {} users (higher is better; liked = held out with {HIGH_RATING}+ stars)",
        results.len()
    );
    let labels = [
        "best predicted rating (engine)",
        "best taste score (U·S·Vᵀ, no baseline)",
        "most-rated films (baseline)",
    ];
    for (ranking, label) in labels.iter().enumerate() {
        println!(
            "   {label:<40} {:>5.1}%   (a listed film has {:.0} raters on average)",
            results.iter().map(|r| r[ranking].0).sum::<f64>() / n * 100.0,
            results.iter().map(|r| r[ranking].1).sum::<f64>() / n
        );
    }
    println!(
        "   time: {:.1} s for all lists on {threads} threads",
        started.elapsed().as_secs_f64()
    );
}

// ---------------------------------------------------------------------------------------------
// C. Twins

fn twins(data: &Data, tuning: Tuning) {
    let (first, second) = split(data, 0.5, 2);
    let started = Instant::now();
    let model = TasteModel::fit_tuned(&first, tuning);
    let fit = started.elapsed().as_secs_f64();

    let users: Vec<UserId> = data.keys().copied().collect();
    let first_sorted: BTreeMap<UserId, &Ratings> = first.iter().map(|(u, r)| (*u, r)).collect();
    let mut rng = Lcg(3);

    let started = Instant::now();
    let exact = exact_twins(&model);
    let exact_fit = started.elapsed().as_secs_f64();
    let index = TwinIndex::from_model(&model);

    let mut engine = Agreement::default();
    let mut exact_svd = Agreement::default();
    let mut pearson = Agreement::default();
    let mut random = Agreement::default();
    let (mut same, mut lists) = (0.0, 0_u32);
    for &user in &users {
        let list = index.twins(user, |_| false);
        if list.is_empty() {
            continue;
        }
        for twin in &list {
            engine.add(&second[&user], &second[&twin.user]);
        }
        let exact_list = &exact[&user];
        for other in exact_list {
            exact_svd.add(&second[&user], &second[other]);
        }
        let shared = list.iter().filter(|t| exact_list.contains(&t.user)).count();
        same += shared as f64 / list.len() as f64;
        lists += 1;
        for other in pearson_twins(user, &first_sorted, list.len()) {
            pearson.add(&second[&user], &second[&other]);
        }
        let mut drawn = 0;
        while drawn < list.len() {
            let other = users[(rng.next() % users.len() as u64) as usize];
            if other != user {
                random.add(&second[&user], &second[&other]);
                drawn += 1;
            }
        }
    }
    println!("C. Twins found on half of the ratings, checked on the other half (fit {fit:.2} s)");
    println!(
        "   Pearson correlation on films both rated in the other half (≥ {MIN_COMMON} films; higher is better)"
    );
    engine.print("engine twins (SVD)");
    exact_svd.print("twins from an exact SVD");
    pearson.print("plain Pearson twins (no SVD)");
    random.print("random users");
    println!(
        "   engine lists and exact-SVD lists: {:.1}% of the top {TWIN_LIST_LEN} the same (exact SVD: {exact_fit:.2} s)",
        same / f64::from(lists.max(1)) * 100.0
    );

    println!("   confidence weight n/(n+shrink), n = the smaller rating count (D4):");
    for shrink in [0.0, 5.0, 10.0, 25.0, 50.0] {
        let index = TwinIndex::from_model(&model).with_confidence_shrink(shrink);
        let mut weighted = Agreement::default();
        for &user in &users {
            for twin in index.twins(user, |_| false) {
                weighted.add(&second[&user], &second[&twin.user]);
            }
        }
        let note = if shrink == CONFIDENCE_SHRINK {
            " (current)"
        } else {
            ""
        };
        weighted.print(&format!("shrink {shrink:>4}{note}"));
    }
}

/// Twin lists from a full SVD of the dense normalized matrix of `model`, with the engine's own
/// rules (cosine of `U·S` rows, `MIN_RATINGS`, list length, ties by user id).
fn exact_twins(model: &TasteModel) -> HashMap<UserId, Vec<UserId>> {
    let matrix = model.matrix();
    let dense = matrix.residuals(model.baseline()).to_dense();
    let svd = dense.svd(true, false);
    let (u, s) = (svd.u.expect("requested"), svd.singular_values);
    let mut order: Vec<usize> = (0..s.len()).collect();
    order.sort_by(|&x, &y| s[y].total_cmp(&s[x]));
    order.truncate(model.k());
    let n = matrix.users().len();
    let taste = DMatrix::from_fn(n, order.len(), |i, c| u[(i, order[c])] * s[order[c]]);
    let unit: Vec<Vec<f64>> = (0..n)
        .map(|i| {
            let norm = taste.row(i).norm();
            taste
                .row(i)
                .iter()
                .map(|x| if norm == 0.0 { 0.0 } else { x / norm })
                .collect()
        })
        .collect();
    let listed: Vec<usize> = (0..n)
        .filter(|&i| matrix.rating_count(i) >= MIN_RATINGS)
        .collect();
    listed
        .iter()
        .map(|&me| {
            let mut scored: Vec<(UserId, f64)> = listed
                .iter()
                .filter(|&&other| other != me)
                .map(|&other| {
                    let dot: f64 = unit[me].iter().zip(&unit[other]).map(|(a, b)| a * b).sum();
                    (matrix.users()[other], dot)
                })
                .collect();
            scored.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
            scored.truncate(TWIN_LIST_LEN);
            (
                matrix.users()[me],
                scored.into_iter().map(|(user, _)| user).collect(),
            )
        })
        .collect()
}

/// Users with the highest Pearson correlation to `user` on films both rated (at least
/// `MIN_COMMON`), best first: user-based filtering without SVD, as a reference.
fn pearson_twins(user: UserId, first: &BTreeMap<UserId, &Ratings>, n: usize) -> Vec<UserId> {
    let mine = first[&user];
    let mut scored: Vec<(UserId, f64)> = first
        .iter()
        .filter(|(other, _)| **other != user)
        .filter_map(|(&other, theirs)| Some((other, correlation(mine, theirs)?)))
        .collect();
    scored.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    scored.into_iter().take(n).map(|(u, _)| u).collect()
}

/// Mean correlation of checked pairs, and the share of pairs with enough common films.
#[derive(Default)]
struct Agreement {
    sum: f64,
    checked: u32,
    pairs: u32,
}

impl Agreement {
    fn add(&mut self, a: &Ratings, b: &Ratings) {
        self.pairs += 1;
        if let Some(r) = correlation(a, b) {
            self.sum += r;
            self.checked += 1;
        }
    }

    fn print(&self, label: &str) {
        println!(
            "   {label:<30} {:+.3}   ({} of {} pairs had enough common films)",
            self.sum / f64::from(self.checked.max(1)),
            self.checked,
            self.pairs
        );
    }
}

/// Pearson correlation on films both rated; `None` under `MIN_COMMON` films or no variance.
fn correlation(a: &Ratings, b: &Ratings) -> Option<f64> {
    let common: Vec<(f64, f64)> = a
        .iter()
        .filter_map(|(f, &x)| Some((f64::from(x), f64::from(*b.get(f)?))))
        .collect();
    if common.len() < MIN_COMMON {
        return None;
    }
    let n = common.len() as f64;
    let (mx, my) = (
        common.iter().map(|c| c.0).sum::<f64>() / n,
        common.iter().map(|c| c.1).sum::<f64>() / n,
    );
    let (mut xy, mut xx, mut yy) = (0.0, 0.0, 0.0);
    for (x, y) in common {
        xy += (x - mx) * (y - my);
        xx += (x - mx) * (x - mx);
        yy += (y - my) * (y - my);
    }
    (xx > 0.0 && yy > 0.0).then(|| xy / (xx.sqrt() * yy.sqrt()))
}

fn mean(values: impl Iterator<Item = f32>) -> f64 {
    let (sum, n) = values.fold((0.0, 0_u32), |(s, n), v| (s + f64::from(v), n + 1));
    if n == 0 { 0.0 } else { sum / f64::from(n) }
}

// ---------------------------------------------------------------------------------------------
// D. Surprise's benchmark protocol

/// Folds of the cross-validation, as in Surprise's benchmark.
const FOLDS: usize = 5;

/// 5-fold cross-validation over all ratings (not per user), the protocol of the published
/// Surprise numbers. Writes the folds to `dir` for `examples/surprise_compare.py`.
fn surprise_protocol(data: &Data, tuning: Tuning, dir: &std::path::Path) {
    let mut all: Vec<(UserId, FilmId, f32)> = data
        .iter()
        .flat_map(|(&user, ratings)| ratings.iter().map(move |&(film, r)| (user, film, r)))
        .collect();
    Lcg(7).shuffle(&mut all);
    let fold_of = |i: usize| i % FOLDS;

    if let Err(error) = write_folds(&all, dir) {
        eprintln!("could not write the folds to {}: {error}", dir.display());
    }

    let (mut rmse, mut mae, mut fit_s, mut test_s, mut fallback) = (0.0, 0.0, 0.0, 0.0, 0);
    for fold in 0..FOLDS {
        let mut train: HashMap<UserId, Ratings> = HashMap::new();
        let mut test = Vec::new();
        for (i, &(user, film, rating)) in all.iter().enumerate() {
            if fold_of(i) == fold {
                test.push((user, film, rating));
            } else {
                train.entry(user).or_default().insert(film, rating);
            }
        }
        let mean = train
            .values()
            .flat_map(|r| r.values())
            .map(|&r| f64::from(r))
            .sum::<f64>()
            / train.values().map(|r| r.len()).sum::<usize>() as f64;

        let started = Instant::now();
        let model = TasteModel::fit_tuned(&train, tuning);
        fit_s += started.elapsed().as_secs_f64();

        let started = Instant::now();
        let (mut squared, mut absolute) = (0.0, 0.0);
        for &(user, film, actual) in &test {
            // As Surprise: an unknown user or film gets the global mean, and every prediction
            // is clipped to the data set's scale (1–5 stars here).
            let predicted = model.predict(user, film).map_or_else(
                || {
                    fallback += 1;
                    mean
                },
                f64::from,
            );
            let error = predicted.clamp(1.0, 5.0) - f64::from(actual);
            squared += error * error;
            absolute += error.abs();
        }
        test_s += started.elapsed().as_secs_f64();
        let n = test.len() as f64;
        rmse += (squared / n).sqrt();
        mae += absolute / n;
    }
    let f = FOLDS as f64;
    println!(
        "D. Surprise's protocol: {FOLDS}-fold cross-validation over all ratings, same folds as \
         examples/surprise_compare.py"
    );
    println!(
        "   method                 |  RMSE |  MAE  | fit (s) | test (s), means over the folds"
    );
    println!(
        "   engine (SVD + item)    | {:.3} | {:.3} | {:>7.2} | {:>7.2}",
        rmse / f,
        mae / f,
        fit_s / f,
        test_s / f
    );
    println!(
        "   ({fallback} test ratings of a film or user unknown to the fold's model got the mean; \
         one thread)"
    );
}

/// `dir/u{n}.base` and `dir/u{n}.test` (n = 1…5) in `u.data` format.
fn write_folds(all: &[(UserId, FilmId, f32)], dir: &std::path::Path) -> std::io::Result<()> {
    use std::fmt::Write as _;
    std::fs::create_dir_all(dir)?;
    for fold in 0..FOLDS {
        let (mut base, mut test) = (String::new(), String::new());
        for (i, &(user, film, rating)) in all.iter().enumerate() {
            let target = if i % FOLDS == fold {
                &mut test
            } else {
                &mut base
            };
            let _ = writeln!(target, "{}\t{}\t{rating}\t0", user.0.as_u128(), film.0);
        }
        std::fs::write(dir.join(format!("u{}.base", fold + 1)), base)?;
        std::fs::write(dir.join(format!("u{}.test", fold + 1)), test)?;
    }
    Ok(())
}
