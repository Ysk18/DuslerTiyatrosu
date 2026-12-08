//! Helpers of the cross-feature integration tests (`integration_*.rs`, WBS-17.3; plan
//! `docs/testing/integration-tests.md`). Requests go through the whole app as a client sends
//! them; setup only registers accounts and inserts catalogue rows.
#![allow(dead_code, reason = "each test file uses a different subset")]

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

pub const PASSWORD: &str = "correct horse battery staple";

/// An answer: the status and the JSON body (`Null` when empty).
pub type Answer = (StatusCode, Value);

pub struct TestApp {
    pub app: Router,
    pub state: AppState,
    pub mailer: Arc<MemoryMailer>,
    pub db: PgPool,
    /// Each login comes from its own address, so the per-address login limit never trips.
    next_ip: AtomicU8,
}

/// A logged-in account.
pub struct User {
    pub id: UserId,
    pub name: String,
    pub token: String,
}

impl User {
    pub fn bearer(&self) -> Option<&str> {
        Some(&self.token)
    }
}

impl TestApp {
    pub fn new(db: PgPool) -> Self {
        let mailer = Arc::new(MemoryMailer::default());
        let state = AppState::new(db.clone(), testing::test_config(), mailer.clone());
        Self::from_state(state, mailer, db)
    }

    /// The app with Google sign-in on for the returned test keys (sign in with
    /// [`TestApp::google_sign_in`], sign tokens with `identity::testing::google_token`).
    pub fn with_google(db: PgPool) -> (Self, GoogleTestKeys) {
        let keys = GoogleTestKeys::new();
        let mailer = Arc::new(MemoryMailer::default());
        let mut state = AppState::new(db.clone(), testing::google_test_config(), mailer.clone());
        state.identity = state
            .identity
            .clone()
            .with_google_keys(Arc::new(keys.clone()));
        (Self::from_state(state, mailer, db), keys)
    }

    fn from_state(state: AppState, mailer: Arc<MemoryMailer>, db: PgPool) -> Self {
        Self {
            app: api::app(state.clone()),
            state,
            mailer,
            db,
            next_ip: AtomicU8::new(1),
        }
    }

    /// Inserts catalogue films (id, title), as the TMDB import would.
    pub async fn films(&self, films: &[(i64, &str)]) {
        for &(id, title) in films {
            sqlx::query(
                "INSERT INTO catalog.films (id, title, original_title, release_date)
                 VALUES ($1, $2, $2, DATE '2020-01-01')",
            )
            .bind(id)
            .bind(title)
            .execute(&self.db)
            .await
            .unwrap();
        }
    }

    /// Registers, verifies and logs in `name` with the role `User`.
    pub async fn user(&self, name: &str) -> User {
        self.user_with_role(name, Role::User).await
    }

    /// Registers, verifies and logs in `name` with `role`.
    pub async fn user_with_role(&self, name: &str, role: Role) -> User {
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
        let token = self.log_in(&email).await;
        User {
            id,
            name: name.to_owned(),
            token,
        }
    }

    /// A new access token for the account with `email`.
    pub async fn log_in(&self, email: &str) -> String {
        let ip = self.next_ip.fetch_add(1, Ordering::Relaxed);
        self.state
            .identity
            .login(LoginInput {
                email: email.to_owned(),
                password: PASSWORD.into(),
                user_agent: None,
                ip: IpAddr::from([10, 0, 0, ip]),
            })
            .await
            .unwrap()
            .access_token
    }

    pub async fn call(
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
        let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, body)
    }

    pub async fn get(&self, uri: &str, bearer: Option<&str>) -> Answer {
        self.call(Method::GET, uri, bearer, None).await
    }

    pub async fn put(&self, uri: &str, bearer: Option<&str>, body: Option<Value>) -> Answer {
        self.call(Method::PUT, uri, bearer, body).await
    }

    pub async fn post(&self, uri: &str, bearer: Option<&str>, body: Value) -> Answer {
        self.call(Method::POST, uri, bearer, Some(body)).await
    }

    pub async fn patch(&self, uri: &str, bearer: Option<&str>, body: Value) -> Answer {
        self.call(Method::PATCH, uri, bearer, Some(body)).await
    }

    pub async fn delete(&self, uri: &str, bearer: Option<&str>) -> Answer {
        self.call(Method::DELETE, uri, bearer, None).await
    }

    /// Sends raw bytes (a photo upload).
    pub async fn put_bytes(&self, uri: &str, bearer: Option<&str>, bytes: Vec<u8>) -> StatusCode {
        let mut request =
            Request::put(uri).header(header::CONTENT_TYPE, "application/octet-stream");
        if let Some(token) = bearer {
            request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        let response = self
            .app
            .clone()
            .oneshot(request.body(Body::from(bytes)).unwrap())
            .await
            .unwrap();
        response.status()
    }

    // Flow steps, each one request of the contract.

    /// `POST /api/auth/google` with a fresh token of `subject` (an app from
    /// [`TestApp::with_google`]); the answer's body.
    pub async fn google_sign_in(&self, keys: &GoogleTestKeys, subject: &str, email: &str) -> Value {
        let answer = self
            .post(
                "/api/auth/google",
                None,
                json!({ "id_token": google_token(keys, subject, email) }),
            )
            .await;
        expect(&answer, StatusCode::OK);
        answer.1
    }

    /// `PUT /api/ratings/{film}`.
    pub async fn rate(&self, user: &User, film: i64, stars: f32) {
        let answer = self
            .put(
                &format!("/api/ratings/{film}"),
                user.bearer(),
                Some(json!({ "stars": stars })),
            )
            .await;
        expect(&answer, StatusCode::NO_CONTENT);
    }

    /// `POST /api/diary`; returns the entry id.
    pub async fn log_film(&self, user: &User, film: i64, rating: Option<f32>) -> String {
        let answer = self
            .post(
                "/api/diary",
                user.bearer(),
                json!({ "film_id": film, "watched_on": "2026-11-20", "rating": rating }),
            )
            .await;
        expect(&answer, StatusCode::CREATED);
        answer.1["id"].as_str().unwrap().to_owned()
    }

    /// Logs `film` and reviews it; returns the review id as the film page shows it.
    pub async fn review(&self, user: &User, film: i64, text: &str) -> String {
        let entry = self.log_film(user, film, Some(4.0)).await;
        let answer = self
            .put(
                &format!("/api/diary/{entry}/review"),
                user.bearer(),
                Some(json!({ "text": text, "spoiler": false })),
            )
            .await;
        expect(&answer, StatusCode::NO_CONTENT);
        let page = self
            .get(&format!("/api/films/{film}/reviews"), user.bearer())
            .await;
        expect(&page, StatusCode::OK);
        page.1["reviews"]
            .as_array()
            .unwrap()
            .iter()
            .find(|review| review["username"] == user.name.as_str())
            .expect("the author sees their own review")["id"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    /// `POST /api/lists` with `films`; returns the list id.
    pub async fn list(&self, user: &User, title: &str, films: &[i64]) -> String {
        let created = self
            .post("/api/lists", user.bearer(), json!({ "title": title }))
            .await;
        expect(&created, StatusCode::CREATED);
        let list = created.1["id"].as_str().unwrap().to_owned();
        for film in films {
            let added = self
                .post(
                    &format!("/api/lists/{list}/films"),
                    user.bearer(),
                    json!({ "film_id": film }),
                )
                .await;
            expect(&added, StatusCode::NO_CONTENT);
        }
        list
    }

    /// `PUT /api/users/me/blocks/{other}`.
    pub async fn block(&self, user: &User, other: &User) {
        let answer = self
            .put(
                &format!("/api/users/me/blocks/{}", other.id),
                user.bearer(),
                None,
            )
            .await;
        expect(&answer, StatusCode::NO_CONTENT);
    }

    /// `DELETE /api/users/me/blocks/{other}`.
    pub async fn unblock(&self, user: &User, other: &User) {
        let answer = self
            .delete(&format!("/api/users/me/blocks/{}", other.id), user.bearer())
            .await;
        expect(&answer, StatusCode::NO_CONTENT);
    }

    /// The usernames whose reviews `viewer` sees on the film page.
    pub async fn reviewers(&self, film: i64, viewer: Option<&str>) -> Vec<String> {
        let page = self
            .get(&format!("/api/films/{film}/reviews"), viewer)
            .await;
        expect(&page, StatusCode::OK);
        page.1["reviews"]
            .as_array()
            .unwrap()
            .iter()
            .map(|review| review["username"].as_str().unwrap().to_owned())
            .collect()
    }
}

/// Asserts the status, showing the body when it differs.
pub fn expect(answer: &Answer, status: StatusCode) {
    assert_eq!(answer.0, status, "{}", answer.1);
}

/// Asserts the status and the contract's error code.
pub fn expect_error(answer: &Answer, status: StatusCode, code: &str) {
    assert_eq!(answer.0, status, "{}", answer.1);
    assert_eq!(answer.1["error"]["code"], code, "{}", answer.1);
}

/// Every `uuid` column of the area schemas that still holds `user`, as `schema.table.column`
/// (account deletion, ADR 0020, SEC-ID-04).
pub async fn columns_holding(db: &PgPool, user: UserId) -> Vec<String> {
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

/// The film ids of a JSON array of ids or of film cards (`{"id": …, "title": …}`).
pub fn ids(value: &Value) -> Vec<i64> {
    value
        .as_array()
        .unwrap_or_else(|| panic!("not an array: {value}"))
        .iter()
        .map(|film| {
            film.as_i64()
                .or_else(|| film["id"].as_i64())
                .unwrap_or_else(|| panic!("not a film id or card: {film}"))
        })
        .collect()
}
