//! Movie Night use cases before the result (design sections 5–7; FR-13.1–FR-13.5, FR-13.10,
//! FR-13.11). Closing the vote, the pick and the live steps come with the minute job.

use std::collections::{HashMap, HashSet};

use chat::{RoomCard, RoomKind};
use kernel::{Actor, AppError, FilmId, MovieNightId, RoomId, UserId};
use moderation::{ContentKind, ContentRef};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::films::{FilmCards, ScreeningFilm};
use super::notices::kind;
use super::people::ScreeningUser;
use super::{
    CancelView, OPEN_NIGHTS_PER_ROOM, ScreeningsService, acts_as_creator, may_manage, may_pick,
};
use crate::domain::{self, CandidateState, NightState, ROOM_LIST_PAGE, Source};
use crate::store::{self, nights::NewCandidate, nights::NewNightRow, nights::NightRow};

/// A new Movie Night (N1, N2, FR-13.1). Times carry their UTC offset (NFR-34).
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct NewMovieNight {
    #[schema(value_type = Uuid)]
    pub room: RoomId,
    pub title: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub starts_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub voting_deadline: OffsetDateTime,
}

/// A new start, and a new voting deadline while voting is open (N6, FR-13.10).
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct NightTimeChange {
    #[serde(with = "time::serde::rfc3339")]
    pub starts_at: OffsetDateTime,
    #[serde(default, with = "time::serde::rfc3339::option")]
    pub voting_deadline: Option<OffsetDateTime>,
}

/// How a Movie Night's film was chosen (V3–V5; BG-SCR-04).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum NightDecision {
    /// The most "yes" votes (V3).
    Votes,
    /// Tied on "yes" votes; the group score or the candidate added first decided (V4).
    TieBreak,
    /// Nobody said yes; the creator or a room moderator picked it (V5).
    Pick,
}

impl NightDecision {
    const ALL: [Self; 3] = [Self::Votes, Self::TieBreak, Self::Pick];

    /// The stored text (`movie_nights.decision`).
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Votes => "votes",
            Self::TieBreak => "tie_break",
            Self::Pick => "pick",
        }
    }

    fn parse(value: &str) -> Result<Self, AppError> {
        Self::ALL
            .into_iter()
            .find(|decision| decision.as_str() == value)
            .ok_or_else(|| AppError::internal(format!("unknown night decision {value:?}")))
    }
}

/// The optional note shown with a cancelled night or event (M-NIGHT-08, M-EVENT-03; BG-SCR-06).
#[derive(Debug, Deserialize, ToSchema)]
pub struct CancelInput {
    /// At most 200 characters; trimmed; empty means none. Passes the content filter.
    pub note: Option<String>,
}

/// Why a Movie Night was cancelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum NightCancelReason {
    Creator,
    RoomModerator,
    NoParticipants,
    NoFilm,
    RoomClosed,
    Moderation,
}

impl NightCancelReason {
    const ALL: [Self; 6] = [
        Self::Creator,
        Self::RoomModerator,
        Self::NoParticipants,
        Self::NoFilm,
        Self::RoomClosed,
        Self::Moderation,
    ];

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Creator => "creator",
            Self::RoomModerator => "room_moderator",
            Self::NoParticipants => "no_participants",
            Self::NoFilm => "no_film",
            Self::RoomClosed => "room_closed",
            Self::Moderation => "moderation",
        }
    }

    fn parse(value: &str) -> Result<Self, AppError> {
        Self::ALL
            .into_iter()
            .find(|reason| reason.as_str() == value)
            .ok_or_else(|| AppError::internal(format!("unknown cancel reason {value:?}")))
    }
}

/// One candidate film. Votes stay private: only the caller's own vote is shown (V2).
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Candidate {
    pub film: ScreeningFilm,
    pub source: Source,
    /// Who added it; `None` for a suggestion, a deleted account, or a user the caller may not
    /// see (A2).
    pub added_by: Option<ScreeningUser>,
    pub added_by_name: Option<String>,
    pub my_vote: Option<bool>,
}

/// The caller's own part in a night, and what they may do with it. The apps show only the
/// actions that will work; the service checks every action again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
pub struct MyNightPart {
    pub participant: bool,
    /// May change the time or cancel (N6, N7): the creator or a room moderator, before live.
    pub can_manage: bool,
    /// May pick the film (V5): the night waits for a pick and the caller is the creator, or a
    /// room moderator once the creator has left the room.
    pub can_pick: bool,
    /// May report it (FR-15.5): anyone but its creator, in every state, since moderation
    /// refuses one's own content (FR-02.11); nobody once the creator deleted their account.
    pub can_report: bool,
}

/// One page of a room's Movie Nights, newest first (FR-13.11).
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MovieNightPage {
    pub items: Vec<MovieNight>,
    pub page: u32,
    /// Whether the next page has nights.
    pub has_more: bool,
}

/// A Movie Night as its card and detail screen show it (D1).
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MovieNight {
    #[schema(value_type = Uuid)]
    pub id: MovieNightId,
    #[schema(value_type = Uuid)]
    pub room: RoomId,
    /// `None` after the creator deleted their account; `created_by_name` stays (ADR 0020).
    pub created_by: Option<ScreeningUser>,
    pub created_by_name: String,
    pub title: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub starts_at: OffsetDateTime,
    #[serde(with = "time::serde::rfc3339")]
    pub voting_deadline: OffsetDateTime,
    pub state: NightState,
    pub winner: Option<ScreeningFilm>,
    /// Set exactly when `winner` is set, so always set in the `scheduled`, `live` and `ended`
    /// states; `null` while voting or without a pick (BG-CAT-11).
    #[serde(with = "time::serde::rfc3339::option")]
    pub ends_at: Option<OffsetDateTime>,
    /// The card's "time changed" flag (FR-13.10).
    pub time_changed: bool,
    pub cancelled: Option<NightCancelReason>,
    /// Everyone taking part, the same number for every viewer (A2).
    pub participant_count: i64,
    /// Participants in the order they joined, without users blocked with the caller or
    /// suspended (FR-13.11).
    pub participants: Vec<ScreeningUser>,
    /// Participants who voted on every candidate: "6 of 7 voted" (V2).
    pub finished_voters: i64,
    /// The shown participants (`participants`) who voted on every current candidate (V2): a mark
    /// next to each. Never says what anyone voted. Users hidden from the caller are left out,
    /// like in `participants`; `finished_voters` still counts everyone.
    #[schema(value_type = Vec<Uuid>)]
    pub finished_voter_ids: Vec<UserId>,
    /// "Yes" votes of the winner when it was decided; `None` while there is no winner.
    pub winner_yes: Option<i64>,
    /// How the winner was decided; `None` while there is no winner.
    pub decision: Option<NightDecision>,
    /// The start before the latest change that moved it ("Was 19:30"); `None` if the start
    /// never moved.
    #[serde(with = "time::serde::rfc3339::option")]
    pub previous_starts_at: Option<OffsetDateTime>,
    /// Who cancelled it, for `creator` and `room_moderator`; `None` for the other reasons, a
    /// deleted account (then `cancelled_by_name` stays) or a user hidden from the caller (A2,
    /// then the name and the note are `None` too).
    pub cancelled_by: Option<ScreeningUser>,
    pub cancelled_by_name: Option<String>,
    /// The canceller's note; `None` without one or when the canceller is hidden from the caller.
    pub cancel_note: Option<String>,
    /// Added first first (FR-13.7).
    pub candidates: Vec<Candidate>,
    pub me: MyNightPart,
}

impl ScreeningsService {
    /// N2: a room member creates a Movie Night and is its first participant; in a private
    /// conversation both users take part. Suggestions are added (C3) and the card goes into the
    /// room timeline (FR-11.15).
    pub async fn create_night(
        &self,
        actor: &Actor,
        input: NewMovieNight,
    ) -> Result<MovieNight, AppError> {
        self.count_write(actor)?;
        self.counting_create(actor, self.try_create_night(actor, input))
            .await
    }

    async fn try_create_night(
        &self,
        actor: &Actor,
        input: NewMovieNight,
    ) -> Result<MovieNight, AppError> {
        let membership = self.member(actor, input.room).await?;
        let now = self.now();
        let title = domain::clean_title(input.title.as_deref())?;
        domain::check_night_times(now, input.voting_deadline, input.starts_at)?;
        let id = MovieNightId(Uuid::now_v7());
        if let Some(title) = &title {
            let target = ContentRef {
                kind: ContentKind::MovieNight,
                id: id.0,
            };
            // SR-02: in a private conversation a flag copies nothing into the staff queue.
            if membership.kind == RoomKind::Direct {
                self.moderation
                    .screen_private(actor.id, target, title)
                    .await?;
            } else {
                self.moderation.screen(actor.id, target, title).await?;
            }
        }
        let name = self.username(actor).await?;
        let mut taking_part = vec![actor.id];
        if membership.kind == RoomKind::Direct {
            taking_part.extend(
                self.chat
                    .members(input.room)
                    .await?
                    .into_iter()
                    .filter(|user| *user != actor.id),
            );
        }

        let mut tx = self.db.begin().await?;
        // SR-25: one create at a time per room, so the count below holds until the commit.
        store::lock_room_creates(&mut tx, input.room.0).await?;
        if store::nights::open_in_room(&mut tx, input.room.0).await? >= OPEN_NIGHTS_PER_ROOM {
            return Err(AppError::Conflict(format!(
                "This room already has {OPEN_NIGHTS_PER_ROOM} open Movie Nights. Wait for one to end, or cancel one."
            )));
        }
        let row = NewNightRow {
            id: id.0,
            room_id: input.room.0,
            created_by: actor.id.0,
            created_by_name: &name,
            title: title.as_deref(),
            starts_at: input.starts_at,
            voting_deadline: input.voting_deadline,
        };
        store::nights::insert(&mut tx, &row).await?;
        for user in taking_part {
            store::nights::join(&mut tx, id.0, user.0).await?;
        }
        tx.commit().await?;

        self.refresh(id).await;
        // After the commit (room contract): a failed card does not undo the night.
        if let Err(error) = self
            .chat
            .post_card(actor.id, input.room, RoomCard::MovieNight(id))
            .await
        {
            tracing::error!(%error, night = %id, "the Movie Night card could not be posted");
        }
        self.night_updated(input.room, id);
        match self.chat.members(input.room).await {
            Ok(members) => {
                self.notify(kind::NIGHT_CREATED, input.room, id.0, members, Some(actor))
                    .await
            }
            Err(error) => tracing::error!(%error, night = %id, "screening notice not sent"),
        }
        self.movie_night(actor, id).await
    }

    /// One Movie Night, for members of its room (A1, FR-13.11).
    pub async fn movie_night(
        &self,
        actor: &Actor,
        id: MovieNightId,
    ) -> Result<MovieNight, AppError> {
        let row = self.visible_night(actor, id).await?.0;
        Ok(self.night_views(actor, vec![row]).await?.remove(0))
    }

    /// One page of the open Movie Nights `actor` takes part in, across the rooms they can open
    /// now: live first, then by the voting deadline or the start, soonest first (BG-SCR-01).
    /// [`ROOM_LIST_PAGE`] a page; `Validation` for a page outside 1 to 1000, before anything
    /// else. The rooms come from chat (A1), asked before a connection is taken.
    pub async fn my_nights(&self, actor: &Actor, page: u32) -> Result<MovieNightPage, AppError> {
        let offset = domain::page_offset(page)?;
        let rooms = self.my_rooms(actor).await?;
        let mut rows =
            store::nights::mine(&self.db, actor.id.0, &rooms, offset, super::page_rows()?).await?;
        let has_more = rows.len() > ROOM_LIST_PAGE;
        rows.truncate(ROOM_LIST_PAGE);
        Ok(MovieNightPage {
            items: self.night_views(actor, rows).await?,
            page,
            has_more,
        })
    }

    /// One page of the room's Movie Nights, newest first, [`ROOM_LIST_PAGE`] a page
    /// (SEC-SCR-05). `Validation` for a page outside 1 to 1000, before the membership check.
    pub async fn room_nights(
        &self,
        actor: &Actor,
        room: RoomId,
        page: u32,
    ) -> Result<MovieNightPage, AppError> {
        let offset = domain::page_offset(page)?;
        self.member(actor, room).await?;
        let mut rows =
            store::nights::of_room(&self.db, room.0, offset, super::page_rows()?).await?;
        let has_more = rows.len() > ROOM_LIST_PAGE;
        rows.truncate(ROOM_LIST_PAGE);
        Ok(MovieNightPage {
            items: self.night_views(actor, rows).await?,
            page,
            has_more,
        })
    }

    /// N3: a room member joins while voting is open. Joining twice changes nothing.
    pub async fn join_night(&self, actor: &Actor, id: MovieNightId) -> Result<(), AppError> {
        self.count_write(actor)?;
        let room = RoomId(self.visible_night(actor, id).await?.0.room_id);
        let mut tx = self.db.begin().await?;
        self.lock_voting(&mut tx, id).await?;
        store::nights::join(&mut tx, id.0, actor.id.0).await?;
        tx.commit().await?;
        self.refresh(id).await;
        self.night_updated(room, id);
        Ok(())
    }

    /// N3, N4: a participant leaves while voting is open, taking their votes. When the last one
    /// leaves, the night is cancelled. Leaving twice changes nothing.
    pub async fn leave_night(&self, actor: &Actor, id: MovieNightId) -> Result<(), AppError> {
        self.count_write(actor)?;
        let room = RoomId(self.visible_night(actor, id).await?.0.room_id);
        let mut tx = self.db.begin().await?;
        self.lock_voting(&mut tx, id).await?;
        let mut cancelled = false;
        if store::nights::leave(&mut tx, id.0, actor.id.0).await?
            && store::nights::participants(&mut tx, &[id.0])
                .await?
                .is_empty()
        {
            cancelled = store::nights::cancel(
                &mut tx,
                id.0,
                NightCancelReason::NoParticipants.as_str(),
                None,
            )
            .await?;
        }
        tx.commit().await?;
        if !cancelled {
            self.refresh(id).await;
        }
        self.night_updated(room, id);
        Ok(())
    }

    /// C2: a participant adds a catalogue film while voting is open.
    pub async fn add_candidate(
        &self,
        actor: &Actor,
        id: MovieNightId,
        film: FilmId,
    ) -> Result<(), AppError> {
        self.count_write(actor)?;
        let room = RoomId(self.visible_night(actor, id).await?.0.room_id);
        let name = self.username(actor).await?;
        let mut tx = self.db.begin().await?;
        self.lock_voting(&mut tx, id).await?;
        self.ensure_participant(&mut tx, actor, id).await?;
        let on_night: Vec<FilmId> = store::nights::candidates(&mut tx, &[id.0])
            .await?
            .into_iter()
            .map(|c| FilmId(c.film_id))
            .collect();
        domain::check_add(&on_night, film)?;
        let row = NewCandidate {
            night: id.0,
            film: film.0,
            source: Source::Added.as_str(),
            added_by: Some(actor.id.0),
            added_by_name: Some(&name),
        };
        store::nights::add_candidate(&mut tx, &row)
            .await
            .map_err(|error| {
                if store::violates(&error, store::nights::FILM_KEY) {
                    AppError::Validation("This film is not in the catalogue.".into())
                } else {
                    error.into()
                }
            })?;
        tx.commit().await?;
        self.night_updated(room, id);
        Ok(())
    }

    /// V1: a participant votes "yes" or "no" on a candidate while voting is open. The same vote
    /// again changes nothing; a new one overwrites it (NFR-32).
    pub async fn vote(
        &self,
        actor: &Actor,
        id: MovieNightId,
        film: FilmId,
        yes: bool,
    ) -> Result<(), AppError> {
        self.count_write(actor)?;
        let room = RoomId(self.visible_night(actor, id).await?.0.room_id);
        let mut tx = self.db.begin().await?;
        self.lock_voting(&mut tx, id).await?;
        self.ensure_participant(&mut tx, actor, id).await?;
        let is_candidate = store::nights::candidates(&mut tx, &[id.0])
            .await?
            .iter()
            .any(|c| c.film_id == film.0);
        if !is_candidate {
            return Err(AppError::Validation(
                "Vote on one of the candidates.".into(),
            ));
        }
        store::nights::vote(&mut tx, id.0, film.0, actor.id.0, yes).await?;
        tx.commit().await?;
        self.night_updated(room, id);
        Ok(())
    }

    /// N6: the creator or a room moderator moves the night. While voting is open the deadline
    /// may move too; `ends_at` moves with the start.
    pub async fn change_night_time(
        &self,
        actor: &Actor,
        id: MovieNightId,
        change: NightTimeChange,
    ) -> Result<MovieNight, AppError> {
        self.count_write(actor)?;
        let (row, membership) = self.visible_night(actor, id).await?;
        if !may_manage(actor, row.created_by, &membership) {
            return Err(AppError::Forbidden);
        }
        let mut tx = self.db.begin().await?;
        let row = self.lock(&mut tx, id).await?;
        let now = self.now();
        let deadline = domain::check_time_change(
            parse_state(&row.state)?,
            now,
            row.voting_deadline,
            change.starts_at,
            change.voting_deadline,
        )?;
        let ends_at = row
            .ends_at
            .map(|end| end + (change.starts_at - row.starts_at));
        store::nights::set_times(&mut tx, id.0, change.starts_at, deadline, ends_at, now).await?;
        tx.commit().await?;
        self.night_updated(RoomId(row.room_id), id);
        self.notify_night(kind::NIGHT_CHANGED, RoomId(row.room_id), id, Some(actor))
            .await;
        self.movie_night(actor, id).await
    }

    /// N7: the creator or a room moderator cancels a night that is not live or over.
    /// `note` is shown with the cancelled night (BG-SCR-06).
    pub async fn cancel_night(
        &self,
        actor: &Actor,
        id: MovieNightId,
        note: Option<&str>,
    ) -> Result<MovieNight, AppError> {
        self.count_write(actor)?;
        let (row, membership) = self.visible_night(actor, id).await?;
        if !may_manage(actor, row.created_by, &membership) {
            return Err(AppError::Forbidden);
        }
        let by_creator = acts_as_creator(actor, row.created_by);
        let reason = if by_creator {
            NightCancelReason::Creator
        } else {
            NightCancelReason::RoomModerator
        };
        let private = membership.kind == RoomKind::Direct;
        let note = self
            .cancel_note(
                actor,
                by_creator,
                private,
                ContentKind::MovieNight,
                id.0,
                note,
            )
            .await?;
        let name = self.username(actor).await?;
        let mut tx = self.db.begin().await?;
        self.lock(&mut tx, id).await?;
        let by = store::nights::Canceller {
            user: actor.id.0,
            name: &name,
            note: note.as_deref(),
        };
        if !store::nights::cancel(&mut tx, id.0, reason.as_str(), Some(&by)).await? {
            return Err(AppError::Conflict(
                "This Movie Night can no longer be cancelled.".into(),
            ));
        }
        tx.commit().await?;
        self.night_updated(RoomId(row.room_id), id);
        self.notify_night(kind::NIGHT_CANCELLED, RoomId(row.room_id), id, Some(actor))
            .await;
        self.movie_night(actor, id).await
    }

    /// BG-SCR-06: the cleaned cancel note. Only the creator may add one (a room moderator's is
    /// `Validation`, SEC-SCR-10), and it passes the content filter as the creator's text, so a
    /// flag on it names its real author. Asked before any transaction. In a private conversation
    /// (`private`) a flag copies nothing into the staff queue (SR-02).
    pub(super) async fn cancel_note(
        &self,
        actor: &Actor,
        by_creator: bool,
        private: bool,
        kind: ContentKind,
        id: Uuid,
        note: Option<&str>,
    ) -> Result<Option<String>, AppError> {
        let Some(note) = domain::clean_cancel_note(note)? else {
            return Ok(None);
        };
        if !by_creator {
            return Err(AppError::Validation(
                "Only the creator can add a note.".into(),
            ));
        }
        let target = ContentRef { kind, id };
        if private {
            self.moderation
                .screen_private(actor.id, target, &note)
                .await?;
        } else {
            self.moderation.screen(actor.id, target, &note).await?;
        }
        Ok(Some(note))
    }

    /// C3: replaces the suggestions nobody voted on with fresh group suggestions. A failing
    /// recommender leaves the list as it was and is logged; the next join or leave tries again
    /// (C4). Not for a participant left alone who did not create the night
    /// ([`domain::may_refresh`], SR-15).
    pub(super) async fn refresh(&self, id: MovieNightId) {
        if let Err(error) = self.try_refresh(id).await {
            tracing::warn!(%error, night = %id, "the group suggestions could not be refreshed");
        }
    }

    async fn try_refresh(&self, id: MovieNightId) -> Result<(), AppError> {
        // First, without the lock: who is in the group and what the recommender suggests.
        // Identity and the recommender take connections of their own; asking them while holding
        // the night's row lock and a connection starved a busy pool (#100 report): every holder
        // waited for a connection until the acquire timeout. The suggestions are fetched for the
        // candidates as they are now; under the lock `take_suggestions` drops any film that
        // became a candidate meanwhile.
        let unlocked = self
            .candidate_states(&mut *self.db.acquire().await?, id)
            .await?;
        let wanted = domain::plan_refresh(&unlocked);
        let answers = if wanted.ask > 0 {
            let group = self.group(id).await?;
            let creator = store::nights::find(&self.db, id.0)
                .await?
                .ok_or(AppError::NotFound)?
                .created_by
                .map(UserId);
            if !domain::may_refresh(&group, creator) {
                return Ok(());
            }
            self.films
                .suggestions(&group, &wanted.keep, domain::MAX_SUGGESTED)
                .await?
        } else {
            Vec::new()
        };

        let mut tx = self.db.begin().await?;
        let row = self.lock(&mut tx, id).await?;
        if parse_state(&row.state)? != NightState::Voting {
            return Ok(());
        }
        let plan = domain::plan_refresh(&self.candidate_states(&mut tx, id).await?);
        let removed: Vec<i64> = plan.remove.iter().map(|film| film.0).collect();
        store::nights::remove_candidates(&mut tx, id.0, &removed).await?;
        for film in domain::take_suggestions(&plan, &answers) {
            let row = NewCandidate {
                night: id.0,
                film: film.0,
                source: Source::Suggested.as_str(),
                added_by: None,
                added_by_name: None,
            };
            store::nights::add_candidate(&mut tx, &row).await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// The night's candidates as C3 sees them: source and whether anyone voted on them.
    async fn candidate_states(
        &self,
        conn: &mut sqlx::PgConnection,
        id: MovieNightId,
    ) -> Result<Vec<CandidateState>, AppError> {
        store::nights::candidates(conn, &[id.0])
            .await?
            .into_iter()
            .map(|c| {
                Ok(CandidateState {
                    film: FilmId(c.film_id),
                    source: parse_source(&c.source)?,
                    has_votes: c.has_votes,
                })
            })
            .collect()
    }

    /// The participants passed to the recommender: already members, suspended users left out
    /// (C3, A2).
    /// V5 (FR-13.7, #87): a night that closed without a "yes" vote gets its film from the
    /// creator, or from a room moderator when the creator is no longer in the room. After the
    /// start it is too late; the minute job cancels the night (`no_film`).
    pub async fn pick_film(
        &self,
        actor: &Actor,
        id: MovieNightId,
        film: FilmId,
    ) -> Result<(), AppError> {
        self.count_write(actor)?;
        let (row, membership) = self.visible_night(actor, id).await?;
        let creator_is_member = match row.created_by {
            Some(creator) => self
                .chat
                .members(RoomId(row.room_id))
                .await?
                .contains(&UserId(creator)),
            None => false,
        };
        if !may_pick(actor, row.created_by, creator_is_member, &membership) {
            return Err(AppError::Forbidden);
        }
        // Catalog is asked before the row lock (#174); a film that is not a candidate is
        // refused under the lock.
        let runtime = self.runtime_of(film).await?;

        let mut tx = self.db.begin().await?;
        let row = store::nights::lock(&mut tx, id.0)
            .await?
            .ok_or(AppError::NotFound)?;
        let state = parse_state(&row.state)?;
        let due = domain::due_step(
            state,
            self.now(),
            row.voting_deadline,
            row.starts_at,
            row.ends_at,
        );
        if due == Some(domain::Step::CancelWithoutFilm) {
            return Err(AppError::Conflict(
                "It is too late to pick a film: the Movie Night has started.".into(),
            ));
        }
        let candidates: Vec<FilmId> = store::nights::candidates(&mut tx, &[id.0])
            .await?
            .into_iter()
            .map(|c| FilmId(c.film_id))
            .collect();
        domain::check_pick(state, &candidates, film)?;
        let ends_at = domain::ends_at(row.starts_at, runtime);
        // The picked film's "yes" votes, counted under the lock: 0 by V5 (BG-SCR-04).
        let yes = store::nights::tally(&mut tx, id.0)
            .await?
            .into_iter()
            .find(|(candidate, _, _)| *candidate == film.0)
            .map_or(0, |(_, yes, _)| yes);
        if !store::nights::decide(
            &mut tx,
            id.0,
            "awaiting_pick",
            film.0,
            ends_at,
            i32::try_from(yes).unwrap_or(i32::MAX),
            NightDecision::Pick.as_str(),
        )
        .await?
        {
            return Err(AppError::Conflict(
                "This Movie Night is not waiting for a pick.".into(),
            ));
        }
        tx.commit().await?;
        self.night_updated(RoomId(row.room_id), id);
        self.notify_night(kind::NIGHT_DECIDED, RoomId(row.room_id), id, Some(actor))
            .await;
        Ok(())
    }

    pub(super) async fn group(&self, id: MovieNightId) -> Result<Vec<UserId>, AppError> {
        // The connection goes back to the pool before identity is asked (see `try_refresh`).
        let rows = store::nights::participants(&mut *self.db.acquire().await?, &[id.0]).await?;
        let policy = self.identity.policy();
        let mut group = Vec::new();
        for row in rows {
            let user = UserId(row.user_id);
            if !policy.is_suspended(user).await? {
                group.push(user);
            }
        }
        Ok(group)
    }

    /// The night and the actor's membership of its room. `NotFound` for an unknown or removed
    /// night, a non-member and a closed room alike (A1).
    async fn visible_night(
        &self,
        actor: &Actor,
        id: MovieNightId,
    ) -> Result<(NightRow, chat::Membership), AppError> {
        let row = store::nights::find(&self.db, id.0)
            .await?
            .ok_or(AppError::NotFound)?;
        let membership = self.member(actor, RoomId(row.room_id)).await?;
        Ok((row, membership))
    }

    async fn lock(
        &self,
        conn: &mut sqlx::PgConnection,
        id: MovieNightId,
    ) -> Result<NightRow, AppError> {
        store::nights::lock(conn, id.0)
            .await?
            .ok_or(AppError::NotFound)
    }

    /// Locks the night; `Conflict` unless voting is open (N3).
    async fn lock_voting(
        &self,
        conn: &mut sqlx::PgConnection,
        id: MovieNightId,
    ) -> Result<NightRow, AppError> {
        let row = self.lock(conn, id).await?;
        let state = parse_state(&row.state)?;
        if state == NightState::Cancelled {
            return Err(AppError::Conflict("This Movie Night was cancelled.".into()));
        }
        if !domain::is_voting_open(state, self.now(), row.voting_deadline) {
            return Err(AppError::Conflict("Voting has closed.".into()));
        }
        Ok(row)
    }

    /// `Forbidden` unless the actor takes part: they can see the night but not act in it.
    async fn ensure_participant(
        &self,
        conn: &mut sqlx::PgConnection,
        actor: &Actor,
        id: MovieNightId,
    ) -> Result<(), AppError> {
        let taking_part = store::nights::participants(conn, &[id.0])
            .await?
            .iter()
            .any(|row| row.user_id == actor.id.0);
        if taking_part {
            Ok(())
        } else {
            Err(AppError::Forbidden)
        }
    }

    /// The cards of `rows` for the actor: own votes only, lists filtered (V2, A2).
    async fn night_views(
        &self,
        actor: &Actor,
        rows: Vec<NightRow>,
    ) -> Result<Vec<MovieNight>, AppError> {
        let ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
        let mut conn = self.db.acquire().await?;
        let mut participants: HashMap<Uuid, Vec<UserId>> = HashMap::new();
        for row in store::nights::participants(&mut conn, &ids).await? {
            participants
                .entry(row.night_id)
                .or_default()
                .push(UserId(row.user_id));
        }
        let mut candidates: HashMap<Uuid, Vec<store::nights::CandidateRow>> = HashMap::new();
        for row in store::nights::candidates(&mut conn, &ids).await? {
            candidates.entry(row.night_id).or_default().push(row);
        }
        let mut votes: HashMap<Uuid, Vec<store::nights::VoteRow>> = HashMap::new();
        for row in store::nights::votes(&mut conn, &ids).await? {
            votes.entry(row.night_id).or_default().push(row);
        }
        drop(conn);

        let rooms: Vec<RoomId> = rows.iter().map(|row| RoomId(row.room_id)).collect();
        let memberships = self.memberships(actor, rooms).await?;
        let mut creator_present: HashMap<Uuid, bool> = HashMap::new();
        for row in &rows {
            // Only a night waiting for a pick, seen by someone other than its creator, asks
            // whether the creator is still in the room (V5).
            if row.state == NightState::AwaitingPick.as_str()
                && let Some(creator) = row.created_by.filter(|creator| *creator != actor.id.0)
            {
                let members = self.chat.members(RoomId(row.room_id)).await?;
                creator_present.insert(row.id, members.contains(&UserId(creator)));
            }
        }

        let country = self.identity.me(actor).await?.country;
        let cards = FilmCards::of(
            &self.catalog,
            candidates
                .values()
                .flatten()
                .map(|c| FilmId(c.film_id))
                .chain(rows.iter().filter_map(|row| row.winner_film_id.map(FilmId))),
            &country,
        )
        .await?;

        // Everyone a list could name, checked once (A2).
        let named: HashSet<UserId> = participants
            .values()
            .flatten()
            .copied()
            .chain(
                candidates
                    .values()
                    .flatten()
                    .filter_map(|c| c.added_by.map(UserId)),
            )
            .chain(rows.iter().filter_map(|row| row.cancelled_by.map(UserId)))
            .collect();
        let visible: HashSet<UserId> = self
            .visible(actor.id, named.into_iter().collect())
            .await?
            .into_iter()
            .collect();
        let people = self
            .people(
                visible
                    .iter()
                    .copied()
                    .chain(rows.iter().filter_map(|row| row.created_by.map(UserId))),
            )
            .await?;

        let mut views = Vec::with_capacity(rows.len());
        for row in rows {
            let taking_part = participants.remove(&row.id).unwrap_or_default();
            let candidates = candidates.remove(&row.id).unwrap_or_default();
            let votes = votes.remove(&row.id).unwrap_or_default();
            let films: Vec<FilmId> = candidates.iter().map(|c| FilmId(c.film_id)).collect();
            let cast: Vec<(UserId, FilmId)> = votes
                .iter()
                .map(|v| (UserId(v.user_id), FilmId(v.film_id)))
                .collect();
            let finished = domain::finished_voters(&taking_part, &films, &cast);
            let mine: HashMap<i64, bool> = votes
                .iter()
                .filter(|v| v.user_id == actor.id.0)
                .map(|v| (v.film_id, v.yes))
                .collect();
            let candidates = candidates
                .into_iter()
                .map(|c| {
                    let shown = c.added_by.map(UserId).filter(|user| visible.contains(user));
                    Ok(Candidate {
                        film: cards.get(FilmId(c.film_id))?,
                        source: parse_source(&c.source)?,
                        added_by: shown.and_then(|user| people.get(user)),
                        added_by_name: if c.added_by.is_some() && shown.is_none() {
                            None
                        } else {
                            c.added_by_name
                        },
                        my_vote: mine.get(&c.film_id).copied(),
                    })
                })
                .collect::<Result<Vec<_>, AppError>>()?;
            let state = parse_state(&row.state)?;
            let membership = memberships.get(&RoomId(row.room_id)).cloned().flatten();
            let can_manage = state.is_changeable()
                && membership
                    .as_ref()
                    .is_some_and(|m| may_manage(actor, row.created_by, m));
            let can_pick = state == NightState::AwaitingPick
                && membership.as_ref().is_some_and(|m| {
                    // No entry: the viewer is the creator (present), or the creator deleted
                    // their account (absent, A4), as `pick_film` decides.
                    let present = creator_present
                        .get(&row.id)
                        .copied()
                        .unwrap_or(row.created_by.is_some());
                    may_pick(actor, row.created_by, present, m)
                });
            // Not one's own, and not one without a creator: moderation answers NotFound for a
            // report with no author (#211 review).
            let can_report = row.created_by.is_some_and(|creator| creator != actor.id.0);
            let cancel = CancelView::of(
                row.cancel_reason.as_deref() == Some(NightCancelReason::Creator.as_str()),
                row.cancelled_by,
                row.cancelled_by_name.clone(),
                row.cancel_note.clone(),
                &visible,
                &people,
            );
            views.push(MovieNight {
                id: MovieNightId(row.id),
                room: RoomId(row.room_id),
                created_by: row.created_by.and_then(|user| people.get(UserId(user))),
                created_by_name: row.created_by_name,
                title: row.title,
                starts_at: row.starts_at,
                voting_deadline: row.voting_deadline,
                state,
                winner: row
                    .winner_film_id
                    .map(|film| cards.get(FilmId(film)))
                    .transpose()?,
                ends_at: row.ends_at,
                time_changed: row.time_changed_at.is_some(),
                cancelled: row
                    .cancel_reason
                    .as_deref()
                    .map(NightCancelReason::parse)
                    .transpose()?,
                participant_count: count(taking_part.len()),
                me: MyNightPart {
                    participant: taking_part.contains(&actor.id),
                    can_manage,
                    can_pick,
                    can_report,
                },
                // Who finished voting, in the participants' order, without the users hidden
                // from the caller (A2); the count keeps everyone (BG-SCR-03).
                finished_voter_ids: taking_part
                    .iter()
                    .copied()
                    .filter(|user| finished.contains(user) && visible.contains(user))
                    .collect(),
                participants: taking_part
                    .into_iter()
                    .filter(|user| visible.contains(user))
                    .filter_map(|user| people.get(user))
                    .collect(),
                finished_voters: count(finished.len()),
                // Stored with the winner, never recomputed (BG-SCR-04).
                winner_yes: row.winner_yes.map(i64::from),
                decision: row
                    .decision
                    .as_deref()
                    .map(NightDecision::parse)
                    .transpose()?,
                // The start before the latest move (BG-SCR-05).
                previous_starts_at: row.previous_starts_at,
                cancelled_by: cancel.by,
                cancelled_by_name: cancel.name,
                cancel_note: cancel.note,
                candidates,
            });
        }
        Ok(views)
    }
}

fn count(n: usize) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

fn parse_state(value: &str) -> Result<NightState, AppError> {
    NightState::parse(value)
        .ok_or_else(|| AppError::internal(format!("unknown night state {value:?}")))
}

fn parse_source(value: &str) -> Result<Source, AppError> {
    Source::parse(value)
        .ok_or_else(|| AppError::internal(format!("unknown candidate source {value:?}")))
}
