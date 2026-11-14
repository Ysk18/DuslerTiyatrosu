//! Pure business rules of the profile area: plain Rust, no database, HTTP or async.

use kernel::AppError;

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

#[cfg(test)]
mod tests {
    use super::*;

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
}
