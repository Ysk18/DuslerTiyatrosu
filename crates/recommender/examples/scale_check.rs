//! Scale check of the taste-matching engine. Measurement only: it changes no engine code and
//! writes only to temporary tables.
//!
//!     cargo run --release -p recommender --example scale_check
//!
//! Synthetic, repeatable data: users in 8 taste groups, 1000 films, 40 ratings per user.
//!
//! - A: the fit (sparse matrix, randomized SVD) at growing user and film counts; how close its
//!   twin lists are to those of an exact SVD; and the time to compute every twin list.
//! - B: fold-in. B1 checks that `A·V_k` equals `U_k·S_k` (the twin vectors). B2 gives 50 users
//!   3 new ratings each and compares their twin lists from fold-in (old `V_k`) with a full refit.
//! - C: twin list at request time: cosine against every user's vector in memory, top 20.
//! - D: job writes: stored twin lists (today) against one vector per user. Needs `DATABASE_URL`.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use kernel::{FilmId, UserId};
use nalgebra::DMatrix;
use recommender::Ratings;
use recommender::baseline::Baseline;
use recommender::matrix::RatingMatrix;
use recommender::taste::{TasteModel, Twin};
use recommender::thresholds::{MIN_RATINGS, SVD_K, TWIN_LIST_LEN};
use sqlx::Connection;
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
    println!("    users |  films |  ratings | stored ratings | dense would be |  fit");
    for (users, films) in [
        (1000_u64, FILMS),
        (4000, FILMS),
        (20_000, FILMS),
        (100_000, FILMS),
        (100_000, 10_000),
    ] {
        let ratings = synthetic_catalog(users, films, 7);
        let start = Instant::now();
        let model = TasteModel::fit(&ratings);
        let fit = secs(start.elapsed());

        let stored = model.matrix().len();
        // A stored rating is a film index and a rating; the fit adds its residual and index.
        let sparse_mb = stored as f64 * (8.0 + 4.0 + 8.0 + 8.0) / 1e6;
        let dense_mb = users as f64 * model.matrix().films().len() as f64 * 8.0 / 1e6;
        println!(
            "   {users:>6} | {films:>6} | {stored:>8} | {sparse_mb:>11.0} MB | {dense_mb:>11.0} MB | {fit:>5.2} s"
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
    let matrix = RatingMatrix::new(&ratings);
    let (n, f) = (matrix.users().len(), matrix.films().len());
    let k = SVD_K.min(n).min(f);

    // The same decomposition as `TasteModel::fit_with_k`.
    let normalized = matrix.normalized(&Baseline::fit(&matrix));
    let a = DMatrix::from_fn(n, f, |i, j| normalized[i][j]);
    let svd = a.clone().svd(true, true);
    let (u, v_t, s) = (
        svd.u.expect("requested"),
        svd.v_t.expect("requested"),
        svd.singular_values,
    );
    let mut order: Vec<usize> = (0..s.len()).collect();
    order.sort_by(|&x, &y| s[y].total_cmp(&s[x]));
    order.truncate(k);
    let v_k = DMatrix::from_fn(f, k, |j, c| v_t[(order[c], j)]);
    let us = DMatrix::from_fn(n, k, |i, c| u[(i, order[c])] * s[order[c]]);

    println!("B. Fold-in ({users} users, k = {k})");
    let folded = &a * &v_k;
    let max_diff = (&folded - &us).abs().max();
    println!(
        "   B1 exactness: max |A·V_k - U_k·S_k| = {max_diff:.1e} (fold-in of a fitted user = its twin vector)"
    );

    // 50 users log 3 new ratings each between two full refits.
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

    // Fold-in: the user's new normalized row times the old V_k.
    let fold = |r: &Ratings| -> Vec<f64> {
        let mean = r.values().map(|&x| f64::from(x)).sum::<f64>() / r.len() as f64;
        let mut taste = vec![0.0; k];
        for (film, &rating) in r {
            if let Some(j) = matrix.film_index(*film) {
                let d = f64::from(rating) - mean;
                for (c, t) in taste.iter_mut().enumerate() {
                    *t += d * v_k[(j, c)];
                }
            }
        }
        taste
    };

    let mut vectors = vectors_before_changes(&us, n, k);
    let start = Instant::now();
    for &c in &changed {
        let index = matrix.user_index(user(c)).expect("generated");
        vectors[index] = fold(&new_ratings[&user(c)]);
    }
    let fold_time = secs(start.elapsed()) / changed.len() as f64;

    let old_model = TasteModel::fit(&ratings);
    let start = Instant::now();
    let refit = TasteModel::fit(&new_ratings);
    let refit_time = secs(start.elapsed());

    let (mut fold_overlap, mut fold_diff, mut stale_overlap, mut stale_diff) = (0.0, 0.0, 0.0, 0.0);
    let (mut fold_right, mut stale_right, mut refit_right) = (0.0, 0.0, 0.0);
    for &c in &changed {
        let me = matrix.user_index(user(c)).expect("generated");
        assert!(new_ratings[&user(c)].len() >= MIN_RATINGS);
        let want = refit.twins(user(c));
        let folded = top_twins(&vectors, matrix.users(), me);
        let stale = old_model.twins(user(c));
        let (o, d) = compare(&folded, &want);
        fold_overlap += o;
        fold_diff += d;
        let (o, d) = compare(&stale, &want);
        stale_overlap += o;
        stale_diff += d;
        fold_right += same_group(user(c), &folded);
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
        "      fold-in (old V_k):     {:>5.1}% of the top {TWIN_LIST_LEN} the same, mean score difference {:.3}",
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
    let mut vectors_b3 = vectors_before_changes(&us, n, k);
    let mut ids_b3 = matrix.users().to_vec();
    for &c in &newcomers {
        let row = rate_user(&mut rng, c, 15);
        vectors_b3.push(fold(&row));
        ids_b3.push(user(c));
        all_ratings.insert(user(c), row);
    }
    let refit_b3 = TasteModel::fit(&all_ratings);
    let (mut fold_right, mut refit_right, mut overlap) = (0.0, 0.0, 0.0);
    for (offset, &c) in newcomers.iter().enumerate() {
        let folded = top_twins(&vectors_b3, &ids_b3, n + offset);
        let want = refit_b3.twins(user(c));
        fold_right += same_group(user(c), &folded);
        refit_right += same_group(user(c), &want);
        overlap += compare(&folded, &want).0;
    }
    let m = newcomers.len() as f64;
    println!(
        "   B3 50 new users (15 ratings, not in the fit): share in their real taste group: \
         refit {:.1}%, fold-in {:.1}%, no update: no list until the next refit",
        100.0 * refit_right / m,
        100.0 * fold_right / m
    );
    println!(
        "      fold-in and refit lists: {:.1}% of the top {TWIN_LIST_LEN} the same",
        100.0 * overlap / m
    );
    println!();
}

fn section_c() {
    println!(
        "C. Twin list at request time: cosine against every user's vector in memory, top {TWIN_LIST_LEN}"
    );
    println!("       users | memory  |  mean   |  p95");
    let k = SVD_K;
    for n in [100_000_usize, 1_000_000] {
        let mut rng = Lcg(5);
        let mut data: Vec<f32> = (0..n * k).map(|_| rng.unit() - 0.5).collect();
        for row in data.chunks_mut(k) {
            let norm = row.iter().map(|x| x * x).sum::<f32>().sqrt();
            for x in row.iter_mut() {
                *x /= norm;
            }
        }

        let mut times = Vec::new();
        for q in 0..100 {
            let me = (q * 7919) % n;
            let start = Instant::now();
            let query = &data[me * k..(me + 1) * k];
            let mut scored: Vec<(f32, u32)> = data
                .chunks(k)
                .enumerate()
                .filter(|&(i, _)| i != me)
                .map(|(i, row)| (row.iter().zip(query).map(|(a, b)| a * b).sum(), i as u32))
                .collect();
            scored.select_nth_unstable_by(TWIN_LIST_LEN, |a, b| b.0.total_cmp(&a.0));
            scored.truncate(TWIN_LIST_LEN);
            scored.sort_by(|a, b| b.0.total_cmp(&a.0));
            std::hint::black_box(&scored);
            times.push(start.elapsed());
        }
        times.sort();
        let mean = times.iter().map(|d| secs(*d)).sum::<f64>() / times.len() as f64;
        let p95 = secs(times[94]);
        let mb = (n * k * 4) as f64 / 1e6;
        println!(
            "   {n:>9} | {mb:>4.0} MB | {:>5.1} ms | {:>5.1} ms",
            mean * 1e3,
            p95 * 1e3
        );
    }
    println!();
}

async fn section_d() -> Result<(), sqlx::Error> {
    let Ok(url) = std::env::var("DATABASE_URL") else {
        println!("D. skipped: DATABASE_URL is not set");
        return Ok(());
    };
    println!("D. Job writes (temporary tables, dropped when the connection closes)");
    let mut conn = sqlx::PgConnection::connect(&url).await?;
    sqlx::query(
        "CREATE TEMP TABLE scale_lists (
             user_id uuid NOT NULL, twin_id uuid NOT NULL, score real NOT NULL,
             PRIMARY KEY (user_id, twin_id))",
    )
    .execute(&mut conn)
    .await?;
    sqlx::query("CREATE INDEX ON scale_lists (user_id, score DESC)")
        .execute(&mut conn)
        .await?;
    sqlx::query("CREATE TEMP TABLE scale_vectors (user_id uuid PRIMARY KEY, taste bytea NOT NULL)")
        .execute(&mut conn)
        .await?;
    let id = |n: u64| Uuid::from_u128(u128::from(n) + 1);
    let lists = TWIN_LIST_LEN as u64;

    // 1. Today's job: per user one transaction, delete, then one insert per twin.
    let sample = 1000_u64;
    let start = Instant::now();
    for u in 0..sample {
        let mut tx = conn.begin().await?;
        sqlx::query("DELETE FROM scale_lists WHERE user_id = $1")
            .bind(id(u))
            .execute(&mut *tx)
            .await?;
        for t in 0..lists {
            sqlx::query("INSERT INTO scale_lists VALUES ($1, $2, $3)")
                .bind(id(u))
                .bind(id(1_000_000 + t))
                .bind(0.5_f32)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
    }
    let per_user = secs(start.elapsed()) / sample as f64;
    println!(
        "   today's job ({sample} users measured): {:.2} ms per user -> ~{:.0} s for 100 000 users",
        per_user * 1e3,
        per_user * 100_000.0
    );

    // 2. Twin lists of 100 000 users in bulk (2 000 000 rows), one transaction.
    sqlx::query("TRUNCATE scale_lists")
        .execute(&mut conn)
        .await?;
    let users = 100_000_u64;
    let start = Instant::now();
    let mut tx = conn.begin().await?;
    for chunk in (0..users).collect::<Vec<_>>().chunks(10_000) {
        let mut user_ids = Vec::new();
        let mut twin_ids = Vec::new();
        let mut scores = Vec::new();
        for &u in chunk {
            for t in 0..lists {
                user_ids.push(id(u));
                twin_ids.push(id((u + 1 + t) % users));
                scores.push(0.5_f32);
            }
        }
        sqlx::query(
            "INSERT INTO scale_lists SELECT * FROM UNNEST($1::uuid[], $2::uuid[], $3::real[])",
        )
        .bind(&user_ids)
        .bind(&twin_ids)
        .bind(&scores)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    println!(
        "   twin lists in bulk: {} rows in {:.1} s",
        users * lists,
        secs(start.elapsed())
    );

    // 3. One vector (k = 20 floats) per user, in bulk, one transaction.
    let start = Instant::now();
    let user_ids: Vec<Uuid> = (0..users).map(id).collect();
    let vectors: Vec<Vec<u8>> = (0..users)
        .map(|u| {
            (0..SVD_K)
                .flat_map(|c| ((u as f32) * 0.001 + c as f32).to_le_bytes())
                .collect()
        })
        .collect();
    let mut tx = conn.begin().await?;
    sqlx::query("INSERT INTO scale_vectors SELECT * FROM UNNEST($1::uuid[], $2::bytea[])")
        .bind(&user_ids)
        .bind(&vectors)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    println!(
        "   one vector per user in bulk: {users} rows in {:.1} s",
        secs(start.elapsed())
    );
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    section_a();
    section_b();
    section_c();
    section_d().await?;
    Ok(())
}
