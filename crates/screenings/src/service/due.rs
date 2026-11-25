//! The minute job of Movie Nights (design J1 steps 2–4): closing the vote and the winner
//! (V3–V6), cancelling a night nobody picked a film for (V5), going live and ending (FR-13.9).
//! The voting and event reminders (J1 steps 1 and 5) come with the notifications.

use kernel::{AppError, FilmId, MovieNightId, RoomId};
use time::OffsetDateTime;
use uuid::Uuid;

use super::ScreeningsService;
use crate::domain::{self, Leaders, NightState, Step, Tallied};
use crate::store;

/// Nights one run looks at; the rest wait for the next minute.
const NIGHTS_PER_RUN: i64 = 500;

/// What one run did: one count per step (J1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DueReport {
    /// Voting closed: a winner, or waiting for a pick (V3–V5).
    pub decided: u32,
    /// Cancelled because nobody picked a film before the start (V5).
    pub cancelled: u32,
    pub live: u32,
    pub ended: u32,
}

impl ScreeningsService {
    /// J1 steps 2–4 for every night with a step due at `now`. A night that is behind (the job
    /// was down) takes every due step in this run. A failing night is logged and skipped, so it
    /// does not hold up the others; the next run tries it again.
    pub async fn run_due(&self, now: OffsetDateTime) -> Result<DueReport, AppError> {
        let mut report = DueReport::default();
        for id in store::nights::due(&self.db, now, NIGHTS_PER_RUN).await? {
            // At most one step per state: voting → scheduled → live → ended.
            for _ in 0..4 {
                match self.next_step(MovieNightId(id), now).await {
                    Ok(Some((step, room))) => {
                        report.count(step);
                        self.night_updated(room, MovieNightId(id));
                    }
                    Ok(None) => break,
                    Err(error) => {
                        tracing::warn!(night = %id, %error, "movie night step failed");
                        break;
                    }
                }
            }
        }
        Ok(report)
    }

    /// The step due for the night at `now`, done under its row lock; `None` when nothing is due
    /// (or another run did it first).
    async fn next_step(
        &self,
        id: MovieNightId,
        now: OffsetDateTime,
    ) -> Result<Option<(Done, RoomId)>, AppError> {
        let mut tx = self.db.begin().await?;
        let Some(row) = store::nights::lock(&mut tx, id.0).await? else {
            return Ok(None);
        };
        let state = NightState::parse(&row.state)
            .ok_or_else(|| AppError::internal(format!("unknown night state {:?}", row.state)))?;
        let Some(step) =
            domain::due_step(state, now, row.voting_deadline, row.starts_at, row.ends_at)
        else {
            return Ok(None);
        };
        let done = match step {
            Step::CloseVoting => {
                let decided = self.close_voting(&mut tx, id, row.starts_at).await?;
                decided.then_some(Done::Decided)
            }
            Step::CancelWithoutFilm => store::nights::cancel_unpicked(&mut tx, id.0)
                .await?
                .then_some(Done::Cancelled),
            Step::GoLive => store::nights::advance(&mut tx, id.0, "scheduled", "live")
                .await?
                .then_some(Done::Live),
            Step::End => store::nights::advance(&mut tx, id.0, "live", "ended")
                .await?
                .then_some(Done::Ended),
        };
        tx.commit().await?;
        Ok(done.map(|done| (done, RoomId(row.room_id))))
    }

    /// V3–V6 under the night's row lock: the most "yes" votes win, a tie goes to the group
    /// score of the final participants, no "yes" waits for a pick.
    async fn close_voting(
        &self,
        tx: &mut sqlx::PgConnection,
        id: MovieNightId,
        starts_at: OffsetDateTime,
    ) -> Result<bool, AppError> {
        let tally: Vec<Tallied> = store::nights::tally(tx, id.0)
            .await?
            .into_iter()
            .map(|(film, yes, added_at)| Tallied {
                film: FilmId(film),
                yes: u32::try_from(yes).unwrap_or(u32::MAX),
                added_at,
            })
            .collect();
        let winner = match domain::leaders(&tally) {
            Leaders::NoYes => {
                return Ok(store::nights::advance(tx, id.0, "voting", "awaiting_pick").await?);
            }
            Leaders::Winner(film) => film,
            Leaders::Tie(tied) => {
                let group = self.group(tx, id).await?;
                let films: Vec<FilmId> = tied.iter().map(|t| t.film).collect();
                // An engine that fails is an engine that is unavailable (V4, C4).
                let scores = self
                    .films
                    .scores(&group, &films)
                    .await
                    .inspect_err(|error| tracing::warn!(%error, "group scores unavailable"))
                    .ok()
                    .flatten();
                domain::break_tie(&tied, scores.as_ref())
            }
        };
        self.store_winner(tx, id.0, "voting", winner, starts_at)
            .await
    }

    /// V6: the winner with `ends_at = starts_at + runtime` (120 minutes when unknown).
    pub(super) async fn store_winner(
        &self,
        tx: &mut sqlx::PgConnection,
        id: Uuid,
        from: &str,
        winner: FilmId,
        starts_at: OffsetDateTime,
    ) -> Result<bool, AppError> {
        let runtime = self
            .catalog
            .summaries(&[winner])
            .await?
            .remove(&winner)
            .and_then(|film| film.runtime_minutes)
            .and_then(|minutes| u32::try_from(minutes).ok());
        let ends_at = domain::ends_at(starts_at, runtime);
        Ok(store::nights::decide(tx, id, from, winner.0, ends_at).await?)
    }
}

/// A step that was done, for the report.
#[derive(Debug, Clone, Copy)]
enum Done {
    Decided,
    Cancelled,
    Live,
    Ended,
}

impl DueReport {
    fn count(&mut self, done: Done) {
        match done {
            Done::Decided => self.decided += 1,
            Done::Cancelled => self.cancelled += 1,
            Done::Live => self.live += 1,
            Done::Ended => self.ended += 1,
        }
    }
}
