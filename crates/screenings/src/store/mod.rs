//! SQL of the screenings area. Every query targets the `screenings` schema only
//! (`scripts/check-schema-boundaries.sh` enforces this in CI).

pub mod counts;
pub mod events;
pub mod nights;

/// Serialises the creates of one room until the transaction ends, so its open-night and
/// upcoming-event counts hold until the commit (SR-25).
pub async fn lock_room_creates(
    conn: &mut sqlx::PgConnection,
    room: uuid::Uuid,
) -> sqlx::Result<()> {
    sqlx::query(
        "SELECT pg_advisory_xact_lock(hashtextextended('screenings.room_creates:' || $1::text, 0))",
    )
    .bind(room)
    .execute(conn)
    .await
    .map(|_| ())
}

/// True when `error` is a violation of the foreign key `constraint`, such as a film that is not
/// in the catalogue.
pub fn violates(error: &sqlx::Error, constraint: &str) -> bool {
    error
        .as_database_error()
        .is_some_and(|e| e.code().as_deref() == Some("23503") && e.constraint() == Some(constraint))
}
