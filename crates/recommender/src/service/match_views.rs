//! What the match routes answer (spec `2026-11-25-recommender-matching-routes-design.md`): twin
//! cards, the twin detail, requests and matches, each user with their current name and blue tick
//! (FR-03.4), each film with its title and poster.
//!
//! Every list leaves out the users the actor may not see here ([`RecommenderService::visible_users`]):
//! the twin list and detail as discovery, requests and matches as things the two users already
//! have (`Listing`).

use std::collections::{HashMap, HashSet};

use identity::Scope;
use kernel::{Actor, AppError, FilmId, UserId};
use serde::Serialize;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{People, RecommenderService};
use crate::Ratings;
use crate::domain::favorites::{agreement, shared_favorites, their_loved_unseen};
use crate::domain::relation::Relation;
use crate::domain::visibility::Listing;
use crate::store;
use crate::thresholds::MIN_RATINGS;

/// Posters of shared favorites on a twin card (W-TWINS-02).
const CARD_FILMS: usize = 3;
/// Longest film list in a twin detail.
const DETAIL_FILMS: usize = 20;
/// Longest received or sent request list.
const REQUESTS_LEN: i64 = 100;
/// Longest match list. Keep it at most profile's `MAX_LOOKUP_USERS` (200): the list's display
/// names and photos come from `display_names` and `photo_versions`, which answer `Internal` above
/// that, and the whole Matches tab would fail.
const MATCHES_LEN: i64 = 200;

/// A user as every match screen shows them (`C-USER-CHIP`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct UserCard {
    pub id: Uuid,
    pub username: String,
    /// The user's display name; `null` when unset or when their profile is hidden from the
    /// caller (then show the username).
    pub display_name: Option<String>,
    /// The user's photo: load `GET /api/profiles/{username}/photo?v={photo_version}`; `null`
    /// without a photo or when their profile is hidden from the caller.
    pub photo_version: Option<String>,
    /// The blue tick (FR-03.4).
    pub verified: bool,
    /// The blue tick's account type; `null` unless `verified`.
    pub account_type: Option<identity::AccountType>,
}

/// A film with what a poster tile needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct FilmCard {
    #[schema(value_type = i64)]
    pub id: FilmId,
    pub title: String,
    pub release_year: Option<i32>,
    /// TMDB image path (`/abc.jpg`); clients build the image URL.
    pub poster_path: Option<String>,
}

/// Why a twin list is empty, or that it is not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum TwinListStatus {
    /// The list is computed (it may still be empty: nobody shares the taste yet).
    Ready,
    /// The actor has fewer than `MIN_RATINGS` ratings ("Rate {n} more films", UC-09.1 A1).
    TooFewRatings,
    /// No taste model yet.
    Unavailable,
}

/// "Find your film twin" (FR-09.2): best match first, at most 20.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct TwinList {
    pub status: TwinListStatus,
    /// Films still to rate before the list is computed; 0 unless `too_few_ratings`.
    pub ratings_needed: u32,
    pub twins: Vec<TwinCard>,
}

/// One twin on the list.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct TwinCard {
    pub user: UserCard,
    /// `round(score × 100)`, 1–100 (`C-MATCH-BADGE`).
    pub match_percent: u8,
    pub relation: Relation,
    /// The first shared favorites (at most 3), for the posters; empty when the twin's diary is
    /// hidden from the actor.
    pub shared_favorites: Vec<FilmCard>,
    pub shared_favorites_count: u32,
}

/// A twin's detail (FR-09.3, UC-09.1 step 4).
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct TwinDetail {
    pub user: UserCard,
    pub match_percent: u8,
    pub relation: Relation,
    /// Films both rated highly, at most 20.
    pub shared_favorites: Vec<FilmCard>,
    /// Films the twin rated highly that the actor has not watched, at most 20.
    pub loved_unseen: Vec<FilmCard>,
    /// The twin's privacy level hides their diary from the actor: both lists are empty.
    pub films_hidden: bool,
    /// Films both users rated; `null` when `films_hidden`.
    pub both_rated: Option<u32>,
    /// Of those, films whose two ratings are at most 1 star apart; `null` when `films_hidden`.
    pub agreed: Option<u32>,
}

/// A match request on the Requests tab.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct RequestEntry {
    pub user: UserCard,
    /// `round(score × 100)`, 1–100, as on twin cards; `null` when there is no score (either user
    /// has too few ratings, no shared taste, or the other user turned off "Use my ratings for film
    /// twins").
    pub match_percent: Option<u8>,
    #[serde(with = "time::serde::rfc3339")]
    #[schema(value_type = String, format = DateTime)]
    pub sent_at: OffsetDateTime,
}

/// The Requests tab, newest first, at most 100 each.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct MatchRequests {
    /// Pending requests to the actor.
    pub received: Vec<RequestEntry>,
    /// The actor's requests that show as "request sent".
    pub sent: Vec<RequestEntry>,
}

/// A match on the Matches tab.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct MatchEntry {
    pub user: UserCard,
    /// `round(score × 100)`, 1–100, as on twin cards; `null` when there is no score (either user
    /// has too few ratings, no shared taste, or the other user turned off "Use my ratings for film
    /// twins").
    pub match_percent: Option<u8>,
    #[serde(with = "time::serde::rfc3339")]
    #[schema(value_type = String, format = DateTime)]
    pub matched_at: OffsetDateTime,
}

/// Everyone the actor is matched with, newest first, at most 200.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct MatchList {
    pub matches: Vec<MatchEntry>,
}

/// `score` as the whole percent clients show: 1–100 (choice 83 keeps listed scores at 10 % or more).
fn match_percent(score: f32) -> u8 {
    (score * 100.0).round().clamp(1.0, 100.0) as u8
}

impl RecommenderService {
    /// The actor's twin list with names, ticks, relations and shared favorites (W-TWINS-02).
    pub async fn twin_list(&self, actor: &Actor) -> Result<TwinList, AppError> {
        let people = self.people()?;
        let own = self.ratings.ratings_of(&[actor.id]).await?;
        let rated = own.get(&actor.id).map_or(0, |ratings| ratings.len());
        if rated < MIN_RATINGS {
            return Ok(TwinList {
                status: TwinListStatus::TooFewRatings,
                ratings_needed: u32::try_from(MIN_RATINGS - rated).unwrap_or(u32::MAX),
                twins: Vec::new(),
            });
        }
        if !self.ensure_engine().await? {
            return Ok(TwinList {
                status: TwinListStatus::Unavailable,
                ratings_needed: 0,
                twins: Vec::new(),
            });
        }
        let twins = self.twins(actor).await?;
        let ids: Vec<UserId> = twins.iter().map(|twin| twin.user).collect();
        let users = user_cards(people, actor, &ids).await?;
        let relations = self.relations(actor, &ids).await?;
        let open = diary_visible(people, actor, &ids).await?;
        let mut asked = ids.clone();
        asked.push(actor.id);
        let ratings = self.ratings.ratings_of(&asked).await?;
        let mine = ratings.get(&actor.id).cloned().unwrap_or_default();

        let shared: HashMap<UserId, Vec<FilmId>> = ids
            .iter()
            .filter(|id| open.contains(id))
            .map(|id| (*id, shared_of(&mine, ratings.get(id))))
            .collect();
        let shown: Vec<FilmId> = shared
            .values()
            .flat_map(|films| films.iter().take(CARD_FILMS).copied())
            .collect();
        let films = self.film_cards(&shown).await?;

        let twins = twins
            .iter()
            .filter_map(|twin| {
                let user = users.get(&twin.user)?.clone();
                let favorites = shared.get(&twin.user).map(Vec::as_slice).unwrap_or(&[]);
                Some(TwinCard {
                    user,
                    match_percent: match_percent(twin.score),
                    relation: relations.get(&twin.user).copied().unwrap_or(Relation::None),
                    shared_favorites: pick(&films, favorites, CARD_FILMS),
                    shared_favorites_count: u32::try_from(favorites.len()).unwrap_or(u32::MAX),
                })
            })
            .collect();
        Ok(TwinList {
            status: TwinListStatus::Ready,
            ratings_needed: 0,
            twins,
        })
    }

    /// The detail of `user` (FR-09.3). `NotFound` unless `user` is on the actor's twin list now,
    /// so nobody reads a stranger's ratings through it. The films follow the twin's privacy
    /// level for the diary (UC-09.1 step 4).
    pub async fn twin_detail(&self, actor: &Actor, user: UserId) -> Result<TwinDetail, AppError> {
        let people = self.people()?;
        let twin = self
            .twins(actor)
            .await?
            .into_iter()
            .find(|twin| twin.user == user)
            .ok_or(AppError::NotFound)?;
        let card = user_cards(people, actor, &[user])
            .await?
            .remove(&user)
            .ok_or(AppError::NotFound)?;
        let relation = self
            .relations(actor, &[user])
            .await?
            .get(&user)
            .copied()
            .unwrap_or(Relation::None);

        let films_hidden = !diary_visible(people, actor, &[user]).await?.contains(&user);
        let (shared, unseen, counts) = if films_hidden {
            (Vec::new(), Vec::new(), None)
        } else {
            let ratings = self.ratings.ratings_of(&[actor.id, user]).await?;
            let mine = ratings.get(&actor.id).cloned().unwrap_or_default();
            let watched = self
                .ratings
                .watched_films(&[actor.id])
                .await?
                .remove(&actor.id)
                .unwrap_or_default();
            let theirs = ratings.get(&user).cloned().unwrap_or_default();
            let mut unseen = their_loved_unseen(&watched, &theirs);
            unseen.truncate(DETAIL_FILMS);
            let mut shared = shared_favorites(&mine, &theirs);
            shared.truncate(DETAIL_FILMS);
            (shared, unseen, Some(agreement(&mine, &theirs)))
        };
        let all: Vec<FilmId> = shared.iter().chain(&unseen).copied().collect();
        let films = self.film_cards(&all).await?;
        Ok(TwinDetail {
            user: card,
            match_percent: match_percent(twin.score),
            relation,
            shared_favorites: pick(&films, &shared, DETAIL_FILMS),
            loved_unseen: pick(&films, &unseen, DETAIL_FILMS),
            films_hidden,
            // Diary data, like the films (SEC-REC-06): none while the diary is hidden.
            both_rated: counts.map(|(both, _)| both),
            agreed: counts.map(|(_, agreed)| agreed),
        })
    }

    /// The Requests tab: received (pending) and sent requests, newest first.
    pub async fn match_requests(&self, actor: &Actor) -> Result<MatchRequests, AppError> {
        let received = store::received_requests(&self.db, actor.id, REQUESTS_LEN).await?;
        let sent = store::sent_requests(&self.db, actor.id, REQUESTS_LEN).await?;
        let received = self.entries(actor, received).await?;
        let sent = self.entries(actor, sent).await?;
        let ids: Vec<UserId> = received
            .iter()
            .chain(&sent)
            .map(|(user, _)| UserId(user.id))
            .collect();
        let scores = self.pair_scores(actor, &ids).await?;
        let entry = |(user, sent_at): (UserCard, OffsetDateTime)| RequestEntry {
            match_percent: scores.get(&UserId(user.id)).copied().map(match_percent),
            user,
            sent_at,
        };
        Ok(MatchRequests {
            received: received.into_iter().map(entry).collect(),
            sent: sent.into_iter().map(entry).collect(),
        })
    }

    /// The Matches tab: everyone the actor is matched with, newest first.
    pub async fn match_list(&self, actor: &Actor) -> Result<MatchList, AppError> {
        let matches = store::recent_matches(&self.db, actor.id, MATCHES_LEN).await?;
        let matches = self.entries(actor, matches).await?;
        let ids: Vec<UserId> = matches.iter().map(|(user, _)| UserId(user.id)).collect();
        let scores = self.pair_scores(actor, &ids).await?;
        Ok(MatchList {
            matches: matches
                .into_iter()
                .map(|(user, matched_at)| MatchEntry {
                    match_percent: scores.get(&UserId(user.id)).copied().map(match_percent),
                    user,
                    matched_at,
                })
                .collect(),
        })
    }

    /// The actor's pair score with each of `others` that has one (BG-SOC-04): the twin lists'
    /// rule, so a percent is the same on a twin card and on a request. Users who turned off "Use
    /// my ratings for film twins" get none (FR-02.12; one-way: the actor's own opt-out hides
    /// nothing from them). Loads the stored model first, as the twin list does, so the percent
    /// is there after a restart; no model: none.
    async fn pair_scores(
        &self,
        actor: &Actor,
        others: &[UserId],
    ) -> Result<HashMap<UserId, f32>, AppError> {
        if others.is_empty() || !self.ensure_engine().await? {
            return Ok(HashMap::new());
        }
        let opted_out = match &self.people {
            Some(people) => people.identity.policy().twin_opt_outs().await?,
            None => HashSet::new(),
        };
        let counted: Vec<UserId> = others
            .iter()
            .copied()
            .filter(|user| !opted_out.contains(user))
            .collect();
        Ok(self.pair_scores_from_index(actor.id, &counted))
    }

    /// `rows` (requests or matches the actor already has) with a [`UserCard`] each, leaving out
    /// users hidden from the actor, in order. A user who opted out of film twins stays.
    async fn entries(
        &self,
        actor: &Actor,
        rows: Vec<(UserId, OffsetDateTime)>,
    ) -> Result<Vec<(UserCard, OffsetDateTime)>, AppError> {
        let people = self.people()?;
        let ids: Vec<UserId> = rows.iter().map(|(id, _)| *id).collect();
        let shown = self.visible_users(actor, &ids, Listing::Existing).await?;
        let shown: Vec<UserId> = ids.into_iter().filter(|id| shown.contains(id)).collect();
        let mut cards = user_cards(people, actor, &shown).await?;
        Ok(rows
            .into_iter()
            .filter_map(|(id, at)| Some((cards.remove(&id)?, at)))
            .collect())
    }

    fn people(&self) -> Result<&People, AppError> {
        self.people
            .as_ref()
            .ok_or_else(|| AppError::internal("recommender: with_people was not called"))
    }

    /// Titles and posters of `films`; none without [`Self::with_film_summaries`].
    pub(super) async fn film_cards(
        &self,
        films: &[FilmId],
    ) -> Result<HashMap<FilmId, FilmCard>, AppError> {
        let Some(catalog) = &self.films else {
            return Ok(HashMap::new());
        };
        if films.is_empty() {
            return Ok(HashMap::new());
        }
        let mut wanted = films.to_vec();
        wanted.sort_unstable();
        wanted.dedup();
        Ok(catalog
            .summaries(&wanted)
            .await?
            .into_iter()
            .map(|(id, film)| {
                (
                    id,
                    FilmCard {
                        id,
                        title: film.title,
                        release_year: film.release_year,
                        poster_path: film.poster_path,
                    },
                )
            })
            .collect())
    }
}

/// Cards of `ids` for `actor`: username, display name and photo version (only where profile shows
/// them to the actor), blue tick and its account type (BG-SOC-02). An id without an account is
/// missing. Three batch calls besides the names, bounded by the list sizes.
async fn user_cards(
    people: &People,
    actor: &Actor,
    ids: &[UserId],
) -> Result<HashMap<UserId, UserCard>, AppError> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let names = people.identity.usernames(ids).await?;
    // One answer for the tick and its type, so they never disagree (BG-SOC-01).
    let mut types = people.verification.account_types(ids).await?;
    // As profile gives them to the actor (`Scope::Profile`); none without the profile service.
    let (mut display_names, mut photo_versions) = match &people.profile {
        Some(profile) => (
            profile.display_names(Some(actor), ids).await?,
            profile.photo_versions(Some(actor), ids).await?,
        ),
        None => (HashMap::new(), HashMap::new()),
    };
    Ok(names
        .into_iter()
        .map(|(id, username)| {
            let account_type = types.remove(&id);
            (
                id,
                UserCard {
                    id: id.0,
                    username,
                    display_name: display_names.remove(&id),
                    photo_version: photo_versions.remove(&id),
                    verified: account_type.is_some(),
                    account_type,
                },
            )
        })
        .collect())
}

/// The users among `owners` whose diary (and so their ratings) the actor may see.
async fn diary_visible(
    people: &People,
    actor: &Actor,
    owners: &[UserId],
) -> Result<HashSet<UserId>, AppError> {
    people
        .identity
        .policy()
        .visible_owners(Some(actor), owners, Scope::Diary)
        .await
}

fn shared_of(mine: &Ratings, theirs: Option<&Ratings>) -> Vec<FilmId> {
    theirs.map_or_else(Vec::new, |theirs| shared_favorites(mine, theirs))
}

/// The cards of `ids` in order, at most `limit`; films the catalog does not know are left out.
pub(super) fn pick(
    films: &HashMap<FilmId, FilmCard>,
    ids: &[FilmId],
    limit: usize,
) -> Vec<FilmCard> {
    ids.iter()
        .filter_map(|id| films.get(id).cloned())
        .take(limit)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::match_percent;
    use crate::domain::thresholds::MIN_TWIN_SCORE;

    /// The lowest listed score shows as 10 %, never 9 % (choice 83, review of #373).
    #[test]
    fn the_floor_shows_as_ten_percent() {
        assert_eq!(match_percent(MIN_TWIN_SCORE), 10);
    }

    #[test]
    fn match_percent_is_a_whole_number_from_1_to_100() {
        assert_eq!(match_percent(0.005), 1);
        assert_eq!(match_percent(0.874), 87);
        assert_eq!(match_percent(0.876), 88);
        assert_eq!(match_percent(1.0), 100);
        // Never 0 % or more than 100 %, even for scores outside the listed range.
        assert_eq!(match_percent(0.001), 1);
        assert_eq!(match_percent(1.2), 100);
    }
}
