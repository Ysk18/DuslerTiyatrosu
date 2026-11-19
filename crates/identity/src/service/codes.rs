//! Short-lived single-use codes kept in memory: WebSocket tickets (30 s) and web hand-off codes
//! (60 s). Keyed by the SHA-256 of the code, so the store never holds a usable value (spec §5:
//! not in the database; single instance, ADR 0015).

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use kernel::Actor;
use time::OffsetDateTime;

use crate::tokens::{OpaqueToken, hash_opaque, new_opaque_token};

/// Above this many entries an insert first drops the expired ones (flood guard).
const SWEEP_ABOVE: usize = 10_000;

/// SHA-256 of a code → the actor it was issued to and its expiry.
type Entries = HashMap<[u8; 32], (Actor, OffsetDateTime)>;

#[derive(Clone, Default)]
pub(crate) struct SingleUseCodes {
    entries: Arc<Mutex<Entries>>,
}

impl SingleUseCodes {
    /// A new code for `actor`, valid until `expires_at`. Returns the plain code.
    pub(crate) fn issue(
        &self,
        actor: Actor,
        now: OffsetDateTime,
        expires_at: OffsetDateTime,
    ) -> String {
        let OpaqueToken { plain, hash } = new_opaque_token();
        let mut entries = self.entries.lock().expect("codes lock");
        if entries.len() >= SWEEP_ABOVE {
            entries.retain(|_, (_, expiry)| *expiry > now);
        }
        entries.insert(hash, (actor, expires_at));
        plain
    }

    /// Removes the code and returns its actor if it was still valid. Single use: a second call
    /// with the same code finds nothing.
    pub(crate) fn redeem(&self, code: &str, now: OffsetDateTime) -> Option<Actor> {
        let (actor, expires_at) = self
            .entries
            .lock()
            .expect("codes lock")
            .remove(&hash_opaque(code))?;
        (expires_at > now).then_some(actor)
    }

    /// Drops expired codes; returns how many.
    pub(crate) fn sweep(&self, now: OffsetDateTime) -> usize {
        let mut entries = self.entries.lock().expect("codes lock");
        let before = entries.len();
        entries.retain(|_, (_, expiry)| *expiry > now);
        before - entries.len()
    }
}
