//! The stored taste model: `recommender.models`, `film_vectors` and `user_vectors` (plan part 5).
//!
//! Only the latest model is kept. Saving replaces the model with all its film and user vectors in
//! one transaction; after that, a user's vector is changed one at a time (fold-in). A fold-in
//! computed against an older model is refused, because its vector would not fit the new film
//! directions. Saving takes an exclusive advisory lock and a single write takes a shared one, so
//! a write either lands before a save (and is replaced by it) or sees the new version and is
//! refused.
//!
//! Numbers are written as text with Rust's shortest exact form and read back as `float8`, so a
//! loaded model is bit for bit the saved one.

use std::fmt::Write as _;

use kernel::{FilmId, UserId};
use sqlx::{PgConnection, PgPool};

use crate::recommend::AlsoLiked;
use crate::taste::{SavedFilm, SavedModel, TasteVector};

/// Version of a stored model; a newer save gets a higher one.
pub(crate) type ModelVersion = i64;

/// Rows sent to `COPY` in one message.
const COPY_BATCH_BYTES: usize = 1 << 20;

/// Saves `model` as the new current model and drops the previous one. Returns its version.
pub(crate) async fn save_model(db: &PgPool, model: &SavedModel) -> sqlx::Result<ModelVersion> {
    let mut tx = db.begin().await?;
    lock_model(&mut tx, true).await?;
    let (version,): (ModelVersion,) = sqlx::query_as(
        "INSERT INTO recommender.models (mean, user_bias_shrink, singular_values, ratings_at_fit)
         VALUES ($1, $2, $3, $4) RETURNING version",
    )
    .bind(model.mean)
    .bind(model.user_bias_shrink)
    .bind(&model.singular_values)
    .bind(i64::try_from(model.rating_count).unwrap_or(i64::MAX))
    .fetch_one(&mut *tx)
    .await?;
    // Older models go, and their vectors with them (ON DELETE CASCADE).
    sqlx::query("DELETE FROM recommender.models WHERE version <> $1")
        .bind(version)
        .execute(&mut *tx)
        .await?;

    copy_rows(
        &mut tx,
        "COPY recommender.film_vectors (model_version, position, film_id, bias, raters, direction)
         FROM STDIN",
        model.films.iter().enumerate(),
        |line, (position, film)| {
            let _ = write!(
                line,
                "{version}\t{position}\t{}\t{}\t{}\t",
                film.film.0, film.bias, film.raters
            );
            push_array(line, &film.direction);
        },
    )
    .await?;
    copy_rows(
        &mut tx,
        "COPY recommender.user_vectors (user_id, model_version, rating_count, vector) FROM STDIN",
        model.users.iter(),
        |line, user| {
            let _ = write!(line, "{}\t{version}\t{}\t", user.user.0, user.rating_count);
            push_array(line, &user.values);
        },
    )
    .await?;
    // Collected first: a borrowing iterator held across the `COPY` awaits makes the future not
    // `Send` (spawned jobs need it).
    let also_liked: Vec<(i64, usize, i64, u32)> = model
        .also_liked
        .iter()
        .flat_map(|(film, list)| {
            list.iter()
                .enumerate()
                .map(|(rank, &(other, likers))| (film.0, rank, other.0, likers))
        })
        .collect();
    copy_rows(
        &mut tx,
        "COPY recommender.also_liked (model_version, film_id, rank, other_film_id, likers)
         FROM STDIN",
        also_liked.into_iter(),
        |line, (film, rank, other, likers)| {
            let _ = write!(line, "{version}	{film}	{rank}	{other}	{likers}");
        },
    )
    .await?;
    tx.commit().await?;
    Ok(version)
}

/// The current model and its version; `None` before the first save. Users are ordered by id.
pub(crate) async fn load_model(db: &PgPool) -> sqlx::Result<Option<(ModelVersion, SavedModel)>> {
    let mut tx = db.begin().await?;
    lock_model(&mut tx, false).await?;
    let Some((version, mean, user_bias_shrink, singular_values, ratings_at_fit)) =
        sqlx::query_as::<_, (ModelVersion, f64, f64, Vec<f64>, i64)>(
            "SELECT version, mean, user_bias_shrink, singular_values, ratings_at_fit
             FROM recommender.models ORDER BY version DESC LIMIT 1",
        )
        .fetch_optional(&mut *tx)
        .await?
    else {
        return Ok(None);
    };

    let films: Vec<(i64, f64, i32, Vec<f64>)> = sqlx::query_as(
        "SELECT film_id, bias, raters, direction FROM recommender.film_vectors
         WHERE model_version = $1 ORDER BY position",
    )
    .bind(version)
    .fetch_all(&mut *tx)
    .await?;
    let users: Vec<(UserId, i32, Vec<f64>)> = sqlx::query_as(
        "SELECT user_id, rating_count, vector FROM recommender.user_vectors
         WHERE model_version = $1 ORDER BY user_id",
    )
    .bind(version)
    .fetch_all(&mut *tx)
    .await?;
    let also_liked: Vec<(i64, i64, i32)> = sqlx::query_as(
        "SELECT film_id, other_film_id, likers FROM recommender.also_liked
         WHERE model_version = $1 ORDER BY film_id, rank",
    )
    .bind(version)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;

    let mut lists = AlsoLiked::new();
    for (film, other, likers) in also_liked {
        lists
            .entry(FilmId(film))
            .or_default()
            .push((FilmId(other), u32::try_from(likers).unwrap_or(0)));
    }

    Ok(Some((
        version,
        SavedModel {
            mean,
            user_bias_shrink,
            singular_values,
            rating_count: usize::try_from(ratings_at_fit).unwrap_or(0),
            films: films
                .into_iter()
                .map(|(film, bias, raters, direction)| SavedFilm {
                    film: FilmId(film),
                    bias,
                    direction,
                    raters: u32::try_from(raters).unwrap_or(0),
                })
                .collect(),
            users: users
                .into_iter()
                .map(|(user, rating_count, values)| TasteVector {
                    user,
                    rating_count: usize::try_from(rating_count).unwrap_or(0),
                    values,
                })
                .collect(),
            also_liked: lists,
        },
    )))
}

/// Stores `vector` (a fold-in against model `version`) as its user's taste vector. `false`, and
/// nothing written, when `version` is no longer the current model.
pub(crate) async fn upsert_user_vector(
    db: &PgPool,
    version: ModelVersion,
    vector: &TasteVector,
) -> sqlx::Result<bool> {
    let mut tx = db.begin().await?;
    lock_model(&mut tx, false).await?;
    let written = sqlx::query(
        "INSERT INTO recommender.user_vectors (user_id, model_version, rating_count, vector)
         SELECT $1, $2, $3, $4
         WHERE EXISTS (SELECT 1 FROM recommender.models WHERE version = $2)
         ON CONFLICT (user_id) DO UPDATE
         SET model_version = EXCLUDED.model_version, rating_count = EXCLUDED.rating_count,
             vector = EXCLUDED.vector, updated_at = now()",
    )
    .bind(vector.user)
    .bind(version)
    .bind(i32::try_from(vector.rating_count).unwrap_or(i32::MAX))
    .bind(&vector.values)
    .execute(&mut *tx)
    .await?
    .rows_affected()
        == 1;
    tx.commit().await?;
    Ok(written)
}

/// Deletes the taste vector of `user` (they fell under `MIN_RATINGS`), if there is one. `false`,
/// and nothing deleted, when `version` is no longer the current model.
pub(crate) async fn remove_user_vector(
    db: &PgPool,
    version: ModelVersion,
    user: UserId,
) -> sqlx::Result<bool> {
    let mut tx = db.begin().await?;
    lock_model(&mut tx, false).await?;
    let current: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM recommender.models WHERE version = $1)")
            .bind(version)
            .fetch_one(&mut *tx)
            .await?;
    if current {
        sqlx::query("DELETE FROM recommender.user_vectors WHERE user_id = $1")
            .bind(user)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(current)
}

/// Records that ratings changed after model `version` was fitted (no-op for an older version).
pub(crate) async fn note_ratings_changed(db: &PgPool, version: ModelVersion) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE recommender.models SET changed_since_fit = true
         WHERE version = $1 AND NOT changed_since_fit",
    )
    .bind(version)
    .execute(db)
    .await?;
    Ok(())
}

/// Whether model `version` should be refitted (D6): ratings changed since its fit and it is at
/// least `every` old. `false` for an unknown version.
pub(crate) async fn refit_due(
    db: &PgPool,
    version: ModelVersion,
    every: std::time::Duration,
) -> sqlx::Result<bool> {
    let due: Option<bool> = sqlx::query_scalar(
        "SELECT changed_since_fit AND fitted_at <= now() - make_interval(secs => $2)
         FROM recommender.models WHERE version = $1",
    )
    .bind(version)
    .bind(every.as_secs_f64())
    .fetch_optional(db)
    .await?;
    Ok(due.unwrap_or(false))
}

/// The model lock, held until the transaction ends: exclusive for a save, shared otherwise.
async fn lock_model(conn: &mut PgConnection, exclusive: bool) -> sqlx::Result<()> {
    let sql = if exclusive {
        "SELECT pg_advisory_xact_lock(hashtextextended('recommender.models', 0))"
    } else {
        "SELECT pg_advisory_xact_lock_shared(hashtextextended('recommender.models', 0))"
    };
    sqlx::query(sql).execute(conn).await?;
    Ok(())
}

/// Sends `rows` to a `COPY … FROM STDIN` (text format), `write` adding one row's columns.
async fn copy_rows<T>(
    conn: &mut PgConnection,
    statement: &str,
    rows: impl Iterator<Item = T>,
    write: impl Fn(&mut String, T),
) -> sqlx::Result<()> {
    let mut copy = conn.copy_in_raw(statement).await?;
    let mut batch = String::new();
    for row in rows {
        write(&mut batch, row);
        batch.push('\n');
        if batch.len() >= COPY_BATCH_BYTES {
            copy.send(std::mem::take(&mut batch).into_bytes()).await?;
        }
    }
    if !batch.is_empty() {
        copy.send(batch.into_bytes()).await?;
    }
    copy.finish().await?;
    Ok(())
}

/// `{a,b,c}`: a Postgres array literal; Rust's `Display` of `f64` is the shortest text that
/// reads back to the same number.
fn push_array(line: &mut String, values: &[f64]) {
    line.push('{');
    for (i, value) in values.iter().enumerate() {
        if i > 0 {
            line.push(',');
        }
        let _ = write!(line, "{value}");
    }
    line.push('}');
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use uuid::Uuid;

    use super::*;
    use crate::domain::Ratings;
    use crate::taste::{FilmSpace, TasteModel};

    fn user(n: u128) -> UserId {
        UserId(Uuid::from_u128(n))
    }

    /// 40 users in 2 taste groups with uneven ratings, 24 films; user 40 rated too few.
    fn ratings(shift: f32) -> HashMap<UserId, Ratings> {
        (1..=40_u128)
            .map(|n| {
                let films = if n == 40 { 5 } else { 24 };
                let r = (0..films)
                    .map(|f| {
                        let liked = (f + n as usize).is_multiple_of(2);
                        let wobble = ((n as usize * 7 + f * 3) % 5) as f32 * 0.25;
                        let stars = if liked { 3.5 + wobble } else { 1.0 + wobble } + shift;
                        (FilmId(100 + f as i64), stars.clamp(0.5, 5.0))
                    })
                    .collect();
                (user(n), r)
            })
            .collect()
    }

    fn by_user(mut model: SavedModel) -> SavedModel {
        model.users.sort_by_key(|v| v.user);
        model
    }

    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../../tests/fixtures", scripts("users"))
    )]
    async fn nothing_is_loaded_before_the_first_save(db: PgPool) {
        assert!(load_model(&db).await.unwrap().is_none());
    }

    /// Bit for bit: a loaded model folds users in exactly like the fitted one.
    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../../tests/fixtures", scripts("users"))
    )]
    async fn a_saved_model_loads_back_the_same(db: PgPool) {
        let all = ratings(0.0);
        let model = TasteModel::fit(&all);
        let mut saved = model.to_saved();
        saved.also_liked = crate::recommend::also_liked(&all, 20);
        assert!(!saved.also_liked.is_empty());
        let version = save_model(&db, &saved).await.unwrap();

        let (loaded_version, loaded) = load_model(&db).await.unwrap().unwrap();
        assert_eq!(loaded_version, version);
        assert_eq!(loaded, by_user(saved));
        assert_eq!(loaded.users.len(), 39, "user 40 is under MIN_RATINGS");

        let space = FilmSpace::from_saved(&loaded);
        for (u, r) in &all {
            assert_eq!(space.fold_in(*u, r), model.fold_in(*u, r));
        }
    }

    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../../tests/fixtures", scripts("users"))
    )]
    async fn a_new_save_replaces_the_old_model(db: PgPool) {
        let first = save_model(&db, &TasteModel::fit(&ratings(0.0)).to_saved())
            .await
            .unwrap();
        let mut fewer = ratings(0.5);
        fewer.retain(|u, _| *u <= user(20));
        let newer = TasteModel::fit(&fewer).to_saved();
        let second = save_model(&db, &newer).await.unwrap();
        assert!(second > first);

        let (version, loaded) = load_model(&db).await.unwrap().unwrap();
        assert_eq!(version, second);
        assert_eq!(loaded, by_user(newer));
        let (models, users): (i64, i64) = sqlx::query_as(
            "SELECT (SELECT count(*) FROM recommender.models),
                    (SELECT count(*) FROM recommender.user_vectors)",
        )
        .fetch_one(&db)
        .await
        .unwrap();
        assert_eq!((models, users), (1, 20), "the old model's rows are gone");
    }

    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../../tests/fixtures", scripts("users"))
    )]
    async fn a_fold_in_is_written_only_against_the_current_model(db: PgPool) {
        let all = ratings(0.0);
        let model = TasteModel::fit(&all);
        let old = save_model(&db, &model.to_saved()).await.unwrap();

        let mut mine = all[&user(1)].clone();
        mine.insert(FilmId(100), 0.5);
        let moved = model.fold_in(user(1), &mine).unwrap();
        assert!(upsert_user_vector(&db, old, &moved).await.unwrap());
        let newcomer = model.fold_in(user(77), &all[&user(2)]).unwrap();
        assert!(upsert_user_vector(&db, old, &newcomer).await.unwrap());
        let (_, loaded) = load_model(&db).await.unwrap().unwrap();
        assert!(loaded.users.contains(&moved));
        assert!(loaded.users.iter().any(|v| v.user == user(77)));

        // A refit lands; the same fold-in, computed against the old model, is refused.
        let refit = TasteModel::fit(&ratings(0.25)).to_saved();
        save_model(&db, &refit).await.unwrap();
        assert!(!upsert_user_vector(&db, old, &moved).await.unwrap());
        assert!(!remove_user_vector(&db, old, user(2)).await.unwrap());
        let (_, loaded) = load_model(&db).await.unwrap().unwrap();
        assert_eq!(loaded, by_user(refit));
    }

    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../../tests/fixtures", scripts("users"))
    )]
    async fn a_refit_is_due_only_after_a_change_and_the_waiting_time(db: PgPool) {
        let hour = std::time::Duration::from_secs(3600);
        let version = save_model(&db, &TasteModel::fit(&ratings(0.0)).to_saved())
            .await
            .unwrap();
        let fitted_hours_ago = |hours: f64| {
            sqlx::query(
                "UPDATE recommender.models SET fitted_at = now() - make_interval(secs => $1)",
            )
            .bind(hours * 3600.0)
            .execute(&db)
        };
        fitted_hours_ago(2.0).await.unwrap();
        assert!(
            !refit_due(&db, version, hour).await.unwrap(),
            "nothing changed"
        );

        note_ratings_changed(&db, version).await.unwrap();
        assert!(refit_due(&db, version, hour).await.unwrap());
        fitted_hours_ago(0.5).await.unwrap();
        assert!(
            !refit_due(&db, version, hour).await.unwrap(),
            "fitted recently"
        );
        assert!(!refit_due(&db, version + 1, hour).await.unwrap(), "unknown");

        // A new model starts unchanged.
        let newer = save_model(&db, &TasteModel::fit(&ratings(0.1)).to_saved())
            .await
            .unwrap();
        fitted_hours_ago(2.0).await.unwrap();
        assert!(!refit_due(&db, newer, hour).await.unwrap());
    }

    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../../tests/fixtures", scripts("users"))
    )]
    async fn a_user_vector_can_be_removed(db: PgPool) {
        let version = save_model(&db, &TasteModel::fit(&ratings(0.0)).to_saved())
            .await
            .unwrap();
        assert!(remove_user_vector(&db, version, user(3)).await.unwrap());
        assert!(
            remove_user_vector(&db, version, user(3)).await.unwrap(),
            "nothing left to delete, but the version is current"
        );
        let (_, loaded) = load_model(&db).await.unwrap().unwrap();
        assert_eq!(loaded.users.len(), 38);
        assert!(loaded.users.iter().all(|v| v.user != user(3)));
    }

    /// Measurement, not a check (plan part 5): saving and loading a model of 100 000 users and
    /// 10 000 films at k = 20.
    /// `cargo test --release -p recommender --lib -- --ignored --nocapture save_and_load_time`
    #[ignore = "measurement"]
    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../../tests/fixtures", scripts("many_users"))
    )]
    async fn save_and_load_time(db: PgPool) {
        measure_save_and_load(&db, 10_000).await;
    }

    /// As [`save_and_load_time`] with 100 000 films.
    #[ignore = "measurement"]
    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../../tests/fixtures", scripts("many_users"))
    )]
    async fn save_and_load_time_large_catalog(db: PgPool) {
        measure_save_and_load(&db, 100_000).await;
    }

    async fn measure_save_and_load(db: &PgPool, films: i64) {
        use crate::thresholds::SVD_K;
        let mut seed = 7_u64;
        let mut next = move || {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (seed >> 11) as f64 / (1_u64 << 53) as f64 - 0.5
        };
        let model = SavedModel {
            mean: 3.5,
            user_bias_shrink: 10.0,
            singular_values: (0..SVD_K).rev().map(|c| c as f64 + 1.0).collect(),
            rating_count: 4_000_000,
            films: (0..films)
                .map(|f| SavedFilm {
                    film: FilmId(f),
                    bias: next(),
                    direction: (0..SVD_K).map(|_| next()).collect(),
                    raters: 40,
                })
                .collect(),
            users: (0..100_000_u128)
                .map(|n| TasteVector {
                    user: user(n + 1),
                    rating_count: 40,
                    values: (0..SVD_K).map(|_| next()).collect(),
                })
                .collect(),
            also_liked: AlsoLiked::new(),
        };
        let started = std::time::Instant::now();
        let version = save_model(db, &model).await.unwrap();
        let save = started.elapsed();
        let started = std::time::Instant::now();
        let (_, loaded) = load_model(db).await.unwrap().unwrap();
        let load = started.elapsed();
        assert_eq!(loaded.users.len(), 100_000);
        let started = std::time::Instant::now();
        for v in &model.users[..1000] {
            upsert_user_vector(db, version, v).await.unwrap();
        }
        let upsert = started.elapsed() / 1000;
        let size: (String,) = sqlx::query_as(
            "SELECT pg_size_pretty(pg_total_relation_size('recommender.user_vectors')
                                 + pg_total_relation_size('recommender.film_vectors'))",
        )
        .fetch_one(db)
        .await
        .unwrap();
        println!(
            "{films} films: save {:.2} s, load {:.2} s, one fold-in write {:.2} ms, on disk {}",
            save.as_secs_f64(),
            load.as_secs_f64(),
            upsert.as_secs_f64() * 1e3,
            size.0
        );
    }
}
