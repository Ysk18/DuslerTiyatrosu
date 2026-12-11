//! The registry of live WebSocket connections and who receives what.
//!
//! The hub never touches a socket: `services/api` owns the `/ws` route, redeems the ticket,
//! calls [`Hub::connect`] and pumps the [`Connection`] into the socket. That keeps this crate
//! free of HTTP and lets the rules below be tested without a network.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard};

use kernel::{DomainEvent, RoomId, SessionId, UserId};
use tokio::sync::mpsc::{self, error::TryRecvError, error::TrySendError};

use crate::{Envelope, Topic};

/// Frames a connection may have waiting before the hub drops it as too slow.
pub const DEFAULT_BUFFER: usize = 256;

/// Open connections one user may have: a phone, a laptop and a few browser tabs. A new
/// connection beyond it closes the user's oldest one with [`CloseReason::Replaced`] once it is
/// activated ([`Connection::activate`]).
pub const MAX_CONNECTIONS_PER_USER: usize = 5;

/// Identifies one open connection inside the hub.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConnectionId(u64);

/// What the socket pump receives: a frame to send, or the instruction to close the socket.
#[derive(Debug, Clone, PartialEq)]
pub enum Outgoing {
    Frame(Envelope),
    Close(CloseReason),
}

/// Why the hub closed a connection. The pump maps it to a WebSocket close code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseReason {
    /// The user was suspended (FR-02.10): every connection of the user is closed.
    Suspended,
    /// The session the socket was opened from ended (logout, password change, ...).
    SessionEnded,
    /// The user opened more than [`MAX_CONNECTIONS_PER_USER`] connections; this was the oldest.
    /// The client reconnects only when it is used again, so two tabs do not take turns.
    Replaced,
}

/// One registered connection. Receive its frames with [`Connection::recv`]; dropping it
/// unregisters it. When the hub lets go of a slow connection, `recv` returns the frames already
/// waiting and then `None`: the client reconnects and reloads what it missed over REST.
pub struct Connection {
    id: ConnectionId,
    receiver: mpsc::Receiver<Outgoing>,
    hub: Hub,
}

impl Connection {
    pub fn id(&self) -> ConnectionId {
        self.id
    }

    /// The next frame or close instruction; `None` once the hub has let go of this connection.
    pub async fn recv(&mut self) -> Option<Outgoing> {
        self.receiver.recv().await
    }

    /// Like [`Connection::recv`] without waiting.
    pub fn try_recv(&mut self) -> Result<Outgoing, TryRecvError> {
        self.receiver.try_recv()
    }

    /// Whether the hub has let go of this connection (closed or dropped as too slow).
    pub fn is_closed(&self) -> bool {
        self.receiver.is_closed()
    }

    /// The socket is open: when the user now has more than [`MAX_CONNECTIONS_PER_USER`]
    /// connections, the oldest others are closed with [`CloseReason::Replaced`]. Called only
    /// after every check and the upgrade, so a refused or unfinished handshake never replaces
    /// a working tab (review on #103). Calling it again changes nothing.
    pub fn activate(&self) {
        let mut state = self.hub.lock();
        let Some(user) = state.connections.get(&self.id).map(|entry| entry.user) else {
            return;
        };
        let mut others: Vec<ConnectionId> = state
            .of_user(user)
            .into_iter()
            .filter(|id| *id != self.id)
            .collect();
        if others.len() >= MAX_CONNECTIONS_PER_USER {
            // Ids only grow, so the smallest are the oldest connections.
            others.sort_unstable_by_key(|id| id.0);
            others.truncate(others.len() + 1 - MAX_CONNECTIONS_PER_USER);
            state.close(&others, CloseReason::Replaced);
        }
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        self.hub.lock().remove(self.id);
    }
}

/// The WebSocket hub (WBS-16.6). Cloning shares the same registry.
///
/// Delivery is best effort: `publish` never waits. A connection whose buffer is full is
/// dropped, so one slow client cannot hold up the rest. Areas store their data before they
/// publish it, so nothing is lost for good.
#[derive(Clone)]
pub struct Hub {
    state: Arc<Mutex<State>>,
}

#[derive(Default)]
struct State {
    buffer: usize,
    next_id: u64,
    connections: HashMap<ConnectionId, Entry>,
    by_user: HashMap<UserId, HashSet<ConnectionId>>,
    by_room: HashMap<RoomId, HashSet<ConnectionId>>,
}

struct Entry {
    user: UserId,
    session: SessionId,
    rooms: HashSet<RoomId>,
    sender: mpsc::Sender<Outgoing>,
}

impl Default for Hub {
    fn default() -> Self {
        Self::new()
    }
}

impl Hub {
    pub fn new() -> Self {
        Self::with_buffer(DEFAULT_BUFFER)
    }

    /// A hub whose connections may each have `buffer` frames waiting.
    pub fn with_buffer(buffer: usize) -> Self {
        assert!(buffer > 0, "a connection needs room for at least one frame");
        Self {
            state: Arc::new(Mutex::new(State {
                buffer,
                ..State::default()
            })),
        }
    }

    /// Registers a connection of `user` opened from `session`, subscribed to `Topic::User`.
    /// Call it only after the ticket was redeemed (identity auth spec, section 8.4). Rooms are
    /// added with [`Hub::subscribe`] once `chat` has confirmed the memberships. The connection
    /// counts toward [`MAX_CONNECTIONS_PER_USER`] only once [`Connection::activate`] is called.
    pub fn connect(&self, user: UserId, session: SessionId) -> Connection {
        let mut state = self.lock();
        let id = ConnectionId(state.next_id);
        state.next_id += 1;
        let (sender, receiver) = mpsc::channel(state.buffer);
        state.connections.insert(
            id,
            Entry {
                user,
                session,
                rooms: HashSet::new(),
                sender,
            },
        );
        state.by_user.entry(user).or_default().insert(id);
        Connection {
            id,
            receiver,
            hub: self.clone(),
        }
    }

    /// Subscribes one connection to `room`. The caller has checked membership.
    pub fn subscribe(&self, connection: ConnectionId, room: RoomId) {
        let mut state = self.lock();
        if let Some(entry) = state.connections.get_mut(&connection) {
            entry.rooms.insert(room);
            state.by_room.entry(room).or_default().insert(connection);
        }
    }

    /// Subscribes every open connection of `user` to `room`, after they joined it. Connections
    /// opened later get the room through [`Hub::subscribe`].
    pub fn join_room(&self, user: UserId, room: RoomId) {
        let mut state = self.lock();
        for connection in state.of_user(user) {
            if let Some(entry) = state.connections.get_mut(&connection) {
                entry.rooms.insert(room);
            }
            state.by_room.entry(room).or_default().insert(connection);
        }
    }

    /// Unsubscribes every connection of `user` from `room` at once, after they left or were
    /// removed (FR-11.5).
    pub fn leave_room(&self, user: UserId, room: RoomId) {
        let mut state = self.lock();
        for connection in state.of_user(user) {
            if let Some(entry) = state.connections.get_mut(&connection) {
                entry.rooms.remove(&room);
            }
            state.unlink_room(room, connection);
        }
    }

    /// Sends `envelope` to every connection subscribed to `topic` and returns how many got
    /// it. Never waits; connections that cannot keep up are dropped.
    pub fn publish(&self, topic: Topic, envelope: Envelope) -> usize {
        self.publish_except(topic, envelope, &[])
    }

    /// Like [`Hub::publish`], but no connection of the users in `skip` gets it: a chat message
    /// skips the members blocked with its author (FR-11.13).
    pub fn publish_except(&self, topic: Topic, envelope: Envelope, skip: &[UserId]) -> usize {
        let mut state = self.lock();
        let targets: Vec<ConnectionId> = match topic {
            Topic::User(user) => state.of_user(user),
            Topic::Room(room) => state
                .by_room
                .get(&room)
                .map(|ids| ids.iter().copied().collect())
                .unwrap_or_default(),
        };
        let mut delivered = 0;
        for id in targets {
            let Some(entry) = state.connections.get(&id) else {
                continue;
            };
            if skip.contains(&entry.user) {
                continue;
            }
            match entry.sender.try_send(Outgoing::Frame(envelope.clone())) {
                Ok(()) => delivered += 1,
                Err(TrySendError::Full(_)) => {
                    tracing::warn!(user = %entry.user, "dropping a WebSocket client that does not keep up");
                    state.remove(id);
                }
                Err(TrySendError::Closed(_)) => state.remove(id),
            }
        }
        delivered
    }

    /// Closes every connection of `user` (`UserSuspended`) and returns how many were open.
    pub fn disconnect_user(&self, user: UserId) -> usize {
        let mut state = self.lock();
        let targets = state.of_user(user);
        state.close(&targets, CloseReason::Suspended)
    }

    /// Closes the connections opened from `sessions` (`SessionsRevoked`) and returns how many
    /// there were.
    pub fn disconnect_sessions(&self, sessions: &[SessionId]) -> usize {
        let mut state = self.lock();
        let targets = state.matching(|entry| sessions.contains(&entry.session));
        state.close(&targets, CloseReason::SessionEnded)
    }

    /// Reacts to the domain events that end connections; every other event is ignored.
    /// Handling the same event twice is harmless.
    pub fn handle_event(&self, event: &DomainEvent) {
        match event {
            DomainEvent::UserSuspended { user } => {
                self.disconnect_user(*user);
            }
            DomainEvent::SessionsRevoked { user, sessions } => {
                let mut state = self.lock();
                let targets = state
                    .matching(|entry| entry.user == *user && sessions.contains(&entry.session));
                state.close(&targets, CloseReason::SessionEnded);
            }
            _ => {}
        }
    }

    /// Lets go of every connection without a close reason and returns how many there were.
    /// For an event handler that missed events: it cannot tell which connections they would
    /// have closed, so every client reconnects with a new ticket, which checks the session again.
    pub fn drop_all(&self) -> usize {
        let mut state = self.lock();
        let all: Vec<ConnectionId> = state.connections.keys().copied().collect();
        for id in &all {
            state.remove(*id);
        }
        all.len()
    }

    /// The number of open connections.
    pub fn connections(&self) -> usize {
        self.lock().connections.len()
    }

    /// Nothing inside the lock can panic halfway through a change, so a poisoned lock still
    /// holds a consistent registry.
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl State {
    fn of_user(&self, user: UserId) -> Vec<ConnectionId> {
        self.by_user
            .get(&user)
            .map(|ids| ids.iter().copied().collect())
            .unwrap_or_default()
    }

    fn matching(&self, keep: impl Fn(&Entry) -> bool) -> Vec<ConnectionId> {
        self.connections
            .iter()
            .filter(|(_, entry)| keep(entry))
            .map(|(id, _)| *id)
            .collect()
    }

    /// Tells each connection why it closes, then lets go of it.
    fn close(&mut self, targets: &[ConnectionId], reason: CloseReason) -> usize {
        for id in targets {
            if let Some(entry) = self.connections.get(id) {
                // A full buffer cannot take the close; dropping the sender still ends the stream.
                let _ = entry.sender.try_send(Outgoing::Close(reason));
            }
            self.remove(*id);
        }
        targets.len()
    }

    fn remove(&mut self, id: ConnectionId) {
        let Some(entry) = self.connections.remove(&id) else {
            return;
        };
        if let Some(ids) = self.by_user.get_mut(&entry.user) {
            ids.remove(&id);
            if ids.is_empty() {
                self.by_user.remove(&entry.user);
            }
        }
        for room in entry.rooms {
            self.unlink_room(room, id);
        }
    }

    fn unlink_room(&mut self, room: RoomId, id: ConnectionId) {
        if let Some(ids) = self.by_room.get_mut(&room) {
            ids.remove(&id);
            if ids.is_empty() {
                self.by_room.remove(&room);
            }
        }
    }
}
