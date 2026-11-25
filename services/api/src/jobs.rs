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
    screenings_steps(state);
}

/// Forwards domain events to the areas that react to them.
fn forward_events(state: &AppState) {
    let mut events = state.events.subscribe();
    let recommender = state.recommender.clone();
    let screenings = state.screenings.clone();
    tokio::spawn(async move {
        loop {
            match events.recv().await {
                Ok(event) => {
                    handle(&recommender, &event).await;
                    if let Err(error) = screenings.handle_event(&event).await {
                        tracing::error!(%error, ?event, "screenings could not handle an event");
                    }
                }
                // Dropped events: the recommender cannot tell whose ratings they were, so it
                // marks its model changed and the next due refit reads every rating.
                // Screenings has no catch-up yet: a dropped room event leaves a member on a
                // night until they leave it themselves (SEC-SCR-04).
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

/// The Movie Night steps that are due (closing the vote, going live, ending), every
/// `screenings::jobs::DUE_EVERY`.
fn screenings_steps(state: &AppState) {
    let screenings = state.screenings.clone();
    tokio::spawn(async move {
        let mut ticks = interval(screenings::jobs::DUE_EVERY);
        ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            ticks.tick().await;
            screenings::jobs::every_minute(&screenings).await;
        }
    });
}
