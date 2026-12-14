//! Dropping the `AppState` frees every service. A reference cycle between areas (for example
//! moderation holding a source that holds the service that holds moderation) would keep the
//! services and their connection pool alive; in the tests that exhausted the test database
//! connections.

use std::sync::Arc;
use std::time::Duration;

use api::AppState;
use identity::mail::MemoryMailer;
use sqlx::PgPool;
use tokio::sync::broadcast::error::RecvError;

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn dropping_the_state_frees_every_service(db: PgPool) {
    let state = AppState::new(
        db,
        identity::testing::test_config(),
        Arc::new(MemoryMailer::default()),
    );
    // Every service that publishes holds a clone of the bus; the channel closes only when the
    // last clone is gone.
    let mut events = state.events.subscribe();

    drop(state);

    let closed = tokio::time::timeout(Duration::from_secs(1), events.recv()).await;
    assert!(
        matches!(closed, Ok(Err(RecvError::Closed))),
        "a service outlived the AppState (reference cycle?)"
    );
}
