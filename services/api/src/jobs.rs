//! Background tasks: event handlers and scheduled jobs of the area crates. Only scheduling and
//! forwarding live here; the work itself is in each crate.

use kernel::DomainEvent;
use tokio::sync::broadcast::error::RecvError;
use tokio::time::{MissedTickBehavior, interval};

use crate::AppState;

/// Starts every background task. Call once, after the state is built.
pub fn spawn(state: &AppState) {
    forward_events(state);
    close_ended_connections(state);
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

/// Closes the WebSocket connections of suspended users and ended sessions (SEC-05). Its own
/// subscription, so a slow recommender cannot delay a disconnect. Public for the `/ws` tests,
/// which start only this task (the recommender's first refit is too heavy for many parallel
/// tests).
pub fn close_ended_connections(state: &AppState) {
    let mut events = state.events.subscribe();
    let hub = state.realtime.clone();
    tokio::spawn(async move {
        loop {
            match events.recv().await {
                Ok(event) => hub.handle_event(&event),
                // A missed event may have ended a session or suspended a user, and the hub
                // cannot tell whose: every client reconnects with a new ticket, which is checked.
                Err(RecvError::Lagged(missed)) => {
                    let dropped = hub.drop_all();
                    tracing::warn!(
                        missed,
                        dropped,
                        "hub missed events; dropped every connection"
                    );
                }
                Err(RecvError::Closed) => break,
            }
        }
    });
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
