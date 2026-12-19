//! Limits for every request (authz-hardening; ADR 0015, 0021), on top of the per-route limits of
//! the areas, which stay as they are:
//!
//! - a budget per client IP for all of `/api` and the `/ws` upgrade (`429` + `Retry-After`);
//! - a smaller budget per client IP for film and people searches (`SEARCH_ROUTES`), which cost
//!   the database more than other requests (`429` + `Retry-After`; SR-26);
//! - a size limit for every body (`413 payload_too_large`), 64 KiB by default; a route that
//!   sets its own `DefaultBodyLimit` (the profile photo: 5 MB) keeps it. JSON bodies are read
//!   here, through the limit; other bodies are cut by their extractor, and its plain-text `413`
//!   is answered in the error contract;
//! - a timeout for the whole request, body included (`503 timeout`): `REQUEST_TIMEOUT` (30 s)
//!   by default, `UPLOAD_TIMEOUT` (120 s) for the upload routes (`UPLOAD_ROUTES`, ADR 0030),
//!   whose large body a slow phone connection needs longer to send (review of #153; Caddy
//!   streams the body without buffering it).
//!
//! The budget uses identity's shared limiter and `ClientIp` (`X-Real-IP` only from
//! `TRUSTED_PROXIES`), so the `TrustedProxies` extension must be added outside this layer.
//! `AppError` has no `413` or timeout variant and the kernel is closed (ADR 0016), so those two
//! answers are built here in the same `{"error": {"code", "message"}}` shape.

use std::{net::IpAddr, time::Duration};

use axum::{
    Json, Router,
    body::Body,
    extract::{DefaultBodyLimit, FromRequestParts, Request, State},
    http::{HeaderMap, Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
};
use http_body_util::{BodyExt, LengthLimitError, Limited};
use identity::{ClientIp, KeyedLimit, Quota};
use kernel::AppError;
use serde_json::json;

/// Longest time a request may take, reading its body included (ADR 0028): the default of
/// `RequestLimitSettings::timeout`, which `API_REQUEST_TIMEOUT_SECS` changes.
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// Longest time an upload (`UPLOAD_ROUTES`) may take (ADR 0030): a 5 MB photo at about
/// 350 kbit/s, a weak mobile connection. Not configurable; `limit` never gives an upload less
/// than the general timeout, even when `API_REQUEST_TIMEOUT_SECS` sets more.
pub const UPLOAD_TIMEOUT: Duration = Duration::from_secs(120);

// The defaults keep the rule of ADR 0030: an upload never gets less time than any request.
const _: () = assert!(UPLOAD_TIMEOUT.as_secs() >= REQUEST_TIMEOUT.as_secs());

/// The numbers of the limits; `config.rs` reads them from the environment (`docs/deployment.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RequestLimitSettings {
    /// Requests per minute per client IP (an IPv6 client: per /64), `/api` and `/ws` together.
    pub per_ip_per_minute: u32,
    /// Searches (`SEARCH_ROUTES`) per minute per client IP, counted in `per_ip_per_minute` too.
    pub searches_per_ip_per_minute: u32,
    /// Largest request body in bytes, unless a route sets its own (`DefaultBodyLimit`).
    pub max_body_bytes: usize,
    /// Longest time a request may take, reading its body included.
    pub timeout: Duration,
    /// Longest time an upload (`UPLOAD_ROUTES`) may take (ADR 0030); never less than `timeout`.
    pub upload_timeout: Duration,
}

impl Default for RequestLimitSettings {
    /// High enough for a classroom behind one address (a page load fires several calls at
    /// once, a page of reviews loads every author's photo); low enough that one script cannot
    /// flood the server. Searches: a typing pause sends two (films and people), so
    /// 600 is 30 people behind one address pausing 10 times a minute each. Bodies: the longest
    /// text is a 5000-character JSON review.
    fn default() -> Self {
        Self {
            per_ip_per_minute: 1200,
            searches_per_ip_per_minute: 600,
            max_body_bytes: 64 * 1024,
            timeout: REQUEST_TIMEOUT,
            upload_timeout: UPLOAD_TIMEOUT,
        }
    }
}

/// The routes whose body is a file, with its own `DefaultBodyLimit`: method and path as sent.
/// They get `upload_timeout` instead of `timeout`. `tests/upload_routes.rs` checks that this is
/// exactly the contract's operations with a body that is not JSON.
pub const UPLOAD_ROUTES: &[(Method, &str)] = &[(Method::PUT, "/api/profiles/me/photo")];

fn is_upload(method: &Method, path: &str) -> bool {
    UPLOAD_ROUTES
        .iter()
        .any(|(upload_method, upload_path)| upload_method == method && *upload_path == path)
}

/// The routes with the search budget, all `GET`. Catalog cannot limit them by address itself:
/// `ClientIp` and `KeyedLimit` are in identity, a crate of the same layer.
pub const SEARCH_ROUTES: &[&str] = &["/api/films", "/api/people"];

fn is_search(method: &Method, path: &str) -> bool {
    method == Method::GET && SEARCH_ROUTES.contains(&path.trim_end_matches('/'))
}

/// The limits with their counters. Cheap to clone; every clone shares the counters.
#[derive(Clone)]
pub struct RequestLimits {
    settings: RequestLimitSettings,
    per_ip: KeyedLimit,
    searches: KeyedLimit,
}

impl RequestLimits {
    pub fn new(settings: RequestLimitSettings) -> Self {
        Self {
            settings,
            per_ip: KeyedLimit::new("api_per_ip", Quota::per_minute(settings.per_ip_per_minute)),
            searches: KeyedLimit::new(
                "searches_per_ip",
                Quota::per_minute(settings.searches_per_ip_per_minute),
            ),
        }
    }

    pub fn settings(&self) -> RequestLimitSettings {
        self.settings
    }

    /// Forgets addresses idle for a minute; `main.rs` calls it every minute, so addresses that
    /// came once do not pile up in memory.
    pub fn retain_recent(&self) {
        self.per_ip.retain_recent();
        self.searches.retain_recent();
    }
}

impl Default for RequestLimits {
    fn default() -> Self {
        Self::new(RequestLimitSettings::default())
    }
}

/// Puts the limits around every route of `router`. The body limit is the default of every
/// extractor (`Bytes`, `String`, `JsonBody`); a route's own `DefaultBodyLimit` sits closer to
/// its handler and wins.
pub fn apply(router: Router, limits: RequestLimits) -> Router {
    let max = limits.settings.max_body_bytes;
    router
        .layer(DefaultBodyLimit::max(max))
        .layer(middleware::from_fn_with_state(limits, limit))
}

async fn limit(State(limits): State<RequestLimits>, request: Request, next: Next) -> Response {
    let (mut parts, body) = request.into_parts();
    let ClientIp(ip) = match ClientIp::from_request_parts(&mut parts, &()).await {
        Ok(ip) => ip,
        Err(error) => return error.into_response(),
    };
    // A refusal is logged with the limit's name only, never the address.
    let key = budget_key(ip);
    if let Err(error) = limits.per_ip.check(&key) {
        return error.into_response();
    }
    if is_search(&parts.method, parts.uri.path())
        && let Err(error) = limits.searches.check(&key)
    {
        return error.into_response();
    }
    // Catalog shares out its on-demand TMDB fetches by the same key (SEC-CAT-01); it cannot read
    // the address itself, `ClientIp` is in a crate of its own layer.
    parts.extensions.insert(catalog::FetchClient::new(key));
    let request = Request::from_parts(parts, body);
    let settings = limits.settings;
    let timeout = if is_upload(request.method(), request.uri().path()) {
        settings.upload_timeout.max(settings.timeout)
    } else {
        settings.timeout
    };
    let work = async move {
        match limit_json_body(request, settings.max_body_bytes).await {
            Ok(request) => in_contract(next.run(request).await, settings.max_body_bytes),
            Err(response) => *response,
        }
    };
    // A handler stopped here is dropped at an `.await`, as when the client goes away; an open
    // transaction rolls back. `/ws` answers its upgrade at once, so open sockets are not cut.
    match tokio::time::timeout(timeout, work).await {
        Ok(response) => response,
        Err(_) => {
            tracing::warn!("request timed out");
            error_response(
                StatusCode::SERVICE_UNAVAILABLE,
                "timeout",
                "the request took too long",
            )
        }
    }
}

/// The address a budget (and a share of catalog's on-demand fetches) belongs to: an IPv4 address, or the /64 of an IPv6 address (one host
/// usually owns a whole /64, so single addresses would give it endless budgets). An IPv4-mapped
/// IPv6 address counts as the IPv4 address.
fn budget_key(ip: IpAddr) -> String {
    match ip.to_canonical() {
        IpAddr::V4(ip) => ip.to_string(),
        IpAddr::V6(ip) => {
            let [a, b, c, d, ..] = ip.segments();
            format!("{a:x}:{b:x}:{c:x}:{d:x}::/64")
        }
    }
}

/// Reads a JSON body up to `max` bytes, so no route reads more. Other content types pass as
/// they are: their extractor stops at the `DefaultBodyLimit` set by `apply` (or the route's
/// own, the profile photo), and `in_contract` answers its `413`. The refusal is boxed: a
/// `Response` is too large for an `Err` (`clippy::result_large_err`).
async fn limit_json_body(request: Request, max: usize) -> Result<Request, Box<Response>> {
    if !is_json(request.headers()) {
        return Ok(request);
    }
    let declared = request
        .headers()
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok());
    if declared.is_some_and(|length| length > max as u64) {
        return Err(Box::new(too_large(max)));
    }
    let (parts, body) = request.into_parts();
    match Limited::new(body, max).collect().await {
        Ok(collected) => Ok(Request::from_parts(parts, Body::from(collected.to_bytes()))),
        Err(error) if error.is::<LengthLimitError>() => Err(Box::new(too_large(max))),
        Err(_) => Err(Box::new(
            AppError::Validation("the body could not be read".to_owned()).into_response(),
        )),
    }
}

/// An extractor's own `413` (plain text) in the error contract; a route's own `413`, already
/// in the contract (the profile photo), passes as it is.
fn in_contract(response: Response, max: usize) -> Response {
    if response.status() == StatusCode::PAYLOAD_TOO_LARGE && !is_json(response.headers()) {
        too_large(max)
    } else {
        response
    }
}

/// `application/json` or `application/<something>+json`, as `axum::Json` accepts them.
fn is_json(headers: &HeaderMap) -> bool {
    let Some(content_type) = headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
    else {
        return false;
    };
    let essence = content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    essence == "application/json"
        || (essence.starts_with("application/") && essence.ends_with("+json"))
}

fn too_large(max: usize) -> Response {
    error_response(
        StatusCode::PAYLOAD_TOO_LARGE,
        "payload_too_large",
        &format!("the request body is larger than {}", size_text(max)),
    )
}

/// `64 KiB` when the size is whole KiB, else the bytes, so the message never rounds.
fn size_text(bytes: usize) -> String {
    if bytes >= 1024 && bytes.is_multiple_of(1024) {
        format!("{} KiB", bytes / 1024)
    } else {
        format!("{bytes} bytes")
    }
}

/// The error contract of `kernel::AppError`, for the two answers it has no variant for.
fn error_response(status: StatusCode, code: &str, message: &str) -> Response {
    (
        status,
        Json(json!({ "error": { "code": code, "message": message } })),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budget_keys_group_ipv6_by_64_and_unmap_ipv4() {
        let key = |ip: &str| budget_key(ip.parse().unwrap());
        assert_eq!(key("198.51.100.7"), "198.51.100.7");
        assert_eq!(key("::ffff:198.51.100.7"), "198.51.100.7");
        assert_eq!(key("2001:db8:1:2::1"), key("2001:db8:1:2:ffff::9"));
        assert_ne!(key("2001:db8:1:2::1"), key("2001:db8:1:3::1"));
    }

    #[test]
    fn the_film_and_people_lists_are_searches_their_pages_are_not() {
        assert!(is_search(&Method::GET, "/api/films"));
        assert!(is_search(&Method::GET, "/api/people"));
        assert!(!is_search(&Method::GET, "/api/films/27205"));
        assert!(!is_search(&Method::GET, "/api/genres"));
    }

    #[test]
    fn only_the_exact_upload_route_is_an_upload() {
        assert!(is_upload(&Method::PUT, "/api/profiles/me/photo"));
        assert!(!is_upload(&Method::DELETE, "/api/profiles/me/photo"));
        assert!(!is_upload(&Method::GET, "/api/profiles/me/photo"));
        assert!(!is_upload(&Method::PUT, "/api/profiles/me/photo/"));
        assert!(!is_upload(&Method::PUT, "/api/profiles/ada/photo"));
    }

    #[test]
    fn the_size_in_the_413_message_is_exact() {
        assert_eq!(size_text(64 * 1024), "64 KiB");
        assert_eq!(size_text(1024), "1 KiB");
        assert_eq!(size_text(1000), "1000 bytes");
        assert_eq!(size_text(1536), "1536 bytes");
    }

    #[test]
    fn json_content_types_are_recognised() {
        let json = |value: &str| {
            let mut headers = HeaderMap::new();
            headers.insert(header::CONTENT_TYPE, value.parse().unwrap());
            is_json(&headers)
        };
        assert!(json("application/json"));
        assert!(json("Application/JSON; charset=utf-8"));
        assert!(json("application/merge-patch+json"));
        assert!(!json("image/jpeg"));
        assert!(!json("text/plain"));
        assert!(!is_json(&HeaderMap::new()));
    }
}
