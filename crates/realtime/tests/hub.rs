//! The WebSocket hub without sockets: who receives a published frame, and which connections
//! are closed by suspension, ended sessions and slow clients (FR-11.5, FR-11.13).

use kernel::{DomainEvent, RoomId, SessionId, UserId};
use realtime::{CloseReason, Connection, Envelope, Hub, MAX_CONNECTIONS_PER_USER, Outgoing, Topic};
use uuid::Uuid;

fn user() -> UserId {
    UserId(Uuid::now_v7())
}

fn session() -> SessionId {
    SessionId(Uuid::now_v7())
}

fn room() -> RoomId {
    RoomId(Uuid::now_v7())
}

fn frame(n: u32) -> Envelope {
    Envelope {
        kind: "test".into(),
        data: serde_json::json!({ "n": n }),
    }
}

/// Every frame waiting in `connection`, oldest first.
fn drain(connection: &mut Connection) -> Vec<Outgoing> {
    let mut received = Vec::new();
    while let Ok(item) = connection.try_recv() {
        received.push(item);
    }
    received
}

fn frames(connection: &mut Connection) -> Vec<Envelope> {
    drain(connection)
        .into_iter()
        .map(|item| match item {
            Outgoing::Frame(envelope) => envelope,
            Outgoing::Close(reason) => panic!("unexpected close: {reason:?}"),
        })
        .collect()
}

// Topic::User: notifications and private updates

#[test]
fn a_user_topic_reaches_every_connection_of_that_user_and_nobody_else() {
    let hub = Hub::new();
    let (ada, bob) = (user(), user());
    let mut phone = hub.connect(ada, session());
    let mut laptop = hub.connect(ada, session());
    let mut other = hub.connect(bob, session());

    let delivered = hub.publish(Topic::User(ada), frame(1));

    assert_eq!(delivered, 2);
    assert_eq!(frames(&mut phone), vec![frame(1)]);
    assert_eq!(frames(&mut laptop), vec![frame(1)]);
    assert_eq!(frames(&mut other), vec![]);
}

#[test]
fn publishing_to_a_user_without_connections_delivers_nothing() {
    let hub = Hub::new();

    assert_eq!(hub.publish(Topic::User(user()), frame(1)), 0);
}

// Topic::Room: chat messages and Movie Night updates

#[test]
fn a_room_topic_reaches_only_the_connections_that_joined_it() {
    let hub = Hub::new();
    let (ada, bob) = (user(), user());
    let film_club = room();
    let mut member = hub.connect(ada, session());
    let mut outsider = hub.connect(bob, session());

    hub.join_room(ada, film_club);
    let delivered = hub.publish(Topic::Room(film_club), frame(1));

    assert_eq!(delivered, 1);
    assert_eq!(frames(&mut member), vec![frame(1)]);
    assert_eq!(frames(&mut outsider), vec![]);
}

#[test]
fn a_room_topic_can_leave_some_users_out() {
    // A chat message is not delivered to a member blocked with its author (FR-11.13).
    let hub = Hub::new();
    let (ada, bob, cem) = (user(), user(), user());
    let film_club = room();
    let mut ada_phone = hub.connect(ada, session());
    let mut bob_phone = hub.connect(bob, session());
    let mut bob_laptop = hub.connect(bob, session());
    let mut cem_phone = hub.connect(cem, session());
    for member in [ada, bob, cem] {
        hub.join_room(member, film_club);
    }

    let delivered = hub.publish_except(Topic::Room(film_club), frame(1), &[bob]);

    assert_eq!(delivered, 2);
    assert_eq!(frames(&mut ada_phone), vec![frame(1)]);
    assert_eq!(frames(&mut cem_phone), vec![frame(1)]);
    assert_eq!(frames(&mut bob_phone), vec![]);
    assert_eq!(frames(&mut bob_laptop), vec![]);
}

#[test]
fn joining_a_room_subscribes_every_open_connection_of_the_user() {
    let hub = Hub::new();
    let ada = user();
    let film_club = room();
    let mut phone = hub.connect(ada, session());
    let mut laptop = hub.connect(ada, session());

    hub.join_room(ada, film_club);
    hub.publish(Topic::Room(film_club), frame(1));

    assert_eq!(frames(&mut phone), vec![frame(1)]);
    assert_eq!(frames(&mut laptop), vec![frame(1)]);
}

#[test]
fn a_connection_opened_later_gets_rooms_only_through_subscribe() {
    let hub = Hub::new();
    let ada = user();
    let film_club = room();
    let _phone = hub.connect(ada, session());
    hub.join_room(ada, film_club);

    let mut laptop = hub.connect(ada, session());
    hub.publish(Topic::Room(film_club), frame(1));
    assert_eq!(frames(&mut laptop), vec![]);

    hub.subscribe(laptop.id(), film_club);
    hub.publish(Topic::Room(film_club), frame(2));
    assert_eq!(frames(&mut laptop), vec![frame(2)]);
}

#[test]
fn a_member_who_left_a_room_stops_receiving_it_at_once() {
    let hub = Hub::new();
    let ada = user();
    let film_club = room();
    let mut phone = hub.connect(ada, session());
    hub.join_room(ada, film_club);

    hub.leave_room(ada, film_club);
    let delivered = hub.publish(Topic::Room(film_club), frame(1));

    assert_eq!(delivered, 0);
    assert_eq!(frames(&mut phone), vec![]);
}

#[test]
fn leaving_one_room_keeps_the_others_and_the_user_topic() {
    let hub = Hub::new();
    let ada = user();
    let (left, kept) = (room(), room());
    let mut phone = hub.connect(ada, session());
    hub.join_room(ada, left);
    hub.join_room(ada, kept);

    hub.leave_room(ada, left);
    hub.publish(Topic::Room(kept), frame(1));
    hub.publish(Topic::User(ada), frame(2));

    assert_eq!(frames(&mut phone), vec![frame(1), frame(2)]);
}

// Closing connections (FR-11.13, identity auth spec 10.4)

#[test]
fn a_suspended_user_loses_every_connection() {
    let hub = Hub::new();
    let (ada, bob) = (user(), user());
    let film_club = room();
    let mut phone = hub.connect(ada, session());
    let mut laptop = hub.connect(ada, session());
    let mut other = hub.connect(bob, session());
    hub.join_room(ada, film_club);
    hub.join_room(bob, film_club);

    let closed = hub.disconnect_user(ada);

    assert_eq!(closed, 2);
    for connection in [&mut phone, &mut laptop] {
        assert_eq!(
            drain(connection),
            vec![Outgoing::Close(CloseReason::Suspended)]
        );
    }
    assert_eq!(hub.publish(Topic::Room(film_club), frame(1)), 1);
    assert_eq!(frames(&mut other), vec![frame(1)]);
    assert_eq!(hub.publish(Topic::User(ada), frame(2)), 0);
}

#[test]
fn ending_a_session_closes_only_the_sockets_opened_from_it() {
    let hub = Hub::new();
    let ada = user();
    let (ended, alive) = (session(), session());
    let mut old_phone = hub.connect(ada, ended);
    let mut laptop = hub.connect(ada, alive);

    let closed = hub.disconnect_sessions(&[ended]);

    assert_eq!(closed, 1);
    assert_eq!(
        drain(&mut old_phone),
        vec![Outgoing::Close(CloseReason::SessionEnded)]
    );
    assert_eq!(hub.publish(Topic::User(ada), frame(1)), 1);
    assert_eq!(frames(&mut laptop), vec![frame(1)]);
}

#[test]
fn domain_events_close_the_right_connections() {
    let hub = Hub::new();
    let (ada, bob) = (user(), user());
    let (ended, alive) = (session(), session());
    let mut ada_old = hub.connect(ada, ended);
    let mut ada_new = hub.connect(ada, alive);
    let mut bob_phone = hub.connect(bob, session());

    hub.handle_event(&DomainEvent::SessionsRevoked {
        user: ada,
        sessions: vec![ended],
    });
    hub.handle_event(&DomainEvent::UserSuspended { user: bob });
    hub.handle_event(&DomainEvent::RatingLogged {
        user: ada,
        film: kernel::FilmId(1),
    });

    assert_eq!(
        drain(&mut ada_old),
        vec![Outgoing::Close(CloseReason::SessionEnded)]
    );
    assert_eq!(drain(&mut ada_new), vec![]);
    assert_eq!(
        drain(&mut bob_phone),
        vec![Outgoing::Close(CloseReason::Suspended)]
    );
    assert_eq!(hub.connections(), 1);
}

#[test]
fn a_revoked_session_of_another_user_is_ignored() {
    let hub = Hub::new();
    let (ada, mallory) = (user(), user());
    let shared = session();
    let mut phone = hub.connect(ada, shared);

    hub.handle_event(&DomainEvent::SessionsRevoked {
        user: mallory,
        sessions: vec![shared],
    });

    assert_eq!(drain(&mut phone), vec![]);
    assert_eq!(hub.connections(), 1);
}

#[test]
fn a_dropped_connection_is_unregistered() {
    let hub = Hub::new();
    let ada = user();
    let film_club = room();
    let phone = hub.connect(ada, session());
    hub.join_room(ada, film_club);

    drop(phone);

    assert_eq!(hub.connections(), 0);
    assert_eq!(hub.publish(Topic::User(ada), frame(1)), 0);
    assert_eq!(hub.publish(Topic::Room(film_club), frame(2)), 0);
}

// At most five connections per user: the oldest one makes room (SEC-RT-01)

#[test]
fn a_sixth_connection_closes_the_oldest_one_of_that_user() {
    let hub = Hub::new();
    let (ada, bob) = (user(), user());
    let film_club = room();
    let mut ada_tabs: Vec<Connection> = (0..MAX_CONNECTIONS_PER_USER)
        .map(|_| hub.connect(ada, session()))
        .collect();
    let mut bob_tabs: Vec<Connection> = (0..MAX_CONNECTIONS_PER_USER)
        .map(|_| hub.connect(bob, session()))
        .collect();
    hub.join_room(ada, film_club);

    let mut newest = hub.connect(ada, session());
    newest.activate();

    assert_eq!(
        drain(&mut ada_tabs[0]),
        vec![Outgoing::Close(CloseReason::Replaced)]
    );
    assert!(ada_tabs[0].is_closed());
    assert_eq!(hub.connections(), 2 * MAX_CONNECTIONS_PER_USER);
    // The four kept tabs still get the room; the new one gets it once chat subscribes it.
    assert_eq!(
        hub.publish(Topic::Room(film_club), frame(1)),
        MAX_CONNECTIONS_PER_USER - 1
    );
    assert_eq!(
        hub.publish(Topic::User(ada), frame(2)),
        MAX_CONNECTIONS_PER_USER
    );
    assert_eq!(frames(&mut newest), vec![frame(2)]);
    for tab in &mut ada_tabs[1..] {
        assert_eq!(frames(tab), vec![frame(1), frame(2)]);
    }
    for tab in &mut bob_tabs {
        assert_eq!(drain(tab), vec![]);
    }
}

#[test]
fn a_connection_that_is_never_activated_closes_nobody() {
    // `/ws` registers the connection before its checks and activates it only once the socket
    // is open, so a refused or unfinished handshake never replaces a working tab.
    let hub = Hub::new();
    let ada = user();
    let mut tabs: Vec<Connection> = (0..MAX_CONNECTIONS_PER_USER)
        .map(|_| {
            let tab = hub.connect(ada, session());
            tab.activate();
            tab
        })
        .collect();

    let refused = hub.connect(ada, session());
    drop(refused);

    for tab in &mut tabs {
        assert_eq!(drain(tab), vec![]);
        assert!(!tab.is_closed());
    }
    assert_eq!(hub.connections(), MAX_CONNECTIONS_PER_USER);
}

#[test]
fn activating_counts_only_the_users_other_connections() {
    let hub = Hub::new();
    let ada = user();
    let mut first = hub.connect(ada, session());
    first.activate();
    // Activating again, or with fewer than the limit, closes nothing.
    first.activate();
    let second = hub.connect(ada, session());
    second.activate();

    assert_eq!(drain(&mut first), vec![]);
    assert_eq!(hub.connections(), 2);
}

#[test]
fn a_closed_connection_frees_its_place() {
    let hub = Hub::new();
    let ada = user();
    let mut tabs: Vec<Connection> = (0..MAX_CONNECTIONS_PER_USER)
        .map(|_| hub.connect(ada, session()))
        .collect();

    drop(tabs.remove(2));
    let _newest = hub.connect(ada, session());

    for tab in &mut tabs {
        assert_eq!(drain(tab), vec![]);
    }
    assert_eq!(hub.connections(), MAX_CONNECTIONS_PER_USER);
}

// Missed events: the hub cannot tell whom they closed, so every client reconnects

#[test]
fn dropping_every_connection_ends_each_stream_without_a_close_reason() {
    let hub = Hub::new();
    let film_club = room();
    let mut phone = hub.connect(user(), session());
    let mut laptop = hub.connect(user(), session());
    hub.subscribe(laptop.id(), film_club);

    assert_eq!(hub.drop_all(), 2);

    for connection in [&mut phone, &mut laptop] {
        assert_eq!(drain(connection), vec![]);
        assert!(connection.is_closed());
    }
    assert_eq!(hub.connections(), 0);
    assert_eq!(hub.publish(Topic::Room(film_club), frame(1)), 0);
}

// Slow clients: delivery is best effort and never blocks the publisher

#[test]
fn a_client_that_does_not_keep_up_is_dropped_without_slowing_the_others() {
    let hub = Hub::with_buffer(2);
    let ada = user();
    let film_club = room();
    let mut slow = hub.connect(ada, session());
    let mut fast = hub.connect(user(), session());
    hub.join_room(ada, film_club);
    hub.subscribe(fast.id(), film_club);

    for n in 1..=3 {
        hub.publish(Topic::Room(film_club), frame(n));
        assert_eq!(frames(&mut fast), vec![frame(n)]);
    }

    assert_eq!(frames(&mut slow), vec![frame(1), frame(2)]);
    assert!(slow.is_closed(), "the hub let go of the slow connection");
    assert_eq!(hub.connections(), 1);
}

// The socket pump's view: waiting on `recv` from another task

#[tokio::test]
async fn a_waiting_pump_receives_frames_and_then_the_close() {
    let hub = Hub::new();
    let ada = user();
    let mut phone = hub.connect(ada, session());
    let pump = tokio::spawn(async move {
        let mut seen = Vec::new();
        while let Some(item) = phone.recv().await {
            seen.push(item);
        }
        seen
    });

    hub.publish(Topic::User(ada), frame(1));
    hub.disconnect_user(ada);

    assert_eq!(
        pump.await.unwrap(),
        vec![
            Outgoing::Frame(frame(1)),
            Outgoing::Close(CloseReason::Suspended)
        ]
    );
}
