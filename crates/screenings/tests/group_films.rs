//! The group suggestions come from the recommender (design C3, FR-10.3, FR-13.4):
//! `RecommendedFilms` forwards `recommender::RecommenderService::group_suggestions`. Without a
//! model the recommender answers popular films (NFR-22, C4), which is what these tests see.

use std::collections::HashMap;
use std::sync::Arc;

use kernel::{EventBus, FilmId, UserId};
use recommender::{Ratings, RecommenderService};
use screenings::{GroupFilms, RecommendedFilms};
use sqlx::PgPool;
use uuid::Uuid;

fn film(id: i64) -> FilmId {
    FilmId(id)
}

fn recommender(db: PgPool, popular: Vec<FilmId>) -> RecommenderService {
    RecommenderService::new(
        db,
        EventBus::default(),
        Arc::new(HashMap::<UserId, Ratings>::new()),
    )
    .with_popular(Arc::new(popular))
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn suggestions_are_the_recommenders_group_list(db: PgPool) {
    let popular = (1..=8).map(film).collect::<Vec<_>>();
    let films = RecommendedFilms::new(recommender(db, popular));
    let group = [UserId(Uuid::now_v7()), UserId(Uuid::now_v7())];

    let got = films.suggestions(&group, &[], 5).await.unwrap();

    assert_eq!(got, (1..=5).map(film).collect::<Vec<_>>());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn films_already_on_the_night_are_not_suggested_again(db: PgPool) {
    let popular = (1..=8).map(film).collect::<Vec<_>>();
    let films = RecommendedFilms::new(recommender(db, popular));
    let group = [UserId(Uuid::now_v7())];

    let got = films
        .suggestions(&group, &[film(2), film(4)], 4)
        .await
        .unwrap();

    assert_eq!(got, vec![film(1), film(3), film(5), film(6)]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn without_a_model_there_are_no_scores_for_a_tie(db: PgPool) {
    let films = RecommendedFilms::new(recommender(db, vec![]));
    let group = [UserId(Uuid::now_v7())];

    let scores = films.scores(&group, &[film(1), film(2)]).await.unwrap();

    assert_eq!(scores, None, "V4: the candidate added first wins");
}
