//! Background tasks: event handlers and scheduled jobs of the area crates. Only scheduling and
//! forwarding live here; the work itself is in each crate.

use kernel::DomainEvent;
use tokio::sync::broadcast::error::RecvError;
use tokio::time::{MissedTickBehavior, interval};

use crate::AppState;

/// Starts every background task. Call once, after the state is built.
pub fn spawn(state: &AppState) {
    forward_events(state);
    recompute_twins(state);
    sync_upcoming(state);
}

/// "Coming Soon" (WBS-6.1): checked every hour, runs once a day, and only when the catalog has
/// a TMDB client (`TMDB_ACCESS_TOKEN`). The first check is at startup.
fn sync_upcoming(state: &AppState) {
    let catalog = state.catalog.clone();
    tokio::spawn(async move {
        let mut ticks = interval(std::time::Duration::from_secs(60 * 60));
        ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            ticks.tick().await;
            if let Err(error) = catalog
                .sync_upcoming_if_due(catalog::today_in_istanbul())
                .await
            {
                tracing::error!(%error, "upcoming sync failed; retrying within the hour");
            }
        }
    });
}

/// Forwards domain events to the areas that react to them.
fn forward_events(state: &AppState) {
    let mut events = state.events.subscribe();
    let recommender = state.recommender.clone();
    tokio::spawn(async move {
        loop {
            match events.recv().await {
                Ok(event) => handle(&recommender, &event).await,
                // Dropped events: the recommender cannot tell whose ratings they were, so it
                // marks its model changed and the next due refit reads every rating.
                Err(RecvError::Lagged(missed)) => {
                    tracing::warn!(missed, "event handler lagged; events were dropped");
                    recommender.note_events_missed();
                }
                Err(RecvError::Closed) => break,
            }
        }
    });
}

async fn handle(recommender: &recommender::RecommenderService, event: &DomainEvent) {
    if let Err(error) = recommender.handle_event(event).await {
        tracing::error!(%error, ?event, "recommender could not handle an event");
    }
}

/// The taste model behind the twin lists (FR-09.1), every `recommender::RECOMPUTE_EVERY`; the
/// first run is at startup.
fn recompute_twins(state: &AppState) {
    let recommender = state.recommender.clone();
    tokio::spawn(async move {
        let mut ticks = interval(recommender::RECOMPUTE_EVERY);
        ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            ticks.tick().await;
            match recommender.recompute_twins().await {
                Ok(0) => {}
                Ok(users) => tracing::info!(users, "taste model refreshed"),
                Err(error) => {
                    tracing::error!(%error, "taste model refresh failed; retrying next run")
                }
            }
        }
    });
}
