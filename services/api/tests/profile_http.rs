//! Profile routes over HTTP (design `docs/superpowers/specs/2026-11-26-profile-api-design.md`):
//! own ratings, watchlist, diary and favorites with a login; visiting a cinema without one,
//! behind the privacy check; the usual error body; the write limit (SEC-PROF-01).

use std::{
    convert::Infallible,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use api::AppState;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use identity::{mail::MemoryMailer, testing};
use kernel::UserId;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const PASSWORD: &str = "correct horse battery staple";
const DUNE: i64 = 438_631;
const ARRIVAL: i64 = 329_865;

struct TestApp {
    app: Router,
    state: AppState,
    mailer: Arc<MemoryMailer>,
    db: PgPool,
}

impl TestApp {
    async fn new(db: PgPool) -> Self {
        for (film, title, date) in [
            (DUNE, "Dune", "2021-09-15"),
            (ARRIVAL, "Arrival", "2016-11-10"),
        ] {
            sqlx::query(
                "INSERT INTO catalog.films (id, title, original_title, release_date)
                 VALUES ($1, $2, $2, $3::date)",
            )
            .bind(film)
            .bind(title)
            .bind(date)
            .execute(&db)
            .await
            .unwrap();
        }
        let mailer = Arc::new(MemoryMailer::default());
        let state = AppState::new(db.clone(), testing::test_config(), mailer.clone());
        Self {
            app: api::app(state.clone()),
            state,
            mailer,
            db,
        }
    }

    async fn call(
        &self,
        method: Method,
        uri: &str,
        bearer: Option<&str>,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut request = Request::builder().method(method).uri(uri);
        if let Some(token) = bearer {
            request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        let request = match body {
            Some(body) => request
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string())),
            None => request.body(Body::empty()),
        }
        .unwrap();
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
        self.call(Method::GET, uri, bearer, None).await
    }

    /// Registers, verifies and logs in `name`; returns the user and an access token.
    async fn user(&self, name: &str) -> (UserId, String) {
        let email = format!("{name}@solaris.test");
        let user = testing::register_and_verify(
            &self.state.identity,
            &self.mailer,
            &email,
            name,
            PASSWORD,
        )
        .await;
        let (status, body) = self
            .call(
                Method::POST,
                "/api/auth/login",
                None,
                Some(json!({"email": email, "password": PASSWORD})),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        (user, body["access_token"].as_str().unwrap().to_owned())
    }
}

fn assert_error(answer: &(StatusCode, Value), status: StatusCode, code: &str) {
    assert_eq!(answer.0, status, "{}", answer.1);
    assert_eq!(answer.1["error"]["code"], code, "{}", answer.1);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_user_rates_watchlists_logs_and_a_visitor_sees_it(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, token) = app.user("ada").await;
    let token = Some(token.as_str());

    let rated = app
        .call(
            Method::PUT,
            &format!("/api/ratings/{DUNE}"),
            token,
            Some(json!({"stars": 4.5})),
        )
        .await;
    assert_eq!(rated.0, StatusCode::NO_CONTENT, "{}", rated.1);
    let added = app
        .call(
            Method::PUT,
            &format!("/api/watchlist/{ARRIVAL}"),
            token,
            None,
        )
        .await;
    assert_eq!(added.0, StatusCode::NO_CONTENT, "{}", added.1);

    let (status, state) = app
        .get(&format!("/api/profiles/me/films/{DUNE}"), token)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        state,
        json!({"rating": 4.5, "on_watchlist": false, "logged": false, "viewings": 0, "last_watched": null, "last_entry_id": null, "lists": []})
    );
    let (_, state) = app
        .get(&format!("/api/profiles/me/films/{ARRIVAL}"), token)
        .await;
    assert_eq!(
        state,
        json!({"rating": null, "on_watchlist": true, "logged": false, "viewings": 0, "last_watched": null, "last_entry_id": null, "lists": []})
    );

    let (status, watchlist) = app.get("/api/profiles/ada/watchlist", None).await;
    assert_eq!(status, StatusCode::OK, "{watchlist}");
    assert_eq!(watchlist["films"][0]["title"], "Arrival");
    assert_eq!(watchlist["films"][0]["release_year"], 2016);
    assert_eq!(watchlist["has_more"], false);

    let (status, logged) = app
        .call(
            Method::POST,
            "/api/diary",
            token,
            Some(json!({"film_id": ARRIVAL, "watched_on": "2026-11-01", "rating": 4})),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{logged}");
    let entry = logged["id"].as_str().unwrap().to_owned();

    // Logging took the film off the watchlist (FR-08.6).
    let (_, watchlist) = app.get("/api/profiles/ada/watchlist", None).await;
    assert_eq!(watchlist["films"], json!([]));
    // ... and marks it as logged, so the next log is a rewatch (UC-08.1 A2).
    let (_, state) = app
        .get(&format!("/api/profiles/me/films/{ARRIVAL}"), token)
        .await;
    // The viewing fields are BG-PROF-08's; this test reads the three it is about.
    assert_eq!(
        json!({
            "rating": state["rating"],
            "on_watchlist": state["on_watchlist"],
            "logged": state["logged"],
        }),
        json!({"rating": 4.0, "on_watchlist": false, "logged": true})
    );

    let (status, watched) = app
        .get(
            &format!("/api/profiles/me/watched?films={ARRIVAL},1"),
            token,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{watched}");
    assert_eq!(watched, json!({"films": [ARRIVAL]}));
    for bad in ["", "?films=", "?films=1,x", "?films=-1"] {
        let (status, _) = app
            .get(&format!("/api/profiles/me/watched{bad}"), token)
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{bad}");
    }

    let edited = app
        .call(
            Method::PUT,
            &format!("/api/diary/{entry}"),
            token,
            Some(json!({"watched_on": "2026-11-02", "rating": 5, "rewatch": true})),
        )
        .await;
    assert_eq!(edited.0, StatusCode::NO_CONTENT, "{}", edited.1);

    let (status, diary) = app.get("/api/profiles/ADA/diary?year=2026", None).await;
    assert_eq!(status, StatusCode::OK, "{diary}");
    assert_eq!(diary["page"], 1);
    assert_eq!(diary["has_more"], false);
    let first = &diary["entries"][0];
    assert_eq!(first["id"], entry.as_str());
    assert_eq!(first["film"]["id"], ARRIVAL);
    assert_eq!(first["film"]["title"], "Arrival");
    assert_eq!(first["watched_on"], "2026-11-02");
    assert_eq!(first["rating"], 5.0);
    assert_eq!(first["rewatch"], true);

    let saved = app
        .call(
            Method::PUT,
            "/api/profiles/me/favorites",
            token,
            Some(json!({"films": [ARRIVAL, DUNE]})),
        )
        .await;
    assert_eq!(saved.0, StatusCode::NO_CONTENT, "{}", saved.1);
    let (status, lobby) = app.get("/api/profiles/ada", None).await;
    assert_eq!(status, StatusCode::OK, "{lobby}");
    assert_eq!(lobby["username"], "ada");
    let favorites: Vec<&Value> = lobby["favorites"]
        .as_array()
        .unwrap()
        .iter()
        .map(|film| &film["id"])
        .collect();
    assert_eq!(favorites, vec![&json!(ARRIVAL), &json!(DUNE)]);

    let deleted = app
        .call(Method::DELETE, &format!("/api/diary/{entry}"), token, None)
        .await;
    assert_eq!(deleted.0, StatusCode::NO_CONTENT, "{}", deleted.1);
    let unrated = app
        .call(Method::DELETE, &format!("/api/ratings/{DUNE}"), token, None)
        .await;
    assert_eq!(unrated.0, StatusCode::NO_CONTENT, "{}", unrated.1);
    let unlisted = app
        .call(
            Method::DELETE,
            &format!("/api/watchlist/{DUNE}"),
            token,
            None,
        )
        .await;
    assert_eq!(unlisted.0, StatusCode::NO_CONTENT, "{}", unlisted.1);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn bad_input_answers_the_usual_error_body(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, token) = app.user("ada").await;
    let token = Some(token.as_str());

    let unknown_film = app
        .call(
            Method::PUT,
            "/api/ratings/999999999",
            token,
            Some(json!({"stars": 3})),
        )
        .await;
    assert_error(&unknown_film, StatusCode::NOT_FOUND, "not_found");
    for film in ["abc", "99999999999999999999"] {
        let answer = app
            .call(Method::PUT, &format!("/api/watchlist/{film}"), token, None)
            .await;
        assert_error(&answer, StatusCode::NOT_FOUND, "not_found");
    }
    let bad_stars = app
        .call(
            Method::PUT,
            &format!("/api/ratings/{DUNE}"),
            token,
            Some(json!({"stars": 4.2})),
        )
        .await;
    assert_error(&bad_stars, StatusCode::UNPROCESSABLE_ENTITY, "validation");
    for date in ["2026-02-30", "26.11.2026", "2999-01-01"] {
        let answer = app
            .call(
                Method::POST,
                "/api/diary",
                token,
                Some(json!({"film_id": DUNE, "watched_on": date})),
            )
            .await;
        assert_error(&answer, StatusCode::UNPROCESSABLE_ENTITY, "validation");
    }
    let five = app
        .call(
            Method::PUT,
            "/api/profiles/me/favorites",
            token,
            Some(json!({"films": [1, 2, 3, 4, 5]})),
        )
        .await;
    assert_error(&five, StatusCode::UNPROCESSABLE_ENTITY, "validation");
    let not_an_entry = app
        .call(Method::DELETE, "/api/diary/not-a-uuid", token, None)
        .await;
    assert_error(&not_an_entry, StatusCode::NOT_FOUND, "not_found");

    for uri in [
        "/api/profiles/ada/diary?page=0",
        "/api/profiles/ada/diary?page=abc",
        "/api/profiles/ada/diary?month=3",
        "/api/profiles/ada/watchlist?page=101",
    ] {
        assert_error(
            &app.get(uri, None).await,
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation",
        );
    }
    for uri in [
        "/api/profiles/nobody_here",
        "/api/profiles/nobody_here/diary",
        "/api/profiles/nobody_here/watchlist",
    ] {
        assert_error(
            &app.get(uri, None).await,
            StatusCode::NOT_FOUND,
            "not_found",
        );
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn nobody_changes_another_users_diary_entry(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, ada) = app.user("ada").await;
    let (_, bob) = app.user("bob").await;
    let (_, logged) = app
        .call(
            Method::POST,
            "/api/diary",
            Some(&ada),
            Some(json!({"film_id": DUNE, "watched_on": "2026-11-01"})),
        )
        .await;
    let entry = logged["id"].as_str().unwrap();

    let edit = app
        .call(
            Method::PUT,
            &format!("/api/diary/{entry}"),
            Some(&bob),
            Some(json!({"watched_on": "2026-11-02"})),
        )
        .await;
    assert_error(&edit, StatusCode::NOT_FOUND, "not_found");
    let delete = app
        .call(
            Method::DELETE,
            &format!("/api/diary/{entry}"),
            Some(&bob),
            None,
        )
        .await;
    assert_error(&delete, StatusCode::NOT_FOUND, "not_found");

    let (_, diary) = app.get("/api/profiles/ada/diary", None).await;
    assert_eq!(diary["entries"][0]["watched_on"], "2026-11-01");
}

/// FR-07.8: a hidden cinema is `404` to visitors in every section, not `403`; its owner still
/// sees it.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_hidden_cinema_is_not_found_for_visitors(db: PgPool) {
    let app = TestApp::new(db).await;
    let (ada, ada_token) = app.user("ada").await;
    let (_, bob_token) = app.user("bob").await;
    testing::suspend(&app.db, ada).await;

    for uri in [
        "/api/profiles/ada",
        "/api/profiles/ada/diary",
        "/api/profiles/ada/watchlist",
        "/api/profiles/ada/stats?year=2026",
    ] {
        assert_error(
            &app.get(uri, None).await,
            StatusCode::NOT_FOUND,
            "not_found",
        );
        assert_error(
            &app.get(uri, Some(&bob_token)).await,
            StatusCode::NOT_FOUND,
            "not_found",
        );
    }
    // A suspended user's own token is refused as a whole (identity rule 1), so the owner's view
    // is covered by the service test `a_hidden_owner_is_not_found_except_by_themselves_and_staff`.
    let own = app.get("/api/profiles/ada", Some(&ada_token)).await;
    assert_ne!(own.0, StatusCode::OK);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn visiting_with_an_invalid_token_is_unauthorized(db: PgPool) {
    let app = TestApp::new(db).await;
    app.user("ada").await;
    let answer = app.get("/api/profiles/ada", Some("not-a-token")).await;
    assert_error(&answer, StatusCode::UNAUTHORIZED, "unauthorized");
}

/// SEC-PROF-01: 60 writes a minute per user over all profile write routes, then `429`.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn profile_writes_are_rate_limited(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, ada) = app.user("ada").await;
    let (_, bob) = app.user("bob").await;
    let uri = format!("/api/watchlist/{DUNE}");

    for _ in 0..60 {
        let answer = app.call(Method::PUT, &uri, Some(&ada), None).await;
        assert_eq!(answer.0, StatusCode::NO_CONTENT, "{}", answer.1);
    }
    let limited = app.call(Method::DELETE, &uri, Some(&ada), None).await;
    assert_error(&limited, StatusCode::TOO_MANY_REQUESTS, "rate_limited");

    let other = app.call(Method::PUT, &uri, Some(&bob), None).await;
    assert_eq!(other.0, StatusCode::NO_CONTENT, "{}", other.1);
}

/// FR-08.3 over HTTP: a review is written, replaced and read with its spoiler mark; one that is
/// too long or blocked by moderation's filter is not saved; only the author changes it.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_review_passes_the_filter_and_shows_with_its_spoiler_mark(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, ada) = app.user("ada").await;
    let (_, bob) = app.user("bob").await;
    let (_, logged) = app
        .call(
            Method::POST,
            "/api/diary",
            Some(&ada),
            Some(json!({"film_id": DUNE, "watched_on": "2026-11-01"})),
        )
        .await;
    let review_uri = format!("/api/diary/{}/review", logged["id"].as_str().unwrap());

    let blocked = app
        .call(
            Method::PUT,
            &review_uri,
            Some(&ada),
            Some(json!({"text": "watch it free at http://site.example"})),
        )
        .await;
    assert_error(&blocked, StatusCode::UNPROCESSABLE_ENTITY, "validation");
    let too_long = app
        .call(
            Method::PUT,
            &review_uri,
            Some(&ada),
            Some(json!({"text": "a".repeat(5001)})),
        )
        .await;
    assert_error(&too_long, StatusCode::UNPROCESSABLE_ENTITY, "validation");
    let (_, diary) = app.get("/api/profiles/ada/diary", None).await;
    assert_eq!(diary["entries"][0]["review"], Value::Null);

    let written = app
        .call(
            Method::PUT,
            &review_uri,
            Some(&ada),
            Some(json!({"text": "The ending!", "spoiler": true})),
        )
        .await;
    assert_eq!(written.0, StatusCode::NO_CONTENT, "{}", written.1);
    let not_bobs = app
        .call(
            Method::PUT,
            &review_uri,
            Some(&bob),
            Some(json!({"text": "Hijacked."})),
        )
        .await;
    assert_error(&not_bobs, StatusCode::NOT_FOUND, "not_found");

    let (_, diary) = app.get("/api/profiles/ada/diary", None).await;
    let review = &diary["entries"][0]["review"];
    assert_eq!(review["text"], "The ending!");
    assert_eq!(review["spoiler"], true);

    let deleted = app
        .call(Method::DELETE, &review_uri, Some(&ada), None)
        .await;
    assert_eq!(deleted.0, StatusCode::NO_CONTENT, "{}", deleted.1);
    let (_, diary) = app.get("/api/profiles/ada/diary", None).await;
    assert_eq!(diary["entries"][0]["review"], Value::Null);
}

/// FR-07.6 over HTTP: each watched film once, sorted as asked; a bad sort is `422`.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_shelves_list_each_watched_film_once(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, ada) = app.user("ada").await;
    for (film, day, rating) in [
        (ARRIVAL, "2026-01-01", json!(5)),
        (DUNE, "2026-02-01", json!(3)),
        (ARRIVAL, "2026-03-01", Value::Null),
    ] {
        let (status, body) = app
            .call(
                Method::POST,
                "/api/diary",
                Some(&ada),
                Some(json!({"film_id": film, "watched_on": day, "rating": rating})),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
    }

    let (status, shelves) = app.get("/api/profiles/ada/shelves", None).await;
    assert_eq!(status, StatusCode::OK, "{shelves}");
    let films: Vec<&Value> = shelves["films"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| &item["film"]["id"])
        .collect();
    assert_eq!(films, vec![&json!(ARRIVAL), &json!(DUNE)]);
    assert_eq!(shelves["films"][0]["last_watched"], "2026-03-01");
    assert_eq!(shelves["films"][0]["rating"], 5.0);

    let (_, by_release) = app
        .get("/api/profiles/ada/shelves?sort=release&year=2026", None)
        .await;
    assert_eq!(by_release["films"][0]["film"]["id"], DUNE);

    assert_error(
        &app.get("/api/profiles/ada/shelves?sort=title", None).await,
        StatusCode::UNPROCESSABLE_ENTITY,
        "validation",
    );
}

/// FR-08.8 over HTTP: the yearly statistics of a cinema, with twelve months and ten rating
/// steps; a missing or impossible year is `422`.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_yearly_statistics_are_shown_over_http(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, ada) = app.user("ada").await;
    for (film, day, rating, rewatch) in [
        (ARRIVAL, "2026-01-01", json!(5), false),
        (DUNE, "2026-02-01", json!(3), false),
        (ARRIVAL, "2026-03-01", Value::Null, true),
        (DUNE, "2025-05-01", Value::Null, false),
    ] {
        let (status, body) = app
            .call(
                Method::POST,
                "/api/diary",
                Some(&ada),
                Some(json!({"film_id": film, "watched_on": day, "rating": rating, "rewatch": rewatch})),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
    }

    let (status, stats) = app.get("/api/profiles/ada/stats?year=2026", None).await;
    assert_eq!(status, StatusCode::OK, "{stats}");
    assert_eq!(stats["year"], 2026);
    assert_eq!(stats["films"], 2);
    assert_eq!(stats["viewings"], 3);
    // No film details are stored in this test, so no runtime is known.
    assert_eq!(stats["minutes_watched"], 0);
    assert_eq!(stats["viewings_without_runtime"], 3);
    let months: Vec<i64> = stats["per_month"]
        .as_array()
        .unwrap()
        .iter()
        .map(|month| month["viewings"].as_i64().unwrap())
        .collect();
    assert_eq!(months, vec![1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(stats["per_month"][0]["month"], 1);
    let ratings = stats["ratings"].as_array().unwrap();
    assert_eq!(ratings.len(), 10);
    assert_eq!(ratings[0], json!({"stars": 0.5, "films": 0}));
    assert_eq!(ratings[5], json!({"stars": 3.0, "films": 1}));
    assert_eq!(ratings[9], json!({"stars": 5.0, "films": 1}));
    assert_eq!(stats["unrated_films"], 0);
    assert_eq!(stats["genres"], json!([]));
    assert_eq!(stats["directors"], json!([]));

    // The owner sees the same with a token.
    let (status, own) = app
        .get("/api/profiles/ada/stats?year=2026", Some(&ada))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(own, stats);

    for uri in [
        "/api/profiles/ada/stats",
        "/api/profiles/ada/stats?year=0",
        "/api/profiles/ada/stats?year=10000",
        "/api/profiles/ada/stats?year=last",
    ] {
        assert_error(
            &app.get(uri, None).await,
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation",
        );
    }
    assert_error(
        &app.get("/api/profiles/nobody_here/stats?year=2026", None)
            .await,
        StatusCode::NOT_FOUND,
        "not_found",
    );
}

/// FR-08.7 over HTTP: the film page's average and reviews without a login, with the spoiler
/// mark; an unknown film or a bad id is `404`, a bad page `422`. The route sits next to
/// catalog's `GET /api/films/{id}`, which still answers.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_film_page_shows_the_average_and_the_reviews(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, ada) = app.user("ada").await;
    let (_, bob) = app.user("bob").await;
    for (token, rating, text, spoiler) in [
        (&ada, json!(4.5), "Loved it.", false),
        (&bob, json!(2), "The ending!", true),
    ] {
        let (status, entry) = app
            .call(
                Method::POST,
                "/api/diary",
                Some(token),
                Some(json!({"film_id": DUNE, "watched_on": "2026-11-01", "rating": rating})),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{entry}");
        let uri = format!("/api/diary/{}/review", entry["id"].as_str().unwrap());
        let (status, body) = app
            .call(
                Method::PUT,
                &uri,
                Some(token),
                Some(json!({"text": text, "spoiler": spoiler})),
            )
            .await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    }

    let uri = format!("/api/films/{DUNE}/reviews");
    let (status, page) = app.get(&uri, None).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert_eq!(page["average_rating"], 3.25);
    assert_eq!(page["rating_count"], 2);
    assert_eq!(page["has_more"], false);
    let reviews = page["reviews"].as_array().unwrap();
    assert_eq!(reviews.len(), 2);
    assert_eq!(reviews[0]["username"], "bob");
    assert_eq!(reviews[0]["text"], "The ending!");
    assert_eq!(reviews[0]["spoiler"], true);
    assert_eq!(reviews[0]["rating"], 2.0);
    assert_eq!(reviews[1]["username"], "ada");
    assert_eq!(reviews[1]["watched_on"], "2026-11-01");
    assert_eq!(reviews[1]["rewatch"], false);
    // SEC-PROF-10: the author always gets the viewing of their own review.
    let (status, own) = app.get(&uri, Some(ada.as_str())).await;
    assert_eq!(status, StatusCode::OK, "{own}");
    assert_eq!(own["reviews"][1]["watched_on"], "2026-11-01");
    assert_eq!(own["reviews"][1]["rating"], 4.5);
    assert_eq!(own["reviews"][1]["rewatch"], false);

    let (status, _) = app.get(&format!("/api/films/{DUNE}"), None).await;
    assert_ne!(status, StatusCode::NOT_FOUND);
    for uri in ["/api/films/1/reviews", "/api/films/dune/reviews"] {
        assert_error(
            &app.get(uri, None).await,
            StatusCode::NOT_FOUND,
            "not_found",
        );
    }
    assert_error(
        &app.get(&format!("/api/films/{DUNE}/reviews?page=0"), None)
            .await,
        StatusCode::UNPROCESSABLE_ENTITY,
        "validation",
    );
    assert_error(
        &app.get(&uri, Some("not-a-token")).await,
        StatusCode::UNAUTHORIZED,
        "unauthorized",
    );
}

/// #431, SEC-PROF-13: a review's `photo_version` is the lobby's, `null` without a photo; once the
/// profile is private, a guest gets neither the review nor the photo.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_review_shows_the_authors_photo_version_only_with_a_visible_profile(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, ada) = app.user("ada").await;
    let token = Some(ada.as_str());
    let (status, entry) = app
        .call(
            Method::POST,
            "/api/diary",
            token,
            Some(json!({"film_id": DUNE, "watched_on": "2026-11-01"})),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{entry}");
    let review = format!("/api/diary/{}/review", entry["id"].as_str().unwrap());
    let body = json!({"text": "Loved it.", "spoiler": false});
    let (status, _) = app.call(Method::PUT, &review, token, Some(body)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let uri = format!("/api/films/{DUNE}/reviews");
    let (_, page) = app.get(&uri, None).await;
    let first = page["reviews"][0].as_object().unwrap();
    assert_eq!(first.get("photo_version"), Some(&Value::Null), "{page}");

    let upload = profile::photo_samples::png(300, 300, "x");
    let saved = raw(&app, Method::PUT, "/api/profiles/me/photo", token, upload).await;
    let saved: Value = serde_json::from_slice(&saved.2).unwrap();
    let (_, page) = app.get(&uri, None).await;
    assert_eq!(
        page["reviews"][0]["photo_version"], saved["photo_version"],
        "{page}"
    );

    let (status, _) = app
        .call(
            Method::PATCH,
            "/api/users/me/privacy",
            token,
            Some(json!({"profile": "private"})),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (_, page) = app.get(&uri, None).await;
    assert_eq!(page["reviews"], json!([]), "{page}");
    // The author still sees their own.
    let (_, page) = app.get(&uri, token).await;
    assert_eq!(
        page["reviews"][0]["photo_version"], saved["photo_version"],
        "{page}"
    );
}

/// FR-08.7: a suspended author's review is missing from the film page, and their rating from
/// the average.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_suspended_authors_review_is_missing_from_the_film_page(db: PgPool) {
    let app = TestApp::new(db).await;
    let (ada_id, ada) = app.user("ada").await;
    let (_, bob) = app.user("bob").await;
    let (status, entry) = app
        .call(
            Method::POST,
            "/api/diary",
            Some(&ada),
            Some(json!({"film_id": DUNE, "watched_on": "2026-11-01", "rating": 4})),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{entry}");
    let uri = format!("/api/diary/{}/review", entry["id"].as_str().unwrap());
    let (status, _) = app
        .call(
            Method::PUT,
            &uri,
            Some(&ada),
            Some(json!({"text": "Hidden soon.", "spoiler": false})),
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    testing::suspend(&app.db, ada_id).await;

    let uri = format!("/api/films/{DUNE}/reviews");
    for token in [None, Some(bob.as_str())] {
        let (status, page) = app.get(&uri, token).await;
        assert_eq!(status, StatusCode::OK, "{page}");
        assert_eq!(page["reviews"], json!([]));
        // Their rating leaves the average too.
        assert_eq!(page["average_rating"], Value::Null);
        assert_eq!(page["rating_count"], 0);
    }
}

/// FR-07.7 over HTTP: create, add, refuse a second add, reorder, show and delete a list; only
/// the owner changes it.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_list_is_built_and_shown_over_http(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, ada) = app.user("ada").await;
    let (_, bob) = app.user("bob").await;

    let (status, created) = app
        .call(
            Method::POST,
            "/api/lists",
            Some(&ada),
            Some(json!({"title": "Rainy Sunday films", "description": "Calm ones."})),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    let list = created["id"].as_str().unwrap().to_owned();
    let films_uri = format!("/api/lists/{list}/films");

    for film in [DUNE, ARRIVAL] {
        let added = app
            .call(
                Method::POST,
                &films_uri,
                Some(&ada),
                Some(json!({"film_id": film})),
            )
            .await;
        assert_eq!(added.0, StatusCode::NO_CONTENT, "{}", added.1);
    }
    let twice = app
        .call(
            Method::POST,
            &films_uri,
            Some(&ada),
            Some(json!({"film_id": DUNE})),
        )
        .await;
    assert_error(&twice, StatusCode::CONFLICT, "conflict");
    let bobs = app
        .call(
            Method::POST,
            &films_uri,
            Some(&bob),
            Some(json!({"film_id": DUNE})),
        )
        .await;
    assert_error(&bobs, StatusCode::NOT_FOUND, "not_found");

    let reordered = app
        .call(
            Method::PUT,
            &format!("/api/lists/{list}/order"),
            Some(&ada),
            Some(json!({"films": [ARRIVAL, DUNE]})),
        )
        .await;
    assert_eq!(reordered.0, StatusCode::NO_CONTENT, "{}", reordered.1);
    let bad_order = app
        .call(
            Method::PUT,
            &format!("/api/lists/{list}/order"),
            Some(&ada),
            Some(json!({"films": [ARRIVAL]})),
        )
        .await;
    assert_error(&bad_order, StatusCode::UNPROCESSABLE_ENTITY, "validation");

    let (status, shown) = app.get(&format!("/api/lists/{list}"), None).await;
    assert_eq!(status, StatusCode::OK, "{shown}");
    assert_eq!(shown["username"], "ada");
    assert_eq!(shown["title"], "Rainy Sunday films");
    assert_eq!(shown["films"][0]["id"], ARRIVAL);
    assert_eq!(shown["films"][1]["id"], DUNE);

    let (status, lists) = app.get("/api/profiles/ada/lists", None).await;
    assert_eq!(status, StatusCode::OK, "{lists}");
    assert_eq!(lists["lists"][0]["film_count"], 2);
    assert_eq!(lists["lists"][0]["preview"][0]["id"], ARRIVAL);

    let removed = app
        .call(
            Method::DELETE,
            &format!("{films_uri}/{ARRIVAL}"),
            Some(&ada),
            None,
        )
        .await;
    assert_eq!(removed.0, StatusCode::NO_CONTENT, "{}", removed.1);
    let deleted = app
        .call(
            Method::DELETE,
            &format!("/api/lists/{list}"),
            Some(&ada),
            None,
        )
        .await;
    assert_eq!(deleted.0, StatusCode::NO_CONTENT, "{}", deleted.1);
    assert_error(
        &app.get(&format!("/api/lists/{list}"), None).await,
        StatusCode::NOT_FOUND,
        "not_found",
    );
    assert_error(
        &app.get("/api/lists/not-a-uuid", None).await,
        StatusCode::NOT_FOUND,
        "not_found",
    );
    let blocked = app
        .call(
            Method::POST,
            "/api/lists",
            Some(&ada),
            Some(json!({"title": "free films at http://site.example"})),
        )
        .await;
    assert_error(&blocked, StatusCode::UNPROCESSABLE_ENTITY, "validation");
}

/// Sends `body` as raw bytes; returns the status, the headers and the body bytes.
async fn raw(
    app: &TestApp,
    method: Method,
    uri: &str,
    bearer: Option<&str>,
    body: Vec<u8>,
) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(token) = bearer {
        request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let request = request
        // The server judges the type by the bytes, so a wrong `Content-Type` changes nothing.
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .body(Body::from(body))
        .unwrap();
    let response = app.app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, headers, bytes.to_vec())
}

fn json_error(answer: &(StatusCode, axum::http::HeaderMap, Vec<u8>)) -> (StatusCode, Value) {
    (answer.0, serde_json::from_slice(&answer.2).unwrap())
}

/// FR-07.4 over HTTP: upload, the lobby's version, the served image with its safety headers,
/// refusals with the design's texts, removal.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_profile_photo_is_uploaded_served_and_removed(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, token) = app.user("ada").await;
    let token = Some(token.as_str());

    let upload = profile::photo_samples::png(300, 300, "home address");
    let saved = raw(&app, Method::PUT, "/api/profiles/me/photo", token, upload).await;
    assert_eq!(saved.0, StatusCode::OK);
    let saved: Value = serde_json::from_slice(&saved.2).unwrap();
    let version = saved["photo_version"].as_str().unwrap().to_owned();

    let (status, lobby) = app.get("/api/profiles/ada", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(lobby["photo_version"], version.as_str());

    // A guest gets it too (public profile), with headers that keep it an image.
    let (status, headers, image) = raw(
        &app,
        Method::GET,
        &format!("/api/profiles/ada/photo?v={version}"),
        None,
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers[header::CONTENT_TYPE], "image/png");
    assert_eq!(headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    // Checked again on every view (block, privacy, suspension); the version is in the URL.
    assert_eq!(headers[header::CACHE_CONTROL], "private, no-cache");
    assert_eq!(headers[header::ETAG], format!("\"{version}\"").as_str());
    assert!(
        headers[header::CONTENT_SECURITY_POLICY]
            .to_str()
            .unwrap()
            .contains("sandbox")
    );
    assert!(image.starts_with(b"\x89PNG"));
    assert!(!image.windows(12).any(|w| w == b"home address"));

    let removed = app
        .call(Method::DELETE, "/api/profiles/me/photo", token, None)
        .await;
    assert_eq!(removed.0, StatusCode::NO_CONTENT);
    let (_, lobby) = app.get("/api/profiles/ada", None).await;
    assert_eq!(lobby["photo_version"], Value::Null);
    assert_error(
        &app.get("/api/profiles/ada/photo", None).await,
        StatusCode::NOT_FOUND,
        "not_found",
    );
}

/// `GET /photo` with an `If-None-Match` header.
async fn photo_if_none_match(
    app: &TestApp,
    uri: &str,
    etag: &str,
) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    let request = Request::builder()
        .uri(uri)
        .header(header::IF_NONE_MATCH, etag)
        .body(Body::empty())
        .unwrap();
    let response = app.app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (status, headers, bytes.to_vec())
}

/// SEC-PROF-06: a browser keeps the photo but asks again on every view. An unchanged photo
/// answers `304` only after the privacy check, so a viewer whose access ended gets `404`, not
/// the cached image. The `v` query only changes the URL: a wrong one serves the current photo.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_cached_photo_is_checked_again_on_every_view(db: PgPool) {
    let app = TestApp::new(db).await;
    let (ada, token) = app.user("ada").await;
    let upload = profile::photo_samples::png(50, 50, "x");
    let saved = raw(
        &app,
        Method::PUT,
        "/api/profiles/me/photo",
        Some(&token),
        upload,
    )
    .await;
    let saved: Value = serde_json::from_slice(&saved.2).unwrap();
    let version = saved["photo_version"].as_str().unwrap().to_owned();
    let uri = format!("/api/profiles/ada/photo?v={version}");
    let etag = format!("\"{version}\"");

    let (status, headers, body) = photo_if_none_match(&app, &uri, &etag).await;
    assert_eq!(status, StatusCode::NOT_MODIFIED);
    assert_eq!(headers[header::ETAG], etag.as_str());
    assert_eq!(headers[header::CACHE_CONTROL], "private, no-cache");
    assert!(body.is_empty());

    // Another version's tag (the photo was replaced) gets the image again.
    let (status, _, body) = photo_if_none_match(&app, &uri, "\"old\"").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.starts_with(b"\x89PNG"));

    // The query parameter is only a cache key: a made-up one still serves the current photo.
    let (status, headers, _) = raw(
        &app,
        Method::GET,
        "/api/profiles/ada/photo?v=%3Cscript%3E",
        None,
        Vec::new(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers[header::ETAG], etag.as_str());

    identity::testing::suspend(&app.db, ada).await;
    let hidden = photo_if_none_match(&app, &uri, &etag).await;
    assert_error(&json_error(&hidden), StatusCode::NOT_FOUND, "not_found");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_wrong_or_too_large_photo_is_refused_with_the_reason(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, token) = app.user("ada").await;
    let token = Some(token.as_str());

    let gif = raw(
        &app,
        Method::PUT,
        "/api/profiles/me/photo",
        token,
        b"GIF89a\x01\x00\x01\x00".to_vec(),
    )
    .await;
    let gif = json_error(&gif);
    assert_error(&gif, StatusCode::UNPROCESSABLE_ENTITY, "validation");
    assert_eq!(gif.1["error"]["message"], "Use a JPEG, PNG or WebP image.");

    // Over the body limit: the usual error body, not the framework's plain text.
    let mut huge = profile::photo_samples::png(10, 10, "x");
    huge.resize(profile::PHOTO_MAX_BYTES + 1, 0);
    let huge = json_error(&raw(&app, Method::PUT, "/api/profiles/me/photo", token, huge).await);
    assert_error(&huge, StatusCode::UNPROCESSABLE_ENTITY, "validation");
    assert_eq!(
        huge.1["error"]["message"],
        "This photo is over 5 MB. Choose a smaller one."
    );

    let (_, lobby) = app.get("/api/profiles/ada", None).await;
    assert_eq!(lobby["photo_version"], Value::Null);
}

/// A photo body that records whether the server read it (SR-13): the flag is set only when the
/// body is polled.
fn probe_body(bytes: Vec<u8>) -> (Body, Arc<AtomicBool>) {
    let polled = Arc::new(AtomicBool::new(false));
    let flag = polled.clone();
    let stream = futures::stream::once(async move {
        flag.store(true, Ordering::SeqCst);
        Ok::<_, Infallible>(axum::body::Bytes::from(bytes))
    });
    (Body::from_stream(stream), polled)
}

/// `PUT /api/profiles/me/photo` with `body`, optionally declaring a `Content-Length`.
async fn upload_body(
    app: &TestApp,
    token: &str,
    body: Body,
    declared_length: Option<usize>,
) -> (StatusCode, Value) {
    let mut request = Request::put("/api/profiles/me/photo")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/octet-stream");
    if let Some(length) = declared_length {
        request = request.header(header::CONTENT_LENGTH, length);
    }
    let response = app
        .app
        .clone()
        .oneshot(request.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// SR-13 (SEC-PROF-01, SEC-PROF-06): a user over the photo limit is refused before the body is
/// read, so the limit bounds buffered memory, not only stored photos.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn an_upload_over_the_photo_limit_is_refused_before_its_body_is_read(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, token) = app.user("ada").await;
    let photo = profile::photo_samples::png(10, 10, "x");
    for _ in 0..10 {
        let saved = raw(
            &app,
            Method::PUT,
            "/api/profiles/me/photo",
            Some(&token),
            photo.clone(),
        )
        .await;
        assert_eq!(saved.0, StatusCode::OK);
    }

    let (body, polled) = probe_body(photo);
    let refused = upload_body(&app, &token, body, None).await;
    assert_error(&refused, StatusCode::TOO_MANY_REQUESTS, "rate_limited");
    assert!(!polled.load(Ordering::SeqCst), "the body was read");
}

/// SR-13 (SEC-PROF-01): the write limit is counted before the photo's body is read.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn an_upload_over_the_write_limit_is_refused_before_its_body_is_read(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, token) = app.user("ada").await;
    let uri = format!("/api/watchlist/{DUNE}");
    for _ in 0..60 {
        let answer = app.call(Method::PUT, &uri, Some(&token), None).await;
        assert_eq!(answer.0, StatusCode::NO_CONTENT, "{}", answer.1);
    }

    let (body, polled) = probe_body(profile::photo_samples::png(10, 10, "x"));
    let refused = upload_body(&app, &token, body, None).await;
    assert_error(&refused, StatusCode::TOO_MANY_REQUESTS, "rate_limited");
    assert!(!polled.load(Ordering::SeqCst), "the body was read");
}

/// SR-13: under the limits a streamed body (no `Content-Length`) is read and saved; this also
/// shows that the probe body above notices a read.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_streamed_upload_under_the_limits_is_read_and_saved(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, token) = app.user("ada").await;

    let (body, polled) = probe_body(profile::photo_samples::png(10, 10, "x"));
    let (status, saved) = upload_body(&app, &token, body, None).await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert!(saved["photo_version"].is_string());
    assert!(polled.load(Ordering::SeqCst));
}

/// SR-13: the 5 MB cap holds for a body sent without `Content-Length`, and one that declares
/// more than 5 MB is refused before it is read; both with the usual reason.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn an_upload_over_5_mb_is_refused_streamed_or_declared(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, token) = app.user("ada").await;

    let mut huge = profile::photo_samples::png(10, 10, "x");
    huge.resize(profile::PHOTO_MAX_BYTES + 1, 0);
    let (body, _) = probe_body(huge);
    let streamed = upload_body(&app, &token, body, None).await;
    assert_error(&streamed, StatusCode::UNPROCESSABLE_ENTITY, "validation");
    assert_eq!(
        streamed.1["error"]["message"],
        "This photo is over 5 MB. Choose a smaller one."
    );

    let (body, polled) = probe_body(profile::photo_samples::png(10, 10, "x"));
    let declared = upload_body(&app, &token, body, Some(profile::PHOTO_MAX_BYTES + 1)).await;
    assert_error(&declared, StatusCode::UNPROCESSABLE_ENTITY, "validation");
    assert_eq!(
        declared.1["error"]["message"],
        "This photo is over 5 MB. Choose a smaller one."
    );
    assert!(!polled.load(Ordering::SeqCst), "the body was read");

    let (_, lobby) = app.get("/api/profiles/ada", None).await;
    assert_eq!(lobby["photo_version"], Value::Null);
}

/// FR-07.3 over HTTP: the display name and bio are saved trimmed and shown in the lobby to any
/// visitor; the limits of 50 and 300 characters and moderation's filter refuse a change with
/// the reason and keep the previous texts; a hidden profile hides them (FR-07.8).
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_display_name_and_bio_are_set_checked_and_shown_in_the_lobby(db: PgPool) {
    let app = TestApp::new(db).await;
    let (ada_id, ada) = app.user("ada").await;
    let (_, bob) = app.user("bob").await;
    let uri = "/api/profiles/me/about";

    let (_, lobby) = app.get("/api/profiles/ada", None).await;
    assert_eq!(lobby["display_name"], Value::Null);
    assert_eq!(lobby["bio"], Value::Null);

    let name_50 = "ğ".repeat(50);
    let bio_300 = "ş".repeat(300);
    let saved = app
        .call(
            Method::PUT,
            uri,
            Some(&ada),
            Some(json!({"display_name": format!("  {name_50} "), "bio": bio_300})),
        )
        .await;
    assert_eq!(saved.0, StatusCode::OK, "{}", saved.1);
    assert_eq!(saved.1, json!({"display_name": name_50, "bio": bio_300}));

    for body in [
        json!({"display_name": "ğ".repeat(51), "bio": "Fine."}),
        json!({"display_name": "Ada", "bio": "ş".repeat(301)}),
        json!({"display_name": "Ada", "bio": "watch it free at http://site.example"}),
        json!({"display_name": "Ada http://site.example"}),
    ] {
        let refused = app.call(Method::PUT, uri, Some(&ada), Some(body)).await;
        assert_error(&refused, StatusCode::UNPROCESSABLE_ENTITY, "validation");
        assert!(
            refused.1["error"]["message"]
                .as_str()
                .is_some_and(|m| !m.is_empty())
        );
    }
    for viewer in [None, Some(bob.as_str())] {
        let (status, lobby) = app.get("/api/profiles/ada", viewer).await;
        assert_eq!(status, StatusCode::OK, "{lobby}");
        assert_eq!(
            lobby["display_name"],
            name_50.as_str(),
            "the old texts stay"
        );
        assert_eq!(lobby["bio"], bio_300.as_str());
    }

    // A blank or missing bio removes it.
    let cleared = app
        .call(
            Method::PUT,
            uri,
            Some(&ada),
            Some(json!({"display_name": "Ada", "bio": " "})),
        )
        .await;
    assert_eq!(cleared.1, json!({"display_name": "Ada", "bio": null}));
    let (_, lobby) = app.get("/api/profiles/ada", Some(&bob)).await;
    assert_eq!(lobby["display_name"], "Ada");
    assert_eq!(lobby["bio"], Value::Null);

    testing::suspend(&app.db, ada_id).await;
    for viewer in [None, Some(bob.as_str())] {
        assert_error(
            &app.get("/api/profiles/ada", viewer).await,
            StatusCode::NOT_FOUND,
            "not_found",
        );
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn setting_the_display_name_needs_a_login(db: PgPool) {
    let app = TestApp::new(db).await;
    let answer = app
        .call(
            Method::PUT,
            "/api/profiles/me/about",
            None,
            Some(json!({"display_name": "Ada"})),
        )
        .await;
    assert_error(&answer, StatusCode::UNAUTHORIZED, "unauthorized");
}

/// SEC-PROF-01 also counts name and bio changes.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn display_name_changes_count_against_the_write_limit(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, ada) = app.user("ada").await;
    let body = json!({"display_name": "Ada"});
    for _ in 0..60 {
        let answer = app
            .call(
                Method::PUT,
                "/api/profiles/me/about",
                Some(&ada),
                Some(body.clone()),
            )
            .await;
        assert_eq!(answer.0, StatusCode::OK, "{}", answer.1);
    }
    let limited = app
        .call(
            Method::PUT,
            "/api/profiles/me/about",
            Some(&ada),
            Some(body),
        )
        .await;
    assert_error(&limited, StatusCode::TOO_MANY_REQUESTS, "rate_limited");
}

/// FR-03.4 over HTTP: the lobby says whether the owner is a verified account, to anyone, also
/// without a login; the tick follows approval and revocation.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_lobby_says_whether_the_owner_is_verified(db: PgPool) {
    let app = TestApp::new(db).await;
    let (ada, _) = app.user("ada").await;
    let (root, _) = app.user("verifier").await;
    testing::set_role(&app.db, root, kernel::Role::Admin).await;
    let admin = kernel::Actor {
        id: root,
        role: kernel::Role::Admin,
        session: kernel::SessionId(uuid::Uuid::now_v7()),
    };

    let (status, lobby) = app.get("/api/profiles/ada", None).await;
    assert_eq!(status, StatusCode::OK, "{lobby}");
    assert_eq!(lobby["verified"], false);

    let applicant = kernel::Actor {
        id: ada,
        role: kernel::Role::User,
        session: kernel::SessionId(uuid::Uuid::now_v7()),
    };
    let application = app
        .state
        .verification
        .apply(
            &applicant,
            identity::ApplicationForm {
                account_type: identity::AccountType::FilmClub,
                description: "Kadraj Film Club, weekly screenings since 2019.".into(),
                link: "https://kadraj.org".into(),
            },
        )
        .await
        .unwrap();
    app.state
        .verification
        .approve(&admin, application.id)
        .await
        .unwrap();

    let (_, lobby) = app.get("/api/profiles/ada", None).await;
    assert_eq!(lobby["verified"], true);

    app.state
        .verification
        .revoke(
            &admin,
            ada,
            "The club website no longer links to this account.",
        )
        .await
        .unwrap();
    let (_, lobby) = app.get("/api/profiles/ada", None).await;
    assert_eq!(lobby["verified"], false);
}

/// FR-02.6, FR-02.8 over HTTP: the lobby names its owner's user id, so a visitor can block or
/// report them from the cinema's ⋯ menu (W-PROFILE-01.profile-menu), which address users by id.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_lobby_names_the_owners_user_id(db: PgPool) {
    let app = TestApp::new(db).await;
    let (ada, _) = app.user("ada").await;
    let (_, bob) = app.user("bob").await;

    for viewer in [None, Some(bob.as_str())] {
        let (status, lobby) = app.get("/api/profiles/ADA", viewer).await;
        assert_eq!(status, StatusCode::OK, "{lobby}");
        assert_eq!(lobby["id"], ada.0.to_string(), "{lobby}");
    }
}

/// BG-PROF-05: the watchlist takes `sort` and `unreleased`; a bad value is `422`.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn watchlist_takes_sort_and_unreleased(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, token) = app.user("ada").await;
    let soon = catalog::today_in_istanbul() + time::Duration::days(30);
    sqlx::query("UPDATE catalog.films SET release_date = $2 WHERE id = $1")
        .bind(DUNE)
        .bind(soon)
        .execute(&app.db)
        .await
        .unwrap();
    sqlx::query("UPDATE catalog.films SET release_date = NULL WHERE id = $1")
        .bind(ARRIVAL)
        .execute(&app.db)
        .await
        .unwrap();
    for film in [DUNE, ARRIVAL] {
        let (status, body) = app
            .call(
                Method::PUT,
                &format!("/api/watchlist/{film}"),
                Some(&token),
                None,
            )
            .await;
        assert!(status.is_success(), "{body}");
    }

    let (status, page) = app
        .get("/api/profiles/ada/watchlist?unreleased=true", None)
        .await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert_eq!(page["total"], 1);
    assert_eq!(page["films"][0]["id"], DUNE);
    assert_eq!(page["films"][0]["release_date"], soon.to_string());
    assert_eq!(page["films"][0]["turkish_date"], false);

    let (status, page) = app
        .get("/api/profiles/ada/watchlist?sort=release&page=1", None)
        .await;
    assert_eq!(status, StatusCode::OK, "{page}");
    let order: Vec<&Value> = page["films"]
        .as_array()
        .unwrap()
        .iter()
        .map(|film| &film["id"])
        .collect();
    assert_eq!(order, vec![&json!(DUNE), &json!(ARRIVAL)]);

    for query in ["sort=rating", "unreleased=maybe"] {
        assert_error(
            &app.get(&format!("/api/profiles/ada/watchlist?{query}"), None)
                .await,
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation",
        );
    }
}

/// BG-PROF-01: the lobby answers which sections the caller may open and the counts line, with
/// `null` for a hidden section's count.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn lobby_answers_sections_and_counts(db: PgPool) {
    let app = TestApp::new(db).await;
    let (ada, token) = app.user("ada").await;
    let (status, body) = app
        .call(
            Method::POST,
            "/api/diary",
            Some(&token),
            Some(json!({"film_id": DUNE, "watched_on": "2026-11-01"})),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    testing::set_privacy(
        &app.db,
        ada,
        identity::Scope::Diary,
        identity::PrivacyLevel::Private,
    )
    .await;

    let (status, body) = app.get("/api/profiles/ada", None).await;

    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body["sections"],
        json!({"diary": false, "reviews": true, "lists": true, "watchlist": true, "stats": true})
    );
    assert_eq!(body["film_count"], Value::Null);
    assert_eq!(body["review_count"], json!(0));
    assert_eq!(body["list_count"], json!(0));
    assert_eq!(body["account_type"], Value::Null);

    let (_, own) = app.get("/api/profiles/ada", Some(&token)).await;
    assert_eq!(own["sections"]["diary"], json!(true));
    assert_eq!(own["film_count"], json!(1));
}

/// BG-PROF-06: `null`, a missing field or a blank text means no display name.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn about_accepts_a_null_display_name(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, ada) = app.user("ada").await;
    let uri = "/api/profiles/me/about";

    for body in [
        json!({"display_name": null, "bio": "Night films."}),
        json!({"bio": "Night films."}),
        json!({"display_name": "  ", "bio": "Night films."}),
    ] {
        let (status, saved) = app.call(Method::PUT, uri, Some(&ada), Some(body)).await;
        assert_eq!(status, StatusCode::OK, "{saved}");
        assert_eq!(saved, json!({"display_name": null, "bio": "Night films."}));
    }
    let (_, lobby) = app.get("/api/profiles/ada", None).await;
    assert_eq!(lobby["display_name"], Value::Null);
    assert_eq!(lobby["bio"], "Night films.");

    let (status, cleared) = app
        .call(Method::PUT, uri, Some(&ada), Some(json!({})))
        .await;
    assert_eq!(status, StatusCode::OK, "{cleared}");
    assert_eq!(cleared, json!({"display_name": null, "bio": null}));
}

/// BG-PROF-09: 1–100 positive ids; anything else is `422`. Within the bound the answer has one
/// item per distinct id, in order.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn film_states_refuse_more_than_100_ids(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, token) = app.user("ada").await;
    let (status, body) = app
        .call(
            Method::PUT,
            &format!("/api/ratings/{DUNE}"),
            Some(&token),
            Some(json!({"stars": 4.5})),
        )
        .await;
    assert!(status.is_success(), "{body}");

    let too_many = (1..=101)
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
        .join(",");
    for ids in [too_many.as_str(), "", "12,abc", "0", "-5"] {
        let answer = app
            .get(&format!("/api/profiles/me/films?ids={ids}"), Some(&token))
            .await;
        assert_error(&answer, StatusCode::UNPROCESSABLE_ENTITY, "validation");
    }
    assert_error(
        &app.get("/api/profiles/me/films", Some(&token)).await,
        StatusCode::UNPROCESSABLE_ENTITY,
        "validation",
    );

    let (status, body) = app
        .get(
            &format!("/api/profiles/me/films?ids={ARRIVAL},{DUNE},{ARRIVAL}"),
            Some(&token),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body,
        json!({"films": [
            {"film_id": ARRIVAL, "rating": null, "on_watchlist": false, "viewings": 0, "watched": false},
            {"film_id": DUNE, "rating": 4.5, "on_watchlist": false, "viewings": 0, "watched": true},
        ]})
    );
}

/// BG-PROF-15: `GET /api/diary/{id}` names the owner and gives the entry with its film card;
/// a hidden diary answers `404` like an unknown id.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn entry_view_answers_owner_and_entry(db: PgPool) {
    let app = TestApp::new(db).await;
    let (ada, token) = app.user("ada").await;
    let (status, logged) = app
        .call(
            Method::POST,
            "/api/diary",
            Some(&token),
            Some(json!({"film_id": DUNE, "watched_on": "2026-11-01", "rating": 4})),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{logged}");
    let id = logged["id"].as_str().unwrap().to_owned();

    let (status, body) = app.get(&format!("/api/diary/{id}"), None).await;

    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["owner_id"], ada.0.to_string());
    assert_eq!(body["username"], "ada");
    assert_eq!(body["entry"]["id"], id.as_str());
    assert_eq!(body["entry"]["watched_on"], "2026-11-01");
    assert_eq!(body["entry"]["film"]["title"], "Dune");

    testing::set_privacy(
        &app.db,
        ada,
        identity::Scope::Diary,
        identity::PrivacyLevel::Private,
    )
    .await;
    assert_error(
        &app.get(&format!("/api/diary/{id}"), None).await,
        StatusCode::NOT_FOUND,
        "not_found",
    );
    assert_error(
        &app.get(&format!("/api/diary/{}", uuid::Uuid::now_v7()), None)
            .await,
        StatusCode::NOT_FOUND,
        "not_found",
    );
    let (status, _) = app.get(&format!("/api/diary/{id}"), Some(&token)).await;
    assert_eq!(status, StatusCode::OK);
}

/// BG-PROF-18: each review on the film page names its author's display name (as the lobby
/// shows it) and blue tick.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn film_reviews_carry_the_display_name_and_tick(db: PgPool) {
    let app = TestApp::new(db).await;
    let (ada, token) = app.user("ada").await;
    let (status, body) = app
        .call(
            Method::PUT,
            "/api/profiles/me/about",
            Some(&token),
            Some(json!({"display_name": "Ada L.", "bio": null})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, logged) = app
        .call(
            Method::POST,
            "/api/diary",
            Some(&token),
            Some(json!({"film_id": DUNE, "watched_on": "2026-11-01"})),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{logged}");
    let entry = logged["id"].as_str().unwrap().to_owned();
    let (status, body) = app
        .call(
            Method::PUT,
            &format!("/api/diary/{entry}/review"),
            Some(&token),
            Some(json!({"text": "Sand everywhere.", "spoiler": false})),
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");

    let (status, film) = app.get(&format!("/api/films/{DUNE}/reviews"), None).await;

    assert_eq!(status, StatusCode::OK, "{film}");
    let review = &film["reviews"][0];
    assert_eq!(review["author_id"], ada.0.to_string());
    assert_eq!(review["display_name"], "Ada L.");
    assert_eq!(review["verified"], false);
}

/// BG-PROF-14: Undo brings a deleted entry back once, with the same id; a second restore and
/// another user's restore are `404`.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_deleted_entry_can_be_restored_once(db: PgPool) {
    let app = TestApp::new(db).await;
    let (_, token) = app.user("ada").await;
    let (_, bob) = app.user("bob").await;
    let (status, logged) = app
        .call(
            Method::POST,
            "/api/diary",
            Some(&token),
            Some(json!({"film_id": DUNE, "watched_on": "2026-11-01"})),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{logged}");
    let entry = logged["id"].as_str().unwrap().to_owned();
    let (status, _) = app
        .call(
            Method::DELETE,
            &format!("/api/diary/{entry}"),
            Some(&token),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let restore = format!("/api/diary/{entry}/restore");
    assert_error(
        &app.call(Method::POST, &restore, Some(&bob), None).await,
        StatusCode::NOT_FOUND,
        "not_found",
    );
    let (status, body) = app.call(Method::POST, &restore, Some(&token), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    assert_error(
        &app.call(Method::POST, &restore, Some(&token), None).await,
        StatusCode::NOT_FOUND,
        "not_found",
    );
    let (status, view) = app.get(&format!("/api/diary/{entry}"), None).await;
    assert_eq!(status, StatusCode::OK, "{view}");
    assert_eq!(view["entry"]["id"], entry.as_str());
}
