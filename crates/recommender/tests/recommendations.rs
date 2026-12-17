//! "For you" and its fallback (FR-10.1, FR-10.4) and "also liked" (FR-10.2) through the public
//! service.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use async_trait::async_trait;
use identity::{PrivacyLevel, Scope};
use kernel::{Actor, AppError, EventBus, FilmId, Role, SessionId, UserId};
use recommender::recommend;
use recommender::taste::{FilmSpace, TasteModel};
use recommender::thresholds::FOR_YOU_LEN;
use recommender::{
    FallbackReason, PopularFilms, Ratings, RatingsSource, RecommendationSource, RecommenderService,
};
use sqlx::PgPool;
use uuid::Uuid;

fn user(n: u128) -> UserId {
    UserId(Uuid::from_u128(n))
}

fn actor(id: UserId) -> Actor {
    Actor {
        id,
        role: Role::User,
        session: SessionId(Uuid::now_v7()),
    }
}

/// Two taste groups of 8 users over films 1–16: group A (users 0–7) likes films 1–8, group B
/// films 9–16. Each user leaves out two films, one per group, so each has films left to be
/// recommended. Film 99 is rated by users 0 and 1 only. User 50 has 9 ratings.
fn ratings() -> HashMap<UserId, Ratings> {
    let mut all = HashMap::new();
    for u in 0..16u128 {
        let group_a = u < 8;
        let skip = (u % 8) as i64;
        let mut mine = Ratings::new();
        for f in 1..=16i64 {
            if f == skip + 1 || f == skip + 9 {
                continue;
            }
            let liked = (f <= 8) == group_a;
            mine.insert(FilmId(f), if liked { 4.5 } else { 1.5 });
        }
        if u < 2 {
            mine.insert(FilmId(99), 5.0);
        }
        all.insert(user(u), mine);
    }
    all.insert(user(50), (1..=9).map(|f| (FilmId(f), 4.0)).collect());
    all
}

/// Popular films: 1–16 and 99, most popular first by id.
fn popular() -> Vec<FilmId> {
    (1..=16).chain([99]).map(FilmId).collect()
}

fn service(db: PgPool, ratings: impl RatingsSource + 'static) -> RecommenderService {
    RecommenderService::new(db, EventBus::default(), Arc::new(ratings))
        .with_popular(Arc::new(popular()))
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn for_you_lists_unwatched_films_in_predicted_order(db: PgPool) {
    let all = ratings();
    let service = service(db, all.clone());
    service.recompute_twins().await.unwrap();

    for u in 0..16u128 {
        let me = user(u);
        let list = service.for_you(&actor(me)).await.unwrap();

        assert_eq!(list.source, RecommendationSource::Personal);
        assert_eq!(list.reason, None);
        let watched: HashSet<FilmId> = all[&me].keys().copied().collect();
        assert!(list.films.iter().all(|f| !watched.contains(f)), "user {u}");
        // The same list as the engine computes from the fitted model, in predicted order.
        let space = FilmSpace::from_saved(&TasteModel::fit(&all).to_saved());
        assert_eq!(
            list.films,
            recommend::for_you(&space, &all[&me], &watched, 20),
            "user {u}"
        );
        // The unwatched film of the user's own group comes first.
        let own = if u < 8 {
            (u % 8) as i64 + 1
        } else {
            (u % 8) as i64 + 9
        };
        assert_eq!(list.films.first(), Some(&FilmId(own)), "user {u}");
    }
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn a_film_rated_by_two_users_is_never_recommended(db: PgPool) {
    let service = service(db, ratings());
    service.recompute_twins().await.unwrap();

    for u in 2..16u128 {
        let list = service.for_you(&actor(user(u))).await.unwrap();
        assert!(!list.films.contains(&FilmId(99)), "user {u}");
    }
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn too_few_ratings_get_popular_films_they_have_not_watched(db: PgPool) {
    let service = service(db, ratings());
    service.recompute_twins().await.unwrap();

    let list = service.for_you(&actor(user(50))).await.unwrap();

    assert_eq!(list.source, RecommendationSource::Popular);
    assert_eq!(list.reason, Some(FallbackReason::TooFewRatings));
    let expected: Vec<FilmId> = (10..=16).chain([99]).map(FilmId).collect();
    assert_eq!(list.films, expected);
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn a_new_user_gets_popular_films(db: PgPool) {
    let service = service(db, ratings());
    service.recompute_twins().await.unwrap();

    let list = service.for_you(&actor(user(77))).await.unwrap();

    assert_eq!(list.source, RecommendationSource::Popular);
    assert_eq!(list.reason, Some(FallbackReason::TooFewRatings));
    assert_eq!(list.films, popular());
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn without_a_model_popular_films_are_returned(db: PgPool) {
    let all = ratings();
    let watched: HashSet<FilmId> = all[&user(0)].keys().copied().collect();
    // No job has run: nothing is fitted or stored.
    let service = service(db, all);

    let list = service.for_you(&actor(user(0))).await.unwrap();

    assert_eq!(list.source, RecommendationSource::Popular);
    assert_eq!(list.reason, Some(FallbackReason::Unavailable));
    assert!(!list.films.is_empty());
    assert!(list.films.iter().all(|f| !watched.contains(f)));
}

/// A ratings source whose reads fail.
struct Unavailable;

#[async_trait]
impl RatingsSource for Unavailable {
    async fn all_ratings(&self) -> Result<HashMap<UserId, Ratings>, AppError> {
        Err(AppError::internal("ratings unavailable"))
    }

    async fn ratings_of(&self, _: &[UserId]) -> Result<HashMap<UserId, Ratings>, AppError> {
        Err(AppError::internal("ratings unavailable"))
    }
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn a_failed_ratings_read_falls_back_without_an_error(db: PgPool) {
    let service = service(db, Unavailable);

    let list = service.for_you(&actor(user(0))).await.unwrap();

    assert_eq!(list.source, RecommendationSource::Popular);
    assert_eq!(list.reason, Some(FallbackReason::Unavailable));
    assert_eq!(list.films, popular());
}

/// Popular films that cannot be read.
struct NoCatalog;

#[async_trait]
impl PopularFilms for NoCatalog {
    async fn popular(&self, _: u32) -> Result<Vec<FilmId>, AppError> {
        Err(AppError::internal("catalog unavailable"))
    }
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn a_failed_popular_list_is_an_error(db: PgPool) {
    let service = RecommenderService::new(db, EventBus::default(), Arc::new(ratings()))
        .with_popular(Arc::new(NoCatalog));

    assert!(service.for_you(&actor(user(77))).await.is_err());
}

/// Ratings plus films logged in the diary without a rating (D10, once profile offers them).
struct WithDiary {
    ratings: HashMap<UserId, Ratings>,
    diary: HashMap<UserId, HashSet<FilmId>>,
}

#[async_trait]
impl RatingsSource for WithDiary {
    async fn all_ratings(&self) -> Result<HashMap<UserId, Ratings>, AppError> {
        self.ratings.all_ratings().await
    }

    async fn ratings_of(&self, users: &[UserId]) -> Result<HashMap<UserId, Ratings>, AppError> {
        self.ratings.ratings_of(users).await
    }

    async fn watched_films(
        &self,
        users: &[UserId],
    ) -> Result<HashMap<UserId, HashSet<FilmId>>, AppError> {
        Ok(users
            .iter()
            .filter_map(|u| Some((*u, self.diary.get(u)?.clone())))
            .collect())
    }
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn films_in_the_diary_are_not_recommended(db: PgPool) {
    // User 0 has not rated films 1 and 9 but logged film 1 in the diary.
    let source = WithDiary {
        ratings: ratings(),
        diary: HashMap::from([(user(0), HashSet::from([FilmId(1)]))]),
    };
    let service = service(db, source);
    service.recompute_twins().await.unwrap();

    let list = service.for_you(&actor(user(0))).await.unwrap();

    assert_eq!(list.source, RecommendationSource::Personal);
    assert_eq!(list.films, vec![FilmId(9)]);
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn also_liked_comes_from_the_users_who_liked_the_film(db: PgPool) {
    let all = ratings();
    let service = service(db, all.clone());
    service.recompute_twins().await.unwrap();

    let lists = recommend::also_liked(&all, 20);
    for f in 1..=16i64 {
        let list = service.also_liked(FilmId(f)).await.unwrap();
        let expected: Vec<FilmId> = lists
            .get(&FilmId(f))
            .map(|l| l.iter().map(|&(other, _)| other).collect())
            .unwrap_or_default();
        assert_eq!(list, expected, "film {f}");
    }
    // Group A's films are liked together, never with group B's (rated 1.5 by group A).
    let list = service.also_liked(FilmId(1)).await.unwrap();
    assert_eq!(list.len(), 7);
    assert!(list.iter().all(|f| (2..=8).contains(&f.0)), "{list:?}");
    // Film 99 was liked by two users only: it is in no list and has none worth showing.
    assert!(service.also_liked(FilmId(99)).await.unwrap().is_empty());
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn also_liked_lists_survive_a_restart(db: PgPool) {
    let all = ratings();
    let first = service(db.clone(), all.clone());
    first.recompute_twins().await.unwrap();
    let before = first.also_liked(FilmId(9)).await.unwrap();
    assert!(!before.is_empty());

    // A new service (a restart) loads the stored model and its lists; no refit.
    let restarted = service(db, HashMap::<UserId, Ratings>::new());
    assert_eq!(restarted.also_liked(FilmId(9)).await.unwrap(), before);
}

/// SR-39 (#292), product owner 2026-12-16: "also liked" counts only likers whose diary anyone
/// may see. Users 0 and 1 (two accounts of one attacker) and user 2 (the target) like films 99
/// and 100; without the rule, film 100 under film 99 would tell that user 2 liked it.
#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn also_liked_counts_only_likers_with_a_public_diary(db: PgPool) {
    let mut all: HashMap<UserId, Ratings> = HashMap::new();
    for u in 0..3 {
        all.insert(
            user(u),
            [(FilmId(99), 5.0), (FilmId(100), 4.5)]
                .into_iter()
                .collect(),
        );
    }
    // Each round fits a new model: a stored one would be loaded, not refitted.
    let with_people = async |db: &PgPool| {
        sqlx::query("DELETE FROM recommender.models")
            .execute(db)
            .await
            .unwrap();
        service(db.clone(), all.clone()).with_people(
            identity::testing::test_service(db.clone()).0,
            identity::VerificationService::new(db.clone()),
        )
    };

    let public = with_people(&db).await;
    public.recompute_twins().await.unwrap();
    assert_eq!(
        public.also_liked(FilmId(99)).await.unwrap(),
        vec![FilmId(100)]
    );

    for level in [PrivacyLevel::Private, PrivacyLevel::MatchesOnly] {
        identity::testing::set_privacy(&db, user(2), Scope::Diary, level).await;
        let hidden = with_people(&db).await;
        hidden.recompute_twins().await.unwrap();
        assert!(
            hidden.also_liked(FilmId(99)).await.unwrap().is_empty(),
            "{level:?}"
        );
    }

    // A private profile hides the diary too (the stricter level wins).
    identity::testing::set_privacy(&db, user(2), Scope::Diary, PrivacyLevel::Public).await;
    identity::testing::set_privacy(&db, user(2), Scope::Profile, PrivacyLevel::Private).await;
    let profile_hidden = with_people(&db).await;
    profile_hidden.recompute_twins().await.unwrap();
    assert!(
        profile_hidden
            .also_liked(FilmId(99))
            .await
            .unwrap()
            .is_empty()
    );
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn also_liked_is_empty_without_a_model(db: PgPool) {
    let service = service(db, ratings());

    assert!(service.also_liked(FilmId(1)).await.unwrap().is_empty());
}

/// [`ratings`] plus users who rated 10 films each, so they have unwatched films of both groups:
/// users 60 and 61 like films 1–5 and dislike 9–13 (group A's taste), user 62 the opposite.
fn with_group_users() -> HashMap<UserId, Ratings> {
    let mut all = ratings();
    for (u, liked, disliked) in [(60, 1, 9), (61, 1, 9), (62, 9, 1)] {
        let mine: Ratings = (liked..liked + 5)
            .map(|f| (FilmId(f), 4.5))
            .chain((disliked..disliked + 5).map(|f| (FilmId(f), 1.5)))
            .collect();
        all.insert(user(u), mine);
    }
    all
}

/// What the engine computes for a group from the fitted model: counted members, every
/// participant's rated films left out.
fn expected_group(
    all: &HashMap<UserId, Ratings>,
    participants: &[UserId],
    exclude: &[FilmId],
) -> Vec<FilmId> {
    let space = FilmSpace::from_saved(&TasteModel::fit(all).to_saved());
    let members: Vec<_> = space
        .predictors(all, participants)
        .into_iter()
        .filter(|p| p.known_count() >= 10)
        .collect();
    let mut skip: HashSet<FilmId> = exclude.iter().copied().collect();
    for u in participants {
        skip.extend(all.get(u).into_iter().flat_map(|r| r.keys().copied()));
    }
    recommend::group_ranking(&space, &members, &skip, 10)
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn group_suggestions_rank_by_the_group_and_leave_out_watched_films(db: PgPool) {
    let all = with_group_users();
    let service = service(db, all.clone());
    service.recompute_twins().await.unwrap();
    let group = [user(60), user(61)];

    let list = service.group_suggestions(&group, &[], 10).await.unwrap();

    assert_eq!(list.source, RecommendationSource::Personal);
    assert_eq!(list.films, expected_group(&all, &group, &[]));
    // Unwatched by both: 6–8 (their taste) first, then 14–16; film 99 has two raters only.
    let mut first: Vec<i64> = list.films[..3].iter().map(|f| f.0).collect();
    first.sort_unstable();
    assert_eq!(first, vec![6, 7, 8]);
    let mut rest: Vec<i64> = list.films[3..].iter().map(|f| f.0).collect();
    rest.sort_unstable();
    assert_eq!(rest, vec![14, 15, 16]);
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn group_suggestions_leave_out_the_films_already_on_the_night(db: PgPool) {
    let all = with_group_users();
    let service = service(db, all.clone());
    service.recompute_twins().await.unwrap();
    let group = [user(60), user(62)];
    let exclude = [FilmId(6), FilmId(14)];

    let list = service
        .group_suggestions(&group, &exclude, 10)
        .await
        .unwrap();

    assert_eq!(list.films, expected_group(&all, &group, &exclude));
    assert!(!list.films.contains(&FilmId(6)) && !list.films.contains(&FilmId(14)));
    assert_eq!(list.films.len(), 4);
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn group_scores_agree_with_the_suggestion_order(db: PgPool) {
    let service = service(db, with_group_users());
    service.recompute_twins().await.unwrap();
    let group = [user(60), user(62)];
    let list = service.group_suggestions(&group, &[], 10).await.unwrap();

    // Asked in reverse, with a film the model does not know.
    let mut asked: Vec<FilmId> = list.films.iter().rev().copied().collect();
    asked.push(FilmId(12345));
    let scores = service.group_scores(&group, &asked).await.unwrap().unwrap();

    let order: Vec<FilmId> = scores.iter().map(|&(f, _)| f).collect();
    assert_eq!(
        order, list.films,
        "same order; the unknown film is left out"
    );
    assert!(scores.windows(2).all(|w| w[0].1 >= w[1].1));
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn a_film_that_bores_one_participant_comes_after_the_others(db: PgPool) {
    let service = service(db, with_group_users());
    service.recompute_twins().await.unwrap();
    // Group A's films suit users 60 and 61; group B's films are below the floor for both.
    let scores = service
        .group_scores(&[user(60), user(61)], &[FilmId(14), FilmId(6)])
        .await
        .unwrap()
        .unwrap();

    assert_eq!(scores[0].0, FilmId(6));
    assert!(scores[0].1.passes_floor);
    assert!(!scores[1].1.passes_floor);
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn participants_with_few_ratings_do_not_count_but_their_films_are_left_out(db: PgPool) {
    let all = with_group_users();
    let service = service(db, all.clone());
    service.recompute_twins().await.unwrap();
    // User 50 has 9 ratings (films 1–9): not counted, but films 6–8 are watched by them.
    let group = [user(60), user(50)];

    let list = service.group_suggestions(&group, &[], 10).await.unwrap();

    assert_eq!(list.source, RecommendationSource::Personal);
    assert_eq!(list.films, expected_group(&all, &group, &[]));
    assert!(list.films.iter().all(|f| ![6, 7, 8].contains(&f.0)));
    // Their score is user 60's alone.
    let alone = service
        .group_scores(&[user(60)], &list.films)
        .await
        .unwrap();
    let together = service.group_scores(&group, &list.films).await.unwrap();
    assert_eq!(alone, together);
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn a_group_nobody_can_be_scored_for_gets_popular_films(db: PgPool) {
    let service = service(db, with_group_users());
    service.recompute_twins().await.unwrap();
    // User 50 rated films 1–9; user 77 nothing.
    let group = [user(50), user(77)];

    let list = service
        .group_suggestions(&group, &[FilmId(10)], 5)
        .await
        .unwrap();

    assert_eq!(list.source, RecommendationSource::Popular);
    assert_eq!(list.reason, Some(FallbackReason::TooFewRatings));
    assert_eq!(list.films, [11, 12, 13, 14, 15].map(FilmId).to_vec());
    assert_eq!(
        service.group_scores(&group, &[FilmId(11)]).await.unwrap(),
        None
    );
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn without_a_model_a_group_gets_popular_films_and_no_scores(db: PgPool) {
    let service = service(db, with_group_users());
    let group = [user(60), user(61)];

    let list = service.group_suggestions(&group, &[], 3).await.unwrap();

    assert_eq!(list.source, RecommendationSource::Popular);
    assert_eq!(list.reason, Some(FallbackReason::Unavailable));
    assert_eq!(list.films, [6, 7, 8].map(FilmId).to_vec());
    assert_eq!(
        service.group_scores(&group, &[FilmId(6)]).await.unwrap(),
        None
    );
}

/// [`service`] with identity's access policy, as `services/api` builds it (#268).
fn service_with_people(db: PgPool, ratings: impl RatingsSource + 'static) -> RecommenderService {
    let (identity, _) = identity::testing::test_service(db.clone());
    let verification = identity::VerificationService::new(db.clone());
    service(db, ratings).with_people(identity, verification)
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn a_visible_diary_leaves_its_films_out_of_a_group(db: PgPool) {
    let service = service_with_people(db, with_group_users());
    service.recompute_twins().await.unwrap();
    // User 50's diary is public (the default): films 6–8, which only they watched, stay out.
    let group = [user(60), user(50)];

    let list = service.group_suggestions(&group, &[], 10).await.unwrap();

    assert_eq!(list.source, RecommendationSource::Personal);
    assert!(list.films.iter().all(|f| ![6, 7, 8].contains(&f.0)));
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn a_private_diary_does_not_leave_its_films_out_of_a_group(db: PgPool) {
    identity::testing::set_privacy(
        &db,
        user(50),
        identity::Scope::Diary,
        identity::PrivacyLevel::Private,
    )
    .await;
    let service = service_with_people(db, with_group_users());
    service.recompute_twins().await.unwrap();
    let group = [user(60), user(50)];

    let list = service.group_suggestions(&group, &[], 10).await.unwrap();

    // User 60 watched films 1–5 and 9–13; what user 50 watched (1–9) is theirs to keep, so
    // films 6–8, group A's best for user 60, come first (SR-15, #268).
    let mut first: Vec<i64> = list.films[..3].iter().map(|f| f.0).collect();
    first.sort_unstable();
    assert_eq!(first, vec![6, 7, 8]);
    assert!(list.films.iter().all(|f| !(1..=5).contains(&f.0)));
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn a_matches_only_diary_counts_only_when_every_participant_is_a_match(db: PgPool) {
    identity::testing::set_privacy(
        &db,
        user(50),
        identity::Scope::Diary,
        identity::PrivacyLevel::MatchesOnly,
    )
    .await;
    // No `RelationshipLookup` is bound, so nobody is a match: `matches_only` acts as `private`.
    let service = service_with_people(db, with_group_users());
    service.recompute_twins().await.unwrap();

    let list = service
        .group_suggestions(&[user(60), user(50)], &[], 10)
        .await
        .unwrap();

    assert!(list.films.iter().any(|f| [6, 7, 8].contains(&f.0)));
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn the_popular_fallback_keeps_a_private_diary_too(db: PgPool) {
    identity::testing::set_privacy(
        &db,
        user(50),
        identity::Scope::Diary,
        identity::PrivacyLevel::Private,
    )
    .await;
    let service = service_with_people(db, with_group_users());
    service.recompute_twins().await.unwrap();
    // Nobody can be scored (user 50 has 9 ratings, user 77 none): popular films, and the films
    // user 50 watched (1–9) are not left out for user 77 to notice.
    let group = [user(50), user(77)];

    let list = service.group_suggestions(&group, &[], 5).await.unwrap();

    assert_eq!(list.source, RecommendationSource::Popular);
    assert_eq!(list.films, [1, 2, 3, 4, 5].map(FilmId).to_vec());
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn a_participant_alone_never_sees_their_own_watched_films(db: PgPool) {
    identity::testing::set_privacy(
        &db,
        user(50),
        identity::Scope::Diary,
        identity::PrivacyLevel::Private,
    )
    .await;
    let service = service_with_people(db, with_group_users());
    service.recompute_twins().await.unwrap();

    let list = service
        .group_suggestions(&[user(50)], &[], 5)
        .await
        .unwrap();

    // Nobody else takes part, so a private diary hides nothing from anyone here.
    assert!(list.films.iter().all(|f| !(1..=9).contains(&f.0)));
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn for_you_tells_the_predicted_ratings_and_the_rating_count(db: PgPool) {
    let service = service(db, ratings());
    service.recompute_twins().await.unwrap();

    let list = service.for_you(&actor(user(0))).await.unwrap();

    // 14 of films 1–16 and film 99.
    assert_eq!((list.ratings, list.ratings_needed), (15, 0));
    assert!(!list.films.is_empty());
    assert_eq!(list.predicted_ratings.len(), list.films.len());
    for rating in &list.predicted_ratings {
        assert!((0.5..=5.0).contains(rating), "{rating}");
        assert_eq!((rating * 10.0).round() / 10.0, *rating, "one decimal");
    }
    for pair in list.predicted_ratings.windows(2) {
        assert!(pair[0] >= pair[1], "best first: {pair:?}");
    }
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn too_few_ratings_tell_how_many_more_are_needed(db: PgPool) {
    let service = service(db, ratings());
    service.recompute_twins().await.unwrap();

    let nine = service.for_you(&actor(user(50))).await.unwrap();
    assert_eq!((nine.ratings, nine.ratings_needed), (9, 1));
    assert!(nine.predicted_ratings.is_empty());

    let new = service.for_you(&actor(user(77))).await.unwrap();
    assert_eq!((new.ratings, new.ratings_needed), (0, 10));
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn without_a_model_nothing_is_predicted_or_asked_for(db: PgPool) {
    let service = service(db, ratings());

    let list = service.for_you(&actor(user(0))).await.unwrap();

    assert_eq!(list.reason, Some(FallbackReason::Unavailable));
    assert_eq!((list.ratings, list.ratings_needed), (15, 0));
    assert!(list.predicted_ratings.is_empty());
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn because_you_liked_takes_a_film_the_user_rated_highly(db: PgPool) {
    let all = ratings();
    let service = service(db, all.clone());
    service.recompute_twins().await.unwrap();

    for u in 0..16u128 {
        let me = user(u);
        let (film, films) = service
            .because_you_liked(&actor(me))
            .await
            .unwrap()
            .expect("every user here rated films with a list highly");
        assert!(all[&me][&film] >= 4.0, "user {u}");
        // The film's "also liked" list without the films the user watched; never empty.
        let watched: HashSet<FilmId> = all[&me].keys().copied().collect();
        let expected: Vec<FilmId> = service
            .also_liked(film)
            .await
            .unwrap()
            .into_iter()
            .filter(|other| !watched.contains(other))
            .collect();
        assert!(!films.is_empty(), "user {u}");
        assert_eq!(films, expected, "user {u}");
    }
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn because_you_liked_needs_a_model_and_a_liked_film(db: PgPool) {
    let service = service(db, ratings());
    assert_eq!(
        service.because_you_liked(&actor(user(0))).await.unwrap(),
        None
    );

    service.recompute_twins().await.unwrap();
    // No ratings at all.
    assert_eq!(
        service.because_you_liked(&actor(user(77))).await.unwrap(),
        None
    );
}

/// A recommender whose catalog knows films 1–60, so the screens' lists have cards.
async fn service_with_cards(
    db: PgPool,
    ratings: impl RatingsSource + 'static,
) -> RecommenderService {
    sqlx::raw_sql(
        "INSERT INTO catalog.films (id, title, original_title)
         SELECT n, 'Film ' || n, 'Film ' || n FROM generate_series(1, 60) AS n",
    )
    .execute(&db)
    .await
    .unwrap();
    let service =
        service(db.clone(), ratings).with_film_summaries(catalog::CatalogService::new(db));
    service.recompute_twins().await.unwrap();
    service
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn home_shows_no_film_on_both_shelves_and_for_you_stays_full(db: PgPool) {
    // Users 0–7 like films 1–50 and dislike 51–60, users 8–15 the opposite. User 60 has the
    // first taste and 40 films of it left, enough for both shelves of 20.
    let mut all: HashMap<UserId, Ratings> = (0..16u128)
        .map(|u| {
            let mine = (1..=60i64)
                .map(|f| (FilmId(f), if (f <= 50) == (u < 8) { 4.5 } else { 1.5 }))
                .collect();
            (user(u), mine)
        })
        .collect();
    let me = user(60);
    let mine = (1..=10)
        .map(|f| (FilmId(f), 4.5))
        .chain((51..=55).map(|f| (FilmId(f), 1.5)))
        .collect();
    all.insert(me, mine);
    let service = service_with_cards(db, all).await;

    let (_, other_shelf) = service
        .because_you_liked(&actor(me))
        .await
        .unwrap()
        .unwrap();
    let plain = service.for_you(&actor(me)).await.unwrap();
    let home = service.for_you_films(&actor(me)).await.unwrap();

    assert!(
        plain.films.iter().any(|f| other_shelf.contains(f)),
        "the lists share films before the rule, or this test proves nothing"
    );
    assert_eq!(home.source, RecommendationSource::Personal);
    assert_eq!(home.films.len(), FOR_YOU_LEN);
    assert!(home.films.iter().all(|f| !other_shelf.contains(&f.id)));
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn for_you_keeps_the_films_of_the_other_shelf_when_it_has_no_others(db: PgPool) {
    // User 0 has only films 1 and 9 left; with film 9 in the diary only film 1, which is on the
    // other shelf too.
    let source = WithDiary {
        ratings: ratings(),
        diary: HashMap::from([(user(0), HashSet::from([FilmId(9)]))]),
    };
    let service = service_with_cards(db, source).await;
    let me = actor(user(0));

    let (_, other_shelf) = service.because_you_liked(&me).await.unwrap().unwrap();
    let home = service.for_you_films(&me).await.unwrap();

    assert_eq!(other_shelf, vec![FilmId(1)]);
    let ids: Vec<FilmId> = home.films.iter().map(|f| f.id).collect();
    assert_eq!(ids, vec![FilmId(1)]);
}
