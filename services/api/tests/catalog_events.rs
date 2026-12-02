//! Catalog's events reach the shared bus (`AppState::events`), so notification can turn
//! `ReleaseUpcoming` into reminders (FR-06.7).

use std::sync::Arc;

use api::AppState;
use kernel::{DomainEvent, FilmId};
use sqlx::PgPool;

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn release_reminders_are_published_on_the_shared_bus(db: PgPool) {
    let today = catalog::today_in_istanbul();
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title, release_date)
         VALUES (1, 'Film', 'Film', $1)",
    )
    .bind(today)
    .execute(&db)
    .await
    .unwrap();
    let state = AppState::new(
        db,
        identity::testing::test_config(),
        Arc::new(identity::mail::MemoryMailer::default()),
    );
    let mut events = state.events.subscribe();

    state
        .catalog
        .publish_release_reminders(today)
        .await
        .unwrap();

    assert!(matches!(
        events.try_recv(),
        Ok(DomainEvent::ReleaseUpcoming { film: FilmId(1) })
    ));
}
