//! Film twin and match routes over HTTP (T-09, spec 2026-11-25): names and ticks in the
//! answers, hidden users are `404` and never listed, a request names an existing user, and new
//! requests are limited. Every route answers `401` without a token (`protected_routes.rs`).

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
use kernel::{ActorResolverHandle, DomainEvent, EventBus, FilmId, UserId};
use recommender::{Ratings, RecommenderService};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

const PASSWORD: &str = "correct horse battery staple";

/// Likes films 1–6 and dislikes 7–12 (`likes_first = true`), or the other way round; `nudge`
/// keeps two users of the same taste from being identical.
fn taste(likes_first: bool, nudge: f32) -> Ratings {
    (1..=12)
        .map(|film| {
            let liked = (film <= 6) == likes_first;
            let stars = if liked { 5.0 - nudge } else { 1.0 + nudge };
            (FilmId(film), stars)
        })
        .collect()
}

struct TestApp {
    /// The whole API: logins, blocks and privacy settings.
    api: Router,
    /// The recommender routes over a service with the test ratings.
    matches: Router,
    /// The shared event bus, to check what was announced.
    events: EventBus,
    /// The database, for fixtures no route can make (an approved blue tick).
    db: PgPool,
    users: HashMap<&'static str, UserId>,
    tokens: HashMap<&'static str, String>,
}

impl TestApp {
    /// ada and deniz like the same films; cem has the opposite taste; eve is close to ada.
    /// `rated` users get their ratings; everyone else has none.
    async fn new(db: PgPool, rated: &[(&'static str, Ratings)], others: &[&'static str]) -> Self {
        let mailer = Arc::new(MemoryMailer::default());
        let state = AppState::new(db.clone(), testing::test_config(), mailer.clone());
        let api = api::app(state.clone());

        let mut users = HashMap::new();
        let mut ratings = HashMap::new();
        let names = rated
            .iter()
            .map(|(name, _)| *name)
            .chain(others.iter().copied());
        for name in names {
            let id = testing::register_and_verify(
                &state.identity,
                &mailer,
                &format!("{name}@solaris.test"),
                name,
                PASSWORD,
            )
            .await;
            users.insert(name, id);
        }
        for (name, given) in rated {
            ratings.insert(users[name], given.clone());
        }

        let service = RecommenderService::new(db.clone(), state.events.clone(), Arc::new(ratings))
            .with_people(state.identity.clone(), state.verification.clone())
            .with_display_names(state.profile.clone())
            .with_film_summaries(state.catalog.clone());
        service.recompute_twins().await.unwrap();
        let matches = Router::new()
            .nest("/api", recommender::router(service.clone()))
            .layer(Extension(ActorResolverHandle(Arc::new(
                state.identity.clone(),
            ))));

        let mut app = Self {
            api,
            matches,
            events: state.events.clone(),
            db,
            users,
            tokens: HashMap::new(),
        };
        let all: Vec<&'static str> = app.users.keys().copied().collect();
        for name in all {
            let token = app.log_in(name).await;
            app.tokens.insert(name, token);
        }
        app
    }

    async fn log_in(&self, name: &str) -> String {
        let login = Request::post("/api/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({"email": format!("{name}@solaris.test"), "password": PASSWORD}).to_string(),
            ))
            .unwrap();
        let (status, body) = send(&self.api, login).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        body["access_token"].as_str().unwrap().to_owned()
    }

    fn id(&self, name: &str) -> String {
        self.users[name].0.to_string()
    }

    /// A recommender route as `who`.
    async fn call(
        &self,
        method: &str,
        uri: &str,
        who: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        self.send_as(&self.matches, method, uri, who, body).await
    }

    /// A route of the whole API (blocks, privacy) as `who`.
    async fn api_call(
        &self,
        method: &str,
        uri: &str,
        who: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        self.send_as(&self.api, method, uri, who, body).await
    }

    async fn send_as(
        &self,
        router: &Router,
        method: &str,
        uri: &str,
        who: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut request = Request::builder().method(method).uri(uri).header(
            header::AUTHORIZATION,
            format!("Bearer {}", self.tokens[who]),
        );
        let body = match body {
            Some(json) => {
                request = request.header(header::CONTENT_TYPE, "application/json");
                Body::from(json.to_string())
            }
            None => Body::empty(),
        };
        send(router, request.body(body).unwrap()).await
    }

    /// `who` blocks `other` through identity (FR-02.6).
    async fn block(&self, who: &str, other: &str) {
        let uri = format!("/api/users/me/blocks/{}", self.id(other));
        let (status, body) = self.api_call("PUT", &uri, who, None).await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    }

    /// `who` lifts their block of `other`.
    async fn unblock(&self, who: &str, other: &str) {
        let uri = format!("/api/users/me/blocks/{}", self.id(other));
        let (status, body) = self.api_call("DELETE", &uri, who, None).await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    }

    /// Changes `who`'s privacy settings through identity (FR-02.3, FR-02.12).
    async fn set_privacy(&self, who: &str, change: Value) {
        let (status, body) = self
            .api_call("PATCH", "/api/users/me/privacy", who, Some(change))
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }

    fn usernames(entries: &Value) -> Vec<String> {
        entries
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| entry["user"]["username"].as_str().unwrap().to_owned())
            .collect()
    }

    async fn get(&self, uri: &str, who: &str) -> (StatusCode, Value) {
        self.call("GET", uri, who, None).await
    }

    async fn ask(&self, who: &str, target: &str) -> (StatusCode, Value) {
        let body = json!({ "user_id": target });
        self.call("POST", "/api/matches/requests", who, Some(body))
            .await
    }

    /// `who` uploads a profile photo (FR-07.4); returns its version.
    async fn set_photo(&self, who: &str) -> Value {
        let upload = Request::put("/api/profiles/me/photo")
            .header(
                header::AUTHORIZATION,
                format!("Bearer {}", self.tokens[who]),
            )
            .body(Body::from(profile::photo_samples::png(10, 10, "x")))
            .unwrap();
        let (status, saved) = send(&self.api, upload).await;
        assert_eq!(status, StatusCode::OK, "{saved}");
        saved["photo_version"].clone()
    }

    /// `who` names their cinema through profile (FR-07.3).
    async fn name_cinema(&self, who: &str, display_name: &str) {
        let body = json!({ "display_name": display_name });
        let (status, answer) = self
            .api_call("PUT", "/api/profiles/me/about", who, Some(body))
            .await;
        assert!(status.is_success(), "{status} {answer}");
    }

    /// `who` holds the blue tick as `account_type` (an approved application, as an Admin's
    /// approval stores it).
    async fn tick(&self, who: &str, account_type: &str) {
        sqlx::query(
            "INSERT INTO identity.verification_requests
                 (id, user_id, account_type, description, link, status, decided_at, decided_by_name)
             VALUES ($1, $2, $3, 'A film club with weekly screenings.', 'https://example.org',
                     'approved', now(), 'admin')",
        )
        .bind(Uuid::now_v7())
        .bind(self.users[who].0)
        .bind(account_type)
        .execute(&self.db)
        .await
        .unwrap();
    }

    /// `who`'s relation to `other` (`GET /api/matches/relation/{id}`).
    async fn relation(&self, who: &str, other: &str) -> (StatusCode, Value) {
        let uri = format!("/api/matches/relation/{}", self.id(other));
        self.get(&uri, who).await
    }

    fn twin_names(list: &Value) -> Vec<String> {
        list["twins"]
            .as_array()
            .unwrap()
            .iter()
            .map(|twin| twin["user"]["username"].as_str().unwrap().to_owned())
            .collect()
    }
}

async fn send(app: &Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap()
    };
    (status, body)
}

fn club() -> Vec<(&'static str, Ratings)> {
    vec![
        ("ada", taste(true, 0.0)),
        ("deniz", taste(true, 0.5)),
        ("cem", taste(false, 0.0)),
    ]
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_user_with_few_ratings_is_told_how_many_more_to_rate(db: PgPool) {
    let mut rated = club();
    rated.push((
        "eve",
        (1..=4).map(|film| (FilmId(film), 4.0)).collect::<Ratings>(),
    ));
    let app = TestApp::new(db, &rated, &[]).await;

    let (status, body) = app.get("/api/matches/twins", "eve").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "too_few_ratings");
    assert_eq!(body["ratings_needed"], 6);
    assert_eq!(body["twins"], json!([]));
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_twin_list_shows_names_ticks_and_whole_percents(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;

    let (status, body) = app.get("/api/matches/twins", "ada").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "ready");
    // cem's opposite taste is no twin (choice 66).
    assert_eq!(TestApp::twin_names(&body), ["deniz"]);
    let twin = &body["twins"][0];
    assert_eq!(twin["user"]["id"], app.id("deniz"));
    assert_eq!(twin["user"]["verified"], false);
    assert_eq!(twin["relation"], "none");
    let percent = twin["match_percent"].as_u64().unwrap();
    assert!((1..=100).contains(&percent), "{percent}");
    // Films 1–6, both rated 4.5 or more: six shared favorites (no catalog rows, so no cards).
    assert_eq!(twin["shared_favorites_count"], 6);
    assert_eq!(twin["shared_favorites"], json!([]));
    // No e-mail address or score of anyone else in the answer.
    assert!(!body.to_string().contains("@solaris.test"));
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_suspended_twin_is_not_listed_and_their_detail_is_not_found(db: PgPool) {
    let mut rated = club();
    rated.push(("eve", taste(true, 0.25)));
    let app = TestApp::new(db.clone(), &rated, &[]).await;
    let (_, before) = app.get("/api/matches/twins", "ada").await;
    assert!(TestApp::twin_names(&before).contains(&"eve".to_owned()));

    testing::suspend(&db, app.users["eve"]).await;

    let (_, after) = app.get("/api/matches/twins", "ada").await;
    assert_eq!(TestApp::twin_names(&after), ["deniz"]);
    let (status, _) = app
        .get(&format!("/api/matches/twins/{}", app.id("eve")), "ada")
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = app.ask("ada", &app.id("eve")).await;
    assert_eq!(
        status,
        StatusCode::NOT_FOUND,
        "no request to a suspended user"
    );
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_detail_is_only_for_users_on_the_list(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;

    let (status, body) = app
        .get(&format!("/api/matches/twins/{}", app.id("deniz")), "ada")
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["user"]["username"], "deniz");
    assert_eq!(body["films_hidden"], false);
    assert_eq!(body["relation"], "none");

    // cem exists but is not ada's twin: his ratings stay private.
    for uri in [
        format!("/api/matches/twins/{}", app.id("cem")),
        format!("/api/matches/twins/{}", Uuid::now_v7()),
        "/api/matches/twins/not-a-uuid".to_owned(),
    ] {
        let (status, body) = app.get(&uri, "ada").await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(body["error"]["code"], "not_found", "{uri}");
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_request_to_an_unknown_user_is_not_found_and_not_stored(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;

    let (status, body) = app.ask("ada", &Uuid::now_v7().to_string()).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    let (_, requests) = app.get("/api/matches/requests", "ada").await;
    assert_eq!(requests["sent"], json!([]));

    let (status, body) = app.ask("ada", &app.id("ada")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_request_approved_makes_a_match_both_see(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;

    let (status, body) = app.ask("ada", &app.id("deniz")).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["outcome"], "requested");
    let (status, _) = app.ask("ada", &app.id("deniz")).await;
    assert_eq!(status, StatusCode::CONFLICT, "already sent");

    let (_, ada_side) = app.get("/api/matches/requests", "ada").await;
    assert_eq!(ada_side["sent"][0]["user"]["username"], "deniz");
    assert_eq!(ada_side["received"], json!([]));
    let (_, list) = app.get("/api/matches/twins", "ada").await;
    assert_eq!(list["twins"][0]["relation"], "request_sent");

    let (_, deniz_side) = app.get("/api/matches/requests", "deniz").await;
    assert_eq!(deniz_side["received"][0]["user"]["username"], "ada");
    assert!(deniz_side["received"][0]["sent_at"].is_string());

    let uri = format!("/api/matches/requests/{}/approve", app.id("ada"));
    let (status, _) = app.call("POST", &uri, "deniz", None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (_, ada_matches) = app.get("/api/matches", "ada").await;
    assert_eq!(ada_matches["matches"][0]["user"]["username"], "deniz");
    let (_, deniz_matches) = app.get("/api/matches", "deniz").await;
    assert_eq!(deniz_matches["matches"][0]["user"]["username"], "ada");
    let (_, list) = app.get("/api/matches/twins", "ada").await;
    assert_eq!(list["twins"][0]["relation"], "matched");
    let (_, requests) = app.get("/api/matches/requests", "deniz").await;
    assert_eq!(requests["received"], json!([]));
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_declined_request_still_shows_as_sent(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;
    app.ask("cem", &app.id("ada")).await;

    let uri = format!("/api/matches/requests/{}/decline", app.id("cem"));
    let (status, _) = app.call("POST", &uri, "ada", None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, ada_side) = app.get("/api/matches/requests", "ada").await;
    assert_eq!(ada_side["received"], json!([]));
    // cem is not told: the request still shows as sent.
    let (_, cem_side) = app.get("/api/matches/requests", "cem").await;
    assert_eq!(cem_side["sent"][0]["user"]["username"], "ada");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_withdrawn_request_is_gone(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;
    app.ask("ada", &app.id("deniz")).await;

    let uri = format!("/api/matches/requests/{}", app.id("deniz"));
    let (status, _) = app.call("DELETE", &uri, "ada", None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = app.call("DELETE", &uri, "ada", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "nothing left to withdraw");
    let (_, ada_side) = app.get("/api/matches/requests", "ada").await;
    assert_eq!(ada_side["sent"], json!([]));
    let (_, deniz_side) = app.get("/api/matches/requests", "deniz").await;
    assert_eq!(deniz_side["received"], json!([]));
}

/// SEC-REC-03: withdrawing a request looks the same whether or not it was declined: it leaves
/// "Sent", and a second withdrawal is `404` (the decline is kept in `withdrawn_at`, so the
/// 30-day wait still applies).
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn withdrawing_a_declined_request_looks_like_withdrawing_a_pending_one(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;
    app.ask("cem", &app.id("ada")).await;
    let uri = format!("/api/matches/requests/{}/decline", app.id("cem"));
    app.call("POST", &uri, "ada", None).await;

    let uri = format!("/api/matches/requests/{}", app.id("ada"));
    let (status, _) = app.call("DELETE", &uri, "cem", None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, cem_side) = app.get("/api/matches/requests", "cem").await;
    assert_eq!(cem_side["sent"], json!([]));
    let (status, _) = app.call("DELETE", &uri, "cem", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn answering_a_request_that_does_not_exist_is_not_found(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;
    for action in ["approve", "decline"] {
        let uri = format!("/api/matches/requests/{}/{action}", app.id("deniz"));
        let (status, body) = app.call("POST", &uri, "ada", None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{action}: {body}");
    }
    let (_, matches) = app.get("/api/matches", "ada").await;
    assert_eq!(matches["matches"], json!([]));
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn new_match_requests_are_limited_per_day(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;
    // Every attempt counts, also one that fails: 30 to ids without an account.
    for _ in 0..30 {
        let (status, _) = app.ask("ada", &Uuid::now_v7().to_string()).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }
    let (status, body) = app.ask("ada", &app.id("deniz")).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{body}");
    assert_eq!(body["error"]["code"], "rate_limited");
    // Another user's limit is their own.
    let (status, _) = app.ask("deniz", &app.id("ada")).await;
    assert_eq!(status, StatusCode::OK);
}

/// FR-09.6: neither user of a block appears in the other's twin list, requests or matches, and
/// naming the other is `404`, in both directions, with nothing stored or announced; unblocking
/// shows what was hidden again (SEC-REC-04).
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn blocked_users_are_hidden_from_each_other(db: PgPool) {
    let mut rated = club();
    rated.push(("eve", taste(true, 0.25)));
    let app = TestApp::new(db, &rated, &[]).await;
    // ada and deniz are matched; eve's request to ada waits.
    app.ask("ada", &app.id("deniz")).await;
    let approve = format!("/api/matches/requests/{}/approve", app.id("ada"));
    let (status, _) = app.call("POST", &approve, "deniz", None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    app.ask("eve", &app.id("ada")).await;
    let (_, before) = app.get("/api/matches/twins", "ada").await;
    assert_eq!(TestApp::twin_names(&before).len(), 2, "{before}");

    // ada blocks deniz; eve blocks ada: each block hides in both directions.
    app.block("ada", "deniz").await;
    app.block("eve", "ada").await;

    let (_, ada_twins) = app.get("/api/matches/twins", "ada").await;
    assert_eq!(TestApp::twin_names(&ada_twins), Vec::<String>::new());
    for (viewer, other) in [("deniz", "ada"), ("eve", "ada")] {
        let (_, twins) = app.get("/api/matches/twins", viewer).await;
        assert!(
            !TestApp::twin_names(&twins).contains(&other.to_owned()),
            "{viewer} sees {other}: {twins}"
        );
    }
    for who in ["ada", "deniz"] {
        let (_, matches) = app.get("/api/matches", who).await;
        assert_eq!(matches["matches"], json!([]), "{who}");
    }
    let (_, ada_requests) = app.get("/api/matches/requests", "ada").await;
    assert_eq!(
        TestApp::usernames(&ada_requests["received"]),
        Vec::<String>::new()
    );
    let (_, eve_requests) = app.get("/api/matches/requests", "eve").await;
    assert_eq!(
        TestApp::usernames(&eve_requests["sent"]),
        Vec::<String>::new()
    );

    let mut events = app.events.subscribe();
    for (who, other) in [
        ("ada", "deniz"),
        ("deniz", "ada"),
        ("ada", "eve"),
        ("eve", "ada"),
    ] {
        let detail = format!("/api/matches/twins/{}", app.id(other));
        let (status, _) = app.get(&detail, who).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{who} → {other} detail");
        let (status, body) = app.ask(who, &app.id(other)).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{who} → {other} request");
        assert_eq!(body["error"]["code"], "not_found");
    }
    // A request to or from a blocked user is announced to nobody (SEC-REC-05).
    while let Ok(event) = events.try_recv() {
        assert!(
            !matches!(event, DomainEvent::MatchRequested { .. }),
            "announced: {event:?}"
        );
    }
    // eve's waiting request cannot be answered by ada either.
    let approve_eve = format!("/api/matches/requests/{}/approve", app.id("eve"));
    let (status, _) = app.call("POST", &approve_eve, "ada", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // The block hid the rows, it did not delete them (question 9): unblocking shows the match
    // and eve's request again (identity spec §25). The requests refused with `404` above were
    // never stored, so they do not appear.
    app.unblock("ada", "deniz").await;
    app.unblock("eve", "ada").await;
    for (who, other) in [("ada", "deniz"), ("deniz", "ada")] {
        let (_, matches) = app.get("/api/matches", who).await;
        assert_eq!(TestApp::usernames(&matches["matches"]), [other], "{who}");
    }
    let (_, ada_requests) = app.get("/api/matches/requests", "ada").await;
    assert_eq!(TestApp::usernames(&ada_requests["received"]), ["eve"]);
    assert_eq!(
        TestApp::usernames(&ada_requests["sent"]),
        Vec::<String>::new()
    );
    let (_, deniz_requests) = app.get("/api/matches/requests", "deniz").await;
    assert_eq!(
        TestApp::usernames(&deniz_requests["sent"]),
        Vec::<String>::new()
    );
    let (_, eve_requests) = app.get("/api/matches/requests", "eve").await;
    assert_eq!(TestApp::usernames(&eve_requests["sent"]), ["ada"]);
}

/// FR-02.12: a user who turned off "Use my ratings for film twins" is in nobody else's list
/// but still gets their own.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn an_opted_out_user_is_in_nobody_elses_list(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;

    app.set_privacy("deniz", json!({"use_ratings_for_twins": false}))
        .await;

    let (_, ada_twins) = app.get("/api/matches/twins", "ada").await;
    assert_eq!(TestApp::twin_names(&ada_twins), Vec::<String>::new());
    let detail = format!("/api/matches/twins/{}", app.id("deniz"));
    let (status, _) = app.get(&detail, "ada").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (_, deniz_twins) = app.get("/api/matches/twins", "deniz").await;
    assert_eq!(TestApp::twin_names(&deniz_twins), ["ada"]);

    // Turned on again, deniz is back at once: the setting is read on every list.
    app.set_privacy("deniz", json!({"use_ratings_for_twins": true}))
        .await;
    let (_, ada_twins) = app.get("/api/matches/twins", "ada").await;
    assert_eq!(TestApp::twin_names(&ada_twins), ["deniz"]);
}

/// FR-09.6 (decision of 2026-11-29): an opt-out stops discovery only. A request or match the
/// two users already have stays in both users' lists, and the request can still be approved;
/// a new request to the opted-out user is `404`. The rule itself is unit-tested in
/// `recommender::domain::visibility`.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn an_opt_out_keeps_existing_requests_and_matches(db: PgPool) {
    let mut rated = club();
    rated.push(("eve", taste(true, 0.25)));
    let app = TestApp::new(db, &rated, &[]).await;
    app.ask("ada", &app.id("deniz")).await;
    let approve_ada = format!("/api/matches/requests/{}/approve", app.id("ada"));
    let (status, _) = app.call("POST", &approve_ada, "deniz", None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    app.ask("cem", &app.id("deniz")).await;

    app.set_privacy("deniz", json!({"use_ratings_for_twins": false}))
        .await;

    for (who, other) in [("ada", "deniz"), ("deniz", "ada")] {
        let (_, matches) = app.get("/api/matches", who).await;
        assert_eq!(TestApp::usernames(&matches["matches"]), [other], "{who}");
    }
    let (_, deniz_requests) = app.get("/api/matches/requests", "deniz").await;
    assert_eq!(TestApp::usernames(&deniz_requests["received"]), ["cem"]);
    let approve_cem = format!("/api/matches/requests/{}/approve", app.id("cem"));
    let (status, _) = app.call("POST", &approve_cem, "deniz", None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, body) = app.ask("eve", &app.id("deniz")).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    let (_, eve_requests) = app.get("/api/matches/requests", "eve").await;
    assert_eq!(eve_requests["sent"], json!([]));
}

/// UC-09.1 step 4: the detail's films follow the twin's diary privacy level (SEC-REC-06).
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_private_diary_hides_the_detail_films(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;
    let detail = format!("/api/matches/twins/{}", app.id("deniz"));
    let (_, before) = app.get(&detail, "ada").await;
    assert_eq!(before["films_hidden"], false, "{before}");

    app.set_privacy("deniz", json!({"diary": "private"})).await;

    let (status, body) = app.get(&detail, "ada").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["films_hidden"], true);
    assert_eq!(body["shared_favorites"], json!([]));
    assert_eq!(body["loved_unseen"], json!([]));
    // The twin stays listed: only the films are hidden.
    let (_, twins) = app.get("/api/matches/twins", "ada").await;
    assert_eq!(TestApp::twin_names(&twins), ["deniz"]);
}

/// F8 (regression plan, #162): the blue tick crosses identity → recommender. An admin's approval
/// puts it on the twin in every twin answer at once, and a revocation takes it off again
/// (FR-03.4, FR-03.5); the applicant can then apply again.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn an_approved_tick_shows_on_the_twin_and_a_revocation_removes_it(db: PgPool) {
    let mut app = TestApp::new(db.clone(), &club(), &["tara"]).await;
    sqlx::query("UPDATE identity.users SET role = 'admin' WHERE id = $1")
        .bind(app.users["tara"].0)
        .execute(&db)
        .await
        .unwrap();
    let token = app.log_in("tara").await;
    app.tokens.insert("tara", token);
    let deniz = app.id("deniz");
    let ticked = |body: &Value| body["twins"][0]["user"]["verified"].clone();

    let form = json!({
        "account_type": "critic",
        "description": "I review new releases and festival films every week.",
        "link": "https://example.org/deniz",
    });
    let (status, applied) = app
        .api_call(
            "POST",
            "/api/verification/applications",
            "deniz",
            Some(form),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{applied}");
    // Pending is not verified.
    let (_, twins) = app.get("/api/matches/twins", "ada").await;
    assert_eq!(ticked(&twins), false);

    let approve = format!(
        "/api/admin/verification/applications/{}/approve",
        applied["id"].as_str().unwrap()
    );
    let (status, body) = app.api_call("POST", &approve, "tara", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let (_, twins) = app.get("/api/matches/twins", "ada").await;
    assert_eq!(TestApp::twin_names(&twins), ["deniz"]);
    assert_eq!(ticked(&twins), true);
    let (status, detail) = app.get(&format!("/api/matches/twins/{deniz}"), "ada").await;
    assert_eq!(status, StatusCode::OK, "{detail}");
    assert_eq!(detail["user"]["verified"], true);

    let revoke = format!("/api/admin/users/{deniz}/revoke-verification");
    let (status, body) = app
        .api_call(
            "POST",
            &revoke,
            "tara",
            Some(json!({"reason": "The critic site no longer links to this account."})),
        )
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");

    let (_, twins) = app.get("/api/matches/twins", "ada").await;
    assert_eq!(ticked(&twins), false);
    let (_, detail) = app.get(&format!("/api/matches/twins/{deniz}"), "ada").await;
    assert_eq!(detail["user"]["verified"], false);
    let (status, mine) = app
        .api_call("GET", "/api/verification/me", "deniz", None)
        .await;
    assert_eq!(status, StatusCode::OK, "{mine}");
    assert_eq!(mine["application"]["status"], "revoked");
}

/// BG-SOC-02 (UI-093, UI-158, UI-100; W-TWINS-01/02, M-TWINS-01/02): every card carries the
/// display name and the blue tick's account type: twins, twin detail, requests and matches.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn cards_carry_the_display_name_and_account_type(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;
    app.name_cinema("deniz", "Deniz Aydın").await;
    app.tick("deniz", "festival").await;
    let card = |user: &Value| {
        (
            user["username"].clone(),
            user["display_name"].clone(),
            user["verified"].clone(),
            user["account_type"].clone(),
        )
    };
    let deniz = (
        json!("deniz"),
        json!("Deniz Aydın"),
        json!(true),
        json!("festival"),
    );

    let (_, twins) = app.get("/api/matches/twins", "ada").await;
    assert_eq!(card(&twins["twins"][0]["user"]), deniz, "{twins}");
    let (_, detail) = app
        .get(&format!("/api/matches/twins/{}", app.id("deniz")), "ada")
        .await;
    assert_eq!(card(&detail["user"]), deniz, "{detail}");

    app.ask("ada", &app.id("deniz")).await;
    let (_, requests) = app.get("/api/matches/requests", "ada").await;
    assert_eq!(card(&requests["sent"][0]["user"]), deniz, "{requests}");
    let (_, received) = app.get("/api/matches/requests", "deniz").await;
    // ada has neither a name nor a tick.
    assert_eq!(
        card(&received["received"][0]["user"]),
        (json!("ada"), Value::Null, json!(false), Value::Null)
    );

    let approve = format!("/api/matches/requests/{}/approve", app.id("ada"));
    app.call("POST", &approve, "deniz", None).await;
    let (_, matches) = app.get("/api/matches", "ada").await;
    assert_eq!(card(&matches["matches"][0]["user"]), deniz, "{matches}");
}

/// BG-SOC-02, SEC-PROF-13: no card shows a display name the caller may not see. A user whose
/// profile is hidden from the caller is not on any card at all (the match lists' rule,
/// `visible_owners` with `Scope::Profile`, choice 68; product owner, 2026-12-17), so neither
/// their name nor their username reaches the caller.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_private_profile_shows_no_display_name_on_cards(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;
    app.name_cinema("deniz", "Deniz Aydın").await;
    app.ask("deniz", &app.id("ada")).await;
    app.set_privacy("deniz", json!({"profile": "private"}))
        .await;

    let (_, twins) = app.get("/api/matches/twins", "ada").await;
    let (_, requests) = app.get("/api/matches/requests", "ada").await;
    for answer in [&twins, &requests] {
        let text = answer.to_string();
        assert!(!text.contains("Deniz Aydın"), "{text}");
        assert!(!text.contains("deniz"), "{text}");
    }
    let (status, _) = app
        .get(&format!("/api/matches/twins/{}", app.id("deniz")), "ada")
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// BG-SOC-02: a `matches_only` profile shows its name only to a match (identity's
/// `RelationshipLookup` is bound to the recommender in `AppState`). Strangers do not see the
/// user at all (choice 68), so the match is a fixture: the routes cannot make it.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_matches_only_profile_shows_its_name_to_a_match(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;
    app.name_cinema("deniz", "Deniz Aydın").await;
    app.set_privacy("deniz", json!({"profile": "matches_only"}))
        .await;

    let (_, twins) = app.get("/api/matches/twins", "ada").await;
    assert!(!twins.to_string().contains("deniz"), "{twins}");

    let (a, b) = {
        let (x, y) = (app.users["ada"].0, app.users["deniz"].0);
        if x < y { (x, y) } else { (y, x) }
    };
    sqlx::query("INSERT INTO recommender.matches (user_a, user_b) VALUES ($1, $2)")
        .bind(a)
        .bind(b)
        .execute(&app.db)
        .await
        .unwrap();

    let (_, twins) = app.get("/api/matches/twins", "ada").await;
    assert_eq!(
        twins["twins"][0]["user"]["display_name"], "Deniz Aydın",
        "{twins}"
    );
    let (_, matches) = app.get("/api/matches", "ada").await;
    assert_eq!(
        matches["matches"][0]["user"]["display_name"], "Deniz Aydın",
        "{matches}"
    );
}

/// #431 (FR-07.4), SEC-PROF-13: twin and request cards carry the user's photo version, `null`
/// without a photo. A user whose profile is hidden from the caller, or who is blocked, is on no
/// card at all (choice 68), so their photo does not reach the caller either.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn cards_have_the_photo_version_of_a_visible_profile(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;
    app.ask("deniz", &app.id("ada")).await;
    let cards = async || {
        let (_, twins) = app.get("/api/matches/twins", "ada").await;
        let (_, requests) = app.get("/api/matches/requests", "ada").await;
        (twins["twins"].clone(), requests["received"].clone())
    };

    let (twins, received) = cards().await;
    for list in [&twins, &received] {
        let user = list[0]["user"].as_object().unwrap();
        assert_eq!(user["username"], "deniz");
        assert_eq!(user.get("photo_version"), Some(&Value::Null), "{list}");
    }

    let version = app.set_photo("deniz").await;
    let (twins, received) = cards().await;
    for list in [&twins, &received] {
        assert_eq!(list[0]["user"]["photo_version"], version, "{list}");
    }

    let version = version.as_str().unwrap();
    app.set_privacy("deniz", json!({"profile": "private"}))
        .await;
    let (twins, received) = cards().await;
    for list in [&twins, &received] {
        assert!(!list.to_string().contains(version), "{list}");
        assert!(!list.to_string().contains("deniz"), "{list}");
    }

    app.set_privacy("deniz", json!({"profile": "public"})).await;
    app.block("deniz", "ada").await;
    let (twins, received) = cards().await;
    for list in [&twins, &received] {
        assert!(!list.to_string().contains(version), "{list}");
    }
}

/// BG-SOC-02: each twin card has its own user's name; a user without one has `null`.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn twin_list_cards_have_display_names(db: PgPool) {
    let mut rated = club();
    rated.push(("eve", taste(true, 0.25)));
    rated.push(("ece", taste(true, 0.75)));
    let app = TestApp::new(db, &rated, &[]).await;
    app.name_cinema("deniz", "Deniz Aydın").await;
    app.name_cinema("eve", "Eve's Cinema").await;

    let (_, twins) = app.get("/api/matches/twins", "ada").await;
    let names: HashMap<String, Value> = twins["twins"]
        .as_array()
        .unwrap()
        .iter()
        .map(|twin| {
            (
                twin["user"]["username"].as_str().unwrap().to_owned(),
                twin["user"]["display_name"].clone(),
            )
        })
        .collect();
    assert_eq!(
        names,
        HashMap::from([
            ("deniz".to_owned(), json!("Deniz Aydın")),
            ("eve".to_owned(), json!("Eve's Cinema")),
            ("ece".to_owned(), Value::Null),
        ]),
        "{twins}"
    );
}

/// BG-SOC-03 (UI-093; W-TWINS-01, M-TWINS-01, W-TWINS-02): the detail counts the films both
/// users rated and those they rated at most 1 star apart.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn twin_detail_counts_films_rated_by_both(db: PgPool) {
    let mut deniz = taste(true, 0.5);
    // Film 1: ada 5, deniz 3: 2 stars apart. Film 13: only deniz rated it.
    deniz.insert(FilmId(1), 3.0);
    deniz.insert(FilmId(13), 4.0);
    let rated = vec![
        ("ada", taste(true, 0.0)),
        ("deniz", deniz),
        ("cem", taste(false, 0.0)),
    ];
    let app = TestApp::new(db, &rated, &[]).await;

    let (status, detail) = app
        .get(&format!("/api/matches/twins/{}", app.id("deniz")), "ada")
        .await;
    assert_eq!(status, StatusCode::OK, "{detail}");
    assert_eq!(detail["both_rated"], 12, "{detail}");
    assert_eq!(detail["agreed"], 11, "{detail}");
}

/// BG-SOC-03, SEC-REC-06: the counts are diary data; a diary hidden from the caller hides them.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn twin_detail_hides_the_counts_when_the_diary_is_hidden(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;
    app.set_privacy("deniz", json!({"diary": "private"})).await;

    let (status, detail) = app
        .get(&format!("/api/matches/twins/{}", app.id("deniz")), "ada")
        .await;
    assert_eq!(status, StatusCode::OK, "{detail}");
    assert_eq!(detail["films_hidden"], true);
    assert_eq!(detail["both_rated"], Value::Null, "{detail}");
    assert_eq!(detail["agreed"], Value::Null, "{detail}");
}

/// BG-SOC-04 (UI-093; W-TWINS-02, M-TWINS-02): request and match rows carry the pair's percent,
/// the same as on the twin card; a pair without shared taste has none.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn requests_and_matches_carry_the_pair_percent(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;
    let (_, twins) = app.get("/api/matches/twins", "ada").await;
    let percent = twins["twins"][0]["match_percent"].clone();
    assert!(
        percent.as_u64().is_some_and(|p| (1..=100).contains(&p)),
        "{twins}"
    );

    app.ask("ada", &app.id("deniz")).await;
    app.ask("cem", &app.id("ada")).await;
    let (_, ada_side) = app.get("/api/matches/requests", "ada").await;
    assert_eq!(ada_side["sent"][0]["match_percent"], percent, "{ada_side}");
    // cem's opposite taste is no twin: no percent.
    assert_eq!(ada_side["received"][0]["user"]["username"], "cem");
    assert_eq!(ada_side["received"][0]["match_percent"], Value::Null);
    let (_, deniz_side) = app.get("/api/matches/requests", "deniz").await;
    assert_eq!(deniz_side["received"][0]["match_percent"], percent);

    let approve = format!("/api/matches/requests/{}/approve", app.id("ada"));
    app.call("POST", &approve, "deniz", None).await;
    for who in ["ada", "deniz"] {
        let (_, matches) = app.get("/api/matches", who).await;
        assert_eq!(
            matches["matches"][0]["match_percent"], percent,
            "{who}: {matches}"
        );
    }
}

/// BG-SOC-04, SEC-REC-04, FR-02.12: a user who turned off "Use my ratings for film twins" shows
/// no percent to others; their own view still has it (the opt-out is one-way).
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn an_opted_out_user_has_no_percent_on_requests(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;
    app.ask("deniz", &app.id("ada")).await;
    app.set_privacy("deniz", json!({"use_ratings_for_twins": false}))
        .await;

    let (_, ada_side) = app.get("/api/matches/requests", "ada").await;
    assert_eq!(ada_side["received"][0]["user"]["username"], "deniz");
    assert_eq!(
        ada_side["received"][0]["match_percent"],
        Value::Null,
        "{ada_side}"
    );
    let (_, deniz_side) = app.get("/api/matches/requests", "deniz").await;
    assert!(
        deniz_side["sent"][0]["match_percent"].as_u64().is_some(),
        "{deniz_side}"
    );
}

/// ada asks deniz, deniz declines, then deniz asks ada. Before #341 (UI-156) that is a pending
/// request ("requested"); with #341 the one who declined asking back matches the pair at once
/// ("matched"). The BG-SOC-10 tests hold under both.
async fn decline_then_ask_back(app: &TestApp) -> String {
    app.ask("ada", &app.id("deniz")).await;
    let decline = format!("/api/matches/requests/{}/decline", app.id("ada"));
    let (status, _) = app.call("POST", &decline, "deniz", None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, back) = app.ask("deniz", &app.id("ada")).await;
    assert!(status.is_success(), "{status} {back}");
    back["outcome"].as_str().unwrap_or_default().to_owned()
}

/// BG-SOC-10 (UI-156; W-TWINS-04, M-TWINS-04), SEC-REC-03: once the pair has matched, ada's old
/// request leaves "Sent".
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_sent_request_leaves_sent_once_the_pair_matches(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;
    assert_eq!(decline_then_ask_back(&app).await, "matched");

    let (_, matches) = app.get("/api/matches", "ada").await;
    assert_eq!(
        matches["matches"][0]["user"]["username"], "deniz",
        "{matches}"
    );
    let (_, ada_side) = app.get("/api/matches/requests", "ada").await;
    assert_eq!(ada_side["sent"], json!([]), "{ada_side}");
    assert_eq!(ada_side["received"], json!([]), "{ada_side}");
}

/// BG-SOC-10, SEC-REC-03: deniz declined ada's request, then asks her himself while the decline
/// is hidden. Since #341 that matches the pair at once (choice 77), so ada never sees him under
/// both "Received" and "Sent", and neither side keeps a request.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_sent_request_leaves_sent_while_the_other_person_asks_back(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;
    assert_eq!(decline_then_ask_back(&app).await, "matched");

    let (_, ada_side) = app.get("/api/matches/requests", "ada").await;
    assert_eq!(ada_side["sent"], json!([]), "{ada_side}");
    assert_eq!(ada_side["received"], json!([]), "{ada_side}");
    let (_, deniz_side) = app.get("/api/matches/requests", "deniz").await;
    assert_eq!(deniz_side["sent"], json!([]), "{deniz_side}");
    assert_eq!(deniz_side["received"], json!([]), "{deniz_side}");
}

/// The relation route answers where the caller stands with one user (the profile's relation
/// button, #369 review): exact for anyone visible, not only for users on the bounded lists.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_relation_route_follows_a_request_to_a_match(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;
    let (status, body) = app.relation("ada", "deniz").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body, json!({ "relation": "none" }));

    app.ask("ada", &app.id("deniz")).await;
    assert_eq!(
        app.relation("ada", "deniz").await.1["relation"],
        "request_sent"
    );
    assert_eq!(
        app.relation("deniz", "ada").await.1["relation"],
        "request_received"
    );

    let uri = format!("/api/matches/requests/{}/approve", app.id("ada"));
    app.call("POST", &uri, "deniz", None).await;
    assert_eq!(app.relation("ada", "deniz").await.1["relation"], "matched");
    assert_eq!(app.relation("deniz", "ada").await.1["relation"], "matched");
}

/// cem's taste is the opposite of ada's, so he is no twin of hers and his twin detail is `404`;
/// the relation route still tells ada that he asked her.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_relation_route_answers_for_users_who_are_not_twins(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;
    app.ask("cem", &app.id("ada")).await;

    let (status, _) = app
        .get(&format!("/api/matches/twins/{}", app.id("cem")), "ada")
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "cem is no twin of ada");
    let (status, body) = app
        .get(&format!("/api/matches/relation/{}", app.id("cem")), "ada")
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["relation"], "request_received");
}

/// SEC-REC-04, FR-09.6: a blocked user (either way), a suspended user, an unknown id and a
/// malformed id are all `404`, so the route does not tell a hidden user from a missing one; the
/// caller's own id is `422`, as for a request.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_relation_route_hides_blocked_and_unknown_users(db: PgPool) {
    let app = TestApp::new(db.clone(), &club(), &[]).await;
    app.ask("ada", &app.id("deniz")).await;
    app.block("deniz", "ada").await;

    for (who, other) in [("ada", app.id("deniz")), ("deniz", app.id("ada"))] {
        let (status, _) = app
            .get(&format!("/api/matches/relation/{other}"), who)
            .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{who}");
    }
    // A suspended user's pending request does not show them (review of #374).
    app.ask("cem", &app.id("ada")).await;
    testing::suspend(&db, app.users["cem"]).await;
    let (status, _) = app.relation("ada", "cem").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "suspended");
    let unknown = Uuid::now_v7();
    for id in [unknown.to_string(), "not-a-uuid".to_owned()] {
        let (status, _) = app.get(&format!("/api/matches/relation/{id}"), "ada").await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{id}");
    }
    let (status, _) = app
        .get(&format!("/api/matches/relation/{}", app.id("ada")), "ada")
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

/// FR-02.12: an opt-out keeps existing matches (choice 68), so the relation still says matched.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_relation_route_keeps_a_match_after_an_opt_out(db: PgPool) {
    let app = TestApp::new(db, &club(), &[]).await;
    app.ask("ada", &app.id("deniz")).await;
    let uri = format!("/api/matches/requests/{}/approve", app.id("ada"));
    app.call("POST", &uri, "deniz", None).await;
    app.set_privacy("deniz", json!({"use_ratings_for_twins": false}))
        .await;

    let (status, body) = app
        .get(&format!("/api/matches/relation/{}", app.id("deniz")), "ada")
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["relation"], "matched");
}
