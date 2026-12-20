//! Pure business rules of the screenings area: plain Rust, no database, HTTP or async.
//!
//! Rule ids (N1, C3, V4, E2, …) are those of the design,
//! `docs/superpowers/specs/2026-11-19-screenings-design.md`.

use std::collections::{HashMap, HashSet};

use kernel::{AppError, FilmId, UserId};
use time::{Duration, OffsetDateTime};

/// Most candidates a Movie Night can hold (C1).
pub const MAX_CANDIDATES: usize = 10;
/// Most suggested candidates, voted ones included (C1, FR-13.4).
pub const MAX_SUGGESTED: usize = 5;
/// Longest Movie Night title, in characters.
pub const TITLE_MAX: usize = 80;
/// Longest Film Event venue name, in characters.
pub const VENUE_NAME_MAX: usize = 100;
/// Longest Film Event venue address, in characters.
pub const VENUE_ADDRESS_MAX: usize = 200;
/// Longest Film Event note, in characters.
pub const NOTE_MAX: usize = 500;
/// The longest cancel note of a night or an event (BG-SCR-06).
pub const CANCEL_NOTE_MAX: usize = 200;
/// How far ahead a Movie Night can start (N1).
pub const NIGHT_HORIZON: Duration = Duration::days(180);
/// How far ahead a Film Event can start (E1).
pub const EVENT_HORIZON: Duration = Duration::days(365);
/// Live time of a night whose film has no known runtime (V6).
pub const DEFAULT_RUNTIME: Duration = Duration::minutes(120);
/// When the voting reminder goes out, before the deadline (FR-13.12).
pub const VOTE_REMINDER_BEFORE: Duration = Duration::hours(1);
/// When the Film Event reminder goes out, before the start (E5, FR-14.5).
pub const EVENT_REMINDER_BEFORE: Duration = Duration::hours(24);
/// How long after the start a ticket card is still returned (E3); clients hide it after the
/// end of the event's day in their own time zone.
pub const TICKET_CARD_AFTER_START: Duration = Duration::hours(36);
/// Most ticket cards returned, the soonest first (E3, SEC-SCR-05).
pub const TICKET_CARDS: usize = 20;
/// Movie Nights or Film Events per page of a room's list (FR-13.11, FR-14.2, SEC-SCR-05).
pub const ROOM_LIST_PAGE: usize = 20;
/// Highest page number a room's list accepts.
pub const MAX_PAGE: u32 = 1000;

fn invalid(message: impl Into<String>) -> AppError {
    AppError::Validation(message.into())
}

/// The stored state of a Movie Night (section 4 of the design).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum NightState {
    Voting,
    AwaitingPick,
    Scheduled,
    Live,
    Ended,
    Cancelled,
}

impl NightState {
    pub const ALL: [NightState; 6] = [
        Self::Voting,
        Self::AwaitingPick,
        Self::Scheduled,
        Self::Live,
        Self::Ended,
        Self::Cancelled,
    ];

    /// The value stored in `movie_nights.state`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Voting => "voting",
            Self::AwaitingPick => "awaiting_pick",
            Self::Scheduled => "scheduled",
            Self::Live => "live",
            Self::Ended => "ended",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|state| state.as_str() == value)
    }

    /// The time can be changed and the night cancelled (N6, N7, D2).
    pub fn is_changeable(self) -> bool {
        matches!(self, Self::Voting | Self::AwaitingPick | Self::Scheduled)
    }
}

/// N1: `now < voting_deadline < starts_at ≤ now + 180 days`. The message names the field.
pub fn check_night_times(
    now: OffsetDateTime,
    voting_deadline: OffsetDateTime,
    starts_at: OffsetDateTime,
) -> Result<(), AppError> {
    check_night_start(now, starts_at)?;
    if voting_deadline <= now {
        return Err(invalid("The voting deadline must be in the future."));
    }
    if voting_deadline >= starts_at {
        return Err(invalid("The voting deadline must be before the start."));
    }
    Ok(())
}

/// The start of a night: in the future and within [`NIGHT_HORIZON`].
fn check_night_start(now: OffsetDateTime, starts_at: OffsetDateTime) -> Result<(), AppError> {
    if starts_at <= now {
        return Err(invalid("The start must be in the future."));
    }
    if starts_at > now + NIGHT_HORIZON {
        return Err(invalid("The start can be at most 180 days ahead."));
    }
    Ok(())
}

/// N6: the voting deadline after a time change. While voting is open both times may change and
/// follow N1; after it closed only the start changes, and it must be in the future and within
/// the horizon. `Conflict` when the night can no longer be changed.
pub fn check_time_change(
    state: NightState,
    now: OffsetDateTime,
    current_deadline: OffsetDateTime,
    new_start: OffsetDateTime,
    new_deadline: Option<OffsetDateTime>,
) -> Result<OffsetDateTime, AppError> {
    match state {
        NightState::Voting => {
            let deadline = new_deadline.unwrap_or(current_deadline);
            check_night_times(now, deadline, new_start)?;
            Ok(deadline)
        }
        NightState::AwaitingPick | NightState::Scheduled => {
            if new_deadline.is_some() {
                return Err(invalid("Voting has closed, so only the start can change."));
            }
            check_night_start(now, new_start)?;
            Ok(current_deadline)
        }
        NightState::Live | NightState::Ended | NightState::Cancelled => Err(AppError::Conflict(
            "This Movie Night can no longer be changed.".into(),
        )),
    }
}

/// N3: joining, leaving, adding films and voting happen only while voting is open.
pub fn is_voting_open(state: NightState, now: OffsetDateTime, deadline: OffsetDateTime) -> bool {
    state == NightState::Voting && now < deadline
}

/// Trims `text`; `None` when nothing is left. Longer than `max` characters is `Validation`.
fn clean_optional(text: Option<&str>, max: usize, what: &str) -> Result<Option<String>, AppError> {
    let Some(text) = text.map(str::trim).filter(|text| !text.is_empty()) else {
        return Ok(None);
    };
    if text.chars().count() > max {
        return Err(invalid(format!(
            "The {what} can be at most {max} characters."
        )));
    }
    Ok(Some(text.to_owned()))
}

/// BG-SCR-06: the optional note of a cancelled night or event, trimmed; empty means none.
pub fn clean_cancel_note(note: Option<&str>) -> Result<Option<String>, AppError> {
    clean_optional(note, CANCEL_NOTE_MAX, "note")
}

/// Like [`clean_optional`], but an empty text is `Validation`.
fn clean_required(text: &str, max: usize, what: &str) -> Result<String, AppError> {
    clean_optional(Some(text), max, what)?.ok_or_else(|| invalid(format!("Enter the {what}.")))
}

/// N2: the trimmed title, `None` when empty. Longer than [`TITLE_MAX`] is `Validation`.
pub fn clean_title(title: Option<&str>) -> Result<Option<String>, AppError> {
    clean_optional(title, TITLE_MAX, "title")
}

/// Where a candidate came from (C1): the group suggestions or a participant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
#[schema(as = CandidateSource)]
pub enum Source {
    Suggested,
    Added,
}

impl Source {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Suggested => "suggested",
            Self::Added => "added",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [Self::Suggested, Self::Added]
            .into_iter()
            .find(|source| source.as_str() == value)
    }
}

/// A candidate as the refresh rule sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CandidateState {
    pub film: FilmId,
    pub source: Source,
    /// Somebody has voted on it, "yes" or "no".
    pub has_votes: bool,
}

/// C2: a participant may add `film` unless the list is full or already holds it.
pub fn check_add(on_night: &[FilmId], film: FilmId) -> Result<(), AppError> {
    if on_night.contains(&film) {
        return Err(invalid("This film is already a candidate."));
    }
    if on_night.len() >= MAX_CANDIDATES {
        return Err(invalid(format!(
            "A Movie Night can have at most {MAX_CANDIDATES} candidates."
        )));
    }
    Ok(())
}

/// What a refresh does (C3): the suggestions to remove and how many new ones to ask for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refresh {
    /// Suggested candidates nobody has voted on.
    pub remove: Vec<FilmId>,
    /// The films that stay; they are the recommender's `exclude`.
    pub keep: Vec<FilmId>,
    /// How many suggestions to ask for.
    pub ask: usize,
}

/// C3 steps 1 and 2.
pub fn plan_refresh(candidates: &[CandidateState]) -> Refresh {
    let (remove, kept): (Vec<&CandidateState>, Vec<&CandidateState>) = candidates
        .iter()
        .partition(|c| c.source == Source::Suggested && !c.has_votes);
    let kept_suggested = kept
        .iter()
        .filter(|c| c.source == Source::Suggested)
        .count();
    let ask = MAX_SUGGESTED
        .saturating_sub(kept_suggested)
        .min(MAX_CANDIDATES.saturating_sub(kept.len()));
    Refresh {
        remove: remove.iter().map(|c| c.film).collect(),
        keep: kept.iter().map(|c| c.film).collect(),
        ask,
    }
}

/// C3 and SR-15 (#268): whether the suggestions may be asked again for `group` (the participants
/// who count). Two or more participants, or the night's creator alone. A participant left
/// alone who did not create the night would otherwise get their own personal list, which the
/// rest of the room then reads; their list stays as it was.
pub fn may_refresh(group: &[UserId], creator: Option<UserId>) -> bool {
    match group {
        [] => false,
        [only] => Some(*only) == creator,
        _ => true,
    }
}

/// C3 step 3: the recommender's answers to add, in order, without films already kept, without
/// repeats and at most `plan.ask`.
pub fn take_suggestions(plan: &Refresh, answers: &[FilmId]) -> Vec<FilmId> {
    let mut seen: HashSet<FilmId> = plan.keep.iter().copied().collect();
    answers
        .iter()
        .copied()
        .filter(|film| seen.insert(*film))
        .take(plan.ask)
        .collect()
}

/// V2: the participants who have voted on every current candidate ("6 of 7 voted"). Votes of
/// users who are no longer participants and votes on removed candidates do not count. With no
/// candidates nobody has voted.
pub fn finished_voters(
    participants: &[UserId],
    candidates: &[FilmId],
    votes: &[(UserId, FilmId)],
) -> HashSet<UserId> {
    if candidates.is_empty() {
        return HashSet::new();
    }
    let candidates: HashSet<FilmId> = candidates.iter().copied().collect();
    let mut voted: HashMap<UserId, HashSet<FilmId>> = HashMap::new();
    for (user, film) in votes {
        if candidates.contains(film) {
            voted.entry(*user).or_default().insert(*film);
        }
    }
    participants
        .iter()
        .copied()
        .filter(|user| {
            voted
                .get(user)
                .is_some_and(|films| films.len() == candidates.len())
        })
        .collect()
}

/// One candidate in the final count (V4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tallied {
    pub film: FilmId,
    pub yes: u32,
    pub added_at: OffsetDateTime,
}

/// The candidates with the most "yes" votes (V4, V5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Leaders {
    /// Nobody voted "yes" on any candidate: the creator picks (V5).
    NoYes,
    /// One candidate has the most "yes" votes.
    Winner(FilmId),
    /// Several candidates share the most "yes" votes, ordered by `added_at` (oldest first).
    Tie(Vec<Tallied>),
}

/// V4 first step: count, before the group scores are asked for.
pub fn leaders(tally: &[Tallied]) -> Leaders {
    let most = tally.iter().map(|t| t.yes).max().unwrap_or(0);
    if most == 0 {
        return Leaders::NoYes;
    }
    let mut best: Vec<Tallied> = tally.iter().copied().filter(|t| t.yes == most).collect();
    if let [only] = best.as_slice() {
        return Leaders::Winner(only.film);
    }
    best.sort_by_key(|t| (t.added_at, t.film));
    Leaders::Tie(best)
}

/// The recommender's group score of a film (`passes_floor` first, then `mean`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TieScore {
    pub passes_floor: bool,
    pub mean: f64,
}

impl TieScore {
    fn beats(self, other: Self) -> bool {
        (self.passes_floor, self.mean) > (other.passes_floor, other.mean)
    }
}

/// V4 second step. The score decides only when every tied candidate has one and the best score
/// is unique; otherwise the candidate added first among the best wins. `scores` is `None` when
/// the recommendation engine is unavailable. `tied` must not be empty.
pub fn break_tie(tied: &[Tallied], scores: Option<&HashMap<FilmId, TieScore>>) -> FilmId {
    let mut tied = tied.to_vec();
    tied.sort_by_key(|t| (t.added_at, t.film));
    let first_added = tied[0].film;

    let Some(scores) = scores else {
        return first_added;
    };
    let Some(scored) = tied
        .iter()
        .map(|t| scores.get(&t.film).map(|score| (t.film, *score)))
        .collect::<Option<Vec<_>>>()
    else {
        return first_added;
    };
    // `scored` keeps the added-first order, so the first best one is the added-first among them.
    let mut best = scored[0];
    for &(film, score) in &scored[1..] {
        if score.beats(best.1) {
            best = (film, score);
        }
    }
    best.0
}

/// V5: the creator's pick must be one of the candidates and the night must be waiting for it.
pub fn check_pick(state: NightState, candidates: &[FilmId], film: FilmId) -> Result<(), AppError> {
    if state != NightState::AwaitingPick {
        return Err(AppError::Conflict(
            "This Movie Night is not waiting for a pick.".into(),
        ));
    }
    if !candidates.contains(&film) {
        return Err(invalid("Pick one of the candidates."));
    }
    Ok(())
}

/// V6: when a live night ends.
pub fn ends_at(starts_at: OffsetDateTime, runtime_minutes: Option<u32>) -> OffsetDateTime {
    starts_at
        + runtime_minutes
            .map(|minutes| Duration::minutes(i64::from(minutes)))
            .unwrap_or(DEFAULT_RUNTIME)
}

/// One step of the minute job for a night (J1 steps 2–4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    CloseVoting,
    CancelWithoutFilm,
    GoLive,
    End,
}

/// The step that is due for a night at `now`, if any. `ends_at` is set once a winner exists.
pub fn due_step(
    state: NightState,
    now: OffsetDateTime,
    voting_deadline: OffsetDateTime,
    starts_at: OffsetDateTime,
    ends_at: Option<OffsetDateTime>,
) -> Option<Step> {
    match state {
        NightState::Voting if now >= voting_deadline => Some(Step::CloseVoting),
        NightState::AwaitingPick if now >= starts_at => Some(Step::CancelWithoutFilm),
        NightState::Scheduled if now >= starts_at => Some(Step::GoLive),
        NightState::Live if ends_at.is_some_and(|end| now >= end) => Some(Step::End),
        _ => None,
    }
}

/// J1 step 1: the voting reminder is due one hour before the deadline, once.
pub fn vote_reminder_due(
    state: NightState,
    now: OffsetDateTime,
    voting_deadline: OffsetDateTime,
    already_sent: bool,
) -> bool {
    !already_sent
        && is_voting_open(state, now, voting_deadline)
        && now >= voting_deadline - VOTE_REMINDER_BEFORE
}

/// E1: a Film Event starts in the future and at most 365 days ahead.
pub fn check_event_start(now: OffsetDateTime, starts_at: OffsetDateTime) -> Result<(), AppError> {
    if starts_at <= now {
        return Err(invalid("The date and time must be in the future."));
    }
    if starts_at > now + EVENT_HORIZON {
        return Err(invalid("The date can be at most 365 days ahead."));
    }
    Ok(())
}

/// The texts of a Film Event after trimming (E1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventTexts {
    pub venue_name: String,
    pub venue_address: String,
    pub note: Option<String>,
}

/// E1: venue name and address are required, the note is optional; each has a length limit.
pub fn clean_event_texts(
    venue_name: &str,
    venue_address: &str,
    note: Option<&str>,
) -> Result<EventTexts, AppError> {
    Ok(EventTexts {
        venue_name: clean_required(venue_name, VENUE_NAME_MAX, "venue name")?,
        venue_address: clean_required(venue_address, VENUE_ADDRESS_MAX, "venue address")?,
        note: clean_optional(note, NOTE_MAX, "note")?,
    })
}

/// E2, E4: joining, leaving, changing and cancelling happen before the start of an event that
/// is not cancelled.
pub fn is_event_open(now: OffsetDateTime, starts_at: OffsetDateTime, cancelled: bool) -> bool {
    !cancelled && now < starts_at
}

/// E5: the reminder is due 24 hours before the start, once, for an event that is not cancelled.
pub fn event_reminder_due(
    now: OffsetDateTime,
    starts_at: OffsetDateTime,
    cancelled: bool,
    already_sent: bool,
) -> bool {
    !already_sent
        && is_event_open(now, starts_at, cancelled)
        && now >= starts_at - EVENT_REMINDER_BEFORE
}

/// E3: a ticket card is returned until 36 hours after the start, for an event that is not
/// cancelled.
pub fn ticket_card_visible(
    now: OffsetDateTime,
    starts_at: OffsetDateTime,
    cancelled: bool,
) -> bool {
    !cancelled && now < starts_at + TICKET_CARD_AFTER_START
}

/// The rows a room's list skips before `page` (1 to [`MAX_PAGE`], [`ROOM_LIST_PAGE`] a page).
pub fn page_offset(page: u32) -> Result<i64, AppError> {
    if !(1..=MAX_PAGE).contains(&page) {
        return Err(invalid(PAGE_HINT));
    }
    let size = i64::try_from(ROOM_LIST_PAGE).map_err(AppError::internal)?;
    Ok(i64::from(page - 1) * size)
}

/// The answer to a page number outside 1 to [`MAX_PAGE`], from the rule or the query string.
pub const PAGE_HINT: &str = "The page is a number from 1 to 1000.";

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::datetime;
    use uuid::Uuid;

    const NOW: OffsetDateTime = datetime!(2026-11-20 18:00 UTC);

    fn film(id: i64) -> FilmId {
        FilmId(id)
    }

    fn user() -> UserId {
        UserId(Uuid::now_v7())
    }

    fn validation(result: Result<impl std::fmt::Debug, AppError>) -> String {
        match result {
            Err(AppError::Validation(message)) => message,
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    // States (section 4)

    #[test]
    fn every_state_round_trips_through_its_stored_name() {
        for state in NightState::ALL {
            assert_eq!(NightState::parse(state.as_str()), Some(state));
        }
        assert_eq!(NightState::AwaitingPick.as_str(), "awaiting_pick");
        assert_eq!(NightState::parse("result"), None);
    }

    #[test]
    fn only_nights_that_are_not_live_or_over_can_be_changed() {
        let changeable: Vec<_> = NightState::ALL
            .into_iter()
            .filter(|s| s.is_changeable())
            .collect();
        assert_eq!(
            changeable,
            [
                NightState::Voting,
                NightState::AwaitingPick,
                NightState::Scheduled
            ]
        );
    }

    // N1

    #[test]
    fn valid_night_times_are_accepted() {
        let deadline = NOW + Duration::hours(1);
        assert!(check_night_times(NOW, deadline, deadline + Duration::minutes(1)).is_ok());
        assert!(check_night_times(NOW, deadline, NOW + NIGHT_HORIZON).is_ok());
    }

    #[test]
    fn a_start_in_the_past_names_the_start() {
        let message = validation(check_night_times(NOW, NOW - Duration::hours(2), NOW));
        assert!(message.contains("start"), "{message}");
    }

    #[test]
    fn a_deadline_in_the_past_names_the_deadline() {
        let message = validation(check_night_times(NOW, NOW, NOW + Duration::days(1)));
        assert!(message.contains("deadline"), "{message}");
    }

    #[test]
    fn the_deadline_must_be_before_the_start() {
        let start = NOW + Duration::days(1);
        let message = validation(check_night_times(NOW, start, start));
        assert!(message.contains("before the start"), "{message}");
    }

    #[test]
    fn a_start_beyond_180_days_is_refused() {
        assert_eq!(NIGHT_HORIZON, Duration::days(180));
        let start = NOW + NIGHT_HORIZON + Duration::minutes(1);
        let message = validation(check_night_times(NOW, NOW + Duration::days(1), start));
        assert!(message.contains("180 days"), "{message}");
    }

    // N6

    #[test]
    fn while_voting_both_times_can_change() {
        let deadline = NOW + Duration::hours(2);
        let new_deadline = NOW + Duration::hours(5);
        let new_start = NOW + Duration::hours(6);
        let result = check_time_change(
            NightState::Voting,
            NOW,
            deadline,
            new_start,
            Some(new_deadline),
        );
        assert_eq!(result.unwrap(), new_deadline);
    }

    #[test]
    fn while_voting_the_kept_deadline_must_stay_before_the_new_start() {
        let deadline = NOW + Duration::hours(5);
        let result = check_time_change(
            NightState::Voting,
            NOW,
            deadline,
            NOW + Duration::hours(4),
            None,
        );
        assert!(validation(result).contains("before the start"));
        let ok = check_time_change(
            NightState::Voting,
            NOW,
            deadline,
            NOW + Duration::hours(6),
            None,
        );
        assert_eq!(ok.unwrap(), deadline);
    }

    #[test]
    fn after_voting_only_the_start_changes() {
        let deadline = NOW - Duration::hours(1);
        let new_start = NOW + Duration::hours(3);
        let ok = check_time_change(NightState::Scheduled, NOW, deadline, new_start, None);
        assert_eq!(ok.unwrap(), deadline);

        let moved = check_time_change(
            NightState::Scheduled,
            NOW,
            deadline,
            new_start,
            Some(NOW + Duration::hours(1)),
        );
        assert!(validation(moved).contains("Voting has closed"));

        let past = check_time_change(NightState::AwaitingPick, NOW, deadline, NOW, None);
        assert!(validation(past).contains("start"));
    }

    #[test]
    fn a_live_ended_or_cancelled_night_cannot_change() {
        for state in [NightState::Live, NightState::Ended, NightState::Cancelled] {
            let result = check_time_change(state, NOW, NOW, NOW + Duration::days(1), None);
            assert!(matches!(result, Err(AppError::Conflict(_))), "{state:?}");
        }
    }

    // N3

    #[test]
    fn voting_is_open_until_the_deadline_while_the_state_is_voting() {
        let deadline = NOW + Duration::minutes(1);
        assert!(is_voting_open(NightState::Voting, NOW, deadline));
        assert!(!is_voting_open(NightState::Voting, deadline, deadline));
        assert!(!is_voting_open(NightState::Scheduled, NOW, deadline));
    }

    // N2 title

    #[test]
    fn titles_are_trimmed_and_an_empty_title_is_none() {
        assert_eq!(clean_title(None).unwrap(), None);
        assert_eq!(clean_title(Some("   ")).unwrap(), None);
        assert_eq!(
            clean_title(Some("  Friday  ")).unwrap().as_deref(),
            Some("Friday")
        );
    }

    #[test]
    fn a_title_is_counted_in_characters() {
        let longest = "ş".repeat(TITLE_MAX);
        assert!(clean_title(Some(&longest)).is_ok());
        let message = validation(clean_title(Some(&format!("{longest}ş"))));
        assert!(message.contains("80"), "{message}");
    }

    // C1, C2

    #[test]
    fn sources_round_trip() {
        for source in [Source::Suggested, Source::Added] {
            assert_eq!(Source::parse(source.as_str()), Some(source));
        }
        assert_eq!(Source::parse("popular"), None);
    }

    #[test]
    fn a_film_can_be_added_until_the_list_is_full() {
        let nine: Vec<_> = (1..=9).map(film).collect();
        assert!(check_add(&nine, film(10)).is_ok());

        let ten: Vec<_> = (1..=10).map(film).collect();
        assert!(validation(check_add(&ten, film(11))).contains("10"));
    }

    #[test]
    fn a_film_already_on_the_night_is_refused() {
        let message = validation(check_add(&[film(1), film(2)], film(2)));
        assert!(message.contains("already"), "{message}");
    }

    // C3

    fn candidate(id: i64, source: Source, has_votes: bool) -> CandidateState {
        CandidateState {
            film: film(id),
            source,
            has_votes,
        }
    }

    #[test]
    fn a_new_night_asks_for_five_suggestions() {
        let plan = plan_refresh(&[]);
        assert_eq!(
            plan,
            Refresh {
                remove: vec![],
                keep: vec![],
                ask: MAX_SUGGESTED
            }
        );
    }

    #[test]
    fn unvoted_suggestions_are_replaced_and_voted_ones_count_towards_five() {
        let plan = plan_refresh(&[
            candidate(1, Source::Suggested, true),
            candidate(2, Source::Suggested, false),
            candidate(3, Source::Suggested, true),
            candidate(4, Source::Added, false),
            candidate(5, Source::Suggested, false),
        ]);
        assert_eq!(plan.remove, [film(2), film(5)]);
        assert_eq!(plan.keep, [film(1), film(3), film(4)]);
        assert_eq!(plan.ask, 3);
    }

    #[test]
    fn added_films_limit_the_suggestions_to_ten_candidates() {
        let mut candidates: Vec<_> = (1..=8)
            .map(|id| candidate(id, Source::Added, false))
            .collect();
        candidates.push(candidate(9, Source::Suggested, false));
        let plan = plan_refresh(&candidates);
        assert_eq!(plan.remove, [film(9)]);
        assert_eq!(plan.ask, 2);
    }

    #[test]
    fn a_full_list_of_voted_films_asks_for_nothing() {
        let mut candidates: Vec<_> = (1..=5)
            .map(|id| candidate(id, Source::Suggested, true))
            .collect();
        candidates.extend((6..=7).map(|id| candidate(id, Source::Added, true)));
        let plan = plan_refresh(&candidates);
        assert!(plan.remove.is_empty());
        assert_eq!(plan.ask, 0);
    }

    #[test]
    fn suggestions_skip_kept_films_and_repeats_and_stop_at_the_number_asked() {
        let plan = Refresh {
            remove: vec![film(9)],
            keep: vec![film(1), film(2)],
            ask: 2,
        };
        let taken = take_suggestions(&plan, &[film(2), film(3), film(3), film(9), film(4)]);
        assert_eq!(taken, [film(3), film(9)]);
        assert!(take_suggestions(&Refresh { ask: 0, ..plan }, &[film(5)]).is_empty());
    }

    #[test]
    fn only_two_participants_or_the_creator_alone_refresh() {
        let creator = UserId(Uuid::from_u128(1));
        let other = UserId(Uuid::from_u128(2));
        assert!(may_refresh(&[creator, other], Some(creator)));
        assert!(may_refresh(
            &[other, UserId(Uuid::from_u128(3))],
            Some(creator)
        ));
        assert!(may_refresh(&[creator], Some(creator)));
        // A match left alone would see their own personal list (SR-15, #268).
        assert!(!may_refresh(&[other], Some(creator)));
        // The creator deleted their account (`created_by` is null).
        assert!(!may_refresh(&[other], None));
        assert!(!may_refresh(&[], Some(creator)));
    }

    // V2

    #[test]
    fn a_participant_has_voted_when_every_current_candidate_has_their_vote() {
        let (ada, can, deniz, gone) = (user(), user(), user(), user());
        let candidates = [film(1), film(2)];
        let votes = [
            (ada, film(1)),
            (ada, film(2)),
            (can, film(1)),
            (can, film(7)), // a removed candidate
            (gone, film(1)),
            (gone, film(2)),
        ];
        let done = finished_voters(&[ada, can, deniz], &candidates, &votes);
        assert_eq!(done, HashSet::from([ada]));
    }

    #[test]
    fn with_no_candidates_nobody_has_voted() {
        let ada = user();
        assert!(finished_voters(&[ada], &[], &[]).is_empty());
    }

    // V4, V5

    fn tallied(id: i64, yes: u32, minute: i64) -> Tallied {
        Tallied {
            film: film(id),
            yes,
            added_at: NOW + Duration::minutes(minute),
        }
    }

    #[test]
    fn the_most_yes_votes_win() {
        let tally = [tallied(1, 2, 0), tallied(2, 4, 1), tallied(3, 0, 2)];
        assert_eq!(leaders(&tally), Leaders::Winner(film(2)));
    }

    #[test]
    fn no_yes_vote_lets_the_creator_pick() {
        assert_eq!(
            leaders(&[tallied(1, 0, 0), tallied(2, 0, 1)]),
            Leaders::NoYes
        );
        assert_eq!(leaders(&[]), Leaders::NoYes);
    }

    #[test]
    fn a_tie_lists_the_tied_candidates_oldest_first() {
        let tally = [tallied(1, 3, 5), tallied(2, 1, 0), tallied(3, 3, 2)];
        assert_eq!(
            leaders(&tally),
            Leaders::Tie(vec![tallied(3, 3, 2), tallied(1, 3, 5)])
        );
    }

    fn scores(entries: &[(i64, bool, f64)]) -> HashMap<FilmId, TieScore> {
        entries
            .iter()
            .map(|&(id, passes_floor, mean)| (film(id), TieScore { passes_floor, mean }))
            .collect()
    }

    #[test]
    fn a_higher_group_score_breaks_the_tie() {
        let tied = [tallied(1, 3, 0), tallied(2, 3, 1)];
        let scores = scores(&[(1, true, 3.4), (2, true, 4.1)]);
        assert_eq!(break_tie(&tied, Some(&scores)), film(2));
    }

    #[test]
    fn passing_the_floor_beats_a_higher_mean() {
        let tied = [tallied(1, 3, 0), tallied(2, 3, 1)];
        let scores = scores(&[(1, false, 4.8), (2, true, 3.0)]);
        assert_eq!(break_tie(&tied, Some(&scores)), film(2));
    }

    #[test]
    fn equal_best_scores_go_to_the_candidate_added_first_among_them() {
        let tied = [tallied(1, 3, 0), tallied(2, 3, 1), tallied(3, 3, 2)];
        let scores = scores(&[(1, true, 3.0), (2, true, 4.0), (3, true, 4.0)]);
        assert_eq!(break_tie(&tied, Some(&scores)), film(2));
    }

    #[test]
    fn a_film_without_a_score_makes_the_first_added_win() {
        let tied = [tallied(1, 3, 0), tallied(2, 3, 1)];
        let scores = scores(&[(2, true, 4.9)]);
        assert_eq!(break_tie(&tied, Some(&scores)), film(1));
    }

    #[test]
    fn without_the_engine_the_first_added_wins() {
        let tied = [tallied(1, 3, 0), tallied(2, 3, 1)];
        assert_eq!(break_tie(&tied, None), film(1));
    }

    #[test]
    fn the_pick_must_be_a_candidate_of_a_night_waiting_for_it() {
        let candidates = [film(1), film(2)];
        assert!(check_pick(NightState::AwaitingPick, &candidates, film(2)).is_ok());
        assert!(
            validation(check_pick(NightState::AwaitingPick, &candidates, film(3)))
                .contains("candidate")
        );
        assert!(matches!(
            check_pick(NightState::Scheduled, &candidates, film(1)),
            Err(AppError::Conflict(_))
        ));
    }

    // V6

    #[test]
    fn a_night_ends_after_the_runtime_or_two_hours() {
        assert_eq!(ends_at(NOW, Some(95)), NOW + Duration::minutes(95));
        assert_eq!(ends_at(NOW, None), NOW + DEFAULT_RUNTIME);
    }

    // J1

    #[test]
    fn voting_closes_at_the_deadline_and_not_earlier() {
        let deadline = NOW + Duration::hours(1);
        let start = NOW + Duration::hours(3);
        assert_eq!(
            due_step(NightState::Voting, NOW, deadline, start, None),
            None
        );
        assert_eq!(
            due_step(NightState::Voting, deadline, deadline, start, None),
            Some(Step::CloseVoting)
        );
    }

    #[test]
    fn a_night_still_waiting_for_a_pick_at_the_start_is_cancelled() {
        let deadline = NOW - Duration::hours(1);
        assert_eq!(
            due_step(
                NightState::AwaitingPick,
                NOW,
                deadline,
                NOW + Duration::minutes(1),
                None
            ),
            None
        );
        assert_eq!(
            due_step(NightState::AwaitingPick, NOW, deadline, NOW, None),
            Some(Step::CancelWithoutFilm)
        );
    }

    #[test]
    fn a_scheduled_night_goes_live_at_the_start_and_ends_after_the_film() {
        let deadline = NOW - Duration::hours(2);
        let ends = NOW + Duration::hours(2);
        assert_eq!(
            due_step(NightState::Scheduled, NOW, deadline, NOW, Some(ends)),
            Some(Step::GoLive)
        );
        assert_eq!(
            due_step(NightState::Live, NOW, deadline, NOW, Some(ends)),
            None
        );
        assert_eq!(
            due_step(NightState::Live, ends, deadline, NOW, Some(ends)),
            Some(Step::End)
        );
    }

    #[test]
    fn ended_and_cancelled_nights_have_no_step() {
        for state in [NightState::Ended, NightState::Cancelled] {
            assert_eq!(
                due_step(state, NOW + Duration::days(9), NOW, NOW, Some(NOW)),
                None
            );
        }
    }

    #[test]
    fn the_voting_reminder_is_due_in_the_last_hour_once() {
        let deadline = NOW + Duration::hours(1);
        assert!(vote_reminder_due(NightState::Voting, NOW, deadline, false));
        assert!(!vote_reminder_due(
            NightState::Voting,
            NOW - Duration::seconds(1),
            deadline,
            false
        ));
        assert!(!vote_reminder_due(NightState::Voting, NOW, deadline, true));
        assert!(!vote_reminder_due(
            NightState::Voting,
            deadline,
            deadline,
            false
        ));
        assert!(!vote_reminder_due(
            NightState::Cancelled,
            NOW,
            deadline,
            false
        ));
    }

    // E1–E5

    #[test]
    fn an_event_starts_in_the_future_and_within_a_year() {
        assert!(check_event_start(NOW, NOW + Duration::minutes(1)).is_ok());
        assert!(validation(check_event_start(NOW, NOW)).contains("future"));
        assert!(
            validation(check_event_start(
                NOW,
                NOW + EVENT_HORIZON + Duration::minutes(1)
            ))
            .contains("365 days")
        );
    }

    #[test]
    fn event_texts_are_trimmed_and_the_venue_is_required() {
        let texts = clean_event_texts(" Atlas 1948 ", " İstiklal Cd. 131 ", Some("  ")).unwrap();
        assert_eq!(
            texts,
            EventTexts {
                venue_name: "Atlas 1948".into(),
                venue_address: "İstiklal Cd. 131".into(),
                note: None,
            }
        );
        assert!(validation(clean_event_texts(" ", "Address", None)).contains("venue name"));
        assert!(validation(clean_event_texts("Atlas", "", None)).contains("address"));
    }

    #[test]
    fn event_texts_have_length_limits() {
        let ok = clean_event_texts(
            &"a".repeat(VENUE_NAME_MAX),
            &"b".repeat(VENUE_ADDRESS_MAX),
            Some(&"c".repeat(NOTE_MAX)),
        );
        assert!(ok.is_ok());
        assert!(
            validation(clean_event_texts(
                &"a".repeat(VENUE_NAME_MAX + 1),
                "b",
                None
            ))
            .contains("100")
        );
        assert!(
            validation(clean_event_texts(
                "a",
                &"b".repeat(VENUE_ADDRESS_MAX + 1),
                None
            ))
            .contains("200")
        );
        assert!(
            validation(clean_event_texts("a", "b", Some(&"c".repeat(NOTE_MAX + 1))))
                .contains("500")
        );
    }

    #[test]
    fn an_event_is_open_until_it_starts_unless_cancelled() {
        let start = NOW + Duration::minutes(1);
        assert!(is_event_open(NOW, start, false));
        assert!(!is_event_open(start, start, false));
        assert!(!is_event_open(NOW, start, true));
    }

    #[test]
    fn the_event_reminder_is_due_a_day_before_once() {
        let start = NOW + Duration::hours(24);
        assert!(event_reminder_due(NOW, start, false, false));
        assert!(!event_reminder_due(
            NOW - Duration::seconds(1),
            start,
            false,
            false
        ));
        assert!(!event_reminder_due(NOW, start, false, true));
        assert!(!event_reminder_due(NOW, start, true, false));
        assert!(!event_reminder_due(start, start, false, false));
    }

    #[test]
    fn a_ticket_card_stays_until_thirty_six_hours_after_the_start() {
        assert!(ticket_card_visible(NOW, NOW + Duration::days(3), false));
        assert!(ticket_card_visible(NOW, NOW - Duration::hours(35), false));
        assert!(!ticket_card_visible(
            NOW,
            NOW - TICKET_CARD_AFTER_START,
            false
        ));
        assert!(!ticket_card_visible(NOW, NOW + Duration::days(3), true));
    }

    // SEC-SCR-05: a room's lists are paged.

    #[test]
    fn room_list_pages_run_from_one_to_a_thousand() {
        assert_eq!(page_offset(1).unwrap(), 0);
        assert_eq!(page_offset(2).unwrap(), 20);
        assert_eq!(page_offset(MAX_PAGE).unwrap(), 19_980);
        for page in [0, MAX_PAGE + 1] {
            assert_eq!(validation(page_offset(page)), PAGE_HINT);
        }
    }
}
