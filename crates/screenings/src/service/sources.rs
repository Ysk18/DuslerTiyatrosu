//! How moderation reads and removes Movie Nights and Film Events (design M2; moderation
//! contract K5; FR-15.6). `services/api` registers them with `ModerationService::set_source`.
//!
//! They hold the pool and chat's `RoomAccess`, never a `ScreeningsService` or a `ChatService`:
//! both hold moderation, which holds the sources, and the cycle would keep the whole state
//! alive (dev log 2026-11-22, `services/api/tests/state_drop.rs`).

use async_trait::async_trait;
use chat::RoomAccess;
use kernel::{Actor, AppError, Role, RoomId, UserId};
use moderation::{ContentSnapshot, ContentSource};
use sqlx::PgPool;
use uuid::Uuid;

use super::Updated;
use crate::store;

/// Movie Nights (`ContentKind::MovieNight`): the title.
#[derive(Clone)]
pub struct MovieNightSource {
    db: PgPool,
    rooms: RoomAccess,
}

impl MovieNightSource {
    pub fn new(db: PgPool, rooms: RoomAccess) -> Self {
        Self { db, rooms }
    }
}

/// Film Events (`ContentKind::FilmEvent`): the venue, the note and the links.
#[derive(Clone)]
pub struct FilmEventSource {
    db: PgPool,
    rooms: RoomAccess,
}

impl FilmEventSource {
    pub fn new(db: PgPool, rooms: RoomAccess) -> Self {
        Self { db, rooms }
    }
}

/// Members of the room and staff may read it (A1).
async fn readable(rooms: &RoomAccess, viewer: &Actor, room: Uuid) -> Result<(), AppError> {
    if viewer.role < Role::Moderator {
        rooms.ensure_member(viewer.id, RoomId(room)).await?;
    }
    Ok(())
}

/// The snapshot of a night's or an event's `text`. A creator who deleted their account leaves
/// the content in the room, so it stays moderated under their old name (SR-22).
fn snapshot_of(created_by: Option<Uuid>, created_by_name: String, text: String) -> ContentSnapshot {
    match created_by {
        Some(author) => ContentSnapshot::by(UserId(author), text),
        None => ContentSnapshot::of_deleted_account(created_by_name, text),
    }
}

#[async_trait]
impl ContentSource for MovieNightSource {
    async fn snapshot(&self, viewer: &Actor, id: Uuid) -> Result<ContentSnapshot, AppError> {
        let (room, created_by, created_by_name, title, cancel_note) =
            store::nights::snapshot(&self.db, id)
                .await?
                .ok_or(AppError::NotFound)?;
        readable(&self.rooms, viewer, room).await?;
        // The creator's cancel note is the creator's text too (BG-SCR-06, SEC-SCR-10).
        let text = [title, cancel_note]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join("\n");
        Ok(snapshot_of(created_by, created_by_name, text))
    }

    /// SR-02: a night of a private conversation is left alone by moderation's domain scan.
    async fn in_private_conversation(&self, id: Uuid) -> Result<bool, AppError> {
        match store::nights::snapshot(&self.db, id).await? {
            Some(row) => self.rooms.is_private_conversation(RoomId(row.0)).await,
            None => Ok(false),
        }
    }

    /// Cancels the night (`moderation`) unless it is live or over, and hides it from everyone
    /// but staff. The participants' notice comes with the notifications (J2).
    async fn remove(&self, id: Uuid) -> Result<(), AppError> {
        if let Some(room) = store::nights::remove(&self.db, id).await? {
            // The open room reloads and finds it gone (J3).
            self.rooms
                .broadcast(RoomId(room), "screenings.night_updated", &Updated { id });
        }
        Ok(())
    }

    /// SR-19: shows the night again (still cancelled if the removal cancelled it).
    async fn restore(&self, id: Uuid) -> Result<(), AppError> {
        if let Some(room) = store::nights::restore(&self.db, id).await? {
            self.rooms
                .broadcast(RoomId(room), "screenings.night_updated", &Updated { id });
        }
        Ok(())
    }
}

#[async_trait]
impl ContentSource for FilmEventSource {
    async fn snapshot(&self, viewer: &Actor, id: Uuid) -> Result<ContentSnapshot, AppError> {
        let (
            room,
            created_by,
            created_by_name,
            venue_name,
            venue_address,
            note,
            festival_url,
            ticket_url,
            cancel_note,
        ) = store::events::snapshot(&self.db, id)
            .await?
            .ok_or(AppError::NotFound)?;
        readable(&self.rooms, viewer, room).await?;
        // The creator's cancel note comes last (BG-SCR-06, SEC-SCR-10).
        let text = [
            Some(venue_name),
            Some(venue_address),
            note,
            festival_url,
            ticket_url,
            cancel_note,
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("\n");
        Ok(snapshot_of(created_by, created_by_name, text))
    }

    /// Cancels the event (`moderation`) and hides it from everyone but staff.
    async fn remove(&self, id: Uuid) -> Result<(), AppError> {
        if let Some(room) = store::events::remove(&self.db, id).await? {
            self.rooms
                .broadcast(RoomId(room), "screenings.event_updated", &Updated { id });
        }
        Ok(())
    }

    /// SR-19: shows the event again, still cancelled.
    async fn restore(&self, id: Uuid) -> Result<(), AppError> {
        if let Some(room) = store::events::restore(&self.db, id).await? {
            self.rooms
                .broadcast(RoomId(room), "screenings.event_updated", &Updated { id });
        }
        Ok(())
    }
}
