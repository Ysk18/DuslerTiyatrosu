// `#[sqlx::test(migrations = "../../db/migrations")]` embeds the migrations at compile time.
// Without this, a new migration is not picked up until something else in the crate changes.
fn main() {
    println!("cargo:rerun-if-changed=../../db/migrations");
}
