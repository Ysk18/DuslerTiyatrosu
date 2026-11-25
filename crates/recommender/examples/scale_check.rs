//! Scale check of the taste-matching engine. Measurement only: it changes no engine code and
//! writes only to a temporary database, dropped at the end.
//!
//!     cargo run --release -p recommender --example scale_check
//!     cargo run --release -p recommender --example scale_check -- E    (only section E)
//!
//! Synthetic, repeatable data: users in 8 taste groups, 1000 films, 40 ratings per user.
//!
//! - A: the fit (sparse matrix, randomized SVD) at growing user and film counts; how close its
//!   twin lists are to those of an exact SVD; and the time to compute every twin list.
//! - B: fold-in (`TasteModel::fold_in`). B1 checks that the fold-in of unchanged ratings equals
//!   the fitted vector. B2 gives 50 users 3 new ratings each and compares their twin lists from
//!   fold-in (old model) with a full refit. B3 does the same for 50 users who were not fitted.
//! - C: twin list at request time on `TwinIndex` (random taste vectors): build, memory, one
//!   list (also with 1000 users skipped, as blocks will be), and one upsert.
//! - D: the real service and job at 100 000 users, in a temporary database: first fit, a rating
//!   folded in at once, twin lists, a fold-in run, a refit run and a restart. Needs `DATABASE_URL`.
//! - E: predicted ratings from the stored model (`FilmSpace::predictor`, T-10): every film of
//!   the model predicted for one user, as the "For you" list needs it.
//! - F: "also liked" lists (`recommend::also_liked`, T-10), counted at each refit: time and size.
//! - G: the real service at 100 000 users and 10 000 films (NFR-14), in a temporary database:
//!   "For you", a Movie Night group of 10 (suggestions and scores) and "also liked", with the
//!   ratings reads. Needs `DATABASE_URL`.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use kernel::{Actor, AppError, DomainEvent, EventBus, Role, SessionId};
use kernel::{FilmId, UserId};
use nalgebra::DMatrix;
use recommender::Ratings;
use recommender::recommend;
use recommender::taste::{FilmSpace, TasteModel, TasteVector, Twin};
use recommender::thresholds::{ALSO_LIKED_LEN, MIN_RATINGS, SVD_K, TWIN_LIST_LEN};
use recommender::twin_index::TwinIndex;
use recommender::{RatingsSource, RecommenderService};
use sqlx::Connection;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const GROUPS: u64 = 8;
const FILMS: u64 = 1000;
const RATINGS_PER_USER: usize = 40;

/// Small deterministic generator, so every run measures the same data.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn unit(&mut self) -> f32 {
        (self.next() % 1_000_000) as f32 / 1_000_000.0
    }
}

fn user(n: u64) -> UserId {
    UserId(Uuid::from_u128(u128::from(n) + 1))
}

/// A user of `group` likes the group's own films (4–5 stars) and not the others (1.5–3).
fn stars(rng: &mut Lcg, group: u64, film: u64) -> f32 {
    let base = if film % GROUPS == group { 4.0 } else { 1.5 };
    let rating = base + rng.unit() * 1.5;
    ((rating * 2.0).round() / 2.0).clamp(0.5, 5.0)
}

fn synthetic(users: u64, seed: u64) -> HashMap<UserId, Ratings> {
    synthetic_catalog(users, FILMS, seed)
}

/// [`synthetic`] with a catalog of `films` films.
fn synthetic_catalog(users: u64, films: u64, seed: u64) -> HashMap<UserId, Ratings> {
    let mut rng = Lcg(seed);
    (0..users)
        .map(|u| (user(u), rate_user_in(&mut rng, u, RATINGS_PER_USER, films)))
        .collect()
}

/// `count` ratings of user `u`, who belongs to taste group `u % GROUPS`.
fn rate_user(rng: &mut Lcg, u: u64, count: usize) -> Ratings {
    rate_user_in(rng, u, count, FILMS)
}

/// [`rate_user`] with a catalog of `films` films.
fn rate_user_in(rng: &mut Lcg, u: u64, count: usize, films: u64) -> Ratings {
    let group = u % GROUPS;
    let mut ratings = Ratings::new();
    while ratings.len() < count {
        // Half of the picks among the group's own films, half anywhere.
        let film = if rng.below(2) == 0 {
            rng.below(films / GROUPS) * GROUPS + group
        } else {
            rng.below(films)
        };
        let rating = stars(rng, group, film);
        ratings.insert(FilmId(film as i64 + 1), rating);
    }
    ratings
}

/// The taste group a synthetic user was generated in: the truth the lists are checked against.
fn group_of(u: UserId) -> u64 {
    (u.0.as_u128() - 1) as u64 % GROUPS
}

/// Share of `twins` in the same taste group as `me` (precision against the generated groups).
fn same_group(me: UserId, twins: &[Twin]) -> f64 {
    let right = twins
        .iter()
        .filter(|t| group_of(t.user) == group_of(me))
        .count();
    right as f64 / twins.len().max(1) as f64
}

/// The fitted users' twin vectors (`U_k·S_k` rows).
fn vectors_before_changes(us: &DMatrix<f64>, n: usize, k: usize) -> Vec<Vec<f64>> {
    (0..n)
        .map(|i| (0..k).map(|c| us[(i, c)]).collect())
        .collect()
}

fn secs(d: Duration) -> f64 {
    d.as_secs_f64()
}

fn cosine(a: &[f64], b: &[f64]) -> f64 {
    let dot: f64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let norm = |v: &[f64]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
    let (na, nb) = (norm(a), norm(b));
    if na == 0.0 || nb == 0.0 {
        0.0
    } else {
        dot / (na * nb)
    }
}

/// Top `TWIN_LIST_LEN` users by cosine of `vectors` rows (index `me` excluded).
fn top_twins(vectors: &[Vec<f64>], users: &[UserId], me: usize) -> Vec<Twin> {
    let mut twins: Vec<Twin> = (0..vectors.len())
        .filter(|&other| other != me)
        .map(|other| Twin {
            user: users[other],
            score: cosine(&vectors[me], &vectors[other]) as f32,
        })
        .collect();
    twins.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.user.cmp(&b.user)));
    twins.truncate(TWIN_LIST_LEN);
    twins
}

/// Share of `got`'s users that are also in `want`, and the mean score difference of those.
fn compare(got: &[Twin], want: &[Twin]) -> (f64, f64) {
    let want: HashMap<UserId, f32> = want.iter().map(|t| (t.user, t.score)).collect();
    let common: Vec<f64> = got
        .iter()
        .filter_map(|t| want.get(&t.user).map(|w| f64::from((t.score - w).abs())))
        .collect();
    let overlap = common.len() as f64 / got.len().max(1) as f64;
    let diff = common.iter().sum::<f64>() / common.len().max(1) as f64;
    (overlap, diff)
}

fn section_a() {
    println!(
        "A. Fit: sparse matrix + randomized SVD, {RATINGS_PER_USER} ratings/user, k = {SVD_K}"
    );
    println!(
        "    users |  films |  ratings | stored ratings | dense would be |  fit   | right group | saved model"
    );
    for (users, films) in [
        (1000_u64, FILMS),
        (4000, FILMS),
        (20_000, FILMS),
        (100_000, FILMS),
        (100_000, 10_000),
        (100_000, 100_000),
    ] {
        let ratings = synthetic_catalog(users, films, 7);
        let start = Instant::now();
        let model = TasteModel::fit(&ratings);
        let fit = secs(start.elapsed());

        let stored = model.matrix().len();
        // A stored rating is a film index and a rating; the fit adds its residual and index.
        let sparse_mb = stored as f64 * (8.0 + 4.0 + 8.0 + 8.0) / 1e6;
        let dense_mb = users as f64 * model.matrix().films().len() as f64 * 8.0 / 1e6;
        // Twin quality at this size: share of 200 users' lists in their real taste group.
        let index = TwinIndex::from_model(&model);
        let step = (users / 200).max(1) as usize;
        let sample: Vec<UserId> = model
            .matrix()
            .users()
            .iter()
            .copied()
            .step_by(step)
            .collect();
        let right = sample
            .iter()
            .map(|&u| same_group(u, &index.twins(u, |_| false)))
            .sum::<f64>()
            / sample.len() as f64;
        // What the stored model holds: film directions and user vectors (f64, k values each).
        let saved = model.to_saved();
        let saved_mb =
            (saved.films.len() + saved.users.len()) as f64 * model.k() as f64 * 8.0 / 1e6;
        println!(
            "   {users:>6} | {films:>6} | {stored:>8} | {sparse_mb:>11.0} MB | {dense_mb:>11.0} MB | {fit:>5.2} s | {:>9.1}% | {saved_mb:>5.0} MB",
            right * 100.0
        );
    }

    // How close is the randomized SVD to an exact one? Twin lists of 2000 users, both ways.
    let users = 2000_u64;
    let ratings = synthetic(users, 7);
    let model = TasteModel::fit(&ratings);
    let matrix = model.matrix();
    let (n, f) = (matrix.users().len(), matrix.films().len());
    let k = SVD_K.min(n).min(f);
    let start = Instant::now();
    let dense = matrix.residuals(model.baseline()).to_dense();
    let svd = dense.svd(true, false);
    let (u, s) = (svd.u.expect("requested"), svd.singular_values);
    let exact_fit = secs(start.elapsed());
    let mut order: Vec<usize> = (0..s.len()).collect();
    order.sort_by(|&x, &y| s[y].total_cmp(&s[x]));
    order.truncate(k);
    let us = DMatrix::from_fn(n, k, |i, c| u[(i, order[c])] * s[order[c]]);
    let exact_vectors = vectors_before_changes(&us, n, k);
    let (mut overlap, mut diff, mut right_exact, mut right_engine) = (0.0, 0.0, 0.0, 0.0);
    let sample: Vec<usize> = (0..n).step_by(n / 200).collect();
    for &me in &sample {
        let id = matrix.users()[me];
        let exact = top_twins(&exact_vectors, matrix.users(), me);
        let engine = model.twins(id);
        let (o, d) = compare(&engine, &exact);
        overlap += o;
        diff += d;
        right_exact += same_group(id, &exact);
        right_engine += same_group(id, &engine);
    }
    let m = sample.len() as f64;
    println!(
        "   randomized vs exact SVD ({users} users, {} lists): {:.1}% of the top {TWIN_LIST_LEN} the same, mean score difference {:.3}",
        sample.len(),
        100.0 * overlap / m,
        diff / m
    );
    println!(
        "      (same-group users have almost equal scores here, so which 20 are listed is close to a tie-break; \
         on real ratings quality_check compares the same two lists)"
    );
    println!(
        "      share of the list in the user's real taste group: exact {:.1}%, randomized {:.1}%; exact SVD took {exact_fit:.2} s",
        100.0 * right_exact / m,
        100.0 * right_engine / m
    );

    // Every user's list, one after the other: still all pairs (replaced by the twin index).
    println!("   all twin lists, computed for every user:");
    let mut points: Vec<(f64, f64)> = Vec::new();
    for users in [1000_u64, 2000, 4000] {
        let model = TasteModel::fit(&synthetic(users, 7));
        let start = Instant::now();
        for &u in model.matrix().users() {
            std::hint::black_box(model.twins(u));
        }
        let lists = secs(start.elapsed());
        println!("      {users:>5} users: {lists:>6.2} s");
        points.push((users as f64, lists));
    }
    // Growth from the last two sizes, carried on to 100 000 users (an extrapolation).
    let (n1, l1) = points[points.len() - 2];
    let (n2, l2) = points[points.len() - 1];
    let exp = (l2 / l1).ln() / (n2 / n1).ln();
    println!(
        "      grows ~ users^{exp:.1}: extrapolated to 100 000 users ~ {:.0} s",
        l2 * (100_000.0 / n2).powf(exp)
    );
    println!();
}

fn section_b() {
    let users = 1000_u64;
    let ratings = synthetic(users, 11);
    let model = TasteModel::fit(&ratings);
    let matrix = model.matrix();
    println!("B. Fold-in ({users} users, k = {})", model.k());

    // B1: fold-in of every fitted user's unchanged ratings against their fitted vector.
    let mut max_diff: f64 = 0.0;
    for &u in matrix.users() {
        let (Some(fitted), Some(folded)) = (model.taste_vector(u), model.fold_in(u, &ratings[&u]))
        else {
            continue;
        };
        for (a, b) in fitted.values.iter().zip(&folded.values) {
            max_diff = max_diff.max((a - b).abs());
        }
    }
    println!(
        "   B1 exactness: max |fold-in - fitted vector| = {max_diff:.1e} over {} users",
        matrix.users().len()
    );

    // B2: 50 users log 3 new ratings each between two full refits.
    let mut rng = Lcg(99);
    let changed: Vec<u64> = (0..50).map(|i| i * (users / 50)).collect();
    let mut new_ratings = ratings.clone();
    for &c in &changed {
        let group = c % GROUPS;
        let row = new_ratings.get_mut(&user(c)).expect("generated");
        let mut added = 0;
        while added < 3 {
            let film = rng.below(FILMS);
            let id = FilmId(film as i64 + 1);
            if matrix.film_index(id).is_some() && !row.contains_key(&id) {
                row.insert(id, stars(&mut rng, group, film));
                added += 1;
            }
        }
    }

    let start = Instant::now();
    let folded: Vec<_> = changed
        .iter()
        .map(|&c| {
            model
                .fold_in(user(c), &new_ratings[&user(c)])
                .expect("enough ratings")
        })
        .collect();
    let fold_time = secs(start.elapsed()) / changed.len() as f64;

    let start = Instant::now();
    let refit = TasteModel::fit(&new_ratings);
    let refit_time = secs(start.elapsed());

    let (mut fold_overlap, mut fold_diff, mut stale_overlap, mut stale_diff) = (0.0, 0.0, 0.0, 0.0);
    let (mut fold_right, mut stale_right, mut refit_right) = (0.0, 0.0, 0.0);
    for (&c, me) in changed.iter().zip(&folded) {
        assert!(new_ratings[&user(c)].len() >= MIN_RATINGS);
        let want = refit.twins(user(c));
        let fold = model.twins_of(me);
        let stale = model.twins(user(c));
        let (o, d) = compare(&fold, &want);
        fold_overlap += o;
        fold_diff += d;
        let (o, d) = compare(&stale, &want);
        stale_overlap += o;
        stale_diff += d;
        fold_right += same_group(user(c), &fold);
        stale_right += same_group(user(c), &stale);
        refit_right += same_group(user(c), &want);
    }
    let m = changed.len() as f64;
    println!(
        "   B2 share of the list in the user's real taste group: refit {:.1}%, fold-in {:.1}%, no update {:.1}%",
        100.0 * refit_right / m,
        100.0 * fold_right / m,
        100.0 * stale_right / m
    );
    println!(
        "   B2 after 3 new ratings each (50 users), compared with a full refit (the reference):"
    );
    println!(
        "      fold-in (old model):   {:>5.1}% of the top {TWIN_LIST_LEN} the same, mean score difference {:.3}",
        100.0 * fold_overlap / m,
        fold_diff / m
    );
    println!(
        "      no update (old list):  {:>5.1}% of the top {TWIN_LIST_LEN} the same, mean score difference {:.3}",
        100.0 * stale_overlap / m,
        stale_diff / m
    );
    println!(
        "   time: fold-in {:.1} µs per user, full refit {refit_time:.2} s",
        fold_time * 1e6
    );

    // B3: 50 new users who were not in the fit rate 15 films each. Without fold-in they have no
    // list until the next refit; with fold-in they get one at once.
    let mut rng = Lcg(123);
    let newcomers: Vec<u64> = (users..users + 50).collect();
    let mut all_ratings = ratings.clone();
    for &c in &newcomers {
        all_ratings.insert(user(c), rate_user(&mut rng, c, 15));
    }
    let refit_b3 = TasteModel::fit(&all_ratings);
    let (mut fold_right, mut refit_right, mut overlap) = (0.0, 0.0, 0.0);
    for &c in &newcomers {
        let me = model
            .fold_in(user(c), &all_ratings[&user(c)])
            .expect("15 ratings");
        let fold = model.twins_of(&me);
        let want: Vec<Twin> = refit_b3
            .twins(user(c))
            .into_iter()
            .filter(|t| t.user.0.as_u128() <= u128::from(users))
            .collect();
        fold_right += same_group(user(c), &fold);
        refit_right += same_group(user(c), &want);
        overlap += compare(&fold, &want).0;
    }
    let m = newcomers.len() as f64;
    println!(
        "   B3 50 new users (15 ratings, not in the fit): share in their real taste group: \
         refit {:.1}%, fold-in {:.1}%, no update: no list until the next refit",
        100.0 * refit_right / m,
        100.0 * fold_right / m
    );
    println!(
        "      fold-in and refit lists (refit list without the other new users): {:.1}% of the top {TWIN_LIST_LEN} the same",
        100.0 * overlap / m
    );
    println!();
}

fn section_c() {
    println!("C. Twin list at request time on TwinIndex, top {TWIN_LIST_LEN}, 100 lists each");
    println!("       users | build  | memory | list mean | list p95 | 1000 skipped | upsert");
    let k = SVD_K;
    for n in [100_000_u64, 1_000_000] {
        let mut rng = Lcg(5);
        let vector = |u: u64, rng: &mut Lcg| TasteVector {
            user: user(u),
            rating_count: MIN_RATINGS + rng.below(200) as usize,
            values: (0..k).map(|_| f64::from(rng.unit() - 0.5)).collect(),
        };
        let started = Instant::now();
        let mut index = TwinIndex::new(k);
        for u in 0..n {
            index.upsert(&vector(u, &mut rng));
        }
        let build = started.elapsed();

        let blocked: std::collections::HashSet<UserId> =
            (0..1000).map(|i| user((i * 977) % n)).collect();
        let (mut plain, mut skipping) = (Vec::new(), Vec::new());
        for q in 0..100 {
            let me = user((q * 7919) % n);
            let started = Instant::now();
            std::hint::black_box(index.twins(me, |_| false));
            plain.push(started.elapsed());
            let started = Instant::now();
            std::hint::black_box(index.twins(me, |u| blocked.contains(&u)));
            skipping.push(started.elapsed());
        }
        let changed: Vec<TasteVector> = (0..100).map(|q| vector((q * 131) % n, &mut rng)).collect();
        let started = Instant::now();
        for v in &changed {
            index.upsert(v);
        }
        let upsert = started.elapsed() / 100;

        plain.sort();
        let mean = |t: &[Duration]| t.iter().map(|d| secs(*d)).sum::<f64>() / t.len() as f64;
        println!(
            "   {n:>9} | {:>4.2} s | {:>3.0} MB | {:>6.1} ms | {:>5.1} ms | {:>9.1} ms | {:>3.1} µs",
            secs(build),
            index.memory_bytes() as f64 / 1e6,
            mean(&plain) * 1e3,
            secs(plain[94]) * 1e3,
            mean(&skipping) * 1e3,
            secs(upsert) * 1e6,
        );
    }
    println!();
}

fn section_e() {
    println!("E. Every film predicted for one user from the stored model, 100 users each");
    println!("     users |  films | factors | predict all mean | p95     | one prediction");
    for (users, films) in [(10_000_u64, 1000_u64), (10_000, 10_000)] {
        let all = synthetic_catalog(users, films, 17);
        let saved = TasteModel::fit(&all).to_saved();
        let space = FilmSpace::from_saved(&saved);
        let ids: Vec<FilmId> = space.films().iter().map(|&(film, _)| film).collect();
        let mut times = Vec::new();
        for q in 0..100 {
            let ratings = &all[&user((q * 97) % users)];
            let started = Instant::now();
            let predictor = space.predictor(ratings);
            for &film in &ids {
                std::hint::black_box(predictor.predict(film));
            }
            times.push(started.elapsed());
        }
        let (mean, p95) = mean_p95(&mut times);
        println!(
            "   {users:>7} | {:>6} | {:>4.1} MB | {mean:>13.1} ms | {p95:>4.1} ms | {:>5.2} µs",
            ids.len(),
            (saved.k() * ids.len() * 8) as f64 / 1e6,
            mean * 1e3 / ids.len() as f64,
        );
    }
    println!();
}

fn section_f() {
    println!("F. \"Also liked\" lists of every film, counted as at a refit");
    println!("      users |  films | count time | lists | entries | memory");
    for (users, films) in [(10_000_u64, 1000_u64), (100_000, 1000), (100_000, 10_000)] {
        let all = synthetic_catalog(users, films, 23);
        let started = Instant::now();
        let lists = recommend::also_liked(&all, ALSO_LIKED_LEN);
        let took = started.elapsed();
        let entries: usize = lists.values().map(Vec::len).sum();
        println!(
            "   {users:>8} | {films:>6} | {:>8.2} s | {:>5} | {entries:>7} | {:>4.2} MB",
            secs(took),
            lists.len(),
            (entries * std::mem::size_of::<(FilmId, u32)>()) as f64 / 1e6,
        );
    }
    println!();
}

/// Ratings the measurement changes while the service runs.
struct LiveRatings(std::sync::Mutex<HashMap<UserId, Ratings>>);

#[async_trait]
impl RatingsSource for LiveRatings {
    async fn all_ratings(&self) -> Result<HashMap<UserId, Ratings>, AppError> {
        Ok(self.0.lock().unwrap().clone())
    }

    async fn ratings_of(&self, users: &[UserId]) -> Result<HashMap<UserId, Ratings>, AppError> {
        let all = self.0.lock().unwrap();
        Ok(users
            .iter()
            .filter_map(|u| Some((*u, all.get(u)?.clone())))
            .collect())
    }
}

/// Mean and p95 of `times`, in ms.
fn mean_p95(times: &mut [Duration]) -> (f64, f64) {
    times.sort();
    let mean = times.iter().map(|d| secs(*d)).sum::<f64>() / times.len() as f64;
    let p95 = secs(times[times.len() * 95 / 100]);
    (mean * 1e3, p95 * 1e3)
}

type Outcome = Result<(), Box<dyn std::error::Error>>;

/// A migrated temporary database, dropped by [`TempDb::drop_now`].
struct TempDb {
    admin: sqlx::PgConnection,
    name: String,
    pool: sqlx::PgPool,
}

impl TempDb {
    /// `None` without `DATABASE_URL`.
    async fn create(section: &str) -> Result<Option<Self>, Box<dyn std::error::Error>> {
        let Ok(url) = std::env::var("DATABASE_URL") else {
            println!("{section}. skipped: DATABASE_URL is not set");
            return Ok(None);
        };
        let name = format!(
            "scale_check_{}_{}",
            section.to_lowercase(),
            std::process::id()
        );
        let mut admin = sqlx::PgConnection::connect(&url).await?;
        // `name` is built from constants and the process id only.
        sqlx::query(sqlx::AssertSqlSafe(format!("CREATE DATABASE {name}")))
            .execute(&mut admin)
            .await?;
        let options = url.parse::<PgConnectOptions>()?.database(&name);
        let pool = PgPoolOptions::new()
            .max_connections(8)
            .connect_with(options)
            .await?;
        let migrations =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../db/migrations");
        sqlx::migrate::Migrator::new(migrations)
            .await?
            .run(&pool)
            .await?;
        Ok(Some(Self { admin, name, pool }))
    }

    async fn drop_now(mut self) -> Outcome {
        self.pool.close().await;
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "DROP DATABASE {} WITH (FORCE)",
            self.name
        )))
        .execute(&mut self.admin)
        .await?;
        Ok(())
    }
}

async fn section_d() -> Outcome {
    let Some(temp) = TempDb::create("D").await? else {
        return Ok(());
    };
    let result = section_d_in(&temp.pool).await;
    temp.drop_now().await?;
    result
}

async fn section_d_in(db: &sqlx::PgPool) -> Outcome {
    let users = 100_000_u64;
    println!("D. The real service and job, {users} users, 1000 films (temporary database)");
    let source = Arc::new(LiveRatings(std::sync::Mutex::new(synthetic(users, 7))));
    let service = RecommenderService::new(db.clone(), EventBus::default(), source.clone());

    let started = Instant::now();
    let listed = service.recompute_twins().await?;
    println!(
        "   first run (fit, save, index): {:.1} s, {listed} users listed",
        secs(started.elapsed())
    );

    // 200 users rate 3 new films each; every rating is folded in when its event arrives (D7).
    let mut rng = Lcg(11);
    let mut events = Vec::new();
    for q in 0..200 {
        let u = (q * 499) % users;
        let mut mine = source.0.lock().unwrap()[&user(u)].clone();
        for film in rate_user(&mut rng, u, 3) {
            mine.insert(film.0, film.1);
        }
        source.0.lock().unwrap().insert(user(u), mine);
        let event = DomainEvent::RatingLogged {
            user: user(u),
            film: FilmId(1),
        };
        let started = Instant::now();
        service.handle_event(&event).await?;
        events.push(started.elapsed());
    }
    let (mean, p95) = mean_p95(&mut events);
    println!(
        "   a rating folded in at once (mark, read, fold-in, store, index): {mean:.2} ms (p95 {p95:.2} ms)"
    );

    let mut lists = Vec::new();
    for q in 0..200 {
        let actor = Actor {
            id: user((q * 7919) % users),
            role: Role::User,
            session: SessionId(Uuid::now_v7()),
        };
        let started = Instant::now();
        std::hint::black_box(service.twins(&actor).await?);
        lists.push(started.elapsed());
    }
    let (mean, p95) = mean_p95(&mut lists);
    println!("   twin list of one user (service.twins): {mean:.2} ms (p95 {p95:.2} ms)");

    let started = Instant::now();
    let folded = service.recompute_twins().await?;
    println!(
        "   job run without a refit ({folded} marked users folded in again): {:.2} s",
        secs(started.elapsed())
    );

    sqlx::query("UPDATE recommender.models SET fitted_at = now() - interval '2 hours'")
        .execute(db)
        .await?;
    let event = DomainEvent::RatingLogged {
        user: user(1),
        film: FilmId(1),
    };
    service.handle_event(&event).await?;
    let started = Instant::now();
    service.recompute_twins().await?;
    println!(
        "   job run with a refit (hourly, D6): {:.1} s",
        secs(started.elapsed())
    );

    let restarted = RecommenderService::new(db.clone(), EventBus::default(), source);
    let actor = Actor {
        id: user(1),
        role: Role::User,
        session: SessionId(Uuid::now_v7()),
    };
    let started = Instant::now();
    restarted.twins(&actor).await?;
    println!(
        "   after a restart, first twin list (loads the stored model): {:.2} s",
        secs(started.elapsed())
    );
    Ok(())
}

/// Popular films for the fallback: the first 100 film ids.
struct FirstFilms;

#[async_trait]
impl recommender::PopularFilms for FirstFilms {
    async fn popular(&self, limit: u32) -> Result<Vec<FilmId>, AppError> {
        Ok((1..=i64::from(limit.min(100))).map(FilmId).collect())
    }
}

async fn section_g() -> Outcome {
    let Some(temp) = TempDb::create("G").await? else {
        return Ok(());
    };
    let result = section_g_in(&temp.pool).await;
    temp.drop_now().await?;
    result
}

/// NFR-14: each answer under 1 s with its reads; target 300 ms for the computation.
async fn section_g_in(db: &sqlx::PgPool) -> Outcome {
    let (users, films) = (100_000_u64, 10_000_u64);
    println!(
        "G. Recommendations from the real service, {users} users, {films} films (temporary database)"
    );
    let source = Arc::new(LiveRatings(std::sync::Mutex::new(synthetic_catalog(
        users, films, 29,
    ))));
    let service = RecommenderService::new(db.clone(), EventBus::default(), source)
        .with_popular(Arc::new(FirstFilms));
    let started = Instant::now();
    service.recompute_twins().await?;
    println!(
        "   first run (fit, also-liked lists, save, index): {:.1} s",
        secs(started.elapsed())
    );

    let actor = |n: u64| Actor {
        id: user(n % users),
        role: Role::User,
        session: SessionId(Uuid::now_v7()),
    };
    let rounds = 100_u64;
    let mut for_you = Vec::new();
    for q in 0..rounds {
        let started = Instant::now();
        let list = service.for_you(&actor(q * 7919)).await?;
        for_you.push(started.elapsed());
        assert_eq!(list.source, recommender::RecommendationSource::Personal);
    }

    let mut suggestions = Vec::new();
    let mut scores = Vec::new();
    for q in 0..rounds {
        let group: Vec<UserId> = (0..10)
            .map(|i| user((q * 1009 + i * 104_729) % users))
            .collect();
        let started = Instant::now();
        let list = service.group_suggestions(&group, &[], 10).await?;
        suggestions.push(started.elapsed());
        assert_eq!(list.source, recommender::RecommendationSource::Personal);
        let started = Instant::now();
        std::hint::black_box(service.group_scores(&group, &list.films).await?);
        scores.push(started.elapsed());
    }

    let mut also = Vec::new();
    for q in 0..rounds {
        let started = Instant::now();
        std::hint::black_box(
            service
                .also_liked(FilmId((q * 97 % films) as i64 + 1))
                .await?,
        );
        also.push(started.elapsed());
    }

    println!("   request                              | mean      | p95");
    for (name, times) in [
        ("\"For you\" (for_you)", &mut for_you),
        ("group of 10, suggestions (10 films)", &mut suggestions),
        ("group of 10, scores of 10 films", &mut scores),
        ("\"also liked\" of one film", &mut also),
    ] {
        let (mean, p95) = mean_p95(times);
        println!("   {name:<36} | {mean:>6.2} ms | {p95:>6.2} ms");
    }
    println!();
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Sections named on the command line (`-- B E`), or all of them.
    let chosen: Vec<String> = std::env::args().skip(1).map(|a| a.to_uppercase()).collect();
    let run = |section: &str| chosen.is_empty() || chosen.iter().any(|c| c == section);
    if run("A") {
        section_a();
    }
    if run("B") {
        section_b();
    }
    if run("C") {
        section_c();
    }
    if run("E") {
        section_e();
    }
    if run("F") {
        section_f();
    }
    if run("D") {
        section_d().await?;
    }
    if run("G") {
        section_g().await?;
    }
    Ok(())
}
