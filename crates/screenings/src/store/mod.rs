//! SQL of the screenings area. Every query targets the `screenings` schema only
//! (`scripts/check-schema-boundaries.sh` enforces this in CI).

pub mod counts;
pub mod events;
pub mod nights;

/// True when `error` is a violation of the foreign key `constraint`, such as a film that is not
/// in the catalogue.
pub fn violates(error: &sqlx::Error, constraint: &str) -> bool {
    error
        .as_database_error()
        .is_some_and(|e| e.code().as_deref() == Some("23503") && e.constraint() == Some(constraint))
}
