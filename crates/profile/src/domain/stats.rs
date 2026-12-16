//! Yearly statistics (FR-08.8): pure counting over one user's viewings of one year. The service
//! reads the viewings from the diary and the film data (runtime, genres, directors) from
//! catalog; everything here is plain arithmetic, so the hand-calculated test values are exact.
//!
//! Rules (profile API design §10):
//! - A viewing belongs to the year of its watch date (`watched_on`), not to the day it was logged.
//! - `films` counts each film once, however often it was watched that year; `viewings` counts
//!   every diary entry, so a rewatch adds a viewing but not a film.
//! - Watch time adds the runtime once per viewing: watching a film twice takes twice the time.
//! - Films per month count viewings in the month of their watch date.
//! - The rating distribution counts each film of the year once, with the user's current rating
//!   (the one on the shelves), so changing or removing a rating changes it (FR-08.4).
//! - Genres and directors count films, not viewings, and are ranked by that count.

use std::collections::HashMap;

use kernel::{AppError, FilmId, PersonId};

/// The years a watch date can have (`YYYY-MM-DD`).
pub const MIN_YEAR: i32 = 1;
pub const MAX_YEAR: i32 = 9999;

/// The most genres and directors an answer lists.
pub const TOP_GENRES: usize = 10;
pub const TOP_DIRECTORS: usize = 10;

/// The most films in a year's "highest rated" (BG-PROF-16).
pub const TOP_RATED: usize = 6;

/// A year from [`MIN_YEAR`] to [`MAX_YEAR`]; a year without viewings is valid and counts zero.
pub fn check_year(year: i32) -> Result<(), AppError> {
    if (MIN_YEAR..=MAX_YEAR).contains(&year) {
        Ok(())
    } else {
        Err(AppError::Validation(format!(
            "The year must be from {MIN_YEAR} to {MAX_YEAR}."
        )))
    }
}

/// One film watched in the year, with what the statistics need of it.
#[derive(Debug, Clone, PartialEq)]
pub struct WatchedFilm {
    /// Diary entries of the film in the year (at least one).
    pub viewings: u32,
    /// The user's current rating in half stars (1–10).
    pub half_stars: Option<i16>,
    /// `None` when catalog does not know it.
    pub runtime_minutes: Option<i32>,
    pub genres: Vec<String>,
    pub directors: Vec<(PersonId, String)>,
}

/// A genre and the number of films of the year that have it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenreCount {
    pub name: String,
    pub films: u32,
}

/// A director and the number of films of the year they directed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectorCount {
    pub id: PersonId,
    pub name: String,
    pub films: u32,
}

/// The statistics of one year (FR-08.8).
#[derive(Debug, Clone, PartialEq)]
pub struct YearStats {
    pub year: i32,
    /// Different films watched.
    pub films: u32,
    /// Diary entries, rewatches included.
    pub viewings: u32,
    /// Runtime of every viewing, in minutes; the apps show hours.
    pub minutes: i64,
    /// Viewings whose film has no known runtime, so `minutes` is a lower bound when this is
    /// not zero.
    pub viewings_without_runtime: u32,
    /// Viewings per month, January first.
    pub per_month: [u32; 12],
    /// Films per current rating: index 0 is 0.5 stars, index 9 is 5 stars.
    pub ratings: [u32; 10],
    /// Films of the year without a current rating.
    pub unrated_films: u32,
    /// Most films first, then by name; at most [`TOP_GENRES`].
    pub genres: Vec<GenreCount>,
    /// Most films first, then by name; at most [`TOP_DIRECTORS`].
    pub directors: Vec<DirectorCount>,
}

/// Counts the statistics of `year` from its films and its viewings per month
/// (`(month 1–12, viewings)`).
pub fn year_stats(year: i32, films: &[WatchedFilm], months: &[(i32, i64)]) -> YearStats {
    let mut per_month = [0u32; 12];
    for &(month, viewings) in months {
        if let Some(slot) = usize::try_from(month - 1)
            .ok()
            .and_then(|i| per_month.get_mut(i))
        {
            *slot += u32::try_from(viewings).unwrap_or(u32::MAX);
        }
    }

    let mut ratings = [0u32; 10];
    let mut unrated_films = 0;
    let mut minutes = 0i64;
    let mut viewings = 0u32;
    let mut viewings_without_runtime = 0u32;
    let mut genres: HashMap<&str, u32> = HashMap::new();
    let mut directors: HashMap<PersonId, (&str, u32)> = HashMap::new();
    for film in films {
        viewings += film.viewings;
        match film.runtime_minutes {
            Some(runtime) => minutes += i64::from(runtime) * i64::from(film.viewings),
            None => viewings_without_runtime += film.viewings,
        }
        match film
            .half_stars
            .and_then(|half| usize::try_from(half - 1).ok())
            .and_then(|i| ratings.get_mut(i))
        {
            Some(slot) => *slot += 1,
            None => unrated_films += 1,
        }
        // A genre or director listed twice for one film still counts that film once.
        let mut film_genres: Vec<&str> = film.genres.iter().map(String::as_str).collect();
        film_genres.sort_unstable();
        film_genres.dedup();
        for genre in film_genres {
            *genres.entry(genre).or_default() += 1;
        }
        let mut film_directors: Vec<&(PersonId, String)> = film.directors.iter().collect();
        film_directors.sort_unstable_by_key(|(id, _)| id.0);
        film_directors.dedup_by_key(|(id, _)| id.0);
        for (id, name) in film_directors {
            directors.entry(*id).or_insert((name, 0)).1 += 1;
        }
    }

    let mut genres: Vec<GenreCount> = genres
        .into_iter()
        .map(|(name, films)| GenreCount {
            name: name.to_owned(),
            films,
        })
        .collect();
    genres.sort_by(|a, b| b.films.cmp(&a.films).then_with(|| a.name.cmp(&b.name)));
    genres.truncate(TOP_GENRES);

    let mut directors: Vec<DirectorCount> = directors
        .into_iter()
        .map(|(id, (name, films))| DirectorCount {
            id,
            name: name.to_owned(),
            films,
        })
        .collect();
    directors.sort_by(|a, b| {
        b.films
            .cmp(&a.films)
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.id.0.cmp(&b.id.0))
    });
    directors.truncate(TOP_DIRECTORS);

    YearStats {
        year,
        films: u32::try_from(films.len()).unwrap_or(u32::MAX),
        viewings,
        minutes,
        viewings_without_runtime,
        per_month,
        ratings,
        unrated_films,
        genres,
        directors,
    }
}

/// A year's best-rated films from `(film, current half stars, latest watch date in the year as
/// YYYY-MM-DD)`: the highest rating first, then the latest watch, then the higher film id; at
/// most [`TOP_RATED`] (BG-PROF-16).
pub fn top_rated(rated: &[(FilmId, i16, String)]) -> Vec<(FilmId, i16)> {
    let mut ranked: Vec<&(FilmId, i16, String)> = rated.iter().collect();
    // YYYY-MM-DD sorts as text in date order.
    ranked.sort_by(|a, b| {
        b.1.cmp(&a.1)
            .then_with(|| b.2.cmp(&a.2))
            .then_with(|| b.0.cmp(&a.0))
    });
    ranked
        .into_iter()
        .take(TOP_RATED)
        .map(|(film, half_stars, _)| (*film, *half_stars))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_rated_orders_by_rating_then_latest_watch() {
        let rows = [
            (FilmId(1), 8, "2025-03-01".to_owned()),
            (FilmId(2), 10, "2025-01-01".to_owned()),
            (FilmId(3), 8, "2025-06-01".to_owned()),
            (FilmId(4), 8, "2025-06-01".to_owned()),
            (FilmId(5), 2, "2025-12-01".to_owned()),
            (FilmId(6), 6, "2025-02-01".to_owned()),
            (FilmId(7), 4, "2025-02-01".to_owned()),
        ];
        let ranked: Vec<(i64, i16)> = top_rated(&rows)
            .into_iter()
            .map(|(film, half_stars)| (film.0, half_stars))
            .collect();
        // 5 stars first; among 4 stars the latest watch, then the higher film id; at most six.
        assert_eq!(ranked, [(2, 10), (4, 8), (3, 8), (1, 8), (6, 6), (7, 4)]);
        assert_eq!(TOP_RATED, 6);
        assert!(top_rated(&[]).is_empty());
    }

    fn film(
        viewings: u32,
        half_stars: Option<i16>,
        runtime: Option<i32>,
        genres: &[&str],
        directors: &[(i64, &str)],
    ) -> WatchedFilm {
        WatchedFilm {
            viewings,
            half_stars,
            runtime_minutes: runtime,
            genres: genres.iter().map(|genre| (*genre).to_owned()).collect(),
            directors: directors
                .iter()
                .map(|(id, name)| (PersonId(*id), (*name).to_owned()))
                .collect(),
        }
    }

    #[test]
    fn years_outside_the_date_format_are_refused() {
        assert!(check_year(0).is_err());
        assert!(check_year(10_000).is_err());
        assert!(check_year(-2026).is_err());
        assert!(check_year(1).is_ok());
        assert!(check_year(2026).is_ok());
        assert!(check_year(9999).is_ok());
    }

    #[test]
    fn an_empty_year_counts_zero() {
        let stats = year_stats(2026, &[], &[]);
        assert_eq!(stats.films, 0);
        assert_eq!(stats.viewings, 0);
        assert_eq!(stats.minutes, 0);
        assert_eq!(stats.per_month, [0; 12]);
        assert_eq!(stats.ratings, [0; 10]);
        assert_eq!(stats.unrated_films, 0);
        assert!(stats.genres.is_empty());
        assert!(stats.directors.is_empty());
    }

    #[test]
    fn a_rewatch_adds_a_viewing_and_its_time_but_not_a_film() {
        let stats = year_stats(
            2026,
            &[
                film(2, Some(9), Some(120), &["Drama"], &[(1, "A")]),
                film(1, None, Some(90), &["Drama"], &[(1, "A")]),
            ],
            &[(1, 2), (3, 1)],
        );
        assert_eq!(stats.films, 2);
        assert_eq!(stats.viewings, 3);
        assert_eq!(stats.minutes, 2 * 120 + 90);
        assert_eq!(stats.per_month[0], 2);
        assert_eq!(stats.per_month[2], 1);
        // Genres and directors count films, not viewings.
        assert_eq!(
            stats.genres,
            vec![GenreCount {
                name: "Drama".to_owned(),
                films: 2
            }]
        );
        assert_eq!(stats.directors[0].films, 2);
    }

    #[test]
    fn unknown_runtimes_are_counted_apart() {
        let stats = year_stats(2026, &[film(3, None, None, &[], &[])], &[(5, 3)]);
        assert_eq!(stats.minutes, 0);
        assert_eq!(stats.viewings_without_runtime, 3);
    }

    #[test]
    fn the_rating_distribution_counts_films_by_current_rating() {
        let stats = year_stats(
            2026,
            &[
                film(1, Some(1), None, &[], &[]),
                film(4, Some(10), None, &[], &[]),
                film(1, Some(10), None, &[], &[]),
                film(1, None, None, &[], &[]),
            ],
            &[],
        );
        let mut expected = [0; 10];
        expected[0] = 1;
        expected[9] = 2;
        assert_eq!(stats.ratings, expected);
        assert_eq!(stats.unrated_films, 1);
    }

    #[test]
    fn genres_and_directors_rank_by_films_then_name_and_are_bounded() {
        let many: Vec<String> = (0..15).map(|i| format!("G{i:02}")).collect();
        let many: Vec<&str> = many.iter().map(String::as_str).collect();
        let stats = year_stats(
            2026,
            &[
                film(1, None, None, &many, &[(2, "Zed"), (3, "Amy")]),
                film(1, None, None, &["G14", "G14"], &[(2, "Zed"), (2, "Zed")]),
            ],
            &[],
        );
        assert_eq!(stats.genres.len(), TOP_GENRES);
        assert_eq!(stats.genres[0].name, "G14");
        assert_eq!(stats.genres[0].films, 2);
        assert_eq!(stats.genres[1].name, "G00");
        assert_eq!(
            stats.directors,
            vec![
                DirectorCount {
                    id: PersonId(2),
                    name: "Zed".to_owned(),
                    films: 2
                },
                DirectorCount {
                    id: PersonId(3),
                    name: "Amy".to_owned(),
                    films: 1
                },
            ]
        );
    }

    #[test]
    fn months_outside_one_to_twelve_are_ignored() {
        let stats = year_stats(2026, &[], &[(0, 4), (13, 4), (12, 2)]);
        assert_eq!(stats.per_month[11], 2);
        assert_eq!(stats.per_month.iter().sum::<u32>(), 2);
    }
}
