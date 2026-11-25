//! What chat's room events do to nights and events (design A3, A4; FR-13.3, FR-11.5, FR-11.7).
//! `services/api` forwards the events after chat's commit. Every handler is idempotent: a
//! second delivery finds nothing left to change.

use kernel::{AppError, DomainEvent, FilmEventId, MovieNightId, RoomId, UserId};

use super::ScreeningsService;
use super::events::EventCancelReason;
use super::nights::NightCancelReason;
use crate::domain::{self, NightState};
use crate::store;

impl ScreeningsService {
    /// Reacts to `RoomMemberLeft`, `RoomMemberRemoved` and `RoomClosed`; other events change
    /// nothing.
    pub async fn handle_event(&self, event: &DomainEvent) -> Result<(), AppError> {
        match event {
            DomainEvent::RoomMemberLeft { room, user }
            | DomainEvent::RoomMemberRemoved { room, user } => self.member_gone(*room, *user).await,
            DomainEvent::RoomClosed { room } => self.room_closed(*room).await,
            _ => Ok(()),
        }
    }

    /// A3: `user` is no longer in `room`. They leave its nights that are not live or over and
    /// its upcoming events, with their ticket marks. While voting is open this is a normal leave
    /// (N3, N4): the suggestions are refreshed, and a night left without participants is
    /// cancelled, also when account deletion already removed the participant (A4). After the
    /// deadline only the participant list changes; the result stays.
    async fn member_gone(&self, room: RoomId, user: UserId) -> Result<(), AppError> {
        let now = self.now();
        for id in store::nights::open_of_room(&self.db, room.0).await? {
            let mut tx = self.db.begin().await?;
            let Some(row) = store::nights::lock(&mut tx, id).await? else {
                continue;
            };
            let state = NightState::parse(&row.state).ok_or_else(|| {
                AppError::internal(format!("unknown night state {:?}", row.state))
            })?;
            if !state.is_changeable() {
                continue;
            }
            let left = store::nights::leave(&mut tx, id, user.0).await?;
            let voting = domain::is_voting_open(state, now, row.voting_deadline);
            let mut cancelled = false;
            if voting
                && store::nights::participants(&mut tx, &[id])
                    .await?
                    .is_empty()
            {
                cancelled =
                    store::nights::cancel(&mut tx, id, NightCancelReason::NoParticipants.as_str())
                        .await?;
            }
            tx.commit().await?;
            if voting && left && !cancelled {
                self.refresh(MovieNightId(id)).await;
            }
            if left || cancelled {
                self.night_updated(room, MovieNightId(id));
            }
        }
        let mut conn = self.db.acquire().await?;
        for id in store::events::upcoming_of_room(&self.db, room.0, now).await? {
            if store::events::leave(&mut conn, id, user.0).await? {
                self.event_updated(room, FilmEventId(id));
            }
        }
        Ok(())
    }

    /// A3: the room closed (its last member left, or moderation removed it). Its open nights
    /// and upcoming events are cancelled (`room_closed`); live and past ones stay.
    async fn room_closed(&self, room: RoomId) -> Result<(), AppError> {
        let now = self.now();
        let mut conn = self.db.acquire().await?;
        for id in store::nights::open_of_room(&self.db, room.0).await? {
            store::nights::cancel(&mut conn, id, NightCancelReason::RoomClosed.as_str()).await?;
        }
        for id in store::events::upcoming_of_room(&self.db, room.0, now).await? {
            store::events::cancel(&mut conn, id, EventCancelReason::RoomClosed.as_str(), now)
                .await?;
        }
        Ok(())
    }
}
