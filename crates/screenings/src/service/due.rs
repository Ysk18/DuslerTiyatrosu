//! The minute job of Movie Nights (design J1 steps 2–4): closing the vote and the winner
//! (V3–V6), cancelling a night nobody picked a film for (V5), going live and ending (FR-13.9).
//! The voting and event reminders (J1 steps 1 and 5) come with the notifications.

use kernel::{AppError, FilmId, MovieNightId, RoomId};
use time::OffsetDateTime;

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
    /// (or another run did it first). Closing the vote is prepared before the lock: a tie asks
    /// identity and the recommender, the winner's runtime asks catalog, and none of them is asked
    /// while the lock and its connection are held (#174).
    async fn next_step(
        &self,
        id: MovieNightId,
        now: OffsetDateTime,
    ) -> Result<Option<(Done, RoomId)>, AppError> {
        let prepared = match store::nights::find(&self.db, id.0).await? {
            Some(row) if step_of(&row, now)? == Some(Step::CloseVoting) => {
                Some(self.prepare_close(id).await?)
            }
            _ => None,
        };

        let mut tx = self.db.begin().await?;
        let Some(row) = store::nights::lock(&mut tx, id.0).await? else {
            return Ok(None);
        };
        let Some(step) = step_of(&row, now)? else {
            return Ok(None);
        };
        let done = match step {
            Step::CloseVoting => {
                // Due only since the first read: the next run prepares it.
                let Some(prepared) = prepared else {
                    return Ok(None);
                };
                let decided = self
                    .close_voting(&mut tx, id, row.starts_at, prepared)
                    .await?;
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

    /// V3–V6 without the lock: the count, and what it decides. The most "yes" votes win, a tie
    /// goes to the group score of the final participants, no "yes" waits for a pick.
    async fn prepare_close(&self, id: MovieNightId) -> Result<Closing, AppError> {
        let tally = tally(&mut *self.db.acquire().await?, id).await?;
        let winner = match domain::leaders(&tally) {
            Leaders::NoYes => None,
            Leaders::Winner(film) => Some(film),
            Leaders::Tie(tied) => {
                let group = self.group(id).await?;
                let films: Vec<FilmId> = tied.iter().map(|t| t.film).collect();
                // An engine that fails is an engine that is unavailable (V4, C4).
                let scores = self
                    .films
                    .scores(&group, &films)
                    .await
                    .inspect_err(|error| tracing::warn!(%error, "group scores unavailable"))
                    .ok()
                    .flatten();
                Some(domain::break_tie(&tied, scores.as_ref()))
            }
        };
        let outcome = match winner {
            None => Outcome::AwaitPick,
            Some(film) => Outcome::Winner {
                film,
                runtime: self.runtime_of(film).await?,
            },
        };
        Ok(Closing { tally, outcome })
    }

    /// Closes the vote under the night's row lock with what [`Self::prepare_close`] decided.
    /// `false` when the count changed since (the next run prepares it again) or another run
    /// closed it first.
    async fn close_voting(
        &self,
        tx: &mut sqlx::PgConnection,
        id: MovieNightId,
        starts_at: OffsetDateTime,
        prepared: Closing,
    ) -> Result<bool, AppError> {
        if tally(tx, id).await? != prepared.tally {
            return Ok(false);
        }
        Ok(match prepared.outcome {
            Outcome::AwaitPick => {
                store::nights::advance(tx, id.0, "voting", "awaiting_pick").await?
            }
            Outcome::Winner { film, runtime } => {
                let ends_at = domain::ends_at(starts_at, runtime);
                store::nights::decide(tx, id.0, "voting", film.0, ends_at).await?
            }
        })
    }

    /// The film's runtime in minutes for V6 (`ends_at`), from catalog. Asked before the night's
    /// row is locked.
    pub(super) async fn runtime_of(&self, film: FilmId) -> Result<Option<u32>, AppError> {
        Ok(self
            .catalog
            .summaries(&[film])
            .await?
            .remove(&film)
            .and_then(|film| film.runtime_minutes)
            .and_then(|minutes| u32::try_from(minutes).ok()))
    }
}

/// The step due for `row` at `now`.
fn step_of(row: &store::nights::NightRow, now: OffsetDateTime) -> Result<Option<Step>, AppError> {
    let state = NightState::parse(&row.state)
        .ok_or_else(|| AppError::internal(format!("unknown night state {:?}", row.state)))?;
    Ok(domain::due_step(
        state,
        now,
        row.voting_deadline,
        row.starts_at,
        row.ends_at,
    ))
}

/// The final count of a night (V4).
async fn tally(conn: &mut sqlx::PgConnection, id: MovieNightId) -> Result<Vec<Tallied>, AppError> {
    Ok(store::nights::tally(conn, id.0)
        .await?
        .into_iter()
        .map(|(film, yes, added_at)| Tallied {
            film: FilmId(film),
            yes: u32::try_from(yes).unwrap_or(u32::MAX),
            added_at,
        })
        .collect())
}

/// Closing the vote, prepared without the lock: the count it was decided on and the decision.
struct Closing {
    tally: Vec<Tallied>,
    outcome: Outcome,
}

enum Outcome {
    /// No "yes" vote: the night waits for a pick (V5).
    AwaitPick,
    /// The winner and its runtime (V3, V4, V6).
    Winner { film: FilmId, runtime: Option<u32> },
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
