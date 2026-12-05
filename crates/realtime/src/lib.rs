//! WebSocket hub: one connection per client carries chat messages, notifications and Movie
//! Night updates (WBS-16.6). [`Hub`] decides who receives a frame; `services/api` owns the
//! `/ws` route and the sockets.

mod hub;

pub use hub::{
    CloseReason, Connection, ConnectionId, DEFAULT_BUFFER, Hub, MAX_CONNECTIONS_PER_USER, Outgoing,
};
use kernel::{RoomId, UserId};
use serde::{Deserialize, Serialize};

/// Where a message goes: one user's devices, or every member subscribed to a room.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Topic {
    User(UserId),
    Room(RoomId),
}

/// The frame sent to clients: `{"type": "chat.message", "data": {...}}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Envelope {
    #[serde(rename = "type")]
    pub kind: String,
    pub data: serde_json::Value,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_uses_type_and_data_keys() {
        let envelope = Envelope {
            kind: "notification".into(),
            data: serde_json::json!({ "id": 1 }),
        };
        assert_eq!(
            serde_json::to_value(&envelope).unwrap(),
            serde_json::json!({ "type": "notification", "data": { "id": 1 } })
        );
    }
}
