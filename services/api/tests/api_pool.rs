//! The running API's pool: PostgreSQL ends a query when its request has timed out (SR-26, #279).

use api::{API_MAX_CONNECTIONS, api_pool, limits::REQUEST_TIMEOUT};
use sqlx::PgPool;

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_query_does_not_outlive_its_request(db: PgPool) {
    let pool = api_pool();
    assert_eq!(pool.get_max_connections(), API_MAX_CONNECTIONS);
    let pool = pool
        .connect_with((*db.connect_options()).clone())
        .await
        .unwrap();

    let limit: i64 = sqlx::query_scalar(
        "SELECT setting::bigint FROM pg_settings WHERE name = 'statement_timeout'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(limit, REQUEST_TIMEOUT.as_millis() as i64);
}
