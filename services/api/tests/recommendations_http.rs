//! Recommendation routes over HTTP (T-10): "For you" needs a login, "also liked" does not, and
//! errors keep the usual body (SEC-01, SEC-REC-02). Both answer film cards from the catalog
//! (WBS-10.2), and an unknown film has no "also liked" list.

use std::collections::HashMap;
use std::sync::Arc;

use api::AppState;
use axum::{
    Extension, Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use identity::{mail::MemoryMailer, testing};
use kernel::{ActorResolverHandle, FilmId};
use recommender::{Ratings, RecommenderService};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const PASSWORD: &str = "correct horse battery staple";

/// Two released, popular films with enough votes for the popular list (FR-10.4), and The Matrix
/// (603) with too few votes to be popular.
async fn seed_films(db: &PgPool) {
    sqlx::raw_sql(
        "INSERT INTO catalog.films
             (id, title, original_title, release_date, poster_path, popularity, vote_count, vote_average)
         VALUES (27205, 'Inception', 'Inception', '2010-07-15', '/inception.jpg', 90, 30000, 8.4),
                (157336, 'Interstellar', 'Interstellar', '2014-11-05', NULL, 80, 30000, 8.5),
                (603, 'The Matrix', 'The Matrix', '1999-03-30', '/matrix.jpg', 10, 5, 8.2);",
    )
    .execute(db)
    .await
    .unwrap();
}

struct TestApp {
    app: Router,
    state: AppState,
    mailer: Arc<MemoryMailer>,
}

impl TestApp {
    fn new(db: PgPool) -> Self {
        let mailer = Arc::new(MemoryMailer::default());
        let state = AppState::new(db, testing::test_config(), mailer.clone());
        Self {
            app: api::app(state.clone()),
            state,
            mailer,
        }
    }

    async fn send(&self, request: Request<Body>) -> (StatusCode, Value) {
        let response = self.app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let body = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap()
        };
        (status, body)
    }

    async fn get(&self, uri: &str, bearer: Option<&str>) -> (StatusCode, Value) {
        let mut request = Request::get(uri);
        if let Some(token) = bearer {
            request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        self.send(request.body(Body::empty()).unwrap()).await
    }

    /// A verified user's access token.
    async fn token(&self) -> String {
        testing::register_and_verify(
            &self.state.identity,
            &self.mailer,
            "ada@solaris.test",
            "ada",
            PASSWORD,
        )
        .await;
        let login = Request::post("/api/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({"email": "ada@solaris.test", "password": PASSWORD}).to_string(),
            ))
            .unwrap();
        let (status, body) = self.send(login).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        body["access_token"].as_str().unwrap().to_owned()
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn for_you_needs_a_token(db: PgPool) {
    let app = TestApp::new(db);
    let (status, body) = app.get("/api/recommendations/for-you", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"]["code"], "unauthorized");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn for_you_without_a_model_answers_popular_film_cards(db: PgPool) {
    seed_films(&db).await;
    let app = TestApp::new(db);
    let token = app.token().await;
    let (status, body) = app.get("/api/recommendations/for-you", Some(&token)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["source"], "popular");
    assert_eq!(body["reason"], "unavailable");
    // A new user: no ratings, and nothing to ask for while the engine is down.
    assert_eq!(body["ratings"], 0);
    assert_eq!(body["ratings_needed"], 0);
    // What a poster tile needs, most popular first. Popular films carry no predicted rating, and
    // nothing is about anyone else's ratings (SEC-REC-02).
    assert_eq!(
        body["films"],
        json!([
            {"id": 27205, "title": "Inception", "release_year": 2010, "poster_path": "/inception.jpg", "predicted_rating": null},
            {"id": 157336, "title": "Interstellar", "release_year": 2014, "poster_path": null, "predicted_rating": null},
        ])
    );
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn also_liked_works_without_a_token(db: PgPool) {
    seed_films(&db).await;
    let app = TestApp::new(db);
    let (status, body) = app
        .get("/api/recommendations/films/603/also-liked", None)
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // Film cards only: no rating or user of anyone is in the answer (SEC-REC-02).
    assert_eq!(body, json!({"films": []}));
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn also_liked_with_a_login_gives_the_same_list(db: PgPool) {
    seed_films(&db).await;
    let app = TestApp::new(db);
    let token = app.token().await;
    let (status, body) = app
        .get("/api/recommendations/films/603/also-liked", Some(&token))
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body, json!({"films": []}));
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn also_liked_with_an_invalid_token_is_unauthorized(db: PgPool) {
    let app = TestApp::new(db);
    let (status, body) = app
        .get(
            "/api/recommendations/films/603/also-liked",
            Some("not-a-token"),
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"]["code"], "unauthorized");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn also_liked_for_a_malformed_film_id_is_not_found(db: PgPool) {
    let app = TestApp::new(db);
    for film in ["abc", "0", "-5", "99999999999999999999"] {
        let uri = format!("/api/recommendations/films/{film}/also-liked");
        let (status, body) = app.get(&uri, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{film}");
        assert_eq!(body["error"]["code"], "not_found", "{film}");
    }
}

/// A well-formed id of a film the catalog does not know has no "also liked" list (promised to
/// @akifdundar on #81).
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn also_liked_for_an_unknown_film_is_not_found(db: PgPool) {
    seed_films(&db).await;
    let app = TestApp::new(db);
    let (status, body) = app
        .get("/api/recommendations/films/424242/also-liked", None)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(body["error"]["code"], "not_found");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn because_you_liked_needs_a_token(db: PgPool) {
    let app = TestApp::new(db);
    let (status, body) = app
        .get("/api/recommendations/because-you-liked", None)
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"]["code"], "unauthorized");
}

/// Home's "People who liked X also liked" (M-HOME-01.for-you): nothing before the first model.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn because_you_liked_without_a_model_is_empty(db: PgPool) {
    seed_films(&db).await;
    let app = TestApp::new(db);
    let token = app.token().await;
    let (status, body) = app
        .get("/api/recommendations/because-you-liked", Some(&token))
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body, json!({"film": null, "films": []}));
}

/// With a model: two taste groups of 8 users over films 1–16 (group A likes 1–8, group B 9–16),
/// each leaving out one film per group. The first user of group A is the caller.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn with_a_model_for_you_tells_own_predictions_and_home_gets_a_liked_film(db: PgPool) {
    sqlx::raw_sql(
        "INSERT INTO catalog.films (id, title, original_title, release_date, popularity)
         SELECT n, 'Film ' || n, 'Film ' || n, '2000-01-01', n FROM generate_series(1, 16) n;",
    )
    .execute(&db)
    .await
    .unwrap();
    let app = TestApp::new(db.clone());
    let mut ratings = HashMap::new();
    let mut tokens = Vec::new();
    for u in 0..16i64 {
        let email = format!("user{u}@solaris.test");
        let id = testing::register_and_verify(
            &app.state.identity,
            &app.mailer,
            &email,
            &format!("user{u}"),
            PASSWORD,
        )
        .await;
        let group_a = u < 8;
        let skip = u % 8;
        let mine: Ratings = (1..=16i64)
            .filter(|f| *f != skip + 1 && *f != skip + 9)
            .map(|f| (FilmId(f), if (f <= 8) == group_a { 4.5 } else { 1.5 }))
            .collect();
        ratings.insert(id, mine);
        if u == 0 {
            let login = Request::post("/api/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"email": email, "password": PASSWORD}).to_string(),
                ))
                .unwrap();
            let (_, body) = app.send(login).await;
            tokens.push(body["access_token"].as_str().unwrap().to_owned());
        }
    }
    let service = RecommenderService::new(db, app.state.events.clone(), Arc::new(ratings))
        .with_film_summaries(app.state.catalog.clone());
    service.recompute_twins().await.unwrap();
    let routes = Router::new()
        .nest("/api", recommender::router(service))
        .layer(Extension(ActorResolverHandle(Arc::new(
            app.state.identity.clone(),
        ))));
    let get = |uri: &'static str| {
        let routes = routes.clone();
        let token = tokens[0].clone();
        async move {
            let request = Request::get(uri)
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap();
            let response = routes.oneshot(request).await.unwrap();
            let status = response.status();
            let bytes = response.into_body().collect().await.unwrap().to_bytes();
            (status, serde_json::from_slice::<Value>(&bytes).unwrap())
        }
    };

    let (status, body) = get("/api/recommendations/for-you").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["source"], "personal");
    assert_eq!(
        (body["ratings"].as_u64(), body["ratings_needed"].as_u64()),
        (Some(14), Some(0))
    );
    let films = body["films"].as_array().unwrap();
    assert!(!films.is_empty());
    let ids =
        |films: &[Value]| -> Vec<i64> { films.iter().map(|f| f["id"].as_i64().unwrap()).collect() };
    let mut on_home = ids(films);
    for film in films {
        assert!(
            film["title"].as_str().unwrap().starts_with("Film "),
            "{film}"
        );
        let rating = film["predicted_rating"].as_f64().unwrap();
        assert!((0.5..=5.0).contains(&rating), "{film}");
        // One decimal in the JSON, as clients show it ("4.6★").
        assert_eq!((rating * 10.0).round() / 10.0, rating, "{film}");
    }

    let (status, body) = get("/api/recommendations/because-you-liked").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // A group A film the caller rated 4.5, and unwatched films with cards.
    let liked = body["film"]["id"].as_i64().unwrap();
    assert!((2..=8).contains(&liked), "{body}");
    assert!(body["film"]["title"].is_string());
    let list = body["films"].as_array().unwrap();
    assert!(!list.is_empty(), "{body}");
    assert!(
        list.iter().all(|film| film["id"] == 1 || film["id"] == 9),
        "{body}"
    );
    // The two shelves of Home share no film (UI-118) and together have every unwatched one.
    on_home.extend(ids(list));
    on_home.sort_unstable();
    assert_eq!(on_home, [1, 9]);
}
