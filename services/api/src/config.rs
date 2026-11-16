use anyhow::Context;

pub struct Config {
    pub database_url: String,
    pub port: u16,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL must be set")?;
        let port = match std::env::var("API_PORT") {
            Ok(value) => value.parse().context("API_PORT must be a valid port")?,
            Err(_) => 3000,
        };

        Ok(Self { database_url, port })
    }
}

/// TMDB's API Read Access Token (`TMDB_ACCESS_TOKEN`), used only by the catalog jobs and sent
/// as a bearer token. Secret: GitHub Actions secrets and the server environment only, never sent
/// to a client.
pub fn tmdb_access_token() -> anyhow::Result<String> {
    std::env::var("TMDB_ACCESS_TOKEN")
        .ok()
        .filter(|token| !token.trim().is_empty())
        .context("TMDB_ACCESS_TOKEN must be set (TMDB's API Read Access Token)")
}
