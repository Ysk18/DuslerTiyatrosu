//! Searches cannot take every database connection (SR-26, #279): a few run at once, the others
//! wait a moment and are then refused, and an abandoned request keeps its place until its query
//! ends.

use std::time::Duration;

use catalog::CatalogService;
use kernel::AppError;
use sqlx::{Connection, PgConnection, PgPool, postgres::PgPoolOptions};

/// Queries of this database waiting for a lock: the searches stuck behind the test's lock.
async fn stuck(db: &mut PgConnection) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM pg_stat_activity
         WHERE datname = current_database() AND wait_event_type = 'Lock'",
    )
    .fetch_one(db)
    .await
    .unwrap()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn slow_searches_leave_connections_for_everything_else(db: PgPool) {
    // As many connections as the API has.
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect_with((*db.connect_options()).clone())
        .await
        .unwrap();
    let service = CatalogService::new(pool);
    let mut watcher = PgConnection::connect_with(&db.connect_options())
        .await
        .unwrap();
    // Every film and people query is as slow as it gets: it waits for this lock.
    let mut lock = db.begin().await.unwrap();
    sqlx::raw_sql("LOCK TABLE catalog.films, catalog.people IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *lock)
        .await
        .unwrap();

    let searches: Vec<_> = (0..20)
        .map(|n| {
            let service = service.clone();
            tokio::spawn(async move {
                if n % 2 == 0 {
                    service
                        .search_films(&[("q".into(), "dune".into())])
                        .await
                        .map(drop)
                } else {
                    service.search_people("nolan", None).await.map(drop)
                }
            })
        })
        .collect();
    while stuck(&mut watcher).await < 3 {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    // Another query still gets a connection at once.
    let genres = tokio::time::timeout(Duration::from_secs(1), service.genres()).await;
    assert!(genres.expect("a free connection").is_ok());

    // Those that found no place are refused, not left waiting.
    tokio::time::sleep(Duration::from_millis(2500)).await;
    assert_eq!(stuck(&mut watcher).await, 3);
    let (done, running): (Vec<_>, Vec<_>) = searches.into_iter().partition(|s| s.is_finished());
    assert_eq!((done.len(), running.len()), (17, 3));
    for search in done {
        assert!(matches!(
            search.await.unwrap(),
            Err(AppError::RateLimited { .. })
        ));
    }

    // The callers go away, but their queries still run: no place is free.
    for search in running {
        search.abort();
    }
    assert!(matches!(
        service.search_people("nolan", None).await,
        Err(AppError::RateLimited { .. })
    ));

    lock.rollback().await.unwrap();
    service.search_people("nolan", None).await.unwrap();
}
