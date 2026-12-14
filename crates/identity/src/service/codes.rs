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

/// Above this many entries an insert drops the expired ones first (flood guard), at most once per
/// `SWEEP_EVERY` inserts so a full map does not make every insert scan it.
const SWEEP_ABOVE: usize = 10_000;
const SWEEP_EVERY: usize = 1_000;

/// SHA-256 of a code → the actor it was issued to and its expiry.
type Entries = HashMap<[u8; 32], (Actor, OffsetDateTime)>;

#[derive(Default)]
struct State {
    entries: Entries,
    inserts_since_sweep: usize,
}

#[derive(Clone, Default)]
pub(crate) struct SingleUseCodes {
    state: Arc<Mutex<State>>,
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
        let mut state = self.state.lock().expect("codes lock");
        state.inserts_since_sweep += 1;
        if state.entries.len() >= SWEEP_ABOVE && state.inserts_since_sweep >= SWEEP_EVERY {
            state.entries.retain(|_, (_, expiry)| *expiry > now);
            state.inserts_since_sweep = 0;
        }
        state.entries.insert(hash, (actor, expires_at));
        plain
    }

    /// Removes the code and returns its actor if it was still valid. Single use: a second call
    /// with the same code finds nothing.
    pub(crate) fn redeem(&self, code: &str, now: OffsetDateTime) -> Option<Actor> {
        let (actor, expires_at) = self
            .state
            .lock()
            .expect("codes lock")
            .entries
            .remove(&hash_opaque(code))?;
        (expires_at > now).then_some(actor)
    }

    /// Drops expired codes; returns how many.
    pub(crate) fn sweep(&self, now: OffsetDateTime) -> usize {
        let mut state = self.state.lock().expect("codes lock");
        let before = state.entries.len();
        state.entries.retain(|_, (_, expiry)| *expiry > now);
        state.inserts_since_sweep = 0;
        before - state.entries.len()
    }
}
