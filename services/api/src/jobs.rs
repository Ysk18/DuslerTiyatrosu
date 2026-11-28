//! Background tasks: event handlers and scheduled jobs of the area crates. Only scheduling and
//! forwarding live here; the work itself is in each crate.

use kernel::DomainEvent;
use tokio::sync::broadcast::error::RecvError;
use tokio::time::{MissedTickBehavior, interval};

use crate::AppState;

/// Starts every background task. Call once, after the state is built.
pub fn spawn(state: &AppState) {
    forward_events(state);
    notify_from_events(state);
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

/// Turns domain events into notifications (FR-12.1). Its own subscription, so a slow
/// recommender cannot delay a notification. A lagged subscription loses the notifications of
/// the events it missed; the actions themselves are stored, so nothing else is lost. Public for
/// `tests/notification_http.rs`.
pub fn notify_from_events(state: &AppState) {
    let mut events = state.events.subscribe();
    let notification = state.notification.clone();
    tokio::spawn(async move {
        loop {
            match events.recv().await {
                Ok(event) => {
                    if let Err(error) = notification.handle_event(&event).await {
                        tracing::error!(%error, "notification could not handle an event");
                    }
                }
                Err(RecvError::Lagged(missed)) => {
                    tracing::warn!(missed, "notification handler lagged; notifications lost");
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
