use std::fmt;

use anyhow::{Context, anyhow};
use identity::config::{IdentityConfig, PublicBaseUrl, SecretBytes, parse_trusted_proxies};

/// Settings from the environment (identity auth spec §14). Missing or invalid values stop the API
/// at startup; secrets never have defaults (SEC-40).
pub struct Config {
    pub database_url: String,
    pub port: u16,
    pub identity: IdentityConfig,
    /// Secret in production (holds the SMTP password).
    pub smtp_url: String,
    /// Bare sender address; the display name "Solaris Team" is added by the mailer.
    pub mail_from: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Self::from_vars(|key| std::env::var(key).ok())
    }

    /// Reads the settings through `get`, so tests do not touch the process environment.
    pub fn from_vars(get: impl Fn(&str) -> Option<String>) -> anyhow::Result<Self> {
        let required = |key: &str| {
            get(key)
                .filter(|value| !value.trim().is_empty())
                .with_context(|| format!("{key} must be set"))
        };

        let database_url = required("DATABASE_URL")?;
        let port = match get("API_PORT") {
            Some(value) => value.parse().context("API_PORT must be a valid port")?,
            None => 3000,
        };
        let jwt_secret = SecretBytes::new(required("JWT_SECRET")?.into_bytes())
            .map_err(|error| anyhow!("JWT_SECRET {error}"))?;
        let public_base_url = PublicBaseUrl::parse(&required("PUBLIC_BASE_URL")?)
            .map_err(|error| anyhow!("PUBLIC_BASE_URL {error}"))?;
        let trusted_proxies = parse_trusted_proxies(get("TRUSTED_PROXIES").as_deref())
            .map_err(|error| anyhow!("TRUSTED_PROXIES: {error}"))?;
        let google_client_ids = get("GOOGLE_CLIENT_IDS")
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .map(str::to_owned)
            .collect();

        Ok(Self {
            database_url,
            port,
            identity: IdentityConfig {
                jwt_secret,
                public_base_url,
                trusted_proxies,
                google_client_ids,
            },
            smtp_url: required("SMTP_URL")?,
            mail_from: required("MAIL_FROM")?,
        })
    }
}

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("database_url", &"[redacted]")
            .field("port", &self.port)
            .field("identity", &self.identity)
            .field("smtp_url", &"[redacted]")
            .field("mail_from", &self.mail_from)
            .finish()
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
