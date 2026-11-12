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
}

/// Forwards domain events to the areas that react to them.
fn forward_events(state: &AppState) {
    let mut events = state.events.subscribe();
    let recommender = state.recommender.clone();
    tokio::spawn(async move {
        loop {
            match events.recv().await {
                Ok(event) => handle(&recommender, &event).await,
                // A missed RatingLogged is not lost for long: every recompute rewrites all lists,
                // so that user's list catches up at the next run any other rating triggers.
                Err(RecvError::Lagged(missed)) => {
                    tracing::warn!(missed, "event handler lagged; events were dropped");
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

/// Twin lists (FR-09.1), every `recommender::RECOMPUTE_EVERY`; the first run is at startup.
fn recompute_twins(state: &AppState) {
    let recommender = state.recommender.clone();
    tokio::spawn(async move {
        let mut ticks = interval(recommender::RECOMPUTE_EVERY);
        ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            ticks.tick().await;
            match recommender.recompute_twins().await {
                Ok(0) => {}
                Ok(lists) => tracing::info!(lists, "twin lists recomputed"),
                Err(error) => tracing::error!(%error, "twin recompute failed; retrying next run"),
            }
        }
    });
}
