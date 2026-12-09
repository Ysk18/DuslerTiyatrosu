//! The pool of `catalog_import` (`src/bin/catalog_import.rs`, review of #207, point 1).

use api::{CATALOG_IMPORT_ACQUIRE_TIMEOUT, catalog_import_pool};
use sqlx::postgres::PgPoolOptions;

#[test]
fn a_detail_save_waits_longer_than_sqlx_default_for_a_connection() {
    // The import saves up to 8 films at once on 4 connections, so a save can wait for another
    // film's transaction; sqlx's default would count a slow moment as a failed film.
    let pool = catalog_import_pool();
    assert_eq!(pool.get_acquire_timeout(), CATALOG_IMPORT_ACQUIRE_TIMEOUT);
    assert!(CATALOG_IMPORT_ACQUIRE_TIMEOUT > PgPoolOptions::new().get_acquire_timeout());
}
