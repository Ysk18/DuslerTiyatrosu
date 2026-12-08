//! Initial TMDB import (WBS-5.1): fills the film catalogue once.
//!
//! `yarn catalog:import` (or `cargo run -p api --bin catalog_import`). Needs `DATABASE_URL` and
//! `TMDB_ACCESS_TOKEN` (TMDB's API Read Access Token); applies the migrations first. Safe to run again: it updates what is there.

use anyhow::Context;
use catalog::{ImportOptions, TmdbClient, TmdbConfig};
use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,catalog=debug".into()),
        )
        .init();

    let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL must be set")?;
    let access_token = api::config::tmdb_access_token()?;

    // Supabase's Session pooler allows 15 connections on the free plan, and the running API
    // keeps up to 10 of them: 4 here leave one for `grant_admin` or a psql check.
    let db = PgPoolOptions::new()
        .max_connections(4)
        .connect(&database_url)
        .await
        .context("failed to connect to the database")?;
    api::MIGRATOR
        .run(&db)
        .await
        .context("failed to run database migrations")?;

    let tmdb = TmdbClient::new(TmdbConfig::new(access_token))
        .context("failed to build the TMDB client")?;
    let report = catalog::initial_import(&db, &tmdb, &ImportOptions::default()).await?;
    println!(
        "films: {}, details: {}, details failed: {}, people: {}",
        report.films, report.details, report.details_failed, report.people
    );
    Ok(())
}
