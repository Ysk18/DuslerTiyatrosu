pub mod adapters;
pub mod config;
pub mod jobs;
pub mod limits;
pub mod openapi;
pub mod routes;
mod state;
mod ws;

pub use routes::{HealthResponse, HealthStatus};
pub use state::AppState;

use std::sync::Arc;

use axum::{Extension, Router, body::Body, http::Request};
use identity::TrustedProxies;
use kernel::{ActorResolverHandle, AppError};
use sqlx::migrate::Migrator;
use tower_http::trace::TraceLayer;

/// Migrations from `db/migrations`, embedded at compile time.
pub static MIGRATOR: Migrator = sqlx::migrate!("../../db/migrations");

/// The whole HTTP API: system routes plus the routes of every area crate, under `/api`, and
/// the WebSocket at `/ws`.
pub fn app(state: AppState) -> Router {
    let live = ws::router(state.clone());
    let request_limits = state.request_limits.clone();
    // `identity::ClientIp` trusts `X-Real-IP` only from these proxies (ADR 0015).
    let trusted_proxies = TrustedProxies::new(state.identity.config().trusted_proxies.clone());
    // Handlers that take `kernel::Actor` resolve the bearer token through identity (ADR 0013).
    let resolver = ActorResolverHandle(Arc::new(state.identity.clone()));
    let api = Router::new()
        .merge(routes::router().with_state(state.clone()))
        .merge(openapi::router())
        .merge(identity::router(state.identity))
        .merge(identity::verification_router(state.verification))
        .merge(identity::admin_router(state.admin))
        .merge(catalog::router(state.catalog))
        .merge(profile::router(state.profile))
        .merge(moderation::router(state.moderation))
        .merge(recommender::router(state.recommender))
        .merge(notification::router(state.notification))
        .merge(chat::router(state.chat))
        .merge(screenings::router(state.screenings))
        // An unknown `/api` path answers the error contract like a hidden resource, so a route a
        // caller may not use (a web session's hand-off code, SEC-ID-05) looks the same as none.
        .fallback(|| async { AppError::NotFound })
        .layer(Extension(resolver));

    let routes = Router::new().nest("/api", api).merge(live);
    // Per-IP budget, JSON body size and timeout for `/api` and `/ws` (`limits.rs`). The proxy
    // list is added outside it, so the budget and `/ws` key by the visitor, not by Caddy.
    limits::apply(routes, request_limits)
        .layer(Extension(trusted_proxies))
        .layer(
            // Log the path, never the query string: `/ws?ticket=…` carries a ticket (SEC-80).
            TraceLayer::new_for_http().make_span_with(|request: &Request<Body>| {
                tracing::info_span!(
                    "request",
                    method = %request.method(),
                    path = %request.uri().path(),
                )
            }),
        )
}
