//! SQL of the catalog area. Every query targets the `catalog` schema only
//! (`scripts/check-schema-boundaries.sh` enforces this in CI).
//!
//! Bulk writes pass one array per column and `UNNEST` them, so a page of films or a film's
//! credits is one statement. Dates travel as `YYYY-MM-DD` text and are cast in SQL.

use std::collections::HashSet;

use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::domain::{FilmSort, PersonRole, ProviderKind, ProviderOffer};

/// A row of the film list (`catalog.films`).
#[derive(Debug, Clone)]
pub struct FilmRow {
    pub id: i64,
    pub title: String,
    pub original_title: String,
    pub release_date: Option<String>,
    pub poster_path: Option<String>,
    pub genre_ids: Vec<i32>,
    pub popularity: f32,
    pub vote_average: f32,
    pub vote_count: i32,
}

/// A film's details with everything that hangs off them, written in one transaction.
#[derive(Debug, Clone, Default)]
pub struct DetailsRows {
    pub film_id: i64,
    pub overview: String,
    pub runtime_minutes: Option<i32>,
    pub original_language: Option<String>,
    pub backdrop_path: Option<String>,
    pub permanent: bool,
    pub people: Vec<PersonRow>,
    pub credits: Vec<CreditRow>,
    pub providers: Vec<ProviderRow>,
    pub film_providers: Vec<FilmProviderRow>,
    /// `(date, TMDB release type)` of the Turkish release, if any.
    pub release_tr: Option<(String, i16)>,
}

#[derive(Debug, Clone)]
pub struct PersonRow {
    pub id: i64,
    pub name: String,
    pub profile_path: Option<String>,
    pub known_for_department: Option<String>,
    pub popularity: f32,
}

#[derive(Debug, Clone)]
pub struct CreditRow {
    pub id: String,
    pub person_id: i64,
    pub kind: &'static str,
    pub character: Option<String>,
    pub department: Option<String>,
    pub job: Option<String>,
    pub position: i32,
}

#[derive(Debug, Clone)]
pub struct ProviderRow {
    pub id: i32,
    pub name: String,
    pub logo_path: Option<String>,
    pub display_priority: i32,
}

#[derive(Debug, Clone)]
pub struct FilmProviderRow {
    pub country: String,
    pub kind: &'static str,
    pub provider_id: i32,
}

pub async fn upsert_genres(db: &PgPool, genres: &[(i32, String)]) -> sqlx::Result<()> {
    let (ids, names): (Vec<i32>, Vec<String>) = genres.iter().cloned().unzip();
    sqlx::query(
        "INSERT INTO catalog.genres (id, name)
         SELECT * FROM UNNEST($1::integer[], $2::text[])
         ON CONFLICT (id) DO UPDATE SET name = EXCLUDED.name",
    )
    .bind(ids)
    .bind(names)
    .execute(db)
    .await?;
    Ok(())
}

/// Inserts or updates films of the list. Returns the number of rows written.
pub async fn upsert_films(db: &PgPool, films: &[FilmRow]) -> sqlx::Result<u64> {
    // A statement may not update the same row twice, and parallel writers (the upcoming sync)
    // must lock films in one order: first row of each id, by id.
    let films = in_id_order(films, |f| f.id);
    if films.is_empty() {
        return Ok(0);
    }

    let genre_ids: Vec<String> = films
        .iter()
        .map(|f| {
            let ids: Vec<String> = f.genre_ids.iter().map(i32::to_string).collect();
            format!("{{{}}}", ids.join(","))
        })
        .collect();

    let result = sqlx::query(
        "INSERT INTO catalog.films
             (id, title, original_title, release_date, poster_path, genre_ids,
              popularity, vote_average, vote_count, synced_at)
         SELECT id, title, original_title, release_date::date, poster_path,
                genre_ids::integer[], popularity, vote_average, vote_count, now()
         FROM UNNEST($1::bigint[], $2::text[], $3::text[], $4::text[], $5::text[],
                     $6::text[], $7::real[], $8::real[], $9::integer[])
              AS t(id, title, original_title, release_date, poster_path, genre_ids,
                   popularity, vote_average, vote_count)
         ORDER BY id
         ON CONFLICT (id) DO UPDATE SET
             title = EXCLUDED.title,
             original_title = EXCLUDED.original_title,
             release_date = EXCLUDED.release_date,
             poster_path = EXCLUDED.poster_path,
             genre_ids = EXCLUDED.genre_ids,
             popularity = EXCLUDED.popularity,
             vote_average = EXCLUDED.vote_average,
             vote_count = EXCLUDED.vote_count,
             synced_at = now()",
    )
    .bind(films.iter().map(|f| f.id).collect::<Vec<_>>())
    .bind(films.iter().map(|f| f.title.clone()).collect::<Vec<_>>())
    .bind(
        films
            .iter()
            .map(|f| f.original_title.clone())
            .collect::<Vec<_>>(),
    )
    .bind(
        films
            .iter()
            .map(|f| f.release_date.clone())
            .collect::<Vec<_>>(),
    )
    .bind(
        films
            .iter()
            .map(|f| f.poster_path.clone())
            .collect::<Vec<_>>(),
    )
    .bind(genre_ids)
    .bind(films.iter().map(|f| f.popularity).collect::<Vec<_>>())
    .bind(
        films
            .iter()
            .map(|f| f.vote_average.clamp(0.0, 10.0))
            .collect::<Vec<_>>(),
    )
    .bind(
        films
            .iter()
            .map(|f| f.vote_count.max(0))
            .collect::<Vec<_>>(),
    )
    .execute(db)
    .await?;
    Ok(result.rows_affected())
}

/// Ids of the `limit` most popular films of the list.
pub async fn most_popular_film_ids(db: &PgPool, limit: i64) -> sqlx::Result<Vec<i64>> {
    sqlx::query_scalar("SELECT id FROM catalog.films ORDER BY popularity DESC, id LIMIT $1")
        .bind(limit)
        .fetch_all(db)
        .await
}

/// Ids of the most popular released films with at least `min_votes` votes and an average of at
/// least `min_average`, most popular first.
pub async fn popular_film_ids(
    db: &PgPool,
    limit: i64,
    min_votes: i32,
    min_average: f32,
) -> sqlx::Result<Vec<i64>> {
    sqlx::query_scalar(
        "SELECT id FROM catalog.films
         WHERE release_date <= current_date
           AND vote_count >= $2
           AND vote_average >= $3
         ORDER BY popularity DESC, id
         LIMIT $1",
    )
    .bind(limit)
    .bind(min_votes)
    .bind(min_average)
    .fetch_all(db)
    .await
}

/// One row per known film of `ids`; unknown ids are left out.
#[derive(Debug, sqlx::FromRow)]
pub struct SummaryRow {
    pub id: i64,
    pub title: String,
    pub original_title: String,
    pub release_year: Option<i32>,
    pub poster_path: Option<String>,
    pub genres: Vec<String>,
    pub runtime_minutes: Option<i32>,
    pub director_ids: Option<Vec<i64>>,
    pub director_names: Option<Vec<String>>,
    /// `catalog.releases_tr`'s date (BG-CAT-01).
    pub turkish_date: Option<time::Date>,
    /// TMDB's primary date.
    pub primary_date: Option<time::Date>,
}

/// Summaries of the films in `ids` in one query. Reading them is not a page view, so
/// `last_viewed_at` is not touched.
pub async fn film_summaries(db: &PgPool, ids: &[i64]) -> sqlx::Result<Vec<SummaryRow>> {
    sqlx::query_as(
        "SELECT f.id, f.title, f.original_title,
                extract(year FROM f.release_date)::integer AS release_year,
                f.poster_path,
                ARRAY(SELECT g.name
                      FROM unnest(f.genre_ids) WITH ORDINALITY AS u(genre_id, ord)
                      JOIN catalog.genres g ON g.id = u.genre_id
                      ORDER BY u.ord) AS genres,
                d.runtime_minutes,
                directors.ids AS director_ids,
                directors.names AS director_names,
                r.release_date AS turkish_date,
                f.release_date AS primary_date
         FROM catalog.films f
         LEFT JOIN catalog.film_details d ON d.film_id = f.id
         LEFT JOIN catalog.releases_tr r ON r.film_id = f.id
         LEFT JOIN LATERAL (
             SELECT array_agg(p.id ORDER BY c.position, p.id) AS ids,
                    array_agg(p.name ORDER BY c.position, p.id) AS names
             FROM catalog.credits c
             JOIN catalog.people p ON p.id = c.person_id
             WHERE c.film_id = f.id AND c.kind = 'crew' AND c.job = 'Director'
         ) directors ON true
         WHERE f.id = ANY($1)",
    )
    .bind(ids)
    .fetch_all(db)
    .await
}

/// `(film, Turkish release date, TMDB's primary date)` of the films in `ids` that have either,
/// in one query.
pub async fn release_dates(
    db: &PgPool,
    ids: &[i64],
) -> sqlx::Result<Vec<(i64, Option<time::Date>, Option<time::Date>)>> {
    sqlx::query_as(
        "SELECT f.id, r.release_date, f.release_date
         FROM catalog.films f
         LEFT JOIN catalog.releases_tr r ON r.film_id = f.id
         WHERE f.id = ANY($1) AND coalesce(r.release_date, f.release_date) IS NOT NULL",
    )
    .bind(ids)
    .fetch_all(db)
    .await
}

/// Writes a film's details, credits, providers and Turkish release date in one transaction,
/// replacing what was stored before. A film already marked permanent stays permanent.
/// Returns the number of people rows written.
pub async fn save_details(db: &PgPool, details: &DetailsRows) -> sqlx::Result<u64> {
    let mut tx = db.begin().await?;
    let film_id = details.film_id;

    sqlx::query(
        "INSERT INTO catalog.film_details
             (film_id, overview, runtime_minutes, original_language, backdrop_path, permanent)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (film_id) DO UPDATE SET
             overview = EXCLUDED.overview,
             runtime_minutes = EXCLUDED.runtime_minutes,
             original_language = EXCLUDED.original_language,
             backdrop_path = EXCLUDED.backdrop_path,
             permanent = catalog.film_details.permanent OR EXCLUDED.permanent,
             last_viewed_at = CASE WHEN catalog.film_details.trimmed THEN now()
                                   ELSE catalog.film_details.last_viewed_at END,
             trimmed = false,
             fetched_at = now()",
    )
    .bind(film_id)
    .bind(&details.overview)
    .bind(details.runtime_minutes.filter(|minutes| *minutes > 0))
    .bind(&details.original_language)
    .bind(&details.backdrop_path)
    .bind(details.permanent)
    .execute(&mut *tx)
    .await?;

    let people = upsert_people(&mut tx, &details.people).await?;
    replace_credits(&mut tx, film_id, &details.credits).await?;
    upsert_providers(&mut tx, &details.providers).await?;
    replace_film_providers(&mut tx, film_id, &details.film_providers).await?;

    match &details.release_tr {
        Some((date, kind)) => {
            sqlx::query(
                "INSERT INTO catalog.releases_tr (film_id, release_date, release_type)
                 VALUES ($1, $2::date, $3)
                 ON CONFLICT (film_id) DO UPDATE SET
                     release_date = EXCLUDED.release_date,
                     release_type = EXCLUDED.release_type",
            )
            .bind(film_id)
            .bind(date)
            .bind(kind)
            .execute(&mut *tx)
            .await?;
        }
        None => {
            sqlx::query("DELETE FROM catalog.releases_tr WHERE film_id = $1")
                .bind(film_id)
                .execute(&mut *tx)
                .await?;
        }
    }

    tx.commit().await?;
    Ok(people)
}

/// The rows without repeated ids (the first one wins), sorted by id. People and providers are
/// shared by every film, and films by the import and the upcoming sync; an upsert locks its rows
/// in the order it inserts them: writing them in id order keeps two writers from locking the
/// same rows in opposite orders (deadlock). The upserts also say `ORDER BY id`, so the order
/// does not rest on Postgres reading `UNNEST` in array order.
fn in_id_order<T, K: Ord + Copy>(rows: &[T], id: impl Fn(&T) -> K) -> Vec<&T> {
    let mut rows: Vec<&T> = rows.iter().collect();
    rows.sort_by_key(|row| id(row));
    rows.dedup_by_key(|row| id(row));
    rows
}

async fn upsert_people(
    tx: &mut Transaction<'_, Postgres>,
    people: &[PersonRow],
) -> sqlx::Result<u64> {
    let people = in_id_order(people, |p| p.id);
    if people.is_empty() {
        return Ok(0);
    }
    // Biographies and birthdays come from the person page; they are not overwritten here.
    let result = sqlx::query(
        "INSERT INTO catalog.people (id, name, profile_path, known_for_department, popularity, synced_at)
         SELECT id, name, profile_path, known_for_department, popularity, now()
         FROM UNNEST($1::bigint[], $2::text[], $3::text[], $4::text[], $5::real[])
              AS t(id, name, profile_path, known_for_department, popularity)
         ORDER BY id
         ON CONFLICT (id) DO UPDATE SET
             name = EXCLUDED.name,
             profile_path = EXCLUDED.profile_path,
             known_for_department = EXCLUDED.known_for_department,
             popularity = EXCLUDED.popularity,
             synced_at = now()",
    )
    .bind(people.iter().map(|p| p.id).collect::<Vec<_>>())
    .bind(people.iter().map(|p| p.name.clone()).collect::<Vec<_>>())
    .bind(people.iter().map(|p| p.profile_path.clone()).collect::<Vec<_>>())
    .bind(
        people
            .iter()
            .map(|p| p.known_for_department.clone())
            .collect::<Vec<_>>(),
    )
    .bind(people.iter().map(|p| p.popularity).collect::<Vec<_>>())
    .execute(&mut **tx)
    .await?;
    Ok(result.rows_affected())
}

async fn replace_credits(
    tx: &mut Transaction<'_, Postgres>,
    film_id: i64,
    credits: &[CreditRow],
) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM catalog.credits WHERE film_id = $1")
        .bind(film_id)
        .execute(&mut **tx)
        .await?;

    let mut seen = HashSet::new();
    let credits: Vec<&CreditRow> = credits.iter().filter(|c| seen.insert(&c.id)).collect();
    if credits.is_empty() {
        return Ok(());
    }
    // A credit id that moved to another film keeps its row with the new film.
    sqlx::query(
        "INSERT INTO catalog.credits (id, film_id, person_id, kind, character, department, job, position)
         SELECT id, $1, person_id, kind, character, department, job, position
         FROM UNNEST($2::text[], $3::bigint[], $4::text[], $5::text[], $6::text[], $7::text[], $8::integer[])
              AS t(id, person_id, kind, character, department, job, position)
         ON CONFLICT (id) DO UPDATE SET
             film_id = EXCLUDED.film_id,
             person_id = EXCLUDED.person_id,
             kind = EXCLUDED.kind,
             character = EXCLUDED.character,
             department = EXCLUDED.department,
             job = EXCLUDED.job,
             position = EXCLUDED.position",
    )
    .bind(film_id)
    .bind(credits.iter().map(|c| c.id.clone()).collect::<Vec<_>>())
    .bind(credits.iter().map(|c| c.person_id).collect::<Vec<_>>())
    .bind(credits.iter().map(|c| c.kind.to_owned()).collect::<Vec<_>>())
    .bind(credits.iter().map(|c| c.character.clone()).collect::<Vec<_>>())
    .bind(credits.iter().map(|c| c.department.clone()).collect::<Vec<_>>())
    .bind(credits.iter().map(|c| c.job.clone()).collect::<Vec<_>>())
    .bind(credits.iter().map(|c| c.position).collect::<Vec<_>>())
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn upsert_providers(
    tx: &mut Transaction<'_, Postgres>,
    providers: &[ProviderRow],
) -> sqlx::Result<()> {
    let providers = in_id_order(providers, |p| p.id);
    if providers.is_empty() {
        return Ok(());
    }
    sqlx::query(
        "INSERT INTO catalog.providers (id, name, logo_path, display_priority)
         SELECT * FROM UNNEST($1::integer[], $2::text[], $3::text[], $4::integer[])
              AS t(id, name, logo_path, display_priority)
         ORDER BY id
         ON CONFLICT (id) DO UPDATE SET
             name = EXCLUDED.name,
             logo_path = EXCLUDED.logo_path,
             display_priority = EXCLUDED.display_priority",
    )
    .bind(providers.iter().map(|p| p.id).collect::<Vec<_>>())
    .bind(providers.iter().map(|p| p.name.clone()).collect::<Vec<_>>())
    .bind(
        providers
            .iter()
            .map(|p| p.logo_path.clone())
            .collect::<Vec<_>>(),
    )
    .bind(
        providers
            .iter()
            .map(|p| p.display_priority)
            .collect::<Vec<_>>(),
    )
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn replace_film_providers(
    tx: &mut Transaction<'_, Postgres>,
    film_id: i64,
    rows: &[FilmProviderRow],
) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM catalog.film_providers WHERE film_id = $1")
        .bind(film_id)
        .execute(&mut **tx)
        .await?;

    let mut seen = HashSet::new();
    let rows: Vec<&FilmProviderRow> = rows
        .iter()
        .filter(|r| seen.insert((r.country.clone(), r.kind, r.provider_id)))
        .collect();
    if rows.is_empty() {
        return Ok(());
    }
    sqlx::query(
        "INSERT INTO catalog.film_providers (film_id, country, kind, provider_id)
         SELECT $1, country, kind, provider_id
         FROM UNNEST($2::text[], $3::text[], $4::integer[]) AS t(country, kind, provider_id)",
    )
    .bind(film_id)
    .bind(rows.iter().map(|r| r.country.clone()).collect::<Vec<_>>())
    .bind(rows.iter().map(|r| r.kind.to_owned()).collect::<Vec<_>>())
    .bind(rows.iter().map(|r| r.provider_id).collect::<Vec<_>>())
    .execute(&mut **tx)
    .await?;
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// "Coming Soon" (WBS-6.1)
// ---------------------------------------------------------------------------------------------

/// Takes a film off "Coming Soon" until the next sync lists it again.
pub async fn unlist_upcoming_film(db: &PgPool, film_id: i64) -> sqlx::Result<()> {
    sqlx::query("UPDATE catalog.upcoming_films SET listed = false WHERE film_id = $1")
        .bind(film_id)
        .execute(db)
        .await?;
    Ok(())
}

/// Writes tonight's "Coming Soon" list in one transaction (design §4.2) and returns the number
/// of films it added to the film list:
///
/// - films not in the list yet are inserted and tracked with `added_by_sync`; films already
///   there keep their row as it is (the refresh updates it);
/// - tonight's films are `listed`, every other tracked film is not;
/// - a film the sync did not add stops being tracked once its date (Turkish, else primary) has
///   passed, or when it has no date at all.
pub async fn save_upcoming_list(
    db: &PgPool,
    films: &[FilmRow],
    today: time::Date,
) -> sqlx::Result<u64> {
    // By id, like `upsert_films`: the initial import may write the same films at the same time.
    let films = in_id_order(films, |f| f.id);
    let mut tx = db.begin().await?;
    let ids: Vec<i64> = films.iter().map(|f| f.id).collect();
    let genre_ids: Vec<String> = films
        .iter()
        .map(|f| {
            let ids: Vec<String> = f.genre_ids.iter().map(i32::to_string).collect();
            format!("{{{}}}", ids.join(","))
        })
        .collect();

    let added: Vec<i64> = sqlx::query_scalar(
        "INSERT INTO catalog.films
             (id, title, original_title, release_date, poster_path, genre_ids,
              popularity, vote_average, vote_count)
         SELECT id, title, original_title, release_date::date, poster_path,
                genre_ids::integer[], popularity, vote_average, vote_count
         FROM UNNEST($1::bigint[], $2::text[], $3::text[], $4::text[], $5::text[],
                     $6::text[], $7::real[], $8::real[], $9::integer[])
              AS t(id, title, original_title, release_date, poster_path, genre_ids,
                   popularity, vote_average, vote_count)
         ORDER BY id
         ON CONFLICT (id) DO NOTHING
         RETURNING id",
    )
    .bind(&ids)
    .bind(films.iter().map(|f| f.title.clone()).collect::<Vec<_>>())
    .bind(
        films
            .iter()
            .map(|f| f.original_title.clone())
            .collect::<Vec<_>>(),
    )
    .bind(
        films
            .iter()
            .map(|f| f.release_date.clone())
            .collect::<Vec<_>>(),
    )
    .bind(
        films
            .iter()
            .map(|f| f.poster_path.clone())
            .collect::<Vec<_>>(),
    )
    .bind(genre_ids)
    .bind(films.iter().map(|f| f.popularity).collect::<Vec<_>>())
    .bind(
        films
            .iter()
            .map(|f| f.vote_average.clamp(0.0, 10.0))
            .collect::<Vec<_>>(),
    )
    .bind(
        films
            .iter()
            .map(|f| f.vote_count.max(0))
            .collect::<Vec<_>>(),
    )
    .fetch_all(&mut *tx)
    .await?;

    sqlx::query("UPDATE catalog.upcoming_films SET listed = false WHERE listed")
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "INSERT INTO catalog.upcoming_films (film_id, listed, added_by_sync, last_listed_on)
         SELECT id, true, id = ANY($2), $3 FROM UNNEST($1::bigint[]) AS t(id)
         ON CONFLICT (film_id) DO UPDATE SET
             listed = true,
             last_listed_on = EXCLUDED.last_listed_on",
    )
    .bind(&ids)
    .bind(&added)
    .bind(today)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "DELETE FROM catalog.upcoming_films u
         WHERE NOT u.listed
           AND NOT u.added_by_sync
           AND coalesce(
                   (SELECT r.release_date FROM catalog.releases_tr r WHERE r.film_id = u.film_id),
                   (SELECT f.release_date FROM catalog.films f WHERE f.id = u.film_id),
                   '-infinity'::date
               ) < $1",
    )
    .bind(today)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(added.len() as u64)
}

/// `(id, title, original_title, poster_path, genre names, date, the date is Turkish)` of a film
/// on "Coming Soon".
pub type UpcomingRow = (
    i64,
    String,
    String,
    Option<String>,
    Vec<String>,
    time::Date,
    bool,
);

/// Tonight's "Coming Soon" films whose date (Turkish, else primary) is `today` or later,
/// month by month: in a month the films with a Turkish date first, then nearest first, then the
/// most popular (design §7). The films without a poster yet come after all the others, in the
/// same order, so the page and the Home shelf open on posters. Reads only the database (NFR-21).
pub async fn upcoming_films(
    db: &PgPool,
    today: time::Date,
    genre: Option<i32>,
    limit: i64,
    offset: i64,
) -> sqlx::Result<Vec<UpcomingRow>> {
    sqlx::query_as(
        "SELECT f.id, f.title, f.original_title, f.poster_path,
                ARRAY(SELECT g.name
                      FROM unnest(f.genre_ids) WITH ORDINALITY AS u(genre_id, ord)
                      JOIN catalog.genres g ON g.id = u.genre_id
                      ORDER BY u.ord),
                coalesce(r.release_date, f.release_date) AS day,
                r.release_date IS NOT NULL
         FROM catalog.upcoming_films u
         JOIN catalog.films f ON f.id = u.film_id
         LEFT JOIN catalog.releases_tr r ON r.film_id = f.id
         WHERE u.listed
           AND coalesce(r.release_date, f.release_date) >= $1
           AND ($2::integer IS NULL OR $2 = ANY (f.genre_ids))
         ORDER BY f.poster_path IS NULL,
                  date_trunc('month', coalesce(r.release_date, f.release_date)::timestamp),
                  r.release_date IS NULL, day, f.popularity DESC, f.id
         LIMIT $3 OFFSET $4",
    )
    .bind(today)
    .bind(genre)
    .bind(limit)
    .bind(offset)
    .fetch_all(db)
    .await
}

/// Records a release reminder for every film released on `today` (its Turkish date, else its
/// primary date) that has none yet, and returns those films (FR-06.7, FR-06.8). One statement,
/// so two runs at once cannot both claim a film.
pub async fn claim_release_reminders(db: &PgPool, today: time::Date) -> sqlx::Result<Vec<i64>> {
    sqlx::query_scalar(
        "INSERT INTO catalog.release_reminders (film_id, release_date)
         SELECT r.film_id, r.release_date
         FROM catalog.releases_tr r
         WHERE r.release_date = $1
         UNION ALL
         SELECT f.id, f.release_date
         FROM catalog.films f
         WHERE f.release_date = $1
           AND NOT EXISTS (SELECT 1 FROM catalog.releases_tr r WHERE r.film_id = f.id)
         ON CONFLICT (film_id) DO NOTHING
         RETURNING film_id",
    )
    .bind(today)
    .fetch_all(db)
    .await
}

/// `(film_id, date (Turkish, else primary), last_listed_on, vote_count)` of the films the
/// upcoming sync added that are off tonight's list: the clean-up's candidates (design §5).
pub async fn unlisted_added_films(
    db: &PgPool,
) -> sqlx::Result<Vec<(i64, Option<time::Date>, time::Date, i32)>> {
    sqlx::query_as(
        "SELECT u.film_id, coalesce(r.release_date, f.release_date), u.last_listed_on,
                f.vote_count
         FROM catalog.upcoming_films u
         JOIN catalog.films f ON f.id = u.film_id
         LEFT JOIN catalog.releases_tr r ON r.film_id = f.id
         WHERE NOT u.listed AND u.added_by_sync
         ORDER BY u.film_id",
    )
    .fetch_all(db)
    .await
}

/// Stops tracking a film; it stays in the catalogue.
pub async fn stop_tracking(db: &PgPool, film: i64) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM catalog.upcoming_films WHERE film_id = $1")
        .bind(film)
        .execute(db)
        .await?;
    Ok(())
}

/// Deletes a film the upcoming sync added, with its details, credits, providers, Turkish date,
/// `person_films` rows and tracking row (`CASCADE`), and the people left without credits and
/// without `person_films` rows (BG-CAT-07), in one transaction.
/// Returns `false` and changes nothing when another area uses the film: every key from another
/// area to `catalog.films` is `ON DELETE RESTRICT` (SEC-CAT-04).
pub async fn delete_unused_film(db: &PgPool, film: i64) -> sqlx::Result<bool> {
    let mut tx = db.begin().await?;
    let people: Vec<i64> =
        sqlx::query_scalar("SELECT DISTINCT person_id FROM catalog.credits WHERE film_id = $1")
            .bind(film)
            .fetch_all(&mut *tx)
            .await?;

    let deleted = sqlx::query("DELETE FROM catalog.films WHERE id = $1")
        .bind(film)
        .execute(&mut *tx)
        .await;
    match deleted {
        Ok(_) => {}
        Err(error)
            if error
                .as_database_error()
                .is_some_and(|e| e.is_foreign_key_violation()) =>
        {
            tx.rollback().await?;
            return Ok(false);
        }
        Err(error) => return Err(error),
    }

    delete_people_without_credits(&mut tx, &people).await?;
    tx.commit().await?;
    Ok(true)
}

/// Deletes those of `people` that have no credits left; returns how many. They are locked first,
/// in id order like the saves lock them (`in_id_order`), and their credits are checked again in
/// a second statement: a save that credited one of them meanwhile has committed by then, and
/// only a new statement sees its credit, which the delete would otherwise remove (`CASCADE`).
async fn delete_people_without_credits(
    tx: &mut Transaction<'_, Postgres>,
    people: &[i64],
) -> sqlx::Result<u64> {
    let locked: Vec<i64> = sqlx::query_scalar(
        "SELECT p.id FROM catalog.people p
         WHERE p.id = ANY($1)
           AND NOT EXISTS (SELECT 1 FROM catalog.credits c WHERE c.person_id = p.id)
         ORDER BY p.id
         FOR UPDATE",
    )
    .bind(people)
    .fetch_all(&mut **tx)
    .await?;
    let deleted = sqlx::query(
        "DELETE FROM catalog.people p
         WHERE p.id = ANY($1)
           AND NOT EXISTS (SELECT 1 FROM catalog.credits c WHERE c.person_id = p.id)
           AND NOT EXISTS (SELECT 1 FROM catalog.person_films pf WHERE pf.person_id = p.id)",
    )
    .bind(&locked)
    .execute(&mut **tx)
    .await?;
    Ok(deleted.rows_affected())
}

/// Trims up to `batch` non-permanent details not viewed for `days` days, or beyond the `max`
/// most recently viewed ones: deletes their texts, providers and credits except the directors',
/// then the people left without credits, in one transaction. What [`film_summaries`] reads (the
/// runtime and the directors) stays. Details a save is writing right now are skipped
/// (`SKIP LOCKED`) and taken on a later run. Returns `(details trimmed, people deleted)`.
pub async fn evict_unviewed_details(
    db: &PgPool,
    days: i32,
    max: i64,
    batch: i64,
) -> sqlx::Result<(u64, u64)> {
    let mut tx = db.begin().await?;
    let films: Vec<i64> = sqlx::query_scalar(
        "SELECT film_id FROM catalog.film_details
         WHERE NOT permanent AND NOT trimmed
           AND (last_viewed_at < now() - make_interval(days => $1)
                OR film_id IN (SELECT film_id FROM catalog.film_details
                               WHERE NOT permanent AND NOT trimmed
                               ORDER BY last_viewed_at DESC, film_id
                               OFFSET $2))
         ORDER BY film_id
         LIMIT $3
         FOR UPDATE SKIP LOCKED",
    )
    .bind(days)
    .bind(max)
    .bind(batch)
    .fetch_all(&mut *tx)
    .await?;
    if films.is_empty() {
        tx.commit().await?;
        return Ok((0, 0));
    }

    sqlx::query("DELETE FROM catalog.film_providers WHERE film_id = ANY($1)")
        .bind(&films)
        .execute(&mut *tx)
        .await?;
    let mut people: Vec<i64> = sqlx::query_scalar(
        "DELETE FROM catalog.credits
         WHERE film_id = ANY($1) AND job IS DISTINCT FROM 'Director'
         RETURNING person_id",
    )
    .bind(&films)
    .fetch_all(&mut *tx)
    .await?;
    people.sort_unstable();
    people.dedup();
    let details = sqlx::query(
        "UPDATE catalog.film_details SET overview = '', backdrop_path = NULL, trimmed = true
         WHERE film_id = ANY($1)",
    )
    .bind(&films)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    let people = delete_people_without_credits(&mut tx, &people).await?;
    tx.commit().await?;
    Ok((details, people))
}

/// `(film_id, added_by_sync)` of every film the upcoming sync refreshes.
pub async fn tracked_upcoming_films(db: &PgPool) -> sqlx::Result<Vec<(i64, bool)>> {
    sqlx::query_as("SELECT film_id, added_by_sync FROM catalog.upcoming_films ORDER BY film_id")
        .fetch_all(db)
        .await
}

/// Whether an upcoming sync succeeded in the last `hours` hours.
pub async fn upcoming_synced_within(db: &PgPool, hours: i32) -> sqlx::Result<bool> {
    sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM catalog.import_runs
             WHERE kind = 'upcoming' AND status = 'succeeded'
               AND finished_at > now() - make_interval(hours => $1))",
    )
    .bind(hours)
    .fetch_one(db)
    .await
}

/// Records the start of an importer run (FR-05.1).
pub async fn start_import_run(db: &PgPool, kind: &str) -> sqlx::Result<Uuid> {
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO catalog.import_runs (id, kind) VALUES ($1, $2)")
        .bind(id)
        .bind(kind)
        .execute(db)
        .await?;
    Ok(id)
}

/// Records the end of an importer run: succeeded when `error` is `None`, failed otherwise.
pub async fn finish_import_run(
    db: &PgPool,
    id: Uuid,
    films: u64,
    people: u64,
    error: Option<&str>,
) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE catalog.import_runs
         SET status = CASE WHEN $4::text IS NULL THEN 'succeeded' ELSE 'failed' END,
             finished_at = now(),
             films_upserted = $2,
             people_upserted = $3,
             error = $4
         WHERE id = $1",
    )
    .bind(id)
    .bind(i32::try_from(films).unwrap_or(i32::MAX))
    .bind(i32::try_from(people).unwrap_or(i32::MAX))
    .bind(error)
    .execute(db)
    .await?;
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Film API reads (WBS-5.2)
// ---------------------------------------------------------------------------------------------

/// Columns of a film card ([`CardRow`]), read from `catalog.films f`. The directors come from
/// the stored credits (BG-CAT-02), in credit order, served by `credits_film_idx`; empty without
/// stored details. Bounded by the callers' limits (20 a search page, 300 a filmography group).
const CARD_COLUMNS: &str = "f.id, f.title, f.original_title,
        extract(year FROM f.release_date)::integer AS release_year,
        f.poster_path,
        ARRAY(SELECT g.name
              FROM unnest(f.genre_ids) WITH ORDINALITY AS u(genre_id, ord)
              JOIN catalog.genres g ON g.id = u.genre_id
              ORDER BY u.ord) AS genres,
        ARRAY(SELECT p.id FROM catalog.credits c JOIN catalog.people p ON p.id = c.person_id
              WHERE c.film_id = f.id AND c.kind = 'crew' AND c.job = 'Director'
              ORDER BY c.position, p.id) AS director_ids,
        ARRAY(SELECT p.name FROM catalog.credits c JOIN catalog.people p ON p.id = c.person_id
              WHERE c.film_id = f.id AND c.kind = 'crew' AND c.job = 'Director'
              ORDER BY c.position, p.id) AS director_names";

/// One film card.
#[derive(Debug, sqlx::FromRow)]
pub struct CardRow {
    pub id: i64,
    pub title: String,
    pub original_title: String,
    pub release_year: Option<i32>,
    pub poster_path: Option<String>,
    pub genres: Vec<String>,
    pub director_ids: Vec<i64>,
    pub director_names: Vec<String>,
}

/// A film card with the person's character.
#[derive(Debug, sqlx::FromRow)]
pub struct ActedRow {
    #[sqlx(flatten)]
    pub card: CardRow,
    pub character: Option<String>,
}

/// Bound filters of a film search; `patterns` is `domain::search_patterns(text)`.
pub struct FilmSearchRows<'a> {
    pub text: Option<&'a str>,
    pub patterns: Option<&'a [String; 2]>,
    pub genres: &'a [i32],
    pub year_from: Option<i32>,
    pub year_to: Option<i32>,
    pub director: Option<i64>,
    pub actor: Option<i64>,
    /// `genre_match=any`: one of `genres` is enough (BG-CAT-04).
    pub any_genre: bool,
    pub sort: FilmSort,
    pub limit: i64,
    pub offset: i64,
}

/// The `WHERE` of a film search, shared by the page and its count (`$1`–`$9`).
const FILM_SEARCH_WHERE: &str = "($1::text IS NULL
                OR f.title ILIKE $2 OR f.original_title ILIKE $2
                OR f.title ILIKE $9 OR f.original_title ILIKE $9
                OR f.title % $1 OR f.original_title % $1)
           AND (cardinality($3::integer[]) = 0
                OR CASE WHEN $8 THEN f.genre_ids && $3 ELSE f.genre_ids @> $3 END)
           AND ($4::integer IS NULL OR f.release_date >= make_date($4, 1, 1))
           AND ($5::integer IS NULL OR f.release_date < make_date($5 + 1, 1, 1))
           AND ($6::bigint IS NULL OR EXISTS (
                SELECT 1 FROM catalog.credits c
                WHERE c.film_id = f.id AND c.person_id = $6
                  AND c.kind = 'crew' AND c.job = 'Director')
                OR EXISTS (
                SELECT 1 FROM catalog.person_films pf
                WHERE pf.film_id = f.id AND pf.person_id = $6 AND pf.role = 'director'))
           AND ($7::bigint IS NULL OR EXISTS (
                SELECT 1 FROM catalog.credits c
                WHERE c.film_id = f.id AND c.person_id = $7 AND c.kind = 'cast')
                OR EXISTS (
                SELECT 1 FROM catalog.person_films pf
                WHERE pf.film_id = f.id AND pf.person_id = $7 AND pf.role = 'cast'))";

/// The `ORDER BY` of a sort (BG-CAT-03): chosen from the closed enum, never from input text.
fn film_order(sort: FilmSort) -> &'static str {
    match sort {
        FilmSort::Relevance => {
            "CASE WHEN $1::text IS NULL THEN 0
                  ELSE (f.title ILIKE $2 OR f.original_title ILIKE $2
                        OR f.title ILIKE $9 OR f.original_title ILIKE $9)::integer END DESC,
             CASE WHEN $1::text IS NULL THEN 0
                  ELSE greatest(similarity(f.title, $1), similarity(f.original_title, $1)) END DESC,
             f.popularity DESC, f.id"
        }
        FilmSort::Newest => "f.release_date DESC NULLS LAST, f.popularity DESC, f.id",
        FilmSort::Rating => "f.vote_average DESC, f.vote_count DESC, f.id",
    }
}

/// Films matching a search and every filter, in the search's order. Relevance: with text,
/// substring matches first, then the closest titles (trigram similarity), then the most popular;
/// without text, the most popular first.
pub async fn search_films(db: &PgPool, search: &FilmSearchRows<'_>) -> sqlx::Result<Vec<CardRow>> {
    let order = film_order(search.sort);
    // Only constant fragments are formatted in; every value is a bind parameter.
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {CARD_COLUMNS}
         FROM catalog.films f
         WHERE {FILM_SEARCH_WHERE}
         ORDER BY {order}
         LIMIT $10 OFFSET $11"
    )))
    .bind(search.text)
    .bind(search.patterns.map(|[first, _]| first))
    .bind(search.genres)
    .bind(search.year_from)
    .bind(search.year_to)
    .bind(search.director)
    .bind(search.actor)
    .bind(search.any_genre)
    .bind(search.patterns.map(|[_, second]| second))
    .bind(search.limit)
    .bind(search.offset)
    .fetch_all(db)
    .await
}

/// How many films match the search, all pages together (BG-CAT-03).
pub async fn count_films(db: &PgPool, search: &FilmSearchRows<'_>) -> sqlx::Result<i64> {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT count(*) FROM catalog.films f WHERE {FILM_SEARCH_WHERE}"
    )))
    .bind(search.text)
    .bind(search.patterns.map(|[first, _]| first))
    .bind(search.genres)
    .bind(search.year_from)
    .bind(search.year_to)
    .bind(search.director)
    .bind(search.actor)
    .bind(search.any_genre)
    .bind(search.patterns.map(|[_, second]| second))
    .fetch_one(db)
    .await
}

/// `(id, name, profile_path, known_for_department)`
pub type PersonCardRow = (i64, String, Option<String>, Option<String>);

/// People whose name contains `text` or is close to it, best match first. `role`: only people
/// with a director (`crew` / `Director`) or a cast credit (BG-CAT-05); `credits_person_idx`
/// serves the check.
pub async fn search_people(
    db: &PgPool,
    text: &str,
    patterns: &[String; 2],
    role: Option<PersonRole>,
    limit: i64,
) -> sqlx::Result<Vec<PersonCardRow>> {
    let role = role.map(|role| match role {
        PersonRole::Director => "director",
        PersonRole::Actor => "actor",
    });
    sqlx::query_as(
        "SELECT p.id, p.name, p.profile_path, p.known_for_department
         FROM catalog.people p
         WHERE (p.name ILIKE $2 OR p.name ILIKE $3 OR p.name % $1)
           AND ($5::text IS NULL
                OR EXISTS (
                    SELECT 1 FROM catalog.credits c
                    WHERE c.person_id = p.id
                      AND CASE WHEN $5 = 'director' THEN c.kind = 'crew' AND c.job = 'Director'
                               ELSE c.kind = 'cast' END)
                OR EXISTS (
                    SELECT 1 FROM catalog.person_films pf
                    WHERE pf.person_id = p.id
                      AND pf.role = CASE WHEN $5 = 'director' THEN 'director' ELSE 'cast' END))
         ORDER BY (p.name ILIKE $2 OR p.name ILIKE $3) DESC, similarity(p.name, $1) DESC,
                  p.popularity DESC, p.id
         LIMIT $4",
    )
    .bind(text)
    .bind(&patterns[0])
    .bind(&patterns[1])
    .bind(limit)
    .bind(role)
    .fetch_all(db)
    .await
}

/// `(Turkish date, primary date)` of a film; `None` when it is not in the catalogue.
pub async fn film_release_dates(
    db: &PgPool,
    film: i64,
) -> sqlx::Result<Option<(Option<time::Date>, Option<time::Date>)>> {
    sqlx::query_as(
        "SELECT r.release_date, f.release_date
         FROM catalog.films f
         LEFT JOIN catalog.releases_tr r ON r.film_id = f.id
         WHERE f.id = $1",
    )
    .bind(film)
    .fetch_optional(db)
    .await
}

pub async fn genres(db: &PgPool) -> sqlx::Result<Vec<(i32, String)>> {
    sqlx::query_as("SELECT id, name FROM catalog.genres ORDER BY name, id")
        .fetch_all(db)
        .await
}

/// The genres of tonight's "Coming Soon" films dated `today` or later, by name.
pub async fn upcoming_genres(db: &PgPool, today: time::Date) -> sqlx::Result<Vec<(i32, String)>> {
    sqlx::query_as(
        "SELECT g.id, g.name
         FROM catalog.genres g
         WHERE g.id IN (
             SELECT unnest(f.genre_ids)
             FROM catalog.upcoming_films u
             JOIN catalog.films f ON f.id = u.film_id
             LEFT JOIN catalog.releases_tr r ON r.film_id = f.id
             WHERE u.listed AND coalesce(r.release_date, f.release_date) >= $1)
         ORDER BY g.name, g.id",
    )
    .bind(today)
    .fetch_all(db)
    .await
}

/// `None`: the film is not in the catalogue. Otherwise whether its page should fetch the details
/// now: none are stored or the clean-up trimmed them, and no failed fetch is waiting for its next try.
pub async fn film_needs_details(db: &PgPool, film: i64) -> sqlx::Result<Option<bool>> {
    sqlx::query_scalar(
        "SELECT (f.details_retry_at IS NULL OR f.details_retry_at <= now())
                AND NOT EXISTS (SELECT 1 FROM catalog.film_details d
                                WHERE d.film_id = f.id AND NOT d.trimmed)
         FROM catalog.films f WHERE f.id = $1",
    )
    .bind(film)
    .fetch_optional(db)
    .await
}

/// After a failed fetch: the film's page does not ask TMDB again for `minutes`.
pub async fn film_retry_after(db: &PgPool, film: i64, minutes: i32) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE catalog.films SET details_retry_at = now() + make_interval(mins => $2)
         WHERE id = $1",
    )
    .bind(film)
    .bind(minutes)
    .execute(db)
    .await?;
    Ok(())
}

/// After a failed fetch: the person's page does not ask TMDB again for `minutes`.
pub async fn person_retry_after(db: &PgPool, person: i64, minutes: i32) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE catalog.people SET details_retry_at = now() + make_interval(mins => $2)
         WHERE id = $1",
    )
    .bind(person)
    .bind(minutes)
    .execute(db)
    .await?;
    Ok(())
}

/// `(overview, backdrop_path)` of a film with stored details; `None` after the clean-up trimmed them.
pub async fn film_details(
    db: &PgPool,
    film: i64,
) -> sqlx::Result<Option<(String, Option<String>)>> {
    sqlx::query_as(
        "SELECT overview, backdrop_path FROM catalog.film_details
         WHERE film_id = $1 AND NOT trimmed",
    )
    .bind(film)
    .fetch_optional(db)
    .await
}

/// `(person id, name, character, profile_path)`
pub type CastRow = (i64, String, Option<String>, Option<String>);

/// The main cast of a film, in billing order.
pub async fn film_cast(db: &PgPool, film: i64, limit: i64) -> sqlx::Result<Vec<CastRow>> {
    sqlx::query_as(
        "SELECT p.id, p.name, c.character, p.profile_path
         FROM catalog.credits c
         JOIN catalog.people p ON p.id = c.person_id
         WHERE c.film_id = $1 AND c.kind = 'cast'
         ORDER BY c.position, p.id
         LIMIT $2",
    )
    .bind(film)
    .bind(limit)
    .fetch_all(db)
    .await
}

/// The directors of a film with their photos, in credit order (`character` is always `None`).
/// The film card's directors carry no photo; the film page shows them first in its cast row.
pub async fn film_directors(db: &PgPool, film: i64) -> sqlx::Result<Vec<CastRow>> {
    sqlx::query_as(
        "SELECT p.id, p.name, NULL::text AS character, p.profile_path
         FROM catalog.credits c
         JOIN catalog.people p ON p.id = c.person_id
         WHERE c.film_id = $1 AND c.kind = 'crew' AND c.job = 'Director'
         ORDER BY c.position, p.id",
    )
    .bind(film)
    .fetch_all(db)
    .await
}

/// A provider's name, kind, logo path, display priority and id.
type OfferRow = (String, String, Option<String>, i32, i32);

/// Every way `film` is offered in `country`, one per provider and kind.
pub async fn film_providers(
    db: &PgPool,
    film: i64,
    country: &str,
) -> sqlx::Result<Vec<ProviderOffer>> {
    let rows: Vec<OfferRow> = sqlx::query_as(
        "SELECT pr.name, fp.kind, pr.logo_path, pr.display_priority, pr.id
         FROM catalog.film_providers fp
         JOIN catalog.providers pr ON pr.id = fp.provider_id
         WHERE fp.film_id = $1 AND fp.country = $2",
    )
    .bind(film)
    .bind(country)
    .fetch_all(db)
    .await?;
    rows.into_iter().map(offer).collect()
}

/// A film's id and title, then the columns of [`OfferRow`].
type FilmOfferRow = (i64, String, String, String, Option<String>, i32, i32);

/// `(film, title, offer)` of every way each film in `ids` is offered in `country`, in one query.
pub async fn films_providers(
    db: &PgPool,
    ids: &[i64],
    country: &str,
) -> sqlx::Result<Vec<(i64, String, ProviderOffer)>> {
    let rows: Vec<FilmOfferRow> = sqlx::query_as(
        "SELECT f.id, f.title, pr.name, fp.kind, pr.logo_path, pr.display_priority, pr.id
         FROM catalog.film_providers fp
         JOIN catalog.films f ON f.id = fp.film_id
         JOIN catalog.providers pr ON pr.id = fp.provider_id
         WHERE fp.film_id = ANY($1) AND fp.country = $2",
    )
    .bind(ids)
    .bind(country)
    .fetch_all(db)
    .await?;
    rows.into_iter()
        .map(|(film, title, name, kind, logo_path, priority, id)| {
            Ok((film, title, offer((name, kind, logo_path, priority, id))?))
        })
        .collect()
}

fn offer(
    (name, kind, logo_path, display_priority, provider_id): OfferRow,
) -> sqlx::Result<ProviderOffer> {
    // The table's CHECK allows only the known kinds.
    let kind = ProviderKind::from_stored(&kind)
        .ok_or_else(|| sqlx::Error::Decode(format!("unknown provider kind {kind}").into()))?;
    Ok(ProviderOffer {
        name,
        kind,
        logo_path,
        display_priority,
        provider_id,
    })
}

/// Records that a film page was opened: `last_viewed_at` of non-permanent details moves at most
/// once a day, so the clean-up keeps films people still open (FR-05.14).
pub async fn touch_film_view(db: &PgPool, film: i64) -> sqlx::Result<()> {
    sqlx::query(
        "UPDATE catalog.film_details SET last_viewed_at = now()
         WHERE film_id = $1 AND NOT permanent AND last_viewed_at < now() - interval '1 day'",
    )
    .bind(film)
    .execute(db)
    .await?;
    Ok(())
}

/// `(id, name, biography, profile_path, birthday, deathday, fetch the details now)`; dates as
/// `YYYY-MM-DD`.
/// A person page's stored row.
#[derive(Debug, sqlx::FromRow)]
pub struct PersonPageRow {
    pub id: i64,
    pub name: String,
    pub biography: String,
    pub profile_path: Option<String>,
    pub birthday: Option<String>,
    pub deathday: Option<String>,
    /// TMDB's department (BG-CAT-06).
    pub known_for_department: Option<String>,
    pub details_fetched: bool,
    /// The filmography was fetched within 30 days (BG-CAT-07).
    pub filmography_fresh: bool,
    /// No failed fetch asks to wait (SR-11).
    pub retry_due: bool,
}

pub async fn person(db: &PgPool, id: i64) -> sqlx::Result<Option<PersonPageRow>> {
    sqlx::query_as(
        "SELECT id, name, biography, profile_path,
                to_char(birthday, 'YYYY-MM-DD') AS birthday,
                to_char(deathday, 'YYYY-MM-DD') AS deathday,
                known_for_department,
                details_fetched_at IS NOT NULL AS details_fetched,
                coalesce(filmography_fetched_at > now() - interval '30 days', false)
                    AS filmography_fresh,
                (details_retry_at IS NULL OR details_retry_at <= now()) AS retry_due
         FROM catalog.people WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(db)
    .await
}

/// One film of a person's TMDB credits: `role` is `director` or `cast`; `character` only for
/// cast.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonFilm {
    pub film_id: i64,
    pub role: &'static str,
    pub character: Option<String>,
}

/// Most `person_films` rows kept for one person (TMDB's order).
pub const PERSON_FILMS_MAX: usize = 1000;

/// Stores what the person page fetched from TMDB in one transaction (BG-CAT-07): biography and
/// dates (`YYYY-MM-DD` or `None`), and the person's films replaced by those of `films` that are in
/// the film list. Lock order as the upcoming clean-up's (film, then `person_films`, then people):
/// the films first (`FOR KEY SHARE`, id order), then the person's rows, then the person.
pub async fn save_person_page(
    db: &PgPool,
    id: i64,
    biography: &str,
    birthday: Option<&str>,
    deathday: Option<&str>,
    films: &[PersonFilm],
) -> sqlx::Result<()> {
    let films = &films[..films.len().min(PERSON_FILMS_MAX)];
    let film_ids: Vec<i64> = films.iter().map(|film| film.film_id).collect();
    let mut tx = db.begin().await?;
    sqlx::query("SELECT id FROM catalog.films WHERE id = ANY($1) ORDER BY id FOR KEY SHARE")
        .bind(&film_ids)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM catalog.person_films WHERE person_id = $1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    sqlx::query(
        "INSERT INTO catalog.person_films (person_id, film_id, role, character)
         SELECT $1, t.film_id, t.role, t.character
         FROM UNNEST($2::bigint[], $3::text[], $4::text[]) AS t(film_id, role, character)
         JOIN catalog.films f ON f.id = t.film_id
         ON CONFLICT DO NOTHING",
    )
    .bind(id)
    .bind(&film_ids)
    .bind(films.iter().map(|film| film.role).collect::<Vec<_>>())
    .bind(
        films
            .iter()
            .map(|film| film.character.clone())
            .collect::<Vec<_>>(),
    )
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "UPDATE catalog.people
         SET biography = $2, birthday = $3::date, deathday = $4::date,
             details_fetched_at = now(), filmography_fetched_at = now()
         WHERE id = $1",
    )
    .bind(id)
    .bind(biography)
    .bind(birthday)
    .bind(deathday)
    .execute(&mut *tx)
    .await?;
    tx.commit().await
}

/// Most films one filmography group lists.
const FILMOGRAPHY_LIMIT: i64 = 300;

/// Films the person directed, newest release first: a stored credit or TMDB's
/// `movie_credits` (`person_films`, BG-CAT-07) says so.
pub async fn person_directed(db: &PgPool, person: i64) -> sqlx::Result<Vec<CardRow>> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {CARD_COLUMNS}
         FROM catalog.films f
         WHERE f.id IN (SELECT c.film_id FROM catalog.credits c
                        WHERE c.person_id = $1 AND c.kind = 'crew' AND c.job = 'Director'
                        UNION
                        SELECT pf.film_id FROM catalog.person_films pf
                        WHERE pf.person_id = $1 AND pf.role = 'director')
         ORDER BY f.release_date DESC NULLS LAST, f.id
         LIMIT {FILMOGRAPHY_LIMIT}"
    )))
    .bind(person)
    .fetch_all(db)
    .await
}

/// Films the person acted in, newest release first, with their first-billed character from the
/// stored credits, else from TMDB's `movie_credits` (`person_films`, BG-CAT-07).
pub async fn person_acted(db: &PgPool, person: i64) -> sqlx::Result<Vec<ActedRow>> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {CARD_COLUMNS},
                coalesce(
                    (SELECT c.character FROM catalog.credits c
                     WHERE c.film_id = f.id AND c.person_id = $1 AND c.kind = 'cast'
                     ORDER BY c.position LIMIT 1),
                    (SELECT pf.character FROM catalog.person_films pf
                     WHERE pf.film_id = f.id AND pf.person_id = $1 AND pf.role = 'cast'))
                    AS character
         FROM catalog.films f
         WHERE f.id IN (SELECT c.film_id FROM catalog.credits c
                        WHERE c.person_id = $1 AND c.kind = 'cast'
                        UNION
                        SELECT pf.film_id FROM catalog.person_films pf
                        WHERE pf.person_id = $1 AND pf.role = 'cast')
         ORDER BY f.release_date DESC NULLS LAST, f.id
         LIMIT {FILMOGRAPHY_LIMIT}"
    )))
    .bind(person)
    .fetch_all(db)
    .await
}
