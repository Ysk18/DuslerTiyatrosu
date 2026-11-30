//! Pure business rules of the profile area: plain Rust, no database, HTTP or async.

use std::collections::HashSet;

use kernel::{AppError, FilmId};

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
}
