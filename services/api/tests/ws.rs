//! `/ws` over a real socket: the ticket handshake, the frames a user receives and the close
//! codes (identity auth spec §8.4, §11.3; FR-11.5, FR-11.13; SEC-05, SEC-CHAT-06, SEC-RT-01).

use std::{net::SocketAddr, sync::Arc, time::Duration};

use api::AppState;
use chat::{NewMessage, RoomKind};
use futures::{SinkExt, StreamExt};
use identity::{mail::MemoryMailer, testing};
use kernel::{Actor, DomainEvent, FilmId};
use realtime::{Envelope, MAX_CONNECTIONS_PER_USER, Topic};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::{
    net::{TcpListener, TcpStream},
    sync::{Semaphore, SemaphorePermit},
    time::timeout,
};
use tokio_tungstenite::{
    MaybeTlsStream, WebSocketStream, connect_async,
    tungstenite::{Error as WsError, Message},
};

const PASSWORD: &str = "correct horse battery staple";
const WAIT: Duration = Duration::from_secs(5);

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// Tests that may run a server at once. Each test pool takes up to 5 of the 20 connections
/// `#[sqlx::test]` shares between all tests; with every test of this file at once the pools
/// starve each other and a test waits 30 s for a connection (dev log 2026-11-28).
static SERVERS: Semaphore = Semaphore::const_new(3);

/// The API on a free local port, as `main.rs` starts it, with the one background task `/ws`
/// needs: the hub's event handler.
struct Server {
    _turn: SemaphorePermit<'static>,
    state: AppState,
    mailer: Arc<MemoryMailer>,
    address: SocketAddr,
}

impl Server {
    async fn start(db: PgPool) -> Self {
        let turn = SERVERS
            .acquire()
            .await
            .expect("the semaphore is never closed");
        let mailer = Arc::new(MemoryMailer::default());
        let state = AppState::new(db, testing::test_config(), mailer.clone());
        api::jobs::close_ended_connections(&state);
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let app = api::app(state.clone());
        tokio::spawn(async move {
            axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await
            .unwrap();
        });
        Self {
            _turn: turn,
            state,
            mailer,
            address,
        }
    }

    /// A verified account, logged in (a real session).
    async fn user(&self, name: &str) -> Actor {
        let email = format!("{name}@solaris.test");
        testing::register_and_verify(&self.state.identity, &self.mailer, &email, name, PASSWORD)
            .await;
        testing::log_in(&self.state.identity, &email, PASSWORD).await
    }

    fn ticket(&self, actor: &Actor) -> String {
        self.state.identity.issue_ws_ticket(actor).unwrap().ticket
    }

    async fn open(&self, query: &str) -> Result<Socket, WsError> {
        connect_async(format!("ws://{}/ws{query}", self.address))
            .await
            .map(|(socket, _)| socket)
    }

    async fn connect(&self, actor: &Actor) -> Socket {
        self.open(&format!("?ticket={}", self.ticket(actor)))
            .await
            .expect("the handshake succeeds")
    }
}

/// The HTTP status a refused handshake answered.
fn refused(result: Result<Socket, WsError>) -> u16 {
    match result {
        Err(WsError::Http(response)) => response.status().as_u16(),
        Err(other) => panic!("expected an HTTP answer, got {other}"),
        Ok(_) => panic!("expected the handshake to be refused"),
    }
}

fn test_frame(n: u32) -> Envelope {
    Envelope {
        kind: "test".into(),
        data: json!({ "n": n }),
    }
}

/// The next text frame, parsed; pings and pongs are skipped.
async fn next_frame(socket: &mut Socket) -> Value {
    loop {
        let message = timeout(WAIT, socket.next())
            .await
            .expect("a frame arrives in time")
            .expect("the socket is open")
            .expect("the frame is valid");
        match message {
            Message::Text(text) => return serde_json::from_str(&text).unwrap(),
            Message::Ping(_) | Message::Pong(_) => continue,
            other => panic!("expected a text frame, got {other:?}"),
        }
    }
}

/// The close code the server sent, or `None` when the stream ended without a close frame.
async fn close_code(socket: &mut Socket) -> Option<u16> {
    loop {
        match timeout(WAIT, socket.next())
            .await
            .expect("the socket closes in time")
        {
            Some(Ok(Message::Close(frame))) => return frame.map(|frame| u16::from(frame.code)),
            Some(Ok(_)) => continue,
            Some(Err(_)) | None => return None,
        }
    }
}

/// Waits until the hub's view matches, since the server registers sockets on another task.
async fn until(mut check: impl FnMut() -> bool) {
    timeout(WAIT, async {
        while !check() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the condition holds in time");
}

// The handshake (identity auth spec §8.4)

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_ticket_opens_a_socket_that_receives_the_users_frames(db: PgPool) {
    let server = Server::start(db).await;
    let ada = server.user("ada").await;
    let mut socket = server.connect(&ada).await;

    let delivered = server
        .state
        .realtime
        .publish(Topic::User(ada.id), test_frame(1));

    assert_eq!(delivered, 1);
    assert_eq!(
        next_frame(&mut socket).await,
        json!({ "type": "test", "data": { "n": 1 } })
    );
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_missing_unknown_or_used_ticket_is_refused_with_401(db: PgPool) {
    let server = Server::start(db).await;
    let ada = server.user("ada").await;
    let ticket = server.ticket(&ada);
    let _first = server.open(&format!("?ticket={ticket}")).await.unwrap();

    assert_eq!(
        refused(server.open(&format!("?ticket={ticket}")).await),
        401
    );
    assert_eq!(refused(server.open("?ticket=not-a-ticket").await), 401);
    assert_eq!(refused(server.open("").await), 401);
    assert_eq!(server.state.realtime.connections(), 1);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_suspended_user_is_refused_with_403(db: PgPool) {
    let server = Server::start(db).await;
    let ada = server.user("ada").await;
    let ticket = server.ticket(&ada);
    testing::suspend(&server.state.db, ada.id).await;

    assert_eq!(
        refused(server.open(&format!("?ticket={ticket}")).await),
        403
    );
    assert_eq!(server.state.realtime.connections(), 0);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_ticket_of_a_session_that_ended_is_refused_with_401(db: PgPool) {
    let server = Server::start(db).await;
    let ada = server.user("ada").await;
    let ticket = server.ticket(&ada);
    server.state.identity.logout_all(&ada).await.unwrap();

    assert_eq!(
        refused(server.open(&format!("?ticket={ticket}")).await),
        401
    );
}

// Rooms (FR-11.5)

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_socket_receives_the_messages_of_the_users_rooms(db: PgPool) {
    let server = Server::start(db).await;
    let (ada, bob) = (server.user("ada").await, server.user("bob").await);
    let room = chat::testing::room(&server.state.chat, RoomKind::Private, bob.id, &[ada.id]).await;
    let mut socket = server.connect(&ada).await;

    server
        .state
        .chat
        .send(
            &bob,
            room,
            NewMessage {
                text: "Tonight at nine?".into(),
                spoiler: None,
                reply_to: None,
            },
        )
        .await
        .unwrap();

    let frame = next_frame(&mut socket).await;
    assert_eq!(frame["type"], "chat.message");
    assert_eq!(frame["data"]["body"], "Tonight at nine?");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn after_leaving_a_room_the_socket_no_longer_receives_it(db: PgPool) {
    let server = Server::start(db).await;
    let (ada, bob) = (server.user("ada").await, server.user("bob").await);
    let room = chat::testing::room(&server.state.chat, RoomKind::Private, bob.id, &[ada.id]).await;
    let _socket = server.connect(&ada).await;
    assert_eq!(
        server
            .state
            .realtime
            .publish(Topic::Room(room), test_frame(1)),
        1
    );

    server.state.chat.leave_room(&ada, room).await.unwrap();

    assert_eq!(
        server
            .state
            .realtime
            .publish(Topic::Room(room), test_frame(2)),
        0
    );
}

// Closing (SEC-05, SEC-RT-01)

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn logging_out_everywhere_closes_the_socket_with_4001(db: PgPool) {
    let server = Server::start(db).await;
    let ada = server.user("ada").await;
    let mut socket = server.connect(&ada).await;

    server.state.identity.logout_all(&ada).await.unwrap();

    assert_eq!(close_code(&mut socket).await, Some(4001));
    until(|| server.state.realtime.connections() == 0).await;
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_suspension_closes_every_socket_of_the_user_with_4003(db: PgPool) {
    let server = Server::start(db).await;
    let (ada, bob) = (server.user("ada").await, server.user("bob").await);
    let mut phone = server.connect(&ada).await;
    let mut laptop = server.connect(&ada).await;
    let mut other = server.connect(&bob).await;

    server
        .state
        .events
        .publish(DomainEvent::UserSuspended { user: ada.id });

    assert_eq!(close_code(&mut phone).await, Some(4003));
    assert_eq!(close_code(&mut laptop).await, Some(4003));
    server
        .state
        .realtime
        .publish(Topic::User(bob.id), test_frame(1));
    assert_eq!(next_frame(&mut other).await["data"]["n"], 1);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_sixth_socket_closes_the_oldest_with_4008(db: PgPool) {
    let server = Server::start(db).await;
    let ada = server.user("ada").await;
    let mut sockets = Vec::new();
    for _ in 0..MAX_CONNECTIONS_PER_USER {
        sockets.push(server.connect(&ada).await);
    }

    let _newest = server.connect(&ada).await;

    assert_eq!(close_code(&mut sockets[0]).await, Some(4008));
    assert_eq!(
        server.state.realtime.connections(),
        MAX_CONNECTIONS_PER_USER
    );
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn missed_events_make_every_socket_reconnect_with_1013(db: PgPool) {
    let server = Server::start(db).await;
    let ada = server.user("ada").await;
    let mut socket = server.connect(&ada).await;

    // More events than the bus holds, without yielding: the hub's handler misses some and
    // cannot tell whether one of them ended this session.
    for _ in 0..2_000 {
        server.state.events.publish(DomainEvent::RatingLogged {
            user: ada.id,
            film: FilmId(1),
        });
    }

    assert_eq!(close_code(&mut socket).await, Some(1013));
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn closing_from_the_client_unregisters_the_socket(db: PgPool) {
    let server = Server::start(db).await;
    let ada = server.user("ada").await;
    let mut socket = server.connect(&ada).await;

    socket.close(None).await.unwrap();

    until(|| server.state.realtime.connections() == 0).await;
}

// What the client sends

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn client_text_is_ignored_and_an_oversized_message_closes_the_socket(db: PgPool) {
    let server = Server::start(db).await;
    let ada = server.user("ada").await;
    let mut socket = server.connect(&ada).await;

    socket.send(Message::text("hello")).await.unwrap();
    server
        .state
        .realtime
        .publish(Topic::User(ada.id), test_frame(1));
    assert_eq!(next_frame(&mut socket).await["data"]["n"], 1);

    let _ = socket.send(Message::text("x".repeat(64 * 1024))).await;
    let _ = close_code(&mut socket).await;
    until(|| server.state.realtime.connections() == 0).await;
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_notification_reaches_the_users_socket_and_reads_follow(db: PgPool) {
    let server = Server::start(db).await;
    api::jobs::notify_from_events(&server.state);
    let (ada, bob) = (server.user("ada").await, server.user("bob").await);
    let mut socket = server.connect(&ada).await;

    server.state.events.publish(DomainEvent::MatchApproved {
        a: ada.id,
        b: bob.id,
    });

    let frame = next_frame(&mut socket).await;
    assert_eq!(frame["type"], "notification.created");
    assert_eq!(
        frame["data"]["notification"]["text"],
        "bob accepted your match request"
    );
    assert_eq!(frame["data"]["notification"]["read"], false);
    assert_eq!(frame["data"]["unread"], 1);

    let id = frame["data"]["notification"]["id"].as_str().unwrap();
    server
        .state
        .notification
        .mark_read(&ada, id.parse().unwrap())
        .await
        .unwrap();

    assert_eq!(
        next_frame(&mut socket).await,
        json!({ "type": "notification.read", "data": { "id": id, "unread": 0 } })
    );
}
