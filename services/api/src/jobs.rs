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
    reread_blocked_rooms(state);
    close_ended_connections(state);
    recompute_twins(state);
    screenings_steps(state);
    sync_upcoming(state);
    evict_film_details(state);
    scan_linked_content(state);
}

/// Stored links to a newly blocked domain (FR-15.4), every `moderation::jobs::SCAN_EVERY`.
fn scan_linked_content(state: &AppState) {
    let moderation = state.moderation.clone();
    tokio::spawn(async move {
        let mut ticks = interval(moderation::jobs::SCAN_EVERY);
        ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            ticks.tick().await;
            moderation::jobs::every_five_minutes(&moderation).await;
        }
    });
}

/// "Coming Soon" (WBS-6.1), every hour from startup: the upcoming sync (runs once a day, only
/// with `TMDB_ACCESS_TOKEN`), then the release reminders of the day (FR-06.7).
fn sync_upcoming(state: &AppState) {
    let catalog = state.catalog.clone();
    tokio::spawn(async move {
        let mut ticks = interval(std::time::Duration::from_secs(60 * 60));
        ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            ticks.tick().await;
            let today = catalog::today_in_istanbul();
            if let Err(error) = catalog.sync_upcoming_if_due(today).await {
                tracing::error!(%error, "upcoming sync failed; retrying within the hour");
            }
            // After the sync, so a date it moved to today is announced the same day.
            match catalog.publish_release_reminders(today).await {
                Ok(films) if !films.is_empty() => {
                    tracing::info!(films = films.len(), "release reminders published")
                }
                Ok(_) => {}
                Err(error) => {
                    tracing::error!(%error, "release reminders failed; retrying within the hour")
                }
            }
        }
    });
}

/// Film details nobody opened for 30 days or over the cap (SR-11), every hour from startup:
/// catalog trims them to the runtime and the directors, so details fetched on demand cannot fill the database.
fn evict_film_details(state: &AppState) {
    let catalog = state.catalog.clone();
    tokio::spawn(async move {
        let mut ticks = interval(std::time::Duration::from_secs(60 * 60));
        ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
        loop {
            ticks.tick().await;
            if let Err(error) = catalog.evict_unviewed_details().await {
                tracing::error!(%error, "film details clean-up failed; retrying within the hour");
            }
        }
    });
}

/// Forwards domain events to the areas that react to them.
fn forward_events(state: &AppState) {
    let mut events = state.events.subscribe();
    let recommender = state.recommender.clone();
    let screenings = state.screenings.clone();
    tokio::spawn(async move {
        loop {
            match events.recv().await {
                Ok(event) => forward(&recommender, &screenings, &event).await,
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

/// Hands one event to the recommender and to screenings. A failure logs the error only, never
/// the event: it names users and what they did, such as the film a user rated (SR-40, #293).
/// Public for `tests/event_logs.rs`.
pub async fn forward(
    recommender: &recommender::RecommenderService,
    screenings: &screenings::ScreeningsService,
    event: &DomainEvent,
) {
    if let Err(error) = recommender.handle_event(event).await {
        tracing::error!(%error, "recommender could not handle an event");
    }
    if let Err(error) = screenings.handle_event(event).await {
        tracing::error!(%error, "screenings could not handle an event");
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

/// Asks the open shared rooms of both sides of a new block to read again (SEC-CHAT-16). Its own
/// subscription, so a slow recommender cannot delay it. A lagged subscription loses only the
/// frames: those rooms drop the hidden messages at their next read, as before. Public for
/// `tests/chat_http.rs`.
pub fn reread_blocked_rooms(state: &AppState) {
    let mut events = state.events.subscribe();
    let chat = state.chat.clone();
    tokio::spawn(async move {
        loop {
            match events.recv().await {
                Ok(event) => {
                    if let Err(error) = chat.handle_event(&event).await {
                        tracing::error!(%error, "chat could not handle an event");
                    }
                }
                Err(RecvError::Lagged(missed)) => {
                    tracing::warn!(missed, "chat event handler lagged; room re-reads lost");
                }
                Err(RecvError::Closed) => break,
            }
        }
    });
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
