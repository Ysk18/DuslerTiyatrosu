//! Film recommendations (T-10): the "For you" list and its fallback to popular films
//! (FR-10.1, FR-10.4), "People who liked this also liked" (FR-10.2), and the suggestions and
//! scores of a Movie Night group (FR-10.3, FR-13.4, FR-13.7).

use std::collections::{HashMap, HashSet};

use identity::Scope;
use kernel::{Actor, AppError, FilmId, Role, SessionId, UserId};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::RecommenderService;
use super::match_views::{FilmCard, pick};
use crate::Ratings;
use crate::domain::recommend::{self, GroupScore};
use crate::taste::UserPredictor;
use crate::thresholds::{FOR_YOU_LEN, HIGH_RATING, MIN_RATINGS};

/// Most popular films one call asks for: `catalog`'s own maximum (`POPULAR_MAX_LIMIT`, 100).
const POPULAR_MAX: usize = 100;

/// Longest group suggestion list one call returns; `screenings` asks for 10 candidates.
const GROUP_MAX: usize = 100;

/// Which list a [`Recommendations`] answer is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RecommendationSource {
    /// Computed from the user's taste.
    Personal,
    /// Popular films (FR-10.4): see `reason`.
    Popular,
}

/// Why popular films were returned instead of a personal list (D8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FallbackReason {
    /// The user has rated too few films; the client asks them to rate more (UC-10.1 A1).
    TooFewRatings,
    /// The recommendation engine cannot answer right now (no model yet, or a failed read).
    Unavailable,
}

/// A list of recommended films, best first. Film details come from `catalog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct Recommendations {
    pub source: RecommendationSource,
    /// Set only when `source` is `popular`.
    pub reason: Option<FallbackReason>,
    #[schema(value_type = Vec<i64>)]
    pub films: Vec<FilmId>,
}

/// The caller's "For you" list (FR-10.1): [`Recommendations`] plus what Home shows about it.
#[derive(Debug, Clone, PartialEq)]
pub struct ForYou {
    pub source: RecommendationSource,
    /// Set only when `source` is `popular`.
    pub reason: Option<FallbackReason>,
    pub films: Vec<FilmId>,
    /// The caller's predicted rating of each of `films` (0.5–5 stars, one decimal), in the same
    /// order; empty when `source` is `popular`.
    pub predicted_ratings: Vec<f32>,
    /// How many films the caller rated ("based on 212 ratings").
    pub ratings: u32,
    /// With `reason` `too_few_ratings`: how many more ratings the model needs ("rate 7 more
    /// films"); otherwise 0.
    pub ratings_needed: u32,
}

/// A film of the "For you" list with what a poster tile needs (W-HOME-01, M-HOME-01.for-you).
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct RecommendedFilm {
    #[schema(value_type = i64)]
    pub id: FilmId,
    pub title: String,
    pub release_year: Option<i32>,
    /// TMDB image path (`/abc.jpg`); clients build the image URL.
    pub poster_path: Option<String>,
    /// The caller's own predicted rating (0.5–5 stars, one decimal); `null` for popular films.
    /// Never another user's (SEC-REC-02).
    pub predicted_rating: Option<f32>,
}

/// The "For you" list as the screens show it (WBS-10.2, WBS-10.3): a card per film, best first,
/// with the caller's own predicted ratings and rating count. Nothing about another user
/// (SEC-REC-02).
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct RecommendedFilms {
    pub source: RecommendationSource,
    /// Set only when `source` is `popular`.
    pub reason: Option<FallbackReason>,
    /// How many films the caller rated.
    pub ratings: u32,
    /// With `reason` `too_few_ratings`: how many more ratings the model needs; otherwise 0.
    pub ratings_needed: u32,
    pub films: Vec<RecommendedFilm>,
}

/// Home's "People who liked X also liked" (M-HOME-01.for-you): `film` is X, one the caller rated
/// highly, and `films` its "also liked" list without the films the caller watched. Both empty
/// when there is none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct BecauseYouLiked {
    pub film: Option<FilmCard>,
    pub films: Vec<FilmCard>,
}

/// What the engine could compute for one group request.
enum Personal {
    List(Vec<FilmId>),
    Fallback(FallbackReason),
}

/// What the engine could compute for one "For you" request.
enum PersonalScored {
    /// Films with the predicted rating, best first.
    List(Vec<(FilmId, f32)>),
    /// Popular films instead, and how many more ratings the model needs (0 unless
    /// `TooFewRatings`).
    Fallback(FallbackReason, u32),
}

/// `rating` to one decimal, as clients show it ("4.6★").
fn one_decimal(rating: f32) -> f32 {
    (rating * 10.0).round() / 10.0
}

/// `user` as the viewer of an access check: a member browsing, so staff follow the same rules
/// (identity's policy rule 2); the session plays no part in the check.
fn as_viewer(user: UserId) -> Actor {
    Actor {
        id: user,
        role: Role::User,
        session: SessionId(Uuid::nil()),
    }
}

impl RecommenderService {
    /// The actor's "For you" list (FR-10.1, UC-10.1): films they have not watched, by their
    /// predicted rating, at most `FOR_YOU_LEN`. With fewer than `MIN_RATINGS` ratings the model
    /// knows, or when the engine cannot answer, popular films they have not watched (FR-10.4,
    /// D8). Only a failure of the popular list itself is an error (NFR-22).
    pub async fn for_you(&self, actor: &Actor) -> Result<ForYou, AppError> {
        self.for_you_without(actor, HashSet::new()).await
    }

    /// [`Self::for_you`] without the films of `skip`; the next ones take their places.
    async fn for_you_without(
        &self,
        actor: &Actor,
        skip: HashSet<FilmId>,
    ) -> Result<ForYou, AppError> {
        let mut watched = skip;
        let mut ratings = 0;
        let (fallback, ratings_needed) = match self
            .personal_for_you(actor, &mut watched, &mut ratings)
            .await
        {
            Ok(PersonalScored::List(scored)) => {
                let (films, predicted): (Vec<FilmId>, Vec<f32>) = scored
                    .into_iter()
                    .map(|(film, rating)| (film, one_decimal(rating)))
                    .unzip();
                return Ok(ForYou {
                    source: RecommendationSource::Personal,
                    reason: None,
                    films,
                    predicted_ratings: predicted,
                    ratings,
                    ratings_needed: 0,
                });
            }
            Ok(PersonalScored::Fallback(reason, needed)) => (reason, needed),
            Err(error) => {
                // No user id or rating in the log (security pass).
                tracing::warn!(%error, "personal recommendations unavailable; popular films instead");
                (FallbackReason::Unavailable, 0)
            }
        };
        let list = self.popular_for(fallback, &watched, FOR_YOU_LEN).await?;
        Ok(ForYou {
            source: list.source,
            reason: list.reason,
            films: list.films,
            predicted_ratings: Vec::new(),
            ratings,
            ratings_needed,
        })
    }

    /// The personal list, or why there is none; no film of `watched`. Adds the actor's watched
    /// films to `watched` for the fallback and `ratings`
    /// with how many films the actor rated.
    async fn personal_for_you(
        &self,
        actor: &Actor,
        watched: &mut HashSet<FilmId>,
        ratings: &mut u32,
    ) -> Result<PersonalScored, AppError> {
        // Reads first; the engine lock is taken only for the computation.
        let mine = self
            .read_watched(&[actor.id], watched)
            .await?
            .remove(&actor.id)
            .unwrap_or_default();
        *ratings = u32::try_from(mine.len()).unwrap_or(u32::MAX);
        if !self.ensure_engine().await? {
            return Ok(PersonalScored::Fallback(FallbackReason::Unavailable, 0));
        }
        let computed = self.with_space(|space| {
            // Only ratings of films the model knows count (MIN_RATINGS), so "rate N more" can
            // ask for a few more even when some ratings are of films too new for the model.
            let known = space.predictor(&mine).known_count();
            if known < MIN_RATINGS {
                let needed = u32::try_from(MIN_RATINGS - known).unwrap_or(u32::MAX);
                PersonalScored::Fallback(FallbackReason::TooFewRatings, needed)
            } else {
                PersonalScored::List(recommend::for_you_scored(
                    space,
                    &mine,
                    watched,
                    FOR_YOU_LEN,
                ))
            }
        });
        Ok(computed.unwrap_or(PersonalScored::Fallback(FallbackReason::Unavailable, 0)))
    }

    /// [`Self::for_you`] with a card per film, for the screens (WBS-10.2, WBS-10.3). A film the
    /// catalog does not know is left out; without [`Self::with_film_summaries`] the list is
    /// empty. Films of the shelf under it, [`Self::because_you_liked`], are left to that shelf, so
    /// Home shows no film twice: nearly all of them would be here too, and dropping them there
    /// would empty it. Only when that leaves nothing here does this list keep them.
    pub async fn for_you_films(&self, actor: &Actor) -> Result<RecommendedFilms, AppError> {
        // The other shelf is not worth an error here: without it nothing repeats.
        let other_shelf = match self.because_you_liked(actor).await {
            Ok(shelf) => shelf.map(|(_, films)| films).unwrap_or_default(),
            Err(error) => {
                tracing::warn!(%error, "\"also liked\" shelf unavailable");
                Vec::new()
            }
        };
        let mut list = self
            .for_you_without(actor, other_shelf.into_iter().collect())
            .await?;
        if list.films.is_empty() {
            list = self.for_you(actor).await?;
        }
        let cards = self.film_cards(&list.films).await?;
        let films = list
            .films
            .iter()
            .enumerate()
            .filter_map(|(i, id)| {
                let card = cards.get(id)?.clone();
                Some(RecommendedFilm {
                    id: card.id,
                    title: card.title,
                    release_year: card.release_year,
                    poster_path: card.poster_path,
                    predicted_rating: list.predicted_ratings.get(i).copied(),
                })
            })
            .collect();
        Ok(RecommendedFilms {
            source: list.source,
            reason: list.reason,
            ratings: list.ratings,
            ratings_needed: list.ratings_needed,
            films,
        })
    }

    /// Home's "People who liked X also liked" for the actor (M-HOME-01.for-you): X is one of the
    /// films they rated at least `HIGH_RATING` whose "also liked" list still has a film they have
    /// not watched, a different one each day ([`recommend::anchor_of_day`]). Returns X and that
    /// list without the watched films; `None` before the first model or without such a film.
    pub async fn because_you_liked(
        &self,
        actor: &Actor,
    ) -> Result<Option<(FilmId, Vec<FilmId>)>, AppError> {
        let mut watched = HashSet::new();
        let mine = self
            .read_watched(&[actor.id], &mut watched)
            .await?
            .remove(&actor.id)
            .unwrap_or_default();
        if !self.ensure_engine().await? {
            return Ok(None);
        }
        let mut lists: HashMap<FilmId, Vec<FilmId>> = HashMap::new();
        for (&film, &rating) in &mine {
            if rating < HIGH_RATING {
                continue;
            }
            let films: Vec<FilmId> = self
                .also_liked_from_memory(film)
                .into_iter()
                .map(|(other, _)| other)
                .filter(|other| !watched.contains(other))
                .collect();
            if !films.is_empty() {
                lists.insert(film, films);
            }
        }
        let candidates: Vec<FilmId> = lists.keys().copied().collect();
        let day = time::OffsetDateTime::now_utc()
            .unix_timestamp()
            .div_euclid(86_400);
        Ok(recommend::anchor_of_day(&candidates, day)
            .and_then(|film| lists.remove(&film).map(|films| (film, films))))
    }

    /// [`Self::because_you_liked`] with cards, for Home. Empty when the catalog does not know X.
    pub async fn because_you_liked_films(
        &self,
        actor: &Actor,
    ) -> Result<BecauseYouLiked, AppError> {
        let Some((film, films)) = self.because_you_liked(actor).await? else {
            return Ok(BecauseYouLiked {
                film: None,
                films: Vec::new(),
            });
        };
        let mut wanted = films.clone();
        wanted.push(film);
        let cards = self.film_cards(&wanted).await?;
        let Some(anchor) = cards.get(&film).cloned() else {
            return Ok(BecauseYouLiked {
                film: None,
                films: Vec::new(),
            });
        };
        Ok(BecauseYouLiked {
            film: Some(anchor),
            films: pick(&cards, &films, films.len()),
        })
    }

    /// [`Self::also_liked`] with a card per film, for the screens (WBS-10.2). `NotFound` when
    /// the catalog does not know `film` (promised on #81); films it does not know are left out.
    /// Without [`Self::with_film_summaries`] nothing is checked and the list is empty.
    pub async fn also_liked_films(&self, film: FilmId) -> Result<Vec<FilmCard>, AppError> {
        if let Some(catalog) = &self.films
            && catalog.summaries(&[film]).await?.is_empty()
        {
            return Err(AppError::NotFound);
        }
        let ids = self.also_liked(film).await?;
        let cards = self.film_cards(&ids).await?;
        Ok(pick(&cards, &ids, ids.len()))
    }

    /// "People who liked this also liked" for `film` (FR-10.2, UC-10.1 step 5): films most often
    /// rated highly by the users who rated `film` highly, at most `ALSO_LIKED_LEN`. The same list
    /// for every viewer, so no actor is needed; it never shows who liked what. Memory only;
    /// empty before the first model and for a film without a list.
    pub async fn also_liked(&self, film: FilmId) -> Result<Vec<FilmId>, AppError> {
        self.ensure_engine().await?;
        Ok(self
            .also_liked_from_memory(film)
            .into_iter()
            .map(|(other, _)| other)
            .collect())
    }

    /// Up to `limit` (at most 100) films for a Movie Night of `participants`, best first
    /// (FR-10.3, UC-10.2, FR-13.4): none of `exclude` (films already on the night) and no film
    /// watched by a participant whose diary every other participant may see, ranked by
    /// [`GroupScore`] over the participants with at least `MIN_RATINGS` ratings (D3, D4).
    /// Without such a participant, or when the engine cannot answer, popular films under the
    /// same rule (D8). A private diary's films are not left out: leaving them out would tell the
    /// others what was watched (choice 76, SR-15).
    ///
    /// `screenings` passes participants it has checked (membership, blocks); the answer holds
    /// films only.
    pub async fn group_suggestions(
        &self,
        participants: &[UserId],
        exclude: &[FilmId],
        limit: usize,
    ) -> Result<Recommendations, AppError> {
        let limit = limit.min(GROUP_MAX);
        let mut skip: HashSet<FilmId> = exclude.iter().copied().collect();
        match self.personal_group(participants, &mut skip, limit).await {
            Ok(Personal::List(films)) => Ok(Recommendations {
                source: RecommendationSource::Personal,
                reason: None,
                films,
            }),
            Ok(Personal::Fallback(reason)) => self.popular_for(reason, &skip, limit).await,
            Err(error) => {
                tracing::warn!(%error, "group suggestions unavailable; popular films instead");
                self.popular_for(FallbackReason::Unavailable, &skip, limit)
                    .await
            }
        }
    }

    /// The group score of each of `films` for `participants`, best first in the order of
    /// [`Self::group_suggestions`] (FR-13.7 tie-break, promised on #41). Films the model does not
    /// know are left out; `screenings` treats them as unscored. `None` when the engine cannot
    /// answer or no participant has `MIN_RATINGS` ratings. The score is never shown to users.
    pub async fn group_scores(
        &self,
        participants: &[UserId],
        films: &[FilmId],
    ) -> Result<Option<Vec<(FilmId, GroupScore)>>, AppError> {
        match self.compute_group_scores(participants, films).await {
            Ok(scores) => Ok(scores),
            Err(error) => {
                tracing::warn!(%error, "group scores unavailable");
                Ok(None)
            }
        }
    }

    async fn compute_group_scores(
        &self,
        participants: &[UserId],
        films: &[FilmId],
    ) -> Result<Option<Vec<(FilmId, GroupScore)>>, AppError> {
        let ratings = self.ratings.ratings_of(participants).await?;
        if !self.ensure_engine().await? {
            return Ok(None);
        }
        Ok(self
            .with_space(|space| {
                let members = counted(space.predictors(&ratings, participants));
                (!members.is_empty()).then(|| recommend::group_scores(&members, films))
            })
            .flatten())
    }

    /// The group list, or why there is none. Adds to `skip` the watched films of the
    /// participants whose diary the others may see ([`Self::open_diaries`]).
    async fn personal_group(
        &self,
        participants: &[UserId],
        skip: &mut HashSet<FilmId>,
        limit: usize,
    ) -> Result<Personal, AppError> {
        let open = self.open_diaries(participants).await?;
        let ratings = self.ratings.ratings_of(participants).await?;
        for (user, mine) in &ratings {
            if open.contains(user) {
                skip.extend(mine.keys().copied());
            }
        }
        for (user, films) in self.ratings.watched_films(&open).await? {
            if open.contains(&user) {
                skip.extend(films);
            }
        }
        if !self.ensure_engine().await? {
            return Ok(Personal::Fallback(FallbackReason::Unavailable));
        }
        let computed = self.with_space(|space| {
            let members = counted(space.predictors(&ratings, participants));
            if members.is_empty() {
                Personal::Fallback(FallbackReason::TooFewRatings)
            } else {
                Personal::List(recommend::group_ranking(space, &members, skip, limit))
            }
        });
        Ok(computed.unwrap_or(Personal::Fallback(FallbackReason::Unavailable)))
    }

    /// The participants whose diary every other participant may see (`Scope::Diary`): only their
    /// watched films may be left out of a group list (choice 76, SR-15). A participant alone
    /// counts as open. Every participant without identity (engine-only crate tests).
    async fn open_diaries(&self, participants: &[UserId]) -> Result<Vec<UserId>, AppError> {
        let Some(people) = &self.people else {
            return Ok(participants.to_vec());
        };
        let policy = people.identity.policy();
        let mut open: HashSet<UserId> = participants.iter().copied().collect();
        for &viewer in participants {
            if open.is_empty() {
                break;
            }
            let others: Vec<UserId> = open.iter().copied().filter(|u| *u != viewer).collect();
            if others.is_empty() {
                continue;
            }
            let seen = policy
                .visible_owners(Some(&as_viewer(viewer)), &others, Scope::Diary)
                .await?;
            open.retain(|u| *u == viewer || seen.contains(u));
        }
        Ok(participants
            .iter()
            .copied()
            .filter(|u| open.contains(u))
            .collect())
    }

    /// Current ratings of `users`; adds every film they rated or logged (D10) to `watched`.
    async fn read_watched(
        &self,
        users: &[UserId],
        watched: &mut HashSet<FilmId>,
    ) -> Result<HashMap<UserId, Ratings>, AppError> {
        let ratings = self.ratings.ratings_of(users).await?;
        for mine in ratings.values() {
            watched.extend(mine.keys().copied());
        }
        for films in self.ratings.watched_films(users).await?.into_values() {
            watched.extend(films);
        }
        Ok(ratings)
    }

    /// Popular films minus `watched`, at most `len`.
    async fn popular_for(
        &self,
        reason: FallbackReason,
        watched: &HashSet<FilmId>,
        len: usize,
    ) -> Result<Recommendations, AppError> {
        // Ask for enough films to fill the list after the watched ones are dropped.
        let wanted = (len + watched.len()).min(POPULAR_MAX) as u32;
        let films = self
            .popular
            .popular(wanted)
            .await?
            .into_iter()
            .filter(|film| !watched.contains(film))
            .take(len)
            .collect();
        Ok(Recommendations {
            source: RecommendationSource::Popular,
            reason: Some(reason),
            films,
        })
    }
}

/// The predictors of the participants who count for a group score: at least `MIN_RATINGS`
/// ratings the model knows (D4).
fn counted(predictors: Vec<UserPredictor<'_>>) -> Vec<UserPredictor<'_>> {
    predictors
        .into_iter()
        .filter(|p| p.known_count() >= MIN_RATINGS)
        .collect()
}
