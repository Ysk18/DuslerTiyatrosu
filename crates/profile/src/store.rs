//! SQL of the profile area. Every query targets the `profile` schema only
//! (`scripts/check-schema-boundaries.sh` enforces this in CI).

use kernel::{FilmId, UserId};
use sqlx::{PgConnection, PgExecutor, PgPool};
use uuid::Uuid;

/// Sets the user's current rating of the film, replacing an older one.
pub async fn upsert_rating(
    db: impl PgExecutor<'_>,
    user: UserId,
    film: FilmId,
    half_stars: i16,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO profile.ratings (user_id, film_id, half_stars)
         VALUES ($1, $2, $3)
         ON CONFLICT (user_id, film_id)
         DO UPDATE SET half_stars = EXCLUDED.half_stars, rated_at = now()",
    )
    .bind(user)
    .bind(film)
    .bind(half_stars)
    .execute(db)
    .await?;
    Ok(())
}

/// Deletes the user's rating of the film; returns whether there was one.
pub async fn delete_rating(db: &PgPool, user: UserId, film: FilmId) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM profile.ratings WHERE user_id = $1 AND film_id = $2")
        .bind(user)
        .bind(film)
        .execute(db)
        .await?;
    Ok(result.rows_affected() > 0)
}

/// The user's current rating of the film in half stars, if any.
pub async fn rating(db: &PgPool, user: UserId, film: FilmId) -> Result<Option<i16>, sqlx::Error> {
    sqlx::query_scalar("SELECT half_stars FROM profile.ratings WHERE user_id = $1 AND film_id = $2")
        .bind(user)
        .bind(film)
        .fetch_optional(db)
        .await
}

/// Every rating as `(user, film, half stars)`.
pub async fn all_ratings(db: &PgPool) -> Result<Vec<(UserId, FilmId, i16)>, sqlx::Error> {
    sqlx::query_as("SELECT user_id, film_id, half_stars FROM profile.ratings")
        .fetch_all(db)
        .await
}

/// The ratings of `users` as `(user, film, half stars)`. The primary key starts with
/// `user_id`, so this reads only those users' rows.
pub async fn ratings_of(
    db: &PgPool,
    users: &[UserId],
) -> Result<Vec<(UserId, FilmId, i16)>, sqlx::Error> {
    let user_ids: Vec<Uuid> = users.iter().map(|user| user.0).collect();
    sqlx::query_as(
        "SELECT user_id, film_id, half_stars FROM profile.ratings WHERE user_id = ANY($1)",
    )
    .bind(&user_ids)
    .fetch_all(db)
    .await
}

/// Adds the film to the user's watchlist; a film already on it keeps its place.
pub async fn add_to_watchlist(db: &PgPool, user: UserId, film: FilmId) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO profile.watchlist (user_id, film_id) VALUES ($1, $2)
         ON CONFLICT (user_id, film_id) DO NOTHING",
    )
    .bind(user)
    .bind(film)
    .execute(db)
    .await?;
    Ok(())
}

/// Removes the film from the user's watchlist, if it is there.
pub async fn remove_from_watchlist(
    db: impl PgExecutor<'_>,
    user: UserId,
    film: FilmId,
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM profile.watchlist WHERE user_id = $1 AND film_id = $2")
        .bind(user)
        .bind(film)
        .execute(db)
        .await?;
    Ok(())
}

/// The user's watchlist, most recently added first; `limit` rows after `offset` (`None`: all).
pub async fn watchlist(
    db: &PgPool,
    user: UserId,
    limit: Option<i64>,
    offset: i64,
) -> Result<Vec<FilmId>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT film_id FROM profile.watchlist WHERE user_id = $1
         ORDER BY added_at DESC, film_id DESC
         LIMIT $2 OFFSET $3",
    )
    .bind(user)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}

/// Whether the film is on the user's watchlist.
pub async fn is_on_watchlist(db: &PgPool, user: UserId, film: FilmId) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM profile.watchlist WHERE user_id = $1 AND film_id = $2)",
    )
    .bind(user)
    .bind(film)
    .fetch_one(db)
    .await
}

/// Every `(user, film)` pair where one of `films` is on the user's watchlist.
pub async fn watchers(db: &PgPool, films: &[FilmId]) -> Result<Vec<(UserId, FilmId)>, sqlx::Error> {
    let film_ids: Vec<i64> = films.iter().map(|film| film.0).collect();
    sqlx::query_as("SELECT user_id, film_id FROM profile.watchlist WHERE film_id = ANY($1)")
        .bind(&film_ids)
        .fetch_all(db)
        .await
}

/// Every `(user, film)` that one of `users` rated or logged in the diary, each pair once.
pub async fn watched_films(
    db: &PgPool,
    users: &[UserId],
) -> Result<Vec<(UserId, FilmId)>, sqlx::Error> {
    let user_ids: Vec<Uuid> = users.iter().map(|user| user.0).collect();
    sqlx::query_as(
        "SELECT user_id, film_id FROM profile.ratings WHERE user_id = ANY($1)
         UNION
         SELECT user_id, film_id FROM profile.diary_entries WHERE user_id = ANY($1)",
    )
    .bind(&user_ids)
    .fetch_all(db)
    .await
}

/// Those of `films` that `user` rated or logged in the diary, each once.
pub async fn watched_among(
    db: &PgPool,
    user: UserId,
    films: &[FilmId],
) -> Result<Vec<FilmId>, sqlx::Error> {
    let film_ids: Vec<i64> = films.iter().map(|film| film.0).collect();
    sqlx::query_scalar(
        "SELECT film_id FROM profile.ratings WHERE user_id = $1 AND film_id = ANY($2)
         UNION
         SELECT film_id FROM profile.diary_entries WHERE user_id = $1 AND film_id = ANY($2)
         ORDER BY film_id",
    )
    .bind(user)
    .bind(&film_ids)
    .fetch_all(db)
    .await
}

/// Whether `date` (`YYYY-MM-DD`) is at most tomorrow in UTC. Fails with PostgreSQL's
/// "invalid date" error codes (`22007`, `22008`) for a date that does not exist.
pub async fn date_not_after_tomorrow(
    db: impl PgExecutor<'_>,
    date: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT $1::date <= (now() AT TIME ZONE 'UTC')::date + 1")
        .bind(date)
        .fetch_one(db)
        .await
}

/// A diary entry as stored: `(id, film, watched_on as YYYY-MM-DD, half stars, rewatch, review)`,
/// where the review is `(id, body, spoiler)` unless there is none or it was removed.
pub type EntryRow = (
    Uuid,
    FilmId,
    String,
    Option<i16>,
    bool,
    Option<Uuid>,
    Option<String>,
    Option<bool>,
);

/// Adds a diary entry.
pub async fn insert_entry(
    db: impl PgExecutor<'_>,
    id: Uuid,
    user: UserId,
    film: FilmId,
    watched_on: &str,
    half_stars: Option<i16>,
    rewatch: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO profile.diary_entries (id, user_id, film_id, watched_on, half_stars, rewatch)
         VALUES ($1, $2, $3, $4::date, $5, $6)",
    )
    .bind(id)
    .bind(user)
    .bind(film)
    .bind(watched_on)
    .bind(half_stars)
    .bind(rewatch)
    .execute(db)
    .await?;
    Ok(())
}

/// Serialises `user`'s new diary entries until the transaction ends, so the daily cap
/// (SR-14) is checked and kept by one log at a time.
pub async fn lock_user_logs(db: &mut PgConnection, user: UserId) -> Result<(), sqlx::Error> {
    sqlx::query(
        "SELECT pg_advisory_xact_lock(hashtextextended('profile.diary_entries:' || $1::text, 0))",
    )
    .bind(user)
    .execute(db)
    .await?;
    Ok(())
}

/// The user's diary entries created in the last 24 hours, those in the Undo trash included
/// (deleting and restoring does not make room), and the seconds until the oldest of them is 24
/// hours old (`0` without entries).
pub async fn recent_logs(db: &mut PgConnection, user: UserId) -> Result<(i64, i64), sqlx::Error> {
    sqlx::query_as(
        "SELECT count(*),
                COALESCE(ceil(EXTRACT(EPOCH FROM min(created_at) + interval '1 day'
                                              - clock_timestamp()))::int8, 0)
         FROM (
             SELECT created_at FROM profile.diary_entries
             WHERE user_id = $1 AND created_at > clock_timestamp() - interval '1 day'
             UNION ALL
             SELECT created_at FROM profile.deleted_diary_entries
             WHERE user_id = $1 AND created_at > clock_timestamp() - interval '1 day'
         ) recent",
    )
    .bind(user)
    .fetch_one(db)
    .await
}

/// Changes the user's diary entry; returns its film, or `None` when the user has no such entry.
pub async fn update_entry(
    db: impl PgExecutor<'_>,
    user: UserId,
    id: Uuid,
    watched_on: &str,
    half_stars: Option<i16>,
    rewatch: bool,
) -> Result<Option<FilmId>, sqlx::Error> {
    sqlx::query_scalar(
        "UPDATE profile.diary_entries
         SET watched_on = $3::date, half_stars = $4, rewatch = $5
         WHERE id = $1 AND user_id = $2
         RETURNING film_id",
    )
    .bind(id)
    .bind(user)
    .bind(watched_on)
    .bind(half_stars)
    .bind(rewatch)
    .fetch_optional(db)
    .await
}

/// Whether the user has a newer viewing of the same film with a rating than the entry `id`.
/// "Newer" is the diary order: a later watch date, or the same date logged later.
pub async fn newer_rated_viewing_exists(
    db: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1
             FROM profile.diary_entries entry
             JOIN profile.diary_entries other
               ON other.user_id = entry.user_id AND other.film_id = entry.film_id
             WHERE entry.id = $1
               AND other.id <> entry.id
               AND other.half_stars IS NOT NULL
               AND (other.watched_on, other.created_at) > (entry.watched_on, entry.created_at)
         )",
    )
    .bind(id)
    .fetch_one(db)
    .await
}

/// Deletes the user's diary entry; returns whether there was one.
pub async fn delete_entry(db: &PgPool, user: UserId, id: Uuid) -> Result<bool, sqlx::Error> {
    let mut tx = db.begin().await?;
    // The review's lock first: a moderator's removal running now ends before the copy below,
    // or waits and then marks the trash row (`remove_review`).
    sqlx::query(
        "SELECT r.id FROM profile.reviews r
         JOIN profile.diary_entries e ON e.id = r.entry_id
         WHERE e.id = $1 AND e.user_id = $2
         FOR UPDATE OF r",
    )
    .bind(id)
    .bind(user)
    .execute(&mut *tx)
    .await?;
    // The entry and its review (removed or not) go to the Undo trash first (BG-PROF-14).
    // A delete of the same entry running now has copied it already: this one copies nothing,
    // then finds no entry to delete below, so it is `NotFound` and not a duplicate key error.
    sqlx::query(
        "INSERT INTO profile.deleted_diary_entries
             (id, user_id, film_id, watched_on, half_stars, rewatch, created_at, review_id,
              review_body, review_spoiler, review_created_at, review_updated_at,
              review_removed_at)
         SELECT e.id, e.user_id, e.film_id, e.watched_on, e.half_stars, e.rewatch,
                e.created_at, r.id, r.body, r.spoiler, r.created_at, r.updated_at, r.removed_at
         FROM profile.diary_entries e
         LEFT JOIN profile.reviews r ON r.entry_id = e.id
         WHERE e.id = $1 AND e.user_id = $2
         ON CONFLICT (id) DO NOTHING",
    )
    .bind(id)
    .bind(user)
    .execute(&mut *tx)
    .await?;
    let result = sqlx::query("DELETE FROM profile.diary_entries WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(result.rows_affected() > 0)
}

/// Puts back one of the user's entries deleted after `since`, with its review, the same ids and
/// timestamps, and forgets the trash row (BG-PROF-14). Returns whether there was one.
///
/// One statement: its CTEs take the trash row and insert the entry and the review from it.
/// Foreign keys are checked at the end of the statement, so the review may reference the entry
/// inserted beside it; two restores of one entry wait on the trash row's lock, and the second
/// finds nothing.
pub async fn restore_entry(
    db: &PgPool,
    user: UserId,
    id: Uuid,
    since: time::OffsetDateTime,
) -> Result<bool, sqlx::Error> {
    let restored: Option<(Uuid,)> = sqlx::query_as(
        "WITH trash AS (
             DELETE FROM profile.deleted_diary_entries
             WHERE id = $1 AND user_id = $2 AND deleted_at > $3
             RETURNING *
         ),
         entry AS (
             INSERT INTO profile.diary_entries
                 (id, user_id, film_id, watched_on, half_stars, rewatch, created_at)
             SELECT id, user_id, film_id, watched_on, half_stars, rewatch, created_at FROM trash
             RETURNING id
         ),
         review AS (
             INSERT INTO profile.reviews
                 (id, entry_id, body, spoiler, created_at, updated_at, removed_at)
             SELECT review_id, id, review_body, review_spoiler, review_created_at,
                    review_updated_at, review_removed_at
             FROM trash WHERE review_id IS NOT NULL
         )
         SELECT id FROM entry",
    )
    .bind(id)
    .bind(user)
    .bind(since)
    .fetch_optional(db)
    .await?;
    Ok(restored.is_some())
}

/// Forgets trash rows deleted before `before` (BG-PROF-14). Returns how many.
pub async fn purge_deleted_entries(
    db: &PgPool,
    before: time::OffsetDateTime,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query("DELETE FROM profile.deleted_diary_entries WHERE deleted_at <= $1")
        .bind(before)
        .execute(db)
        .await?;
    Ok(result.rows_affected())
}

/// The user's diary entries, newest viewing first (then the most recently logged), limited to
/// a year and a month when they are given; `limit` rows after `offset` (`None`: all).
pub async fn diary(
    db: &PgPool,
    user: UserId,
    year: Option<i32>,
    month: Option<i32>,
    limit: Option<i64>,
    offset: i64,
) -> Result<Vec<EntryRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT e.id, e.film_id, e.watched_on::text, e.half_stars, e.rewatch,
                r.id, r.body, r.spoiler
         FROM profile.diary_entries e
         LEFT JOIN profile.reviews r ON r.entry_id = e.id AND r.removed_at IS NULL
         WHERE e.user_id = $1
           AND ($2::int IS NULL OR EXTRACT(YEAR FROM e.watched_on) = $2)
           AND ($3::int IS NULL OR EXTRACT(MONTH FROM e.watched_on) = $3)
         ORDER BY e.watched_on DESC, e.created_at DESC, e.id DESC
         LIMIT $4 OFFSET $5",
    )
    .bind(user)
    .bind(year)
    .bind(month)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}

/// An [`EntryRow`] led by its owner.
type OwnedEntryRow = (
    UserId,
    Uuid,
    FilmId,
    String,
    Option<i16>,
    bool,
    Option<Uuid>,
    Option<String>,
    Option<bool>,
);

/// One diary entry by id with its owner (BG-PROF-15), as [`diary`] reads it.
pub async fn diary_entry(db: &PgPool, id: Uuid) -> Result<Option<(UserId, EntryRow)>, sqlx::Error> {
    let row: Option<OwnedEntryRow> = sqlx::query_as(
        "SELECT e.user_id, e.id, e.film_id, e.watched_on::text, e.half_stars, e.rewatch,
                    r.id, r.body, r.spoiler
             FROM profile.diary_entries e
             LEFT JOIN profile.reviews r ON r.entry_id = e.id AND r.removed_at IS NULL
             WHERE e.id = $1",
    )
    .bind(id)
    .fetch_optional(db)
    .await?;
    Ok(row.map(
        |(owner, id, film, watched_on, half_stars, rewatch, review, body, spoiler)| {
            (
                owner,
                (
                    id, film, watched_on, half_stars, rewatch, review, body, spoiler,
                ),
            )
        },
    ))
}

/// Replaces the user's favorite films with `films`, in this order, in one transaction.
pub async fn replace_favorites(
    db: &PgPool,
    user: UserId,
    films: &[FilmId],
) -> Result<(), sqlx::Error> {
    let mut tx = db.begin().await?;
    // Two saves of the same user at once (a double tap) would both delete the old rows and then
    // collide on (user_id, position). Saves of one user wait for each other; the lock ends with
    // the transaction.
    sqlx::query(
        "SELECT pg_advisory_xact_lock(hashtextextended('profile.favorites:' || $1::text, 0))",
    )
    .bind(user)
    .execute(&mut *tx)
    .await?;
    sqlx::query("DELETE FROM profile.favorites WHERE user_id = $1")
        .bind(user)
        .execute(&mut *tx)
        .await?;
    let film_ids: Vec<i64> = films.iter().map(|film| film.0).collect();
    sqlx::query(
        "INSERT INTO profile.favorites (user_id, position, film_id)
         SELECT $1, film.position, film.id
         FROM UNNEST($2::bigint[]) WITH ORDINALITY AS film (id, position)",
    )
    .bind(user)
    .bind(&film_ids)
    .execute(&mut *tx)
    .await?;
    tx.commit().await
}

/// The user's favorite films, first position first.
pub async fn favorites(db: &PgPool, user: UserId) -> Result<Vec<FilmId>, sqlx::Error> {
    sqlx::query_scalar("SELECT film_id FROM profile.favorites WHERE user_id = $1 ORDER BY position")
        .bind(user)
        .fetch_all(db)
        .await
}

/// The review of the user's entry: `Ok(None)` when the user has no such entry, else
/// `(review id, removed)` if the entry has a review.
pub async fn review_of_entry(
    db: impl PgExecutor<'_>,
    user: UserId,
    entry: Uuid,
) -> Result<Option<Option<(Uuid, bool)>>, sqlx::Error> {
    let row: Option<(Option<Uuid>, Option<bool>)> = sqlx::query_as(
        "SELECT r.id, r.removed_at IS NOT NULL
         FROM profile.diary_entries e
         LEFT JOIN profile.reviews r ON r.entry_id = e.id
         WHERE e.id = $1 AND e.user_id = $2",
    )
    .bind(entry)
    .bind(user)
    .fetch_optional(db)
    .await?;
    Ok(row.map(|(id, removed)| id.map(|id| (id, removed.unwrap_or(false)))))
}

/// Writes the review of `entry`, replacing the text of one that is not removed. Returns
/// `false` when the entry's review was removed meanwhile, and nothing changed.
pub async fn upsert_review(
    db: impl PgExecutor<'_>,
    id: Uuid,
    entry: Uuid,
    body: &str,
    spoiler: bool,
) -> Result<bool, sqlx::Error> {
    let written = sqlx::query(
        "INSERT INTO profile.reviews (id, entry_id, body, spoiler) VALUES ($1, $2, $3, $4)
         ON CONFLICT (entry_id) DO UPDATE
             SET body = EXCLUDED.body, spoiler = EXCLUDED.spoiler, updated_at = now()
             WHERE profile.reviews.removed_at IS NULL",
    )
    .bind(id)
    .bind(entry)
    .bind(body)
    .bind(spoiler)
    .execute(db)
    .await?;
    Ok(written.rows_affected() > 0)
}

/// Deletes the review of the user's entry unless a moderator removed it: a removed review
/// stays, so it cannot be written again (SR-37). Returns whether the user has that entry.
pub async fn delete_review(db: &PgPool, user: UserId, entry: Uuid) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "WITH owned AS (
             SELECT id FROM profile.diary_entries WHERE id = $1 AND user_id = $2
         ), gone AS (
             DELETE FROM profile.reviews
             WHERE entry_id IN (SELECT id FROM owned) AND removed_at IS NULL
         )
         SELECT EXISTS (SELECT 1 FROM owned)",
    )
    .bind(entry)
    .bind(user)
    .fetch_one(db)
    .await
}

/// A review that is not removed, for moderation: `(author, body)`.
pub async fn review_snapshot(
    db: &PgPool,
    id: Uuid,
) -> Result<Option<(UserId, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT e.user_id, r.body
         FROM profile.reviews r
         JOIN profile.diary_entries e ON e.id = r.entry_id
         WHERE r.id = $1 AND r.removed_at IS NULL",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}

/// Marks a review removed by a moderator (FR-15.6), also while its entry waits in the Undo
/// trash, so a restore brings it back removed (BG-PROF-14, SEC-PROF-12); a second call or an
/// unknown id changes nothing.
pub async fn remove_review(db: &PgPool, id: Uuid) -> Result<(), sqlx::Error> {
    const LIVE: &str =
        "UPDATE profile.reviews SET removed_at = now() WHERE id = $1 AND removed_at IS NULL";
    const TRASH: &str = "UPDATE profile.deleted_diary_entries SET review_removed_at = now()
                         WHERE review_id = $1 AND review_removed_at IS NULL";
    let mut tx = db.begin().await?;
    // Each statement sees the rows committed before it starts (READ COMMITTED). The first
    // waits for a `delete_entry` that holds the review's lock, so the second then finds its
    // trash row; the second waits for a `restore_entry` that holds the trash row's lock, so the
    // third then finds the restored review.
    for statement in [LIVE, TRASH, LIVE] {
        sqlx::query(statement).bind(id).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(())
}

/// A film on the shelves: `(film, last watch date as YYYY-MM-DD, current rating in half stars)`.
pub type ShelfRow = (FilmId, String, Option<i16>);

/// Each film the user logged once (FR-07.6), with its latest watch date in `year` (any year
/// when `None`) and its current rating, sorted by watch date or rating; `limit` rows after
/// `offset` (`None`: all). Sorting by release year happens in the service, with catalog's data.
pub async fn shelves(
    db: &PgPool,
    user: UserId,
    year: Option<i32>,
    by_rating: bool,
    limit: Option<i64>,
    offset: i64,
) -> Result<Vec<ShelfRow>, sqlx::Error> {
    // Two fixed statements: the sort is chosen here, never built from client text.
    let sql = if by_rating {
        "SELECT e.film_id, max(e.watched_on)::text, r.half_stars
         FROM profile.diary_entries e
         LEFT JOIN profile.ratings r ON r.user_id = e.user_id AND r.film_id = e.film_id
         WHERE e.user_id = $1 AND ($2::int IS NULL OR EXTRACT(YEAR FROM e.watched_on) = $2)
         GROUP BY e.film_id, r.half_stars
         ORDER BY r.half_stars DESC NULLS LAST, max(e.watched_on) DESC, e.film_id DESC
         LIMIT $3 OFFSET $4"
    } else {
        "SELECT e.film_id, max(e.watched_on)::text, r.half_stars
         FROM profile.diary_entries e
         LEFT JOIN profile.ratings r ON r.user_id = e.user_id AND r.film_id = e.film_id
         WHERE e.user_id = $1 AND ($2::int IS NULL OR EXTRACT(YEAR FROM e.watched_on) = $2)
         GROUP BY e.film_id, r.half_stars
         ORDER BY max(e.watched_on) DESC, e.film_id DESC
         LIMIT $3 OFFSET $4"
    };
    sqlx::query_as(sql)
        .bind(user)
        .bind(year)
        .bind(limit)
        .bind(offset)
        .fetch_all(db)
        .await
}

// ---------------------------------------------------------------------------------------------
// Yearly statistics (FR-08.8)
// ---------------------------------------------------------------------------------------------

/// The films the user watched in `year`: `(film, viewings that year, current rating in half
/// stars)`, at most `limit` of them: the most watched, then the most recently watched (SR-14).
/// The year is a date range, so the `(user_id, watched_on)` index is used.
pub async fn year_films(
    db: &PgPool,
    user: UserId,
    year: i32,
    limit: i64,
) -> Result<Vec<(FilmId, i64, Option<i16>)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT e.film_id, count(*), r.half_stars
         FROM profile.diary_entries e
         LEFT JOIN profile.ratings r ON r.user_id = e.user_id AND r.film_id = e.film_id
         WHERE e.user_id = $1
           AND e.watched_on >= make_date($2, 1, 1) AND e.watched_on < make_date($2 + 1, 1, 1)
         GROUP BY e.film_id, r.half_stars
         ORDER BY count(*) DESC, max(e.watched_on) DESC, e.film_id DESC
         LIMIT $3",
    )
    .bind(user)
    .bind(year)
    .bind(limit)
    .fetch_all(db)
    .await
}

/// The films the user watched in `year` and rates now (BG-PROF-16): `(film, current half
/// stars, latest watch date in the year as YYYY-MM-DD)`.
pub async fn year_rated_films(
    db: &PgPool,
    user: UserId,
    year: i32,
) -> Result<Vec<(FilmId, i16, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT e.film_id, r.half_stars, max(e.watched_on)::text
         FROM profile.diary_entries e
         JOIN profile.ratings r ON r.user_id = e.user_id AND r.film_id = e.film_id
         WHERE e.user_id = $1
           AND e.watched_on >= make_date($2, 1, 1) AND e.watched_on < make_date($2 + 1, 1, 1)
         GROUP BY e.film_id, r.half_stars",
    )
    .bind(user)
    .bind(year)
    .fetch_all(db)
    .await
}

/// The user's viewings in `year` per month: `(month 1–12, viewings)`, months without any left out.
pub async fn year_months(
    db: &PgPool,
    user: UserId,
    year: i32,
) -> Result<Vec<(i32, i64)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT EXTRACT(MONTH FROM watched_on)::int, count(*)
         FROM profile.diary_entries
         WHERE user_id = $1
           AND watched_on >= make_date($2, 1, 1) AND watched_on < make_date($2 + 1, 1, 1)
         GROUP BY 1
         ORDER BY 1",
    )
    .bind(user)
    .bind(year)
    .fetch_all(db)
    .await
}

// ---------------------------------------------------------------------------------------------
// The film page (FR-08.7)
// ---------------------------------------------------------------------------------------------

/// The film's ratings: `(average in half stars, number of ratings)`, leaving out the ratings of
/// `excluded` users (the suspended ones); the average is `None` without ratings. Every other
/// user's rating counts, whatever their privacy levels (SEC-PROF-11). Reads the `film_id` index
/// of `profile.ratings`.
pub async fn film_rating(
    db: &PgPool,
    film: FilmId,
    excluded: &[UserId],
) -> Result<(Option<f64>, i64), sqlx::Error> {
    let excluded: Vec<Uuid> = excluded.iter().map(|user| user.0).collect();
    sqlx::query_as(
        "SELECT avg(half_stars)::float8, count(*) FROM profile.ratings
         WHERE film_id = $1 AND user_id <> ALL($2)",
    )
    .bind(film)
    .bind(&excluded)
    .fetch_one(db)
    .await
}

/// The current ratings of the film per half-star value (1–10), raters in `excluded` left out:
/// the population of [`film_rating`] (BG-PROF-17). Values nobody gave are missing.
pub async fn film_rating_counts(
    db: &PgPool,
    film: FilmId,
    excluded: &[UserId],
) -> Result<Vec<(i16, i64)>, sqlx::Error> {
    let excluded: Vec<Uuid> = excluded.iter().map(|user| user.0).collect();
    sqlx::query_as(
        "SELECT half_stars, count(*) FROM profile.ratings
         WHERE film_id = $1 AND user_id <> ALL($2)
         GROUP BY half_stars",
    )
    .bind(film)
    .bind(&excluded)
    .fetch_all(db)
    .await
}

/// The newest review of the film by each author, authors in `excluded` left out, then the
/// newest `limit` of those, as `(review, author)`, newest first (SR-12: one account takes one
/// slot of the window, so it cannot push other reviews out of reach). Removed reviews are not
/// read. Only ids: the texts of one page are read with [`reviews_by_id`].
pub async fn film_review_window(
    db: &PgPool,
    film: FilmId,
    excluded: &[UserId],
    limit: i64,
) -> Result<Vec<(Uuid, UserId)>, sqlx::Error> {
    let excluded: Vec<Uuid> = excluded.iter().map(|user| user.0).collect();
    sqlx::query_as(
        "SELECT id, user_id FROM (
             SELECT DISTINCT ON (e.user_id) r.id, e.user_id, r.created_at
             FROM profile.diary_entries e
             JOIN profile.reviews r ON r.entry_id = e.id
             WHERE e.film_id = $1 AND r.removed_at IS NULL AND e.user_id <> ALL($2)
             ORDER BY e.user_id, r.created_at DESC, r.id DESC
         ) newest
         ORDER BY created_at DESC, id DESC
         LIMIT $3",
    )
    .bind(film)
    .bind(&excluded)
    .bind(limit)
    .fetch_all(db)
    .await
}

/// A review on the film page: `(review, author, text, spoiler, watch date, the log's rating in
/// half stars, rewatch)`.
pub type FilmReviewRow = (Uuid, UserId, String, bool, String, Option<i16>, bool);

/// The reviews with these ids that are not removed, in no particular order.
pub async fn reviews_by_id(db: &PgPool, ids: &[Uuid]) -> Result<Vec<FilmReviewRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT r.id, e.user_id, r.body, r.spoiler, e.watched_on::text, e.half_stars, e.rewatch
         FROM profile.reviews r
         JOIN profile.diary_entries e ON e.id = r.entry_id
         WHERE r.id = ANY($1) AND r.removed_at IS NULL",
    )
    .bind(ids)
    .fetch_all(db)
    .await
}

// ---------------------------------------------------------------------------------------------
// Custom lists (FR-07.7)
// ---------------------------------------------------------------------------------------------

/// Serializes the list changes of one user (creating, adding films, reordering) until the
/// transaction ends, so limits and positions are counted without races.
pub async fn lock_user_lists(db: &mut PgConnection, user: UserId) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('profile.lists:' || $1::text, 0))")
        .bind(user)
        .execute(db)
        .await?;
    Ok(())
}

pub async fn count_lists(db: &mut PgConnection, user: UserId) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT count(*) FROM profile.lists WHERE user_id = $1")
        .bind(user)
        .fetch_one(db)
        .await
}

pub async fn insert_list(
    db: &mut PgConnection,
    id: Uuid,
    user: UserId,
    title: &str,
    description: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO profile.lists (id, user_id, title, description) VALUES ($1, $2, $3, $4)",
    )
    .bind(id)
    .bind(user)
    .bind(title)
    .bind(description)
    .execute(db)
    .await?;
    Ok(())
}

/// Whether the user's list `id` was removed by a moderator; `None` when the user has no such
/// list.
pub async fn own_list_removed(
    db: impl PgExecutor<'_>,
    user: UserId,
    id: Uuid,
) -> Result<Option<bool>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT removed_at IS NOT NULL FROM profile.lists WHERE id = $1 AND user_id = $2",
    )
    .bind(id)
    .bind(user)
    .fetch_optional(db)
    .await
}

/// Changes the texts of a list that is not removed; returns whether it did.
pub async fn update_list(
    db: &PgPool,
    id: Uuid,
    title: &str,
    description: Option<&str>,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "UPDATE profile.lists SET title = $2, description = $3, updated_at = now()
         WHERE id = $1 AND removed_at IS NULL",
    )
    .bind(id)
    .bind(title)
    .bind(description)
    .execute(db)
    .await?;
    Ok(result.rows_affected() > 0)
}

/// Deletes the user's list with its films; returns whether there was one.
pub async fn delete_list(db: &PgPool, user: UserId, id: Uuid) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM profile.lists WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user)
        .execute(db)
        .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn count_list_films(db: &mut PgConnection, list: Uuid) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT count(*) FROM profile.list_films WHERE list_id = $1")
        .bind(list)
        .fetch_one(db)
        .await
}

/// Adds the film after the last one. A film already on the list violates the primary key.
pub async fn add_list_film(
    db: &mut PgConnection,
    list: Uuid,
    film: FilmId,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO profile.list_films (list_id, film_id, position)
         SELECT $1, $2, coalesce(max(position), 0) + 1
         FROM profile.list_films WHERE list_id = $1",
    )
    .bind(list)
    .bind(film)
    .execute(db)
    .await?;
    Ok(())
}

/// Takes `film` off `list`; returns whether it was on it.
pub async fn remove_list_film(
    db: &mut PgConnection,
    list: Uuid,
    film: FilmId,
) -> Result<bool, sqlx::Error> {
    let result = sqlx::query("DELETE FROM profile.list_films WHERE list_id = $1 AND film_id = $2")
        .bind(list)
        .bind(film)
        .execute(db)
        .await?;
    Ok(result.rows_affected() > 0)
}

/// Makes `films` the whole of `list`, in this order (BG-PROF-11): films left out are removed,
/// new ones are added (with `added_at` now), and every position is rewritten. A film outside the
/// catalogue fails the foreign key; the caller's transaction then changes nothing.
pub async fn replace_list_films(
    db: &mut PgConnection,
    list: Uuid,
    films: &[FilmId],
) -> Result<(), sqlx::Error> {
    let film_ids: Vec<i64> = films.iter().map(|film| film.0).collect();
    sqlx::query("DELETE FROM profile.list_films WHERE list_id = $1 AND film_id <> ALL($2)")
        .bind(list)
        .bind(&film_ids)
        .execute(&mut *db)
        .await?;
    sqlx::query(
        "INSERT INTO profile.list_films (list_id, film_id, position)
         SELECT $1, o.film_id, o.position
         FROM UNNEST($2::bigint[]) WITH ORDINALITY AS o (film_id, position)
         ON CONFLICT (list_id, film_id) DO UPDATE SET position = EXCLUDED.position",
    )
    .bind(list)
    .bind(&film_ids)
    .execute(&mut *db)
    .await?;
    Ok(())
}

/// Marks `list` changed now (BG-PROF-10), in the transaction of the change to its films.
pub async fn touch_list(db: &mut PgConnection, list: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE profile.lists SET updated_at = now() WHERE id = $1")
        .bind(list)
        .execute(db)
        .await?;
    Ok(())
}

/// The films of a list in order; `limit` rows after `offset` (`None`: all).
pub async fn list_films(
    db: impl PgExecutor<'_>,
    list: Uuid,
    limit: Option<i64>,
    offset: i64,
) -> Result<Vec<FilmId>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT film_id FROM profile.list_films WHERE list_id = $1
         ORDER BY position, added_at, film_id
         LIMIT $2 OFFSET $3",
    )
    .bind(list)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}

/// Writes positions 1, 2, … in the order of `films`.
pub async fn set_list_order(
    db: &mut PgConnection,
    list: Uuid,
    films: &[FilmId],
) -> Result<(), sqlx::Error> {
    let film_ids: Vec<i64> = films.iter().map(|film| film.0).collect();
    sqlx::query(
        "UPDATE profile.list_films f SET position = o.position
         FROM UNNEST($2::bigint[]) WITH ORDINALITY AS o (film_id, position)
         WHERE f.list_id = $1 AND f.film_id = o.film_id",
    )
    .bind(list)
    .bind(&film_ids)
    .execute(db)
    .await?;
    Ok(())
}

/// A list as stored: `(id, title, description, number of films)`.
pub type ListRow = (Uuid, String, Option<String>, i64);

/// The user's lists that are not removed, newest first; `limit` rows after `offset`.
pub async fn user_lists(
    db: &PgPool,
    user: UserId,
    limit: i64,
    offset: i64,
) -> Result<Vec<ListRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT l.id, l.title, l.description,
                (SELECT count(*) FROM profile.list_films f WHERE f.list_id = l.id)
         FROM profile.lists l
         WHERE l.user_id = $1 AND l.removed_at IS NULL
         ORDER BY l.created_at DESC, l.id DESC
         LIMIT $2 OFFSET $3",
    )
    .bind(user)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}

/// The first `per_list` films of each of `lists`, in order, for the poster previews.
pub async fn first_list_films(
    db: &PgPool,
    lists: &[Uuid],
    per_list: i64,
) -> Result<Vec<(Uuid, FilmId)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT list_id, film_id FROM (
             SELECT list_id, film_id,
                    row_number() OVER (PARTITION BY list_id ORDER BY position, added_at, film_id)
                        AS n
             FROM profile.list_films WHERE list_id = ANY($1)
         ) ranked
         WHERE n <= $2
         ORDER BY list_id, n",
    )
    .bind(lists)
    .bind(per_list)
    .fetch_all(db)
    .await
}

/// A list that is not removed: `(owner, title, description, last change)`.
pub type ListInfo = (UserId, String, Option<String>, time::OffsetDateTime);

/// A list that is not removed, as [`ListInfo`].
pub async fn list_info(db: &PgPool, id: Uuid) -> Result<Option<ListInfo>, sqlx::Error> {
    sqlx::query_as(
        "SELECT user_id, title, description, updated_at FROM profile.lists
         WHERE id = $1 AND removed_at IS NULL",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}

/// Marks a list removed by a moderator (FR-15.6); twice or an unknown id changes nothing.
pub async fn remove_list(db: &PgPool, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE profile.lists SET removed_at = now() WHERE id = $1 AND removed_at IS NULL")
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}

/// The object key and content type of `user`'s photo, if they have one.
pub async fn photo_of(db: &PgPool, user: UserId) -> Result<Option<(String, String)>, sqlx::Error> {
    sqlx::query_as("SELECT object_key, content_type FROM profile.photos WHERE user_id = $1")
        .bind(user)
        .fetch_optional(db)
        .await
}

/// Makes `key` `user`'s photo and returns the key it replaced, so its object can be removed.
pub async fn replace_photo(
    db: &PgPool,
    user: UserId,
    key: &str,
    content_type: &str,
    byte_size: i32,
) -> Result<Option<String>, sqlx::Error> {
    let mut tx = db.begin().await?;
    // Two uploads of one user at once would both read the same old key, and one new object would
    // be left unnamed. Uploads of one user wait for each other; the lock ends with the transaction.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('profile.photos:' || $1::text, 0))")
        .bind(user)
        .execute(&mut *tx)
        .await?;
    let old: Option<String> =
        sqlx::query_scalar("SELECT object_key FROM profile.photos WHERE user_id = $1")
            .bind(user)
            .fetch_optional(&mut *tx)
            .await?;
    sqlx::query(
        "INSERT INTO profile.photos (user_id, object_key, content_type, byte_size)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (user_id) DO UPDATE
         SET object_key = EXCLUDED.object_key, content_type = EXCLUDED.content_type,
             byte_size = EXCLUDED.byte_size, updated_at = now()",
    )
    .bind(user)
    .bind(key)
    .bind(content_type)
    .bind(byte_size)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(old)
}

/// Removes `user`'s photo row and returns its object key; `None` when there was no photo.
pub async fn remove_photo(db: &PgPool, user: UserId) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("DELETE FROM profile.photos WHERE user_id = $1 RETURNING object_key")
        .bind(user)
        .fetch_optional(db)
        .await
}

/// The keys among `keys` that a photo row names.
pub async fn named_photo_keys(db: &PgPool, keys: &[String]) -> Result<Vec<String>, sqlx::Error> {
    // A removed profile's photo is kept for an Admin's restore (SR-19).
    sqlx::query_scalar(
        "SELECT object_key FROM profile.photos WHERE object_key = ANY($1)
         UNION
         SELECT photo_key FROM profile.removed_about WHERE photo_key = ANY($1)",
    )
    .bind(keys)
    .fetch_all(db)
    .await
}

/// `user`'s display name and bio; `None` when they have set neither (no row).
pub async fn about_of(
    db: &PgPool,
    user: UserId,
) -> Result<Option<(Option<String>, Option<String>)>, sqlx::Error> {
    sqlx::query_as("SELECT display_name, bio FROM profile.about WHERE user_id = $1")
        .bind(user)
        .fetch_optional(db)
        .await
}

/// Sets `user`'s display name and bio (`None`: none), replacing the old ones. At least one is
/// set (`about_not_empty`); clearing both is [`delete_about`].
pub async fn set_about(
    db: &PgPool,
    user: UserId,
    display_name: Option<&str>,
    bio: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO profile.about (user_id, display_name, bio)
         VALUES ($1, $2, $3)
         ON CONFLICT (user_id) DO UPDATE
         SET display_name = EXCLUDED.display_name, bio = EXCLUDED.bio, updated_at = now()",
    )
    .bind(user)
    .bind(display_name)
    .bind(bio)
    .execute(db)
    .await?;
    Ok(())
}

/// Removes `user`'s display name and bio (both cleared, BG-PROF-06); without a row is fine.
pub async fn delete_about(db: &PgPool, user: UserId) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM profile.about WHERE user_id = $1")
        .bind(user)
        .execute(db)
        .await?;
    Ok(())
}

/// Moves `user`'s display name, bio and photo into `profile.removed_about` (FR-15.6, SR-19), so
/// an Admin can restore them. The photo file stays; the key of a copy this one replaces is
/// returned, since no row names it any more.
pub async fn clear_profile(db: &PgPool, user: UserId) -> Result<Option<String>, sqlx::Error> {
    let mut tx = db.begin().await?;
    let about: Option<(Option<String>, Option<String>)> =
        sqlx::query_as("DELETE FROM profile.about WHERE user_id = $1 RETURNING display_name, bio")
            .bind(user)
            .fetch_optional(&mut *tx)
            .await?;
    let photo: Option<(String, String, i32)> = sqlx::query_as(
        "DELETE FROM profile.photos WHERE user_id = $1
         RETURNING object_key, content_type, byte_size",
    )
    .bind(user)
    .fetch_optional(&mut *tx)
    .await?;
    if about.is_none() && photo.is_none() {
        tx.commit().await?;
        return Ok(None);
    }
    let replaced: Option<Option<String>> =
        sqlx::query_scalar("SELECT photo_key FROM profile.removed_about WHERE user_id = $1")
            .bind(user)
            .fetch_optional(&mut *tx)
            .await?;
    let (display_name, bio) = about.unwrap_or_default();
    let (key, content_type, size) = match photo {
        Some((key, content_type, size)) => (Some(key), Some(content_type), Some(size)),
        None => (None, None, None),
    };
    sqlx::query(
        "INSERT INTO profile.removed_about
                (user_id, display_name, bio, photo_key, photo_content_type, photo_byte_size)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (user_id) DO UPDATE
         SET display_name = EXCLUDED.display_name, bio = EXCLUDED.bio,
             photo_key = EXCLUDED.photo_key, photo_content_type = EXCLUDED.photo_content_type,
             photo_byte_size = EXCLUDED.photo_byte_size, removed_at = now()",
    )
    .bind(user)
    .bind(display_name)
    .bind(bio)
    .bind(&key)
    .bind(content_type)
    .bind(size)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(replaced.flatten().filter(|old| Some(old) != key.as_ref()))
}

/// `(display_name, bio, photo_key, photo_content_type, photo_byte_size)` of a removed profile.
type RemovedAboutRow = (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<i32>,
);

/// Moves a removed profile back (SR-19): the display name, the bio and the photo each return
/// where `user` has not set a new one since (#425 review). `None` when no copy is kept (restored
/// already, or replaced by a later removal); otherwise the key of a photo that did not return,
/// since no row names it any more.
pub async fn restore_profile(
    db: &PgPool,
    user: UserId,
) -> Result<Option<Option<String>>, sqlx::Error> {
    let mut tx = db.begin().await?;
    let removed: Option<RemovedAboutRow> = sqlx::query_as(
        "DELETE FROM profile.removed_about WHERE user_id = $1
             RETURNING display_name, bio, photo_key, photo_content_type, photo_byte_size",
    )
    .bind(user)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((display_name, bio, key, content_type, size)) = removed else {
        tx.commit().await?;
        return Ok(None);
    };
    if display_name.is_some() || bio.is_some() {
        sqlx::query(
            "INSERT INTO profile.about (user_id, display_name, bio) VALUES ($1, $2, $3)
             ON CONFLICT (user_id) DO UPDATE
             SET display_name = COALESCE(profile.about.display_name, EXCLUDED.display_name),
                 bio = COALESCE(profile.about.bio, EXCLUDED.bio)",
        )
        .bind(user)
        .bind(display_name)
        .bind(bio)
        .execute(&mut *tx)
        .await?;
    }
    let mut orphan = None;
    if let (Some(key), Some(content_type), Some(size)) = (key, content_type, size) {
        let back = sqlx::query(
            "INSERT INTO profile.photos (user_id, object_key, content_type, byte_size)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (user_id) DO NOTHING",
        )
        .bind(user)
        .bind(&key)
        .bind(content_type)
        .bind(size)
        .execute(&mut *tx)
        .await?;
        if back.rows_affected() == 0 {
            orphan = Some(key);
        }
    }
    tx.commit().await?;
    Ok(Some(orphan))
}

/// Shows a removed review again (SR-19), in the diary or in the trash.
pub async fn restore_review(db: &PgPool, id: Uuid) -> Result<(), sqlx::Error> {
    let mut tx = db.begin().await?;
    sqlx::query("UPDATE profile.reviews SET removed_at = NULL WHERE id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "UPDATE profile.deleted_diary_entries SET review_removed_at = NULL WHERE review_id = $1",
    )
    .bind(id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

/// Shows a removed list again (SR-19).
pub async fn restore_list(db: &PgPool, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE profile.lists SET removed_at = NULL WHERE id = $1")
        .bind(id)
        .execute(db)
        .await?;
    Ok(())
}

/// The admin statistics' counts (FR-04.7, ADR 0026): diary entries, and reviews moderation has
/// not removed.
pub async fn platform_counts(db: &PgPool) -> Result<(i64, i64), sqlx::Error> {
    sqlx::query_as(
        "SELECT (SELECT count(*) FROM profile.diary_entries),
                (SELECT count(*) FROM profile.reviews WHERE removed_at IS NULL)",
    )
    .fetch_one(db)
    .await
}

/// The lobby's counts line (BG-PROF-01): `(different films in the diary, reviews not removed,
/// lists not removed)` of `user`, in one statement.
pub async fn lobby_counts(db: &PgPool, user: UserId) -> Result<(i64, i64, i64), sqlx::Error> {
    sqlx::query_as(
        "SELECT (SELECT count(DISTINCT film_id) FROM profile.diary_entries WHERE user_id = $1),
                (SELECT count(*) FROM profile.reviews r
                 JOIN profile.diary_entries e ON e.id = r.entry_id
                 WHERE e.user_id = $1 AND r.removed_at IS NULL),
                (SELECT count(*) FROM profile.lists WHERE user_id = $1 AND removed_at IS NULL)",
    )
    .bind(user)
    .fetch_one(db)
    .await
}

// ---------------------------------------------------------------------------------------------
// Totals of the paged sections (BG-PROF-03): the same `WHERE` as each page query.
// ---------------------------------------------------------------------------------------------

/// The entries of [`diary`] with the same filters, over all pages.
pub async fn diary_count(
    db: &PgPool,
    user: UserId,
    year: Option<i32>,
    month: Option<i32>,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*) FROM profile.diary_entries e
         WHERE e.user_id = $1
           AND ($2::int IS NULL OR EXTRACT(YEAR FROM e.watched_on) = $2)
           AND ($3::int IS NULL OR EXTRACT(MONTH FROM e.watched_on) = $3)",
    )
    .bind(user)
    .bind(year)
    .bind(month)
    .fetch_one(db)
    .await
}

/// The films of [`shelves`] in `year` (all years when `None`), each once.
pub async fn shelves_count(
    db: &PgPool,
    user: UserId,
    year: Option<i32>,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(DISTINCT e.film_id) FROM profile.diary_entries e
         WHERE e.user_id = $1 AND ($2::int IS NULL OR EXTRACT(YEAR FROM e.watched_on) = $2)",
    )
    .bind(user)
    .bind(year)
    .fetch_one(db)
    .await
}

/// The films on the user's watchlist.
pub async fn watchlist_count(db: &PgPool, user: UserId) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT count(*) FROM profile.watchlist WHERE user_id = $1")
        .bind(user)
        .fetch_one(db)
        .await
}

/// The user's lists that are not removed, as [`user_lists`] shows them.
pub async fn lists_count(db: &PgPool, user: UserId) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*) FROM profile.lists WHERE user_id = $1 AND removed_at IS NULL",
    )
    .bind(user)
    .fetch_one(db)
    .await
}

/// The user's viewings of one film (BG-PROF-08): `(count, latest watch date as YYYY-MM-DD,
/// the entry of that latest viewing in diary order)`.
pub async fn film_viewings(
    db: &PgPool,
    user: UserId,
    film: FilmId,
) -> Result<(i64, Option<String>, Option<Uuid>), sqlx::Error> {
    sqlx::query_as(
        "SELECT count(*), max(watched_on)::text,
                (array_agg(id ORDER BY watched_on DESC, created_at DESC, id DESC))[1]
         FROM profile.diary_entries WHERE user_id = $1 AND film_id = $2",
    )
    .bind(user)
    .bind(film)
    .fetch_one(db)
    .await
}

/// The user's lists that are not removed and hold `film`, newest list first (at most
/// `domain::MAX_LISTS` exist).
pub async fn lists_with_film(
    db: &PgPool,
    user: UserId,
    film: FilmId,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT l.id FROM profile.lists l
         JOIN profile.list_films f ON f.list_id = l.id
         WHERE l.user_id = $1 AND f.film_id = $2 AND l.removed_at IS NULL
         ORDER BY l.created_at DESC, l.id DESC",
    )
    .bind(user)
    .bind(film)
    .fetch_all(db)
    .await
}

/// The user's current ratings of `films` in half stars (BG-PROF-09).
pub async fn ratings_of_films(
    db: &PgPool,
    user: UserId,
    films: &[FilmId],
) -> Result<Vec<(FilmId, i16)>, sqlx::Error> {
    let film_ids: Vec<i64> = films.iter().map(|film| film.0).collect();
    sqlx::query_as(
        "SELECT film_id, half_stars FROM profile.ratings
         WHERE user_id = $1 AND film_id = ANY($2::bigint[])",
    )
    .bind(user)
    .bind(&film_ids)
    .fetch_all(db)
    .await
}

/// Those of `films` on the user's watchlist (BG-PROF-09).
pub async fn watchlisted_films(
    db: &PgPool,
    user: UserId,
    films: &[FilmId],
) -> Result<Vec<FilmId>, sqlx::Error> {
    let film_ids: Vec<i64> = films.iter().map(|film| film.0).collect();
    sqlx::query_scalar(
        "SELECT film_id FROM profile.watchlist WHERE user_id = $1 AND film_id = ANY($2::bigint[])",
    )
    .bind(user)
    .bind(&film_ids)
    .fetch_all(db)
    .await
}

/// The user's diary entries per film among `films` (BG-PROF-09).
pub async fn viewings_of_films(
    db: &PgPool,
    user: UserId,
    films: &[FilmId],
) -> Result<Vec<(FilmId, i64)>, sqlx::Error> {
    let film_ids: Vec<i64> = films.iter().map(|film| film.0).collect();
    sqlx::query_as(
        "SELECT film_id, count(*) FROM profile.diary_entries
         WHERE user_id = $1 AND film_id = ANY($2::bigint[])
         GROUP BY film_id",
    )
    .bind(user)
    .bind(&film_ids)
    .fetch_all(db)
    .await
}

/// A user's display name and photo object key, for the per-viewer lookups (BG-PROF-19,
/// BG-STAFF-02): `(user, display name, photo key)`.
pub type ProfileCardRow = (UserId, Option<String>, Option<String>);

/// The display names and photo keys of `users` in one query; users with neither are left out.
pub async fn profile_cards(
    db: &PgPool,
    users: &[UserId],
) -> Result<Vec<ProfileCardRow>, sqlx::Error> {
    let user_ids: Vec<Uuid> = users.iter().map(|user| user.0).collect();
    sqlx::query_as(
        "SELECT u.id, a.display_name, p.object_key
         FROM unnest($1::uuid[]) AS u(id)
         LEFT JOIN profile.about a ON a.user_id = u.id
         LEFT JOIN profile.photos p ON p.user_id = u.id
         WHERE a.display_name IS NOT NULL OR p.object_key IS NOT NULL",
    )
    .bind(&user_ids)
    .fetch_all(db)
    .await
}

/// The film of a review, removed or not.
pub async fn review_film(db: &PgPool, review: Uuid) -> Result<Option<FilmId>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT e.film_id FROM profile.reviews r
         JOIN profile.diary_entries e ON e.id = r.entry_id
         WHERE r.id = $1",
    )
    .bind(review)
    .fetch_optional(db)
    .await
}

/// The title of a list, removed or not.
pub async fn list_title(db: &PgPool, list: Uuid) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT title FROM profile.lists WHERE id = $1")
        .bind(list)
        .fetch_optional(db)
        .await
}

/// A review's log for the moderation panel, removed reviews included: `(entry, film, half
/// stars, watch date, spoiler)`.
pub type ReviewFactsRow = (Uuid, FilmId, Option<i16>, time::Date, bool);

/// The facts of review `id`'s log (BG-STAFF-05); `None` for an unknown review.
pub async fn review_facts(db: &PgPool, id: Uuid) -> Result<Option<ReviewFactsRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT e.id, e.film_id, e.half_stars, e.watched_on, r.spoiler
         FROM profile.reviews r
         JOIN profile.diary_entries e ON e.id = r.entry_id
         WHERE r.id = $1",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}
