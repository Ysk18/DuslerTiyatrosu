//! SQL of the catalog area. Every query targets the `catalog` schema only
//! (`scripts/check-schema-boundaries.sh` enforces this in CI).
//!
//! Bulk writes pass one array per column and `UNNEST` them, so a page of films or a film's
//! credits is one statement. Dates travel as `YYYY-MM-DD` text and are cast in SQL.

use std::collections::HashSet;

use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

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
    // A statement may not update the same row twice: keep the first of each id.
    let mut seen = HashSet::new();
    let films: Vec<&FilmRow> = films.iter().filter(|f| seen.insert(f.id)).collect();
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

/// One row per known film of `ids`: `(id, title, original_title, release_year, poster_path,
/// genre names, runtime, director ids, director names)`. Unknown ids are left out.
pub type SummaryRow = (
    i64,
    String,
    String,
    Option<i32>,
    Option<String>,
    Vec<String>,
    Option<i32>,
    Option<Vec<i64>>,
    Option<Vec<String>>,
);

/// Summaries of the films in `ids` in one query. Reading them is not a page view, so
/// `last_viewed_at` is not touched.
pub async fn film_summaries(db: &PgPool, ids: &[i64]) -> sqlx::Result<Vec<SummaryRow>> {
    sqlx::query_as(
        "SELECT f.id, f.title, f.original_title,
                extract(year FROM f.release_date)::integer,
                f.poster_path,
                ARRAY(SELECT g.name
                      FROM unnest(f.genre_ids) WITH ORDINALITY AS u(genre_id, ord)
                      JOIN catalog.genres g ON g.id = u.genre_id
                      ORDER BY u.ord),
                d.runtime_minutes,
                directors.ids,
                directors.names
         FROM catalog.films f
         LEFT JOIN catalog.film_details d ON d.film_id = f.id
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

async fn upsert_people(
    tx: &mut Transaction<'_, Postgres>,
    people: &[PersonRow],
) -> sqlx::Result<u64> {
    let mut seen = HashSet::new();
    let people: Vec<&PersonRow> = people.iter().filter(|p| seen.insert(p.id)).collect();
    if people.is_empty() {
        return Ok(0);
    }
    // Biographies and birthdays come from the person page; they are not overwritten here.
    let result = sqlx::query(
        "INSERT INTO catalog.people (id, name, profile_path, known_for_department, popularity, synced_at)
         SELECT id, name, profile_path, known_for_department, popularity, now()
         FROM UNNEST($1::bigint[], $2::text[], $3::text[], $4::text[], $5::real[])
              AS t(id, name, profile_path, known_for_department, popularity)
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
    let mut seen = HashSet::new();
    let providers: Vec<&ProviderRow> = providers.iter().filter(|p| seen.insert(p.id)).collect();
    if providers.is_empty() {
        return Ok(());
    }
    sqlx::query(
        "INSERT INTO catalog.providers (id, name, logo_path, display_priority)
         SELECT * FROM UNNEST($1::integer[], $2::text[], $3::text[], $4::integer[])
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
