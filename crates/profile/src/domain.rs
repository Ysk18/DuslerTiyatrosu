//! Pure business rules of the profile area: plain Rust, no database, HTTP or async.

use std::collections::HashSet;

use kernel::{AppError, FilmId};

/// A rating from 0.5 to 5 stars in half-star steps (FR-08.2), kept as a number of half stars
/// (1–10) so that it is stored and compared without rounding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stars(u8);

impl Stars {
    /// Accepts 0.5, 1.0, …, 5.0 and refuses anything else with the reason.
    pub fn new(stars: f32) -> Result<Self, AppError> {
        let half_stars = stars * 2.0;
        if half_stars.is_finite() && half_stars.fract() == 0.0 && (1.0..=10.0).contains(&half_stars)
        {
            // In 1..=10 and whole, so the cast is exact.
            Ok(Self(half_stars as u8))
        } else {
            Err(AppError::Validation(
                "A rating must be from 0.5 to 5 stars in half-star steps.".to_owned(),
            ))
        }
    }

    /// The stored form: 1 = 0.5 stars … 10 = 5 stars.
    pub fn half_stars(self) -> i16 {
        self.0.into()
    }
}

/// Stars from the stored number of half stars.
pub fn stars_from_half(half_stars: i16) -> f32 {
    f32::from(half_stars) / 2.0
}

/// A watch date must be written as `YYYY-MM-DD`. Whether the day exists (`2026-02-30`) and
/// whether it is in the future are checked by the database, which knows the calendar and today.
pub fn check_date_format(date: &str) -> Result<(), AppError> {
    let bytes = date.as_bytes();
    let well_formed = bytes.len() == 10
        && bytes.iter().enumerate().all(|(i, byte)| match i {
            4 | 7 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        });
    if well_formed {
        Ok(())
    } else {
        Err(invalid_date())
    }
}

pub fn invalid_date() -> AppError {
    AppError::Validation("The watch date must be a real day written as YYYY-MM-DD.".to_owned())
}

pub fn future_date() -> AppError {
    AppError::Validation("The watch date cannot be in the future.".to_owned())
}

/// A diary filter: a month (1–12) only together with a year (FR-08.5).
pub fn check_period(year: Option<i32>, month: Option<u32>) -> Result<(), AppError> {
    match (year, month) {
        (None, Some(_)) => Err(AppError::Validation(
            "Choose a year to filter by month.".to_owned(),
        )),
        (_, Some(month)) if !(1..=12).contains(&month) => Err(AppError::Validation(
            "The month must be from 1 to 12.".to_owned(),
        )),
        _ => Ok(()),
    }
}

/// The lobby shows at most this many favorite films (FR-07.2): the four poster slots of the
/// lobby design. The table does not check it, so changing it needs no migration.
pub const MAX_FAVORITES: usize = 4;

/// A new list of favorite films is valid when it has at most four films and none twice.
pub fn check_favorites(films: &[FilmId]) -> Result<(), AppError> {
    if films.len() > MAX_FAVORITES {
        return Err(AppError::Validation(format!(
            "You can choose at most {MAX_FAVORITES} favorite films."
        )));
    }
    let mut seen = HashSet::new();
    if !films.iter().all(|film| seen.insert(film)) {
        return Err(AppError::Validation(
            "A film can be a favorite only once.".to_owned(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: FilmId = FilmId(1);
    const B: FilmId = FilmId(2);
    const C: FilmId = FilmId(3);
    const D: FilmId = FilmId(4);
    const E: FilmId = FilmId(5);

    #[test]
    fn up_to_four_different_films_are_valid() {
        for films in [&[][..], &[A], &[A, B, C, D]] {
            assert!(check_favorites(films).is_ok(), "{films:?}");
        }
    }

    #[test]
    fn five_films_are_too_many() {
        assert!(matches!(
            check_favorites(&[A, B, C, D, E]),
            Err(AppError::Validation(_))
        ));
    }

    #[test]
    fn a_film_cannot_be_a_favorite_twice() {
        assert!(matches!(
            check_favorites(&[A, B, A]),
            Err(AppError::Validation(_))
        ));
    }

    #[test]
    fn every_half_star_from_half_to_five_is_a_rating() {
        for half_stars in 1..=10i16 {
            let stars = stars_from_half(half_stars);
            assert_eq!(
                Stars::new(stars).unwrap().half_stars(),
                half_stars,
                "{stars}"
            );
        }
    }

    #[test]
    fn values_outside_the_range_or_between_half_stars_are_refused() {
        for stars in [
            0.0,
            0.25,
            0.49,
            1.2,
            3.3,
            4.75,
            5.5,
            10.0,
            -0.5,
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
        ] {
            assert!(
                matches!(Stars::new(stars), Err(AppError::Validation(_))),
                "{stars} must be refused"
            );
        }
    }

    #[test]
    fn a_watch_date_is_written_as_year_month_day() {
        assert!(check_date_format("2026-11-01").is_ok());
        for date in [
            "",
            "2026-1-01",
            "01.11.2026",
            "2026/11/01",
            "2026-11-01T20:00",
            "2026-1a-01",
        ] {
            assert!(
                matches!(check_date_format(date), Err(AppError::Validation(_))),
                "{date:?} must be refused"
            );
        }
    }

    #[test]
    fn a_month_filter_needs_a_year_and_a_month_from_1_to_12() {
        assert!(check_period(None, None).is_ok());
        assert!(check_period(Some(2026), None).is_ok());
        assert!(check_period(Some(2026), Some(12)).is_ok());
        for (year, month) in [
            (None, Some(11)),
            (Some(2026), Some(0)),
            (Some(2026), Some(13)),
        ] {
            assert!(
                matches!(check_period(year, month), Err(AppError::Validation(_))),
                "{year:?} {month:?} must be refused"
            );
        }
    }
}
