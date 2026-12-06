//! F3 for a Google-only account (WBS-17.3; plan `docs/testing/integration-tests.md` of #162,
//! "Flows still to land", #151 row): an account made with Google sign-in, which has no
//! password, confirms `DELETE /api/auth/account` with a fresh Google ID token of its own Google
//! account (spec §6.1, auth-google). Then the same checks as
//! `integration_account_deletion.rs` hold: no area keeps the user's id except the report of the
//! account itself (ADR 0020, SEC-ID-04); the cinema, review and rating are gone; the queue
//! keeps the name. Signing in with the same Google account afterwards makes a new, empty account.
//!
//! Self-contained: the helpers of #162 (`tests/common/mod.rs`) are not on this branch. Once
//! both are on `develop`, the quality owner may move these steps onto `common`.

use std::{
    net::IpAddr,
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
    },
};

use api::AppState;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use identity::{
    LoginInput,
    mail::MemoryMailer,
    testing::{self, GoogleTestKeys, google_token},
};
use kernel::{Role, UserId};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

const PASSWORD: &str = "correct horse battery staple";
const SUB: &str = "110169484474386276334";
const GMAIL: &str = "ece@gmail.test";
const DUNE: i64 = 438_631;
const ARRIVAL: i64 = 329_865;

type Answer = (StatusCode, Value);

struct User {
    id: UserId,
    token: String,
}

impl User {
    fn bearer(&self) -> Option<&str> {
        Some(&self.token)
    }
}

/// The whole app with Google sign-in enabled for the test keys, called in process.
struct TestApp {
    app: Router,
    state: AppState,
    keys: GoogleTestKeys,
    mailer: Arc<MemoryMailer>,
    db: PgPool,
    next_ip: AtomicU8,
}

impl TestApp {
    async fn new(db: PgPool) -> Self {
        for (id, title) in [(DUNE, "Dune"), (ARRIVAL, "Arrival")] {
            sqlx::query(
                "INSERT INTO catalog.films (id, title, original_title, release_date)
                 VALUES ($1, $2, $2, DATE '2020-01-01')",
            )
            .bind(id)
            .bind(title)
            .execute(&db)
            .await
            .unwrap();
        }
        let keys = GoogleTestKeys::new();
        let mailer = Arc::new(MemoryMailer::default());
        let mut state = AppState::new(db.clone(), testing::google_test_config(), mailer.clone());
        state.identity = state
            .identity
            .clone()
            .with_google_keys(Arc::new(keys.clone()));
        Self {
            app: api::app(state.clone()),
            state,
            keys,
            mailer,
            db,
            next_ip: AtomicU8::new(1),
        }
    }

    /// A password account, registered, verified and logged in.
    async fn user(&self, name: &str, role: Role) -> User {
        let email = format!("{name}@solaris.test");
        let id = testing::register_and_verify(
            &self.state.identity,
            &self.mailer,
            &email,
            name,
            PASSWORD,
        )
        .await;
        if role != Role::User {
            testing::set_role(&self.db, id, role).await;
        }
        let ip = self.next_ip.fetch_add(1, Ordering::Relaxed);
        let token = self
            .state
            .identity
            .login(LoginInput {
                email,
                password: PASSWORD.to_owned(),
                user_agent: None,
                ip: IpAddr::from([10, 0, 0, ip]),
            })
            .await
            .unwrap()
            .access_token;
        User { id, token }
    }

    /// `POST /api/auth/google` with a fresh token of `subject`; the answer's body.
    async fn google_sign_in(&self, subject: &str, email: &str) -> Value {
        let answer = self
            .call(
                Method::POST,
                "/api/auth/google",
                None,
                Some(json!({"id_token": google_token(&self.keys, subject, email)})),
            )
            .await;
        expect(&answer, StatusCode::OK);
        answer.1
    }

    async fn call(
        &self,
        method: Method,
        uri: &str,
        bearer: Option<&str>,
        body: Option<Value>,
    ) -> Answer {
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
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn get(&self, uri: &str, bearer: Option<&str>) -> Answer {
        self.call(Method::GET, uri, bearer, None).await
    }

    async fn send(&self, method: Method, uri: &str, user: &User, body: Value) -> Answer {
        self.call(method, uri, user.bearer(), Some(body)).await
    }
}

fn expect(answer: &Answer, status: StatusCode) {
    assert_eq!(answer.0, status, "{}", answer.1);
}

fn expect_error(answer: &Answer, status: StatusCode, code: &str) {
    assert_eq!(answer.0, status, "{}", answer.1);
    assert_eq!(answer.1["error"]["code"], code, "{}", answer.1);
}

/// Every `uuid` column of the area schemas that still holds `user`, as `schema.table.column`
/// (the same check as `integration_account_deletion.rs`).
async fn columns_holding(db: &PgPool, user: UserId) -> Vec<String> {
    let columns: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT table_schema::text, table_name::text, column_name::text
         FROM information_schema.columns
         WHERE data_type = 'uuid'
           AND table_schema NOT IN ('pg_catalog', 'information_schema', 'public')
           AND table_schema NOT LIKE 'pg\\_%'
         ORDER BY 1, 2, 3",
    )
    .fetch_all(db)
    .await
    .unwrap();
    assert!(
        columns.len() > 10,
        "the area schemas are there: {columns:?}"
    );
    let mut holding = Vec::new();
    for (schema, table, column) in columns {
        // Identifiers from the catalogue of this test database, not from a client.
        let sql = format!(r#"SELECT count(*) FROM "{schema}"."{table}" WHERE "{column}" = $1"#);
        let count: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(user.0)
            .fetch_one(db)
            .await
            .unwrap();
        if count > 0 {
            holding.push(format!("{schema}.{table}.{column}"));
        }
    }
    holding
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_deleted_google_only_account_leaves_no_data_in_any_area(db: PgPool) {
    let app = TestApp::new(db).await;
    let bob = app.user("bob", Role::User).await;
    let deniz = app.user("deniz", Role::Moderator).await;

    // Ece joins with Google only (no password) and uses her cinema.
    let signed_in = app.google_sign_in(SUB, GMAIL).await;
    assert_eq!(signed_in["created"], true, "{signed_in}");
    assert_eq!(signed_in["user"]["has_password"], false, "{signed_in}");
    let ece = User {
        id: UserId(signed_in["user"]["id"].as_str().unwrap().parse().unwrap()),
        token: signed_in["access_token"].as_str().unwrap().to_owned(),
    };
    let name = signed_in["user"]["username"].as_str().unwrap().to_owned();
    let entry = app
        .send(
            Method::POST,
            "/api/diary",
            &ece,
            json!({"film_id": DUNE, "watched_on": "2026-11-20", "rating": 4.0}),
        )
        .await;
    expect(&entry, StatusCode::CREATED);
    let entry = entry.1["id"].as_str().unwrap().to_owned();
    let reviewed = app
        .send(
            Method::PUT,
            &format!("/api/diary/{entry}/review"),
            &ece,
            json!({"text": "Quiet and huge.", "spoiler": false}),
        )
        .await;
    expect(&reviewed, StatusCode::NO_CONTENT);
    let list = app
        .send(Method::POST, "/api/lists", &ece, json!({"title": "Desert"}))
        .await;
    expect(&list, StatusCode::CREATED);
    let list = list.1["id"].as_str().unwrap().to_owned();
    for (method, uri, body) in [
        (
            Method::PUT,
            format!("/api/ratings/{ARRIVAL}"),
            json!({"stars": 5.0}),
        ),
        (
            Method::POST,
            format!("/api/lists/{list}/films"),
            json!({"film_id": DUNE}),
        ),
        (
            Method::PUT,
            "/api/profiles/me/favorites".to_owned(),
            json!({"films": [DUNE]}),
        ),
        (
            Method::PUT,
            "/api/profiles/me/about".to_owned(),
            json!({"display_name": "Ece", "bio": "Desert films."}),
        ),
    ] {
        let answer = app.send(method, &uri, &ece, body).await;
        assert!(answer.0.is_success(), "{uri}: {}", answer.1);
    }
    let rated = app
        .send(
            Method::PUT,
            &format!("/api/ratings/{DUNE}"),
            &bob,
            json!({"stars": 3.0}),
        )
        .await;
    expect(&rated, StatusCode::NO_CONTENT);
    let page = app.get(&format!("/api/films/{DUNE}/reviews"), None).await;
    let review = page.1["reviews"][0]["id"].as_str().unwrap().to_owned();
    for target in [
        json!({"kind": "review", "id": review}),
        json!({"kind": "user", "id": ece.id.0}),
    ] {
        let reported = app
            .send(
                Method::POST,
                "/api/reports",
                &bob,
                json!({"target": target, "reason": "spam"}),
            )
            .await;
        expect(&reported, StatusCode::NO_CONTENT);
    }
    let blocked = app
        .call(
            Method::PUT,
            &format!("/api/users/me/blocks/{}", bob.id.0),
            ece.bearer(),
            None,
        )
        .await;
    expect(&blocked, StatusCode::NO_CONTENT);

    // A Google token of another Google account does not confirm; nothing is deleted.
    let other = json!({"google_id_token": google_token(&app.keys, "999", "someone@gmail.test")});
    let refused = app
        .send(Method::DELETE, "/api/auth/account", &ece, other)
        .await;
    expect_error(&refused, StatusCode::UNPROCESSABLE_ENTITY, "validation");
    let lobby = app.get(&format!("/api/profiles/{name}"), None).await;
    expect(&lobby, StatusCode::OK);

    // Her own fresh Google token does.
    let confirm = json!({"google_id_token": google_token(&app.keys, SUB, GMAIL)});
    let deleted = app
        .send(Method::DELETE, "/api/auth/account", &ece, confirm)
        .await;
    expect(&deleted, StatusCode::NO_CONTENT);

    // No area keeps her id (her Google link included), except the report of her account.
    assert_eq!(
        columns_holding(&app.db, ece.id).await,
        ["moderation.queue_items.target_id"]
    );
    for uri in [
        format!("/api/profiles/{name}"),
        format!("/api/profiles/{name}/diary"),
        format!("/api/lists/{list}"),
    ] {
        let answer = app.get(&uri, bob.bearer()).await;
        expect_error(&answer, StatusCode::NOT_FOUND, "not_found");
    }
    let page = app.get(&format!("/api/films/{DUNE}/reviews"), None).await;
    assert_eq!(page.1["rating_count"], 1, "{}", page.1);
    assert_eq!(page.1["reviews"], json!([]), "{}", page.1);
    let me = app.get("/api/auth/me", ece.bearer()).await;
    expect_error(&me, StatusCode::UNAUTHORIZED, "unauthorized");
    for kind in ["review", "user"] {
        let queue = app
            .get(
                &format!("/api/moderation/queue?kind={kind}"),
                deniz.bearer(),
            )
            .await;
        expect(&queue, StatusCode::OK);
        let items = queue.1["items"].as_array().unwrap();
        assert_eq!(items.len(), 1, "{kind}: {items:?}");
        assert_eq!(items[0]["author_name"], name.as_str(), "{kind}: {items:?}");
        assert_eq!(items[0]["author_id"], Value::Null, "{kind}: {items:?}");
    }

    // The same Google account signs in again: a new, empty account, not the old one.
    let again = app.google_sign_in(SUB, GMAIL).await;
    assert_eq!(again["created"], true, "{again}");
    let new_id: Uuid = again["user"]["id"].as_str().unwrap().parse().unwrap();
    assert_ne!(new_id, ece.id.0);
    let new_name = again["user"]["username"].as_str().unwrap();
    let diary = app
        .get(&format!("/api/profiles/{new_name}/diary"), bob.bearer())
        .await;
    expect(&diary, StatusCode::OK);
    assert_eq!(diary.1["entries"], json!([]), "{}", diary.1);
}
