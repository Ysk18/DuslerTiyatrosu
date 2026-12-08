//! Rebuild when a migration is added or changed: `#[sqlx::test]` embeds `db/migrations` at
//! compile time, and Cargo does not watch that folder on its own.
fn main() {
    println!("cargo:rerun-if-changed=../../db/migrations");
}
