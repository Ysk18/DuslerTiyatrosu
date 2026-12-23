//! The notices of Movie Nights and Film Events (screenings design J2; FR-13.9, FR-13.10,
//! FR-13.12, FR-14.5, FR-14.6). `notification` cannot ask `chat` who is in a room, so the
//! recipients travel in the event. Published after the commit; a notice is a side effect, so a
//! failure is logged and never undoes the change.

use kernel::{Actor, AppError, DomainEvent, FilmEventId, MovieNightId, RoomId, UserId};
use uuid::Uuid;

use super::ScreeningsService;
use crate::store;

/// The notice kinds (the kernel's `ScreeningNotice::kind`).
pub(crate) mod kind {
    pub const NIGHT_CREATED: &str = "night_created";
    pub const VOTE_REMINDER: &str = "vote_reminder";
    pub const NIGHT_DECIDED: &str = "night_decided";
    pub const NIGHT_PICK_NEEDED: &str = "night_pick_needed";
    pub const NIGHT_LIVE: &str = "night_live";
    pub const NIGHT_CHANGED: &str = "night_changed";
    pub const NIGHT_CANCELLED: &str = "night_cancelled";
    pub const EVENT_CHANGED: &str = "event_changed";
    pub const EVENT_CANCELLED: &str = "event_cancelled";
    pub const EVENT_REMINDER: &str = "event_reminder";
}

impl ScreeningsService {
    /// Publishes `kind` about `target` for `recipients`. With an `actor` (a user's change), the
    /// actor and everyone blocked with them are left out (FR-12.5); a job's notice has none.
    /// Whoever no longer sees the room is left out too: a private conversation is hidden from
    /// both users once a block exists between them (SR-23). Nobody left: nothing is published.
    pub(crate) async fn notify(
        &self,
        kind: &'static str,
        room: RoomId,
        target: Uuid,
        recipients: Vec<UserId>,
        actor: Option<&Actor>,
    ) {
        let Some(bus) = &self.events else {
            return;
        };
        let recipients = match self.recipients(room, recipients, actor).await {
            Ok(recipients) => recipients,
            Err(error) => {
                tracing::error!(%error, kind, %target, "screening notice not sent");
                return;
            }
        };
        if recipients.is_empty() {
            return;
        }
        bus.publish(DomainEvent::ScreeningNotice {
            kind,
            room,
            target,
            recipients,
        });
    }

    async fn recipients(
        &self,
        room: RoomId,
        mut users: Vec<UserId>,
        actor: Option<&Actor>,
    ) -> Result<Vec<UserId>, AppError> {
        let mut seen = std::collections::HashSet::new();
        users.retain(|user| seen.insert(*user));
        if let Some(actor) = actor {
            let blocked = self.identity.policy().blocked_with(actor.id).await?;
            users.retain(|user| *user != actor.id && !blocked.contains(user));
        }
        // SR-23: only a private conversation hides a room from a member (a block between its
        // two users), and it has two members, so a longer list needs no check.
        if users.len() <= 2 {
            let mut seeing = Vec::with_capacity(users.len());
            for user in users {
                match self.chat.ensure_member(user, room).await {
                    Ok(_) => seeing.push(user),
                    Err(AppError::NotFound) => {}
                    Err(error) => return Err(error),
                }
            }
            users = seeing;
        }
        Ok(users)
    }

    /// The participants of a night, in the order they joined.
    pub(crate) async fn night_participants(
        &self,
        id: MovieNightId,
    ) -> Result<Vec<UserId>, AppError> {
        let rows = store::nights::participants(&mut *self.db.acquire().await?, &[id.0]).await?;
        Ok(rows.into_iter().map(|row| UserId(row.user_id)).collect())
    }

    /// Everyone going to an event, in the order they joined.
    pub(crate) async fn event_going(&self, id: FilmEventId) -> Result<Vec<UserId>, AppError> {
        let rows = store::events::going(&self.db, &[id.0]).await?;
        Ok(rows.into_iter().map(|row| UserId(row.user_id)).collect())
    }

    /// Notifies the participants of a night about a change `actor` made.
    pub(crate) async fn notify_night(
        &self,
        kind: &'static str,
        room: RoomId,
        id: MovieNightId,
        actor: Option<&Actor>,
    ) {
        match self.night_participants(id).await {
            Ok(users) => self.notify(kind, room, id.0, users, actor).await,
            Err(error) => tracing::error!(%error, kind, night = %id, "screening notice not sent"),
        }
    }

    /// Notifies everyone going to an event about a change `actor` made.
    pub(crate) async fn notify_event(
        &self,
        kind: &'static str,
        room: RoomId,
        id: FilmEventId,
        actor: Option<&Actor>,
    ) {
        match self.event_going(id).await {
            Ok(users) => self.notify(kind, room, id.0, users, actor).await,
            Err(error) => tracing::error!(%error, kind, event = %id, "screening notice not sent"),
        }
    }
}
