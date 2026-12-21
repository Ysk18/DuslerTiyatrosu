use std::{net::SocketAddr, sync::Arc};

use anyhow::Context;
use api::{AppState, config::Config};
use identity::mail::SmtpMailer;
use sqlx::{Connection, PgConnection};
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,api=debug,tower_http=debug".into()),
        )
        .init();

    let config = Config::from_env()?;

    // On a connection of its own: a migration may take longer than the pool lets a query run.
    let mut connection = PgConnection::connect_with(&config.database)
        .await
        .context("failed to connect to the database")?;
    api::MIGRATOR
        .run(&mut connection)
        .await
        .context("failed to run database migrations")?;
    connection.close().await.ok();

    let db = api::api_pool()
        .connect_with(config.database)
        .await
        .context("failed to connect to the database")?;

    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    let listener = TcpListener::bind(addr).await?;
    tracing::info!("listening on {addr}");

    let mailer = SmtpMailer::new(&config.smtp_url, &config.mail_from)
        .map_err(|error| anyhow::anyhow!("mail settings: {error}"))?;
    if let Some(warning) = identity::config::google_sign_in_warning(&config.identity) {
        tracing::warn!("{warning}");
    }
    let request_limits = config.request_limits;
    if config.photo_store.is_none() {
        tracing::warn!(
            "S3_* are not set: profile photos are kept in memory and a restart forgets them \
             (development only)"
        );
    }
    let mut state =
        AppState::with_photo_store(db, config.identity, Arc::new(mailer), config.photo_store);
    state.request_limits = api::limits::RequestLimits::new(request_limits);
    // The stored word lists, blocked domains and mode (FR-15.9); without this the filter
    // starts empty until staff change a list.
    state
        .moderation
        .load_filter()
        .await
        .map_err(|error| anyhow::anyhow!("moderation filter: {error}"))?;
    // Film and person pages fetch missing details from TMDB when they are opened (FR-05.14).
    // Without a token they show only what is stored, as when TMDB is down (NFR-21).
    match api::config::tmdb_access_token() {
        Ok(token) => {
            let tmdb = catalog::TmdbClient::new(catalog::TmdbConfig::new(token))
                .map_err(|error| anyhow::anyhow!("TMDB client: {error}"))?;
            state.catalog = state
                .catalog
                .with_tmdb(tmdb, catalog::OnDemandFetch::default());
        }
        Err(_) => {
            tracing::warn!("TMDB_ACCESS_TOKEN is not set: film pages show only stored details")
        }
    }
    api::jobs::spawn(&state);
    spawn_hourly_jobs(&state);
    spawn_limit_sweep(&state);

    // Connect info lets `identity::ClientIp` see the TCP peer (ADR 0015).
    axum::serve(
        listener,
        api::app(state).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;

    Ok(())
}

/// Background jobs of the areas (services/api/CLAUDE.md "New background job").
fn spawn_hourly_jobs(state: &AppState) {
    let identity = state.identity.clone();
    let moderation = state.moderation.clone();
    let verification = state.verification.clone();
    let chat = state.chat.clone();
    let notification = state.notification.clone();
    let screenings = state.screenings.clone();
    let admin = state.admin.clone();
    let profile = state.profile.clone();
    tokio::spawn(async move {
        let mut every_hour = tokio::time::interval(std::time::Duration::from_secs(60 * 60));
        loop {
            every_hour.tick().await;
            match identity::jobs::cleanup(&identity).await {
                Ok(report) => tracing::info!(?report, "identity clean-up"),
                Err(error) => tracing::warn!(%error, "identity clean-up failed"),
            }
            moderation::jobs::hourly(&moderation);
            verification.retain_recent();
            screenings::jobs::hourly(&screenings);
            admin.retain_recent();
            profile.retain_recent();
            chat.retain_recent_limits();
            match notification
                .delete_older_than(time::OffsetDateTime::now_utc())
                .await
            {
                Ok(0) => {}
                Ok(deleted) => tracing::info!(deleted, "old notifications deleted"),
                Err(error) => tracing::warn!(%error, "notification clean-up failed"),
            }
            // Photo files no profile names (replaced, failed, deleted accounts; SEC-ID-09).
            match profile.sweep_photos().await {
                Ok(removed) => tracing::info!(removed, "profile photo clean-up"),
                Err(error) => tracing::warn!(%error, "profile photo clean-up failed"),
            }
            // Deleted diary entries past the undo window (BG-PROF-14).
            match profile.purge_deleted_entries().await {
                Ok(0) => {}
                Ok(purged) => tracing::info!(purged, "deleted diary entries purged"),
                Err(error) => tracing::warn!(%error, "deleted diary entry purge failed"),
            }
        }
    });
}

/// Forgets client addresses idle for a minute (the per-IP budget of `limits.rs`), so a flood
/// from many addresses does not stay in memory for an hour.
fn spawn_limit_sweep(state: &AppState) {
    let limits = state.request_limits.clone();
    tokio::spawn(async move {
        let mut every_minute = tokio::time::interval(std::time::Duration::from_secs(60));
        loop {
            every_minute.tick().await;
            limits.retain_recent();
        }
    });
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to listen for Ctrl+C");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to listen for SIGTERM")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
}
