//! The pool of `catalog_import` (`src/bin/catalog_import.rs`, review of #207, point 1).

use api::{
    API_MAX_CONNECTIONS, CATALOG_IMPORT_ACQUIRE_TIMEOUT, CATALOG_IMPORT_MAX_CONNECTIONS,
    SESSION_POOLER_MAX_CONNECTIONS, catalog_import_pool,
};
use sqlx::postgres::PgPoolOptions;

#[test]
fn a_detail_save_waits_longer_than_sqlx_default_for_a_connection() {
    // The import saves up to 8 films at once on 4 connections, so a save can wait for another
    // film's transaction; sqlx's default would count a slow moment as a failed film.
    let pool = catalog_import_pool();
    assert_eq!(pool.get_acquire_timeout(), CATALOG_IMPORT_ACQUIRE_TIMEOUT);
    assert!(CATALOG_IMPORT_ACQUIRE_TIMEOUT > PgPoolOptions::new().get_acquire_timeout());
}

#[test]
fn the_import_and_the_api_fit_in_the_session_pooler_with_one_to_spare() {
    // Supabase's Session pooler refuses the 16th connection (`EMAXCONNSESSION`, dev log
    // 2026-12-09): the running API and the import together leave one for a `psql` check.
    assert_eq!(
        catalog_import_pool().get_max_connections(),
        CATALOG_IMPORT_MAX_CONNECTIONS
    );
    // Checked when the test compiles: the sizes are constants.
    const {
        assert!(
            API_MAX_CONNECTIONS + CATALOG_IMPORT_MAX_CONNECTIONS < SESSION_POOLER_MAX_CONNECTIONS
        )
    };
}
