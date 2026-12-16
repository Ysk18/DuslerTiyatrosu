//! The minute job (design J1): the voting reminder (step 1), closing the vote and the winner
//! (V3–V6), cancelling a night nobody picked a film for (V5), going live and ending (FR-13.9),
//! and the Film Event reminder (step 5, E5). Every step that changes something sends its
//! notice (J2) after its commit.

use kernel::{AppError, FilmEventId, FilmId, MovieNightId, RoomId, UserId};
use time::OffsetDateTime;

use super::ScreeningsService;
use super::nights::NightDecision;
use super::notices::kind;
use crate::domain::{self, Leaders, NightState, Step, Tallied};
use crate::store;

/// Nights (and, for each reminder, nights or events) one run looks at; the rest wait for the
/// next minute.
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
    /// Nights whose voting reminder was claimed (J1 step 1, FR-13.12); one whose participants
    /// had all voted counts too, with nobody to tell.
    pub vote_reminders: u32,
    /// Film Events whose 24-hour reminder was claimed (J1 step 5, FR-14.5).
    pub event_reminders: u32,
}

impl ScreeningsService {
    /// J1 steps 1–5 at `now`. A night that is behind (the job was down) takes every due step in
    /// this run. A failing night is logged and skipped, so it does not hold up the others; the
    /// next run tries it again. A failing reminder claim is logged too and holds up nothing
    /// (#208 review): its reminders wait for the next run.
    pub async fn run_due(&self, now: OffsetDateTime) -> Result<DueReport, AppError> {
        let mut report = DueReport {
            vote_reminders: self.vote_reminders(now).await.unwrap_or_else(|error| {
                tracing::error!(%error, "voting reminders not claimed");
                0
            }),
            ..DueReport::default()
        };
        for id in store::nights::due(&self.db, now, NIGHTS_PER_RUN).await? {
            // At most one step per state: voting → scheduled → live → ended.
            for _ in 0..4 {
                match self.next_step(MovieNightId(id), now).await {
                    Ok(Some((step, room))) => {
                        report.count(step);
                        self.night_updated(room, MovieNightId(id));
                        self.notify_step(step, room, MovieNightId(id)).await;
                    }
                    Ok(None) => break,
                    Err(error) => {
                        tracing::warn!(night = %id, %error, "movie night step failed");
                        break;
                    }
                }
            }
        }
        report.event_reminders = self.event_reminders(now).await.unwrap_or_else(|error| {
            tracing::error!(%error, "event reminders not claimed");
            0
        });
        Ok(report)
    }

    /// J1 step 1 (FR-13.12): an hour before the deadline, the participants who have not voted
    /// on every candidate are reminded, once per night.
    async fn vote_reminders(&self, now: OffsetDateTime) -> Result<u32, AppError> {
        let claimed = store::nights::claim_vote_reminders(&self.db, now, NIGHTS_PER_RUN).await?;
        for (id, room) in &claimed {
            match store::nights::not_fully_voted(&self.db, *id).await {
                Ok(users) => {
                    let users = users.into_iter().map(UserId).collect();
                    self.notify(kind::VOTE_REMINDER, RoomId(*room), *id, users, None)
                        .await;
                }
                Err(error) => tracing::error!(%error, night = %id, "vote reminder not sent"),
            }
        }
        Ok(u32::try_from(claimed.len()).unwrap_or(u32::MAX))
    }

    /// J1 step 5 (E5, FR-14.5): a day before an event, everyone going is reminded, once.
    async fn event_reminders(&self, now: OffsetDateTime) -> Result<u32, AppError> {
        let claimed = store::events::claim_reminders(&self.db, now, NIGHTS_PER_RUN).await?;
        for (id, room) in &claimed {
            self.notify_event(kind::EVENT_REMINDER, RoomId(*room), FilmEventId(*id), None)
                .await;
        }
        Ok(u32::try_from(claimed.len()).unwrap_or(u32::MAX))
    }

    /// The notice of a step the job did (J2).
    async fn notify_step(&self, step: Done, room: RoomId, id: MovieNightId) {
        let kind = match step {
            Done::Decided => kind::NIGHT_DECIDED,
            Done::Cancelled => kind::NIGHT_CANCELLED,
            Done::Live => kind::NIGHT_LIVE,
            Done::Ended => return,
            Done::AwaitingPick => {
                match self.pickers(room, id).await {
                    Ok(users) => {
                        self.notify(kind::NIGHT_PICK_NEEDED, room, id.0, users, None)
                            .await
                    }
                    Err(error) => tracing::error!(%error, night = %id, "pick notice not sent"),
                }
                return;
            }
        };
        self.notify_night(kind, room, id, None).await;
    }

    /// Who may pick the film of a night nobody said yes to (V5): its creator while they are in
    /// the room, otherwise the room's owner and moderators.
    async fn pickers(&self, room: RoomId, id: MovieNightId) -> Result<Vec<UserId>, AppError> {
        let creator = store::nights::find(&self.db, id.0)
            .await?
            .and_then(|row| row.created_by)
            .map(UserId);
        let members = match self.chat.members(room).await {
            Ok(members) => members,
            Err(AppError::NotFound) => return Ok(Vec::new()),
            Err(error) => return Err(error),
        };
        if let Some(creator) = creator.filter(|creator| members.contains(creator)) {
            return Ok(vec![creator]);
        }
        let mut pickers = Vec::new();
        for member in members {
            match self.chat.ensure_member(member, room).await {
                Ok(membership) if membership.role.can_moderate() => pickers.push(member),
                Ok(_) | Err(AppError::NotFound) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(pickers)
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
                self.close_voting(&mut tx, id, row.starts_at, prepared)
                    .await?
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
            Leaders::Winner(film) => Some((film, NightDecision::Votes)),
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
                Some((
                    domain::break_tie(&tied, scores.as_ref()),
                    NightDecision::TieBreak,
                ))
            }
        };
        let outcome = match winner {
            None => Outcome::AwaitPick,
            Some((film, decision)) => Outcome::Winner {
                film,
                runtime: self.runtime_of(film).await?,
                // The winner's count in the tally it was decided on (BG-SCR-04).
                yes: tally.iter().find(|t| t.film == film).map_or(0, |t| t.yes),
                decision,
            },
        };
        Ok(Closing { tally, outcome })
    }

    /// Closes the vote under the night's row lock with what [`Self::prepare_close`] decided.
    /// `None` when the count changed since (the next run prepares it again) or another run
    /// closed it first.
    async fn close_voting(
        &self,
        tx: &mut sqlx::PgConnection,
        id: MovieNightId,
        starts_at: OffsetDateTime,
        prepared: Closing,
    ) -> Result<Option<Done>, AppError> {
        if tally(tx, id).await? != prepared.tally {
            return Ok(None);
        }
        Ok(match prepared.outcome {
            Outcome::AwaitPick => store::nights::advance(tx, id.0, "voting", "awaiting_pick")
                .await?
                .then_some(Done::AwaitingPick),
            Outcome::Winner {
                film,
                runtime,
                yes,
                decision,
            } => {
                let ends_at = domain::ends_at(starts_at, runtime);
                store::nights::decide(
                    tx,
                    id.0,
                    "voting",
                    film.0,
                    ends_at,
                    i32::try_from(yes).unwrap_or(i32::MAX),
                    decision.as_str(),
                )
                .await?
                .then_some(Done::Decided)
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
    /// The winner, its runtime (V3, V4, V6), its "yes" votes and how it won (BG-SCR-04).
    Winner {
        film: FilmId,
        runtime: Option<u32>,
        yes: u32,
        decision: NightDecision,
    },
}

/// A step that was done, for the report.
#[derive(Debug, Clone, Copy)]
enum Done {
    /// A winner (V3, V4).
    Decided,
    /// No "yes" vote: waiting for a pick (V5).
    AwaitingPick,
    Cancelled,
    Live,
    Ended,
}

impl DueReport {
    fn count(&mut self, done: Done) {
        match done {
            Done::Decided | Done::AwaitingPick => self.decided += 1,
            Done::Cancelled => self.cancelled += 1,
            Done::Live => self.live += 1,
            Done::Ended => self.ended += 1,
        }
    }
}
