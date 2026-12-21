//! The admin flow across areas (WBS-17.3; plan `docs/testing/integration-tests.md` of #162,
//! "Flows still to land", #148 row): a suspension given over `POST /api/admin/users/{id}/suspension`
//! has every F5 effect (the user's requests and socket, their cinema, review and rating), and
//! lifting it restores them; a role change over `PUT /api/admin/users/{id}/role` moves the staff
//! tools (the queue, reports of hidden content) and nothing else (staff browse like anyone,
//! FR-02.4).
//!
//! Self-contained: the helpers of #162 (`tests/common/mod.rs`) are not on this branch. Once
//! both are on `develop`, the quality owner may move these steps onto `common`.

use std::{
    net::{IpAddr, SocketAddr},
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
    },
    time::Duration,
};

use api::AppState;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use futures::StreamExt;
use http_body_util::BodyExt;
use identity::{LoginInput, mail::MemoryMailer, testing};
use kernel::{Role, UserId};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::{net::TcpListener, time::timeout};
use tokio_tungstenite::{connect_async, tungstenite::Message};
use tower::ServiceExt;

const PASSWORD: &str = "correct horse battery staple";
const DUNE: i64 = 438_631;
const WAIT: Duration = Duration::from_secs(5);

type Answer = (StatusCode, Value);

struct User {
    id: UserId,
    name: String,
    token: String,
}

impl User {
    fn bearer(&self) -> Option<&str> {
        Some(&self.token)
    }
}

/// The whole app on the test database, called in process; [`Self::serve`] also runs it on a
/// local port for `/ws`.
struct TestApp {
    app: Router,
    state: AppState,
    mailer: Arc<MemoryMailer>,
    /// Each login comes from its own address, so the per-address login limit never trips.
    next_ip: AtomicU8,
}

impl TestApp {
    async fn new(db: PgPool) -> Self {
        sqlx::query(
            "INSERT INTO catalog.films (id, title, original_title, release_date)
             VALUES ($1, 'Dune', 'Dune', DATE '2020-01-01')",
        )
        .bind(DUNE)
        .execute(&db)
        .await
        .unwrap();
        let mailer = Arc::new(MemoryMailer::default());
        let state = AppState::new(db, testing::test_config(), mailer.clone());
        Self {
            app: api::app(state.clone()),
            state,
            mailer,
            next_ip: AtomicU8::new(1),
        }
    }

    /// Serves the same state on a free local port, with the hub's event handler, as `main.rs`
    /// does; returns its address.
    async fn serve(&self) -> SocketAddr {
        api::jobs::close_ended_connections(&self.state);
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let app = api::app(self.state.clone());
        tokio::spawn(async move {
            axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await
            .unwrap();
        });
        address
    }

    /// Registers, verifies and logs in `name` with `role`.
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
            testing::set_role(&self.state.db, id, role).await;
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
        User {
            id,
            name: name.to_owned(),
            token,
        }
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

    /// Logs Dune with four stars and reviews it; returns the review id.
    async fn review(&self, user: &User, text: &str) -> String {
        let entry = self
            .call(
                Method::POST,
                "/api/diary",
                user.bearer(),
                Some(json!({"film_id": DUNE, "watched_on": "2026-11-20", "rating": 4.0})),
            )
            .await;
        expect(&entry, StatusCode::CREATED);
        let entry = entry.1["id"].as_str().unwrap();
        let reviewed = self
            .call(
                Method::PUT,
                &format!("/api/diary/{entry}/review"),
                user.bearer(),
                Some(json!({"text": text, "spoiler": false})),
            )
            .await;
        expect(&reviewed, StatusCode::NO_CONTENT);
        let page = self
            .get(&format!("/api/films/{DUNE}/reviews"), user.bearer())
            .await;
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

    /// A list with Dune; returns its id.
    async fn list(&self, user: &User) -> String {
        let created = self
            .call(
                Method::POST,
                "/api/lists",
                user.bearer(),
                Some(json!({"title": "Desert films"})),
            )
            .await;
        expect(&created, StatusCode::CREATED);
        let list = created.1["id"].as_str().unwrap().to_owned();
        let added = self
            .call(
                Method::POST,
                &format!("/api/lists/{list}/films"),
                user.bearer(),
                Some(json!({"film_id": DUNE})),
            )
            .await;
        expect(&added, StatusCode::NO_CONTENT);
        list
    }

    /// The film page of Dune as `viewer` sees it.
    async fn dune(&self, viewer: Option<&str>) -> Value {
        let page = self
            .get(&format!("/api/films/{DUNE}/reviews"), viewer)
            .await;
        expect(&page, StatusCode::OK);
        page.1
    }

    async fn report(&self, reporter: &User, kind: &str, id: &str) -> Answer {
        self.call(
            Method::POST,
            "/api/reports",
            reporter.bearer(),
            Some(json!({"target": {"kind": kind, "id": id}, "reason": "spam"})),
        )
        .await
    }

    async fn set_role(&self, admin: &User, user: &User, role: &str) {
        let answer = self
            .call(
                Method::PUT,
                &format!("/api/admin/users/{}/role", user.id.0),
                admin.bearer(),
                Some(json!({"role": role, "password": PASSWORD})),
            )
            .await;
        expect(&answer, StatusCode::NO_CONTENT);
    }
}

fn expect(answer: &Answer, status: StatusCode) {
    assert_eq!(answer.0, status, "{}", answer.1);
}

fn expect_error(answer: &Answer, status: StatusCode, code: &str) {
    assert_eq!(answer.0, status, "{}", answer.1);
    assert_eq!(answer.1["error"]["code"], code, "{}", answer.1);
}

fn reviewers(page: &Value) -> Vec<&str> {
    page["reviews"]
        .as_array()
        .unwrap()
        .iter()
        .map(|review| review["username"].as_str().unwrap())
        .collect()
}

/// Every route that shows `name`'s cinema (the photo route is left out: no photo here).
fn cinema_routes(name: &str, list: &str) -> Vec<String> {
    vec![
        format!("/api/profiles/{name}"),
        format!("/api/profiles/{name}/diary"),
        format!("/api/profiles/{name}/watchlist"),
        format!("/api/profiles/{name}/shelves"),
        format!("/api/profiles/{name}/lists"),
        format!("/api/profiles/{name}/stats?year=2026"),
        format!("/api/lists/{list}"),
    ]
}

async fn expect_all(app: &TestApp, routes: &[String], viewer: &User, status: StatusCode) {
    for uri in routes {
        let answer = app.get(uri, viewer.bearer()).await;
        assert_eq!(answer.0, status, "{} GET {uri}: {}", viewer.name, answer.1);
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_suspension_over_http_hides_the_user_everywhere_until_lifted(db: PgPool) {
    let app = TestApp::new(db).await;
    let boss = app.user("boss", Role::Admin).await;
    let ada = app.user("ada", Role::User).await;
    let bob = app.user("bob", Role::User).await;
    app.review(&ada, "Quiet and huge.").await;
    let list = app.list(&ada).await;
    let rated = app
        .call(
            Method::PUT,
            &format!("/api/ratings/{DUNE}"),
            bob.bearer(),
            Some(json!({"stars": 2.0})),
        )
        .await;
    expect(&rated, StatusCode::NO_CONTENT);
    let routes = cinema_routes("ada", &list);
    expect_all(&app, &routes, &bob, StatusCode::OK).await;

    // Ada is online: a socket opened with a ticket, as the clients do.
    let address = app.serve().await;
    let ticket = app
        .call(Method::POST, "/api/auth/ws-ticket", ada.bearer(), None)
        .await;
    expect(&ticket, StatusCode::OK);
    let (mut socket, _) = connect_async(format!(
        "ws://{address}/ws?ticket={}",
        ticket.1["ticket"].as_str().unwrap()
    ))
    .await
    .expect("the handshake succeeds");

    let suspension = format!("/api/admin/users/{}/suspension", ada.id.0);
    let suspended = app
        .call(
            Method::POST,
            &suspension,
            boss.bearer(),
            Some(json!({"reason": "Spam.", "ends_at": null})),
        )
        .await;
    expect(&suspended, StatusCode::NO_CONTENT);

    // Her socket closes with 4003 (SEC-05) and her next request is refused.
    let code = timeout(WAIT, async {
        loop {
            match socket.next().await {
                Some(Ok(Message::Close(frame))) => break frame.map(|frame| u16::from(frame.code)),
                Some(Ok(_)) => continue,
                Some(Err(_)) | None => break None,
            }
        }
    })
    .await
    .expect("the socket closes in time");
    assert_eq!(code, Some(4003));
    let me = app.get("/api/auth/me", ada.bearer()).await;
    expect_error(&me, StatusCode::FORBIDDEN, "account_suspended");

    // Her cinema is not found; her review and rating leave the film page (FR-02.10, FR-08.7).
    expect_all(&app, &routes, &bob, StatusCode::NOT_FOUND).await;
    let page = app.dune(bob.bearer()).await;
    assert!(reviewers(&page).is_empty(), "{page}");
    assert_eq!(page["rating_count"], 1, "{page}");
    assert_eq!(page["average_rating"], 2.0, "{page}");

    let lifted = app
        .call(
            Method::DELETE,
            &suspension,
            boss.bearer(),
            Some(json!({"reason": "Appeal accepted"})),
        )
        .await;
    expect(&lifted, StatusCode::NO_CONTENT);

    // Back with the same token (no new login), and everything shows again.
    let me = app.get("/api/auth/me", ada.bearer()).await;
    expect(&me, StatusCode::OK);
    expect_all(&app, &routes, &bob, StatusCode::OK).await;
    let page = app.dune(bob.bearer()).await;
    assert_eq!(reviewers(&page), ["ada"], "{page}");
    assert_eq!(page["rating_count"], 2, "{page}");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_role_change_over_http_moves_the_staff_tools_and_nothing_else(db: PgPool) {
    let app = TestApp::new(db).await;
    let boss = app.user("boss", Role::Admin).await;
    let ada = app.user("ada", Role::User).await;
    let carl = app.user("carl", Role::User).await;
    let review = app.review(&ada, "Quiet and huge.").await;
    let list = app.list(&ada).await;
    let private = app
        .call(
            Method::PATCH,
            "/api/users/me/privacy",
            ada.bearer(),
            Some(json!({"reviews": "private", "lists": "private"})),
        )
        .await;
    expect(&private, StatusCode::OK);

    // As a user, Carl has no queue and cannot report what he cannot see.
    let queue = app.get("/api/moderation/queue", carl.bearer()).await;
    expect_error(&queue, StatusCode::FORBIDDEN, "forbidden");
    let refused = app.report(&carl, "review", &review).await;
    expect_error(&refused, StatusCode::NOT_FOUND, "not_found");

    app.set_role(&boss, &carl, "moderator").await;

    // From his next request, with the same token: the queue and reports of hidden content
    // (the tools, spec §25), whose text reaches the queue.
    let reported = app.report(&carl, "review", &review).await;
    expect(&reported, StatusCode::NO_CONTENT);
    let queue = app
        .get("/api/moderation/queue?kind=review", carl.bearer())
        .await;
    expect(&queue, StatusCode::OK);
    let items = queue.1["items"].as_array().unwrap();
    assert_eq!(items.len(), 1, "{items:?}");
    assert_eq!(items[0]["text"], "Quiet and huge.", "{items:?}");
    // Browsing the site he follows the same rules as before (FR-02.4).
    let hidden = app.get(&format!("/api/lists/{list}"), carl.bearer()).await;
    expect_error(&hidden, StatusCode::NOT_FOUND, "not_found");
    assert!(reviewers(&app.dune(carl.bearer()).await).is_empty());

    app.set_role(&boss, &carl, "user").await;

    // The tools are gone again from his next request.
    let queue = app.get("/api/moderation/queue", carl.bearer()).await;
    expect_error(&queue, StatusCode::FORBIDDEN, "forbidden");
    let refused = app.report(&carl, "list", &list).await;
    expect_error(&refused, StatusCode::NOT_FOUND, "not_found");

    // A suspended user cannot be given a staff role; a Moderator cannot be suspended.
    app.set_role(&boss, &carl, "moderator").await;
    for (user, status) in [
        (&carl, StatusCode::FORBIDDEN),
        (&ada, StatusCode::NO_CONTENT),
    ] {
        let answer = app
            .call(
                Method::POST,
                &format!("/api/admin/users/{}/suspension", user.id.0),
                boss.bearer(),
                Some(json!({"reason": "Spam.", "ends_at": null})),
            )
            .await;
        expect(&answer, status);
    }
    let promoted = app
        .call(
            Method::PUT,
            &format!("/api/admin/users/{}/role", ada.id.0),
            boss.bearer(),
            Some(json!({"role": "moderator", "password": PASSWORD})),
        )
        .await;
    expect_error(&promoted, StatusCode::CONFLICT, "conflict");
}
