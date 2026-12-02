//! `GET /ws?ticket=…`: the one WebSocket per client (identity auth spec §8.4, §11.3; realtime
//! guide). Only wiring: identity redeems the ticket, `realtime::Hub` decides who receives what,
//! `chat` names the rooms. This file pumps the hub's frames into the socket.
//!
//! Close codes the client acts on:
//!
//! | Code | Why | The client |
//! |---|---|---|
//! | `4001` | the session ended (logout, password change, ...) | goes to the login screen |
//! | `4003` | the account was suspended | shows the suspension |
//! | `4008` | the user opened a sixth connection; this was the oldest | reconnects only when used again |
//! | `1013` | too slow, or the server missed events | reconnects and reloads over REST |

use std::time::Duration;

use axum::{
    Router,
    body::Bytes,
    extract::{
        Query, State,
        rejection::QueryRejection,
        ws::{CloseFrame, Message, WebSocket, WebSocketUpgrade},
    },
    response::Response,
    routing::get,
};
use futures::{SinkExt, StreamExt};
use kernel::AppError;
use realtime::{CloseReason, Connection, Outgoing};
use serde::Deserialize;
use tokio::time::{Instant, interval_at};

use crate::AppState;

/// Clients only answer pings; anything larger than this closes the socket.
const MAX_CLIENT_MESSAGE: usize = 4 * 1024;
/// How often the server pings, so dead connections are noticed and proxies keep the line open.
const PING_EVERY: Duration = Duration::from_secs(30);
/// A client that sent nothing (not even a pong) for this long is gone.
const SILENT_LIMIT: Duration = Duration::from_secs(75);

pub(crate) fn router(state: AppState) -> Router {
    Router::new().route("/ws", get(connect)).with_state(state)
}

#[derive(Deserialize)]
struct TicketQuery {
    ticket: String,
}

/// Everything is checked before the upgrade, so a refusal is a plain `401` or `403`.
async fn connect(
    State(state): State<AppState>,
    query: Result<Query<TicketQuery>, QueryRejection>,
    upgrade: WebSocketUpgrade,
) -> Result<Response, AppError> {
    let Ok(Query(TicketQuery { ticket })) = query else {
        return Err(AppError::Unauthorized);
    };
    let actor = state.identity.redeem_ws_ticket(&ticket).await?;
    let connection = state.realtime.connect(actor.id, actor.session);
    // A revocation handled between the redeem and `connect` did not see this connection; check
    // again now that it is registered (spec §8.4). On error the connection is dropped.
    state.identity.ensure_session_active(&actor).await?;
    state.chat.subscribe_rooms(&actor, connection.id()).await?;
    Ok(upgrade
        .max_message_size(MAX_CLIENT_MESSAGE)
        .max_frame_size(MAX_CLIENT_MESSAGE)
        .on_upgrade(move |socket| pump(socket, connection)))
}

/// Sends the hub's frames as JSON text until the hub, the client or silence ends the socket.
/// Client messages are read only to notice pongs and closes; their content is ignored.
async fn pump(socket: WebSocket, mut connection: Connection) {
    let (mut sink, mut stream) = socket.split();
    let mut pings = interval_at(Instant::now() + PING_EVERY, PING_EVERY);
    let mut last_heard = Instant::now();
    let close = loop {
        tokio::select! {
            outgoing = connection.recv() => match outgoing {
                Some(Outgoing::Frame(envelope)) => {
                    let text = match serde_json::to_string(&envelope) {
                        Ok(text) => text,
                        Err(error) => {
                            tracing::error!(%error, kind = %envelope.kind, "a frame could not be encoded");
                            continue;
                        }
                    };
                    if sink.send(Message::Text(text.into())).await.is_err() {
                        break None;
                    }
                }
                Some(Outgoing::Close(reason)) => break Some(close_frame(Some(reason))),
                None => break Some(close_frame(None)),
            },
            incoming = stream.next() => match incoming {
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break None,
                Some(Ok(_)) => last_heard = Instant::now(),
            },
            _ = pings.tick() => {
                if last_heard.elapsed() > SILENT_LIMIT {
                    break None;
                }
                if sink.send(Message::Ping(Bytes::new())).await.is_err() {
                    break None;
                }
            }
        }
    };
    // Unregister before the close handshake, so nothing more is queued for this socket.
    drop(connection);
    if let Some(frame) = close {
        let _ = sink.send(Message::Close(Some(frame))).await;
    }
    let _ = sink.close().await;
}

/// The close frame for a reason from the hub; `None` means the hub let go of the connection
/// without one (too slow, or missed events).
fn close_frame(reason: Option<CloseReason>) -> CloseFrame {
    let (code, reason) = match reason {
        Some(CloseReason::SessionEnded) => (4001, "session ended"),
        Some(CloseReason::Suspended) => (4003, "account suspended"),
        Some(CloseReason::Replaced) => (4008, "replaced by a newer connection"),
        None => (1013, "reconnect and reload"),
    };
    CloseFrame {
        code,
        reason: reason.into(),
    }
}

#[cfg(test)]
mod tests {
    //! The pump with a client that stopped reading: a socket whose sends never finish (a full
    //! TCP window looks the same to the server). A real socket would need megabytes of frames
    //! before it blocks, and the hub drops a slow connection long before that.

    use std::{
        pin::Pin,
        task::{Context, Poll},
    };

    use futures::{Sink, stream};
    use kernel::{SessionId, UserId};
    use realtime::{Envelope, Hub, Topic};
    use uuid::Uuid;

    use super::*;

    /// A sink that never accepts anything: every send waits forever.
    struct Stalled;

    impl Sink<Message> for Stalled {
        type Error = axum::Error;

        fn poll_ready(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
            Poll::Pending
        }

        fn start_send(self: Pin<&mut Self>, _: Message) -> Result<(), Self::Error> {
            Ok(())
        }

        fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
            Poll::Pending
        }

        fn poll_close(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
            Poll::Pending
        }
    }

    const LIMIT: Duration = Duration::from_millis(100);

    fn user() -> UserId {
        UserId(Uuid::now_v7())
    }

    fn session() -> SessionId {
        SessionId(Uuid::now_v7())
    }

    /// Runs the pump on a stalled socket and fails if it is still running after `within`.
    async fn pump_ends(connection: Connection, within: Duration) {
        tokio::time::timeout(
            within,
            pump_with(Stalled, stream::pending(), connection, LIMIT),
        )
        .await
        .expect("the pump gave up on the stalled socket");
    }

    #[tokio::test]
    async fn a_client_that_stops_reading_is_let_go_when_a_frame_cannot_be_sent() {
        let hub = Hub::new();
        let ada = user();
        let connection = hub.connect(ada, session());
        hub.publish(
            Topic::User(ada),
            Envelope {
                kind: "test".into(),
                data: serde_json::json!({ "n": 1 }),
            },
        );

        pump_ends(connection, LIMIT * 20).await;

        assert_eq!(hub.connections(), 0);
    }

    #[tokio::test]
    async fn a_close_that_cannot_be_sent_does_not_keep_the_socket() {
        let hub = Hub::new();
        let ada = user();
        let connection = hub.connect(ada, session());
        hub.disconnect_user(ada);

        pump_ends(connection, LIMIT * 20).await;

        assert_eq!(hub.connections(), 0);
    }

    #[tokio::test(start_paused = true)]
    async fn a_ping_that_cannot_be_sent_ends_the_socket() {
        let hub = Hub::new();
        let connection = hub.connect(user(), session());

        // Paused time: the first ping is due after PING_EVERY.
        pump_ends(connection, PING_EVERY + LIMIT * 20).await;

        assert_eq!(hub.connections(), 0);
    }
}
