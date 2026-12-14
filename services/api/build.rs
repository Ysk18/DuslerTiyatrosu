//! Rebuild when a migration is added or changed: `sqlx::migrate!` and `#[sqlx::test]` embed
//! `db/migrations` at compile time, and Cargo does not watch that folder on its own.
fn main() {
    println!("cargo:rerun-if-changed=../../db/migrations");
}
