//! Limits for every request (authz-hardening): a per-client-IP budget for `/api` and the `/ws`
//! upgrade, a size limit for JSON bodies and a timeout. The per-route limits of the areas stay
//! on top of these.

use std::{net::SocketAddr, sync::Arc, time::Duration};

use api::{
    AppState,
    limits::{REQUEST_TIMEOUT, RequestLimitSettings, RequestLimits, UPLOAD_TIMEOUT},
};
use axum::{
    Router,
    body::{Body, Bytes},
    extract::ConnectInfo,
    http::{HeaderMap, Request, StatusCode, header},
    routing::get,
};
use http_body_util::BodyExt;
use identity::{config::parse_trusted_proxies, mail::MemoryMailer, testing};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

const PASSWORD: &str = "correct horse battery staple";

/// A small budget, so a test trips it in a few requests.
fn tight() -> RequestLimitSettings {
    RequestLimitSettings {
        per_ip_per_minute: 3,
        ..RequestLimitSettings::default()
    }
}

fn state(db: PgPool, trusted: Option<&str>, settings: RequestLimitSettings) -> AppState {
    let mut config = testing::test_config();
    config.trusted_proxies = parse_trusted_proxies(trusted).unwrap();
    let mut state = AppState::new(db, config, Arc::new(MemoryMailer::default()));
    state.request_limits = RequestLimits::new(settings);
    state
}

/// One request from the TCP peer `peer`, with extra headers.
async fn send(
    app: &Router,
    request: axum::http::request::Builder,
    peer: &str,
    body: Body,
) -> (StatusCode, HeaderMap, Value) {
    let mut request = request.body(body).unwrap();
    let peer: SocketAddr = peer.parse().unwrap();
    request.extensions_mut().insert(ConnectInfo(peer));
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, headers, json)
}

async fn health(app: &Router, peer: &str, real_ip: Option<&str>) -> (StatusCode, HeaderMap, Value) {
    let mut request = Request::get("/api/health");
    if let Some(ip) = real_ip {
        request = request.header("x-real-ip", ip);
    }
    send(app, request, peer, Body::empty()).await
}

fn assert_rate_limited(status: StatusCode, headers: &HeaderMap, body: &Value) {
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{body}");
    assert_eq!(body["error"]["code"], "rate_limited");
    let retry: u64 = headers[header::RETRY_AFTER]
        .to_str()
        .unwrap()
        .parse()
        .unwrap();
    assert!((1..=60).contains(&retry), "Retry-After {retry}");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_per_ip_limit_answers_429_with_retry_after(db: PgPool) {
    let app = api::app(state(db, None, tight()));
    for _ in 0..3 {
        let (status, _, body) = health(&app, "198.51.100.7:4000", None).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    let (status, headers, body) = health(&app, "198.51.100.7:4001", None).await;
    assert_rate_limited(status, &headers, &body);
    // Another address has its own budget.
    let (status, _, _) = health(&app, "198.51.100.8:4000", None).await;
    assert_eq!(status, StatusCode::OK);
}

/// The accepted residual of SEC-OPS-09 (SR-54, #307): the budget is taken before the login is
/// checked, so a signed-in user is refused once someone else behind the same address used it up.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_signed_in_user_behind_an_exhausted_address_gets_429(db: PgPool) {
    let mut config = testing::test_config();
    config.trusted_proxies = parse_trusted_proxies(None).unwrap();
    let mailer = Arc::new(MemoryMailer::default());
    let mut state = AppState::new(db, config, mailer.clone());
    state.request_limits = RequestLimits::new(tight());
    testing::register_and_verify(
        &state.identity,
        &mailer,
        "ada@solaris.test",
        "ada",
        PASSWORD,
    )
    .await;
    let app = api::app(state);
    let (ada, neighbour) = ("198.51.100.7:4000", "198.51.100.7:5000");
    let login = Request::post("/api/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-client", "mobile");
    let credentials = json!({"email": "ada@solaris.test", "password": PASSWORD}).to_string();
    let (status, _, tokens) = send(&app, login, ada, Body::from(credentials)).await;
    assert_eq!(status, StatusCode::OK, "{tokens}");
    let bearer = format!("Bearer {}", tokens["access_token"].as_str().unwrap());
    let me = async |peer: &str| {
        let request = Request::get("/api/auth/me").header(header::AUTHORIZATION, &bearer);
        send(&app, request, peer, Body::empty()).await
    };

    let (status, _, body) = me(ada).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // Someone else behind the address, without a login, takes the last request of the budget.
    let (status, _, _) = health(&app, neighbour, None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, headers, body) = me(ada).await;
    assert_rate_limited(status, &headers, &body);
    // The same login still works from another address.
    let (status, _, body) = me("198.51.100.8:4000").await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_spoofed_x_real_ip_from_an_untrusted_peer_gets_no_fresh_budget(db: PgPool) {
    let app = api::app(state(db, None, tight()));
    for n in 0..3 {
        let spoof = format!("203.0.113.{n}");
        let (status, _, _) = health(&app, "198.51.100.7:4000", Some(&spoof)).await;
        assert_eq!(status, StatusCode::OK);
    }
    let (status, headers, body) = health(&app, "198.51.100.7:4000", Some("203.0.113.99")).await;
    assert_rate_limited(status, &headers, &body);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_trusted_proxy_keys_by_x_real_ip(db: PgPool) {
    let app = api::app(state(db, Some("10.0.0.0/8"), tight()));
    for _ in 0..3 {
        let (status, _, _) = health(&app, "10.0.0.2:4000", Some("203.0.113.1")).await;
        assert_eq!(status, StatusCode::OK);
    }
    let (status, headers, body) = health(&app, "10.0.0.2:4000", Some("203.0.113.1")).await;
    assert_rate_limited(status, &headers, &body);
    // Another visitor behind the same proxy is not limited by the first one.
    let (status, _, _) = health(&app, "10.0.0.2:4000", Some("203.0.113.2")).await;
    assert_eq!(status, StatusCode::OK);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn addresses_of_one_ipv6_64_share_a_budget(db: PgPool) {
    let app = api::app(state(db, None, tight()));
    for n in 1..=3 {
        let peer = format!("[2001:db8:1:2::{n}]:4000");
        let (status, _, _) = health(&app, &peer, None).await;
        assert_eq!(status, StatusCode::OK);
    }
    let (status, headers, body) = health(&app, "[2001:db8:1:2:ffff::9]:4000", None).await;
    assert_rate_limited(status, &headers, &body);
    // The next /64 is another host.
    let (status, _, _) = health(&app, "[2001:db8:1:3::1]:4000", None).await;
    assert_eq!(status, StatusCode::OK);
    // An IPv4-mapped address counts as the IPv4 address.
    for _ in 0..3 {
        let (status, _, _) = health(&app, "198.51.100.7:4000", None).await;
        assert_eq!(status, StatusCode::OK);
    }
    let (status, _, _) = health(&app, "[::ffff:198.51.100.7]:4000", None).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
}

/// Searches cost more than other requests, so they have a smaller budget of their own (SR-26).
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn searches_have_their_own_smaller_budget(db: PgPool) {
    let settings = RequestLimitSettings {
        searches_per_ip_per_minute: 2,
        ..RequestLimitSettings::default()
    };
    let app = api::app(state(db, None, settings));
    let get =
        async |uri: &str, peer: &str| send(&app, Request::get(uri), peer, Body::empty()).await;
    let (ada, ben) = ("198.51.100.7:4000", "198.51.100.8:4000");

    // Film and people searches share it.
    assert_eq!(get("/api/films?q=dune", ada).await.0, StatusCode::OK);
    assert_eq!(get("/api/people?q=nolan", ada).await.0, StatusCode::OK);
    for uri in ["/api/films?q=dune", "/api/films", "/api/people?q=nolan"] {
        let (status, headers, body) = get(uri, ada).await;
        assert_rate_limited(status, &headers, &body);
    }
    // Film pages and the rest are not searches, and another address has its own budget.
    assert_eq!(get("/api/films/1", ada).await.0, StatusCode::NOT_FOUND);
    assert_eq!(get("/api/genres", ada).await.0, StatusCode::OK);
    assert_eq!(get("/api/films?q=dune", ben).await.0, StatusCode::OK);
}

/// Catalog's on-demand TMDB fetches (SEC-CAT-01) are shared out by the same key as the budget.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn on_demand_film_fetches_are_limited_per_visitor(db: PgPool) {
    sqlx::raw_sql(
        "INSERT INTO catalog.films (id, title, original_title)
         VALUES (1, 'Film', 'Film'), (2, 'Film', 'Film');",
    )
    .execute(&db)
    .await
    .unwrap();
    let tmdb = wiremock::MockServer::start().await;
    for film in [1, 2] {
        wiremock::Mock::given(wiremock::matchers::path(format!("/movie/{film}")))
            .respond_with(
                wiremock::ResponseTemplate::new(200).set_body_json(
                    json!({ "id": film, "title": "Film", "original_title": "Film" }),
                ),
            )
            .mount(&tmdb)
            .await;
    }
    let mut config = catalog::TmdbConfig::new("test-token");
    config.base_url = tmdb.uri();
    let mut state = state(db, Some("10.0.0.0/8"), RequestLimitSettings::default());
    state.catalog = state.catalog.with_tmdb(
        catalog::TmdbClient::new(config).unwrap(),
        catalog::OnDemandFetch {
            per_client: 1,
            ..catalog::OnDemandFetch::default()
        },
    );
    let app = api::app(state);
    let open = async |film: i64, visitor: &str| {
        let request = Request::get(format!("/api/films/{film}")).header("x-real-ip", visitor);
        let (status, _, body) = send(&app, request, "10.0.0.2:4000", Body::empty()).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        body["details"].is_object()
    };

    assert!(open(1, "2001:db8:1:2::1").await);
    // The same /64 is the same visitor; another one has its own share.
    assert!(!open(2, "2001:db8:1:2::9").await);
    assert!(open(2, "203.0.113.2").await);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_ws_upgrade_counts_per_client_ip(db: PgPool) {
    // Behind Caddy: `/ws` must key by the visitor's X-Real-IP like `/api`, not by Caddy's address.
    let app = api::app(state(db, Some("10.0.0.0/8"), tight()));
    let ws = |ip: &'static str| Request::get("/ws").header("x-real-ip", ip);
    for _ in 0..3 {
        let (status, _, _) = send(&app, ws("203.0.113.1"), "10.0.0.2:4000", Body::empty()).await;
        assert_ne!(status, StatusCode::TOO_MANY_REQUESTS);
    }
    let (status, headers, body) =
        send(&app, ws("203.0.113.1"), "10.0.0.2:4000", Body::empty()).await;
    assert_rate_limited(status, &headers, &body);
    let (status, _, _) = send(&app, ws("203.0.113.2"), "10.0.0.2:4000", Body::empty()).await;
    assert_ne!(status, StatusCode::TOO_MANY_REQUESTS);
}

fn assert_too_large(status: StatusCode, body: &Value) {
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "{body}");
    assert_eq!(body["error"]["code"], "payload_too_large");
    assert!(body["error"]["message"].is_string());
}

/// A JSON object whose serialised size is `size` bytes.
fn json_of_size(size: usize) -> Vec<u8> {
    let mut body = br#"{"email":"ada@solaris.test","password":""#.to_vec();
    let tail = br#""}"#;
    body.resize(size - tail.len(), b'a');
    body.extend_from_slice(tail);
    body
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn an_oversized_json_body_answers_413(db: PgPool) {
    let limit = RequestLimitSettings::default().max_body_bytes;
    let app = api::app(state(db, None, RequestLimitSettings::default()));
    let request = Request::post("/api/auth/login").header(header::CONTENT_TYPE, "application/json");
    let (status, _, body) = send(
        &app,
        request,
        "198.51.100.7:4000",
        Body::from(json_of_size(limit + 1)),
    )
    .await;
    assert_too_large(status, &body);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn an_oversized_streamed_json_body_answers_413(db: PgPool) {
    // No Content-Length: the body is cut off once it passes the limit.
    let limit = RequestLimitSettings::default().max_body_bytes;
    let app = api::app(state(db, None, RequestLimitSettings::default()));
    let chunks: Vec<Result<Bytes, std::io::Error>> = json_of_size(limit + 1)
        .chunks(1024)
        .map(|chunk| Ok(Bytes::copy_from_slice(chunk)))
        .collect();
    let request = Request::post("/api/auth/login")
        .header(header::CONTENT_TYPE, "application/json; charset=utf-8");
    let (status, _, body) = send(
        &app,
        request,
        "198.51.100.7:4000",
        Body::from_stream(futures::stream::iter(chunks)),
    )
    .await;
    assert_too_large(status, &body);
}

/// Refresh and logout read their body as bytes of any type: the same cap applies to them, in the
/// error contract (review of authz-hardening).
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_large_body_of_another_type_answers_413(db: PgPool) {
    let limit = RequestLimitSettings::default().max_body_bytes;
    let app = api::app(state(db, None, RequestLimitSettings::default()));
    let request = Request::post("/api/auth/refresh").header(header::CONTENT_TYPE, "text/plain");
    let (status, _, body) = send(
        &app,
        request,
        "198.51.100.7:4000",
        Body::from(vec![b'a'; limit + 1]),
    )
    .await;
    assert_too_large(status, &body);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_large_streamed_body_without_a_type_answers_413(db: PgPool) {
    let limit = RequestLimitSettings::default().max_body_bytes;
    let app = api::app(state(db, None, RequestLimitSettings::default()));
    let chunks: Vec<Result<Bytes, std::io::Error>> = vec![b'a'; limit + 1]
        .chunks(1024)
        .map(|chunk| Ok(Bytes::copy_from_slice(chunk)))
        .collect();
    let (status, _, body) = send(
        &app,
        Request::post("/api/auth/logout"),
        "198.51.100.7:4000",
        Body::from_stream(futures::stream::iter(chunks)),
    )
    .await;
    assert_too_large(status, &body);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_json_body_under_the_limit_reaches_the_route(db: PgPool) {
    let limit = RequestLimitSettings::default().max_body_bytes;
    let app = api::app(state(db, None, RequestLimitSettings::default()));
    let request = Request::post("/api/auth/login").header(header::CONTENT_TYPE, "application/json");
    let (status, _, body) = send(
        &app,
        request,
        "198.51.100.7:4000",
        Body::from(json_of_size(limit)),
    )
    .await;
    // The login route itself answers: an unknown e-mail (the password is too long to matter).
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_photo_upload_keeps_its_own_limit(db: PgPool) {
    let mailer = Arc::new(MemoryMailer::default());
    let state = AppState::new(db, testing::test_config(), mailer.clone());
    testing::register_and_verify(
        &state.identity,
        &mailer,
        "ada@solaris.test",
        "ada",
        PASSWORD,
    )
    .await;
    let app = api::app(state);
    let login = Request::post("/api/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .header("x-client", "mobile");
    let credentials = json!({"email": "ada@solaris.test", "password": PASSWORD}).to_string();
    let (status, _, tokens) = send(&app, login, "198.51.100.7:4000", Body::from(credentials)).await;
    assert_eq!(status, StatusCode::OK, "{tokens}");
    let token = tokens["access_token"].as_str().unwrap();

    // 200 KiB is over the JSON limit and far under the photo's 5 MB; the bytes are no image, so
    // the photo route itself refuses them.
    let upload = Request::put("/api/profiles/me/photo")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "image/jpeg");
    let (status, _, body) = send(
        &app,
        upload,
        "198.51.100.7:4000",
        Body::from(vec![0xAB; 200 * 1024]),
    )
    .await;
    assert_ne!(status, StatusCode::PAYLOAD_TOO_LARGE, "{body}");
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
}

#[tokio::test(start_paused = true)]
async fn a_slow_request_answers_503_timeout() {
    let settings = RequestLimitSettings {
        timeout: Duration::from_secs(5),
        ..RequestLimitSettings::default()
    };
    let slow = Router::new()
        .route(
            "/slow",
            get(|| async {
                tokio::time::sleep(Duration::from_secs(60)).await;
                "late"
            }),
        )
        .route("/quick", get(|| async { "ok" }));
    let app = api::limits::apply(slow, RequestLimits::new(settings));

    let (status, _, body) = send(
        &app,
        Request::get("/slow"),
        "198.51.100.7:4000",
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert_eq!(body["error"]["code"], "timeout");

    let (status, _, _) = send(
        &app,
        Request::get("/quick"),
        "198.51.100.7:4000",
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
}

/// The pause between two chunks of `slow_body`.
const GAP: Duration = Duration::from_secs(10);

/// How many chunks of `slow_body` take `length` to send.
fn chunks_lasting(length: Duration) -> usize {
    (length.as_secs() / GAP.as_secs()) as usize
}

/// A body of `chunks` chunks of 1 KiB with `GAP` between them, as a slow phone sends a photo
/// (Caddy streams the body to the API without buffering it).
fn slow_body(chunks: usize) -> Body {
    let stream = futures::stream::unfold(0, move |sent| async move {
        if sent == chunks {
            return None;
        }
        tokio::time::sleep(GAP).await;
        Some((
            Ok::<_, std::io::Error>(Bytes::from(vec![0xAB; 1024])),
            sent + 1,
        ))
    });
    Body::from_stream(stream)
}

/// The real upload route's path and method, with a handler that only counts the bytes, next to
/// an ordinary route that reads its body the same way.
fn upload_and_ordinary_routes() -> Router {
    let count = |body: Bytes| async move { body.len().to_string() };
    Router::new()
        .route(
            "/api/profiles/me/photo",
            axum::routing::put(count).layer(axum::extract::DefaultBodyLimit::max(5 * 1024 * 1024)),
        )
        .route("/api/auth/refresh", axum::routing::post(count))
}

/// Review of #153 (point 1), ADR 0030: a 5 MB photo on a slow connection takes longer than
/// `REQUEST_TIMEOUT`, so the upload route gets more time (`UPLOAD_TIMEOUT`) than every other
/// route.
#[tokio::test(start_paused = true)]
async fn a_slow_upload_is_not_cut_at_30_seconds() {
    let app = api::limits::apply(upload_and_ordinary_routes(), RequestLimits::default());
    // Twice an ordinary request's time (60 s), within the upload's (120 s).
    let length = REQUEST_TIMEOUT * 2;
    assert!(length < UPLOAD_TIMEOUT);
    let chunks = chunks_lasting(length);
    let (status, _, body) = send(
        &app,
        Request::put("/api/profiles/me/photo")
            .header(header::CONTENT_TYPE, "application/octet-stream"),
        "198.51.100.7:4000",
        slow_body(chunks),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // The handler read the whole body.
    assert_eq!(body, json!(chunks * 1024));
}

#[tokio::test(start_paused = true)]
async fn a_slow_body_on_an_ordinary_route_still_ends_after_30_seconds() {
    let app = api::limits::apply(upload_and_ordinary_routes(), RequestLimits::default());
    let started = tokio::time::Instant::now();
    let (status, _, body) = send(
        &app,
        Request::post("/api/auth/refresh").header(header::CONTENT_TYPE, "text/plain"),
        "198.51.100.7:4000",
        slow_body(chunks_lasting(REQUEST_TIMEOUT * 2)),
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert_eq!(body["error"]["code"], "timeout");
    assert_eq!(started.elapsed().as_secs(), REQUEST_TIMEOUT.as_secs());
}

#[tokio::test(start_paused = true)]
async fn a_slow_upload_still_ends_after_120_seconds() {
    let app = api::limits::apply(upload_and_ordinary_routes(), RequestLimits::default());
    let started = tokio::time::Instant::now();
    // Past the upload's time (150 s of body for 120 s).
    let (status, _, body) = send(
        &app,
        Request::put("/api/profiles/me/photo")
            .header(header::CONTENT_TYPE, "application/octet-stream"),
        "198.51.100.7:4000",
        slow_body(chunks_lasting(UPLOAD_TIMEOUT + GAP * 3)),
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert_eq!(body["error"]["code"], "timeout");
    assert_eq!(started.elapsed().as_secs(), UPLOAD_TIMEOUT.as_secs());
}
