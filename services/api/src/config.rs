use std::{fmt, time::Duration};

use anyhow::{Context, anyhow};
use identity::config::{IdentityConfig, PublicBaseUrl, SecretBytes, parse_trusted_proxies};
use profile::S3Settings;
use sqlx::postgres::{PgConnectOptions, PgSslMode};

use crate::limits::RequestLimitSettings;

/// Settings from the environment (identity auth spec §14). Missing or invalid values stop the API
/// at startup; secrets never have defaults (SEC-40).
pub struct Config {
    /// Secret (holds the password); see [`database_options`].
    pub database: PgConnectOptions,
    pub port: u16,
    pub identity: IdentityConfig,
    /// Secret in production (holds the SMTP password).
    pub smtp_url: String,
    /// Bare sender address; the display name "Solaris Team" is added by the mailer.
    pub mail_from: String,
    /// Limits for every request (`limits.rs`); each has a default (`docs/deployment.md`).
    pub request_limits: RequestLimitSettings,
    /// The bucket for profile photos (`S3_*`, issue #52). `None` when none is set: photos are kept
    /// in memory and a restart forgets them. Only a local site may do that (SEC-PROF-06).
    pub photo_store: Option<S3Settings>,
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

        let database = database_options(&required("DATABASE_URL")?)?;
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
        let defaults = RequestLimitSettings::default();
        let request_limits = RequestLimitSettings {
            per_ip_per_minute: positive(&get, "API_RATE_LIMIT_PER_MINUTE")?
                .unwrap_or(defaults.per_ip_per_minute),
            searches_per_ip_per_minute: defaults.searches_per_ip_per_minute,
            max_body_bytes: positive(&get, "API_MAX_BODY_BYTES")?
                .unwrap_or(defaults.max_body_bytes),
            timeout: positive(&get, "API_REQUEST_TIMEOUT_SECS")?
                .map_or(defaults.timeout, Duration::from_secs),
            // Not configurable (ADR 0030): `limits.rs` never gives an upload less than `timeout`.
            upload_timeout: defaults.upload_timeout,
        };

        let photo_store = photo_store(&get)?;
        if photo_store.is_none() && !is_local(&public_base_url) {
            return Err(anyhow!(
                "S3_ENDPOINT, S3_REGION, S3_BUCKET, S3_ACCESS_KEY_ID and S3_SECRET_ACCESS_KEY must \
                 be set: only a local site (PUBLIC_BASE_URL on localhost) keeps photos in memory"
            ));
        }

        Ok(Self {
            database,
            port,
            identity: IdentityConfig {
                jwt_secret,
                public_base_url,
                trusted_proxies,
                google_client_ids,
            },
            smtp_url: required("SMTP_URL")?,
            mail_from: required("MAIL_FROM")?,
            request_limits,
            photo_store,
        })
    }
}

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("database", &"[redacted]")
            .field("port", &self.port)
            .field("identity", &self.identity)
            .field("smtp_url", &"[redacted]")
            .field("mail_from", &self.mail_from)
            .field("request_limits", &self.request_limits)
            .field("photo_store", &self.photo_store)
            .finish()
    }
}

/// Hosts of a local PostgreSQL: the dev container's service and the machine itself, as in
/// `scripts/db-seed.sh`.
const LOCAL_DATABASES: &[&str] = &["postgres", "localhost", "127.0.0.1", "::1", "[::1]"];

/// The root certificate of Supabase's databases and poolers (public; `certs/`).
const SUPABASE_ROOT: &[u8] = include_bytes!("../certs/supabase-root-2021.crt");

/// How every program here connects to `DATABASE_URL`. A database on another host must show a
/// certificate for that host from Supabase's root or a public authority, whatever `sslmode` the
/// URL names: encryption alone does not tell the database from someone in between (SEC-OPS-01).
/// The error does not repeat the URL, which holds the password.
pub fn database_options(url: &str) -> anyhow::Result<PgConnectOptions> {
    options_of("DATABASE_URL", url)
}

/// [`database_options`], naming the variable `key` in the error.
fn options_of(key: &str, url: &str) -> anyhow::Result<PgConnectOptions> {
    let options: PgConnectOptions = url
        .trim()
        .parse()
        .map_err(|_| anyhow!("{key} must be a valid postgres:// URL"))?;
    if is_local_database(&options) {
        return Ok(options);
    }
    Ok(options
        .ssl_mode(PgSslMode::VerifyFull)
        .ssl_root_cert_from_pem(SUPABASE_ROOT.to_vec()))
}

/// Whether the database is this machine's or the dev container's own: it needs no certificate, and
/// the programs migrate it themselves (`schema.rs`).
pub fn is_local_database(options: &PgConnectOptions) -> bool {
    options.get_socket().is_some() || LOCAL_DATABASES.contains(&options.get_host())
}

/// The database as the role that owns the schemas (`MIGRATION_DATABASE_URL`), for the `migrate`
/// program only. Secret; the running API must never have it (SEC-OPS-02).
pub fn migration_database_from_env() -> anyhow::Result<PgConnectOptions> {
    const KEY: &str = "MIGRATION_DATABASE_URL";
    options_of(
        KEY,
        &std::env::var(KEY).context("MIGRATION_DATABASE_URL must be set")?,
    )
}

/// [`database_options`] of the environment's `DATABASE_URL`, for the operator commands.
pub fn database_from_env() -> anyhow::Result<PgConnectOptions> {
    database_options(&std::env::var("DATABASE_URL").context("DATABASE_URL must be set")?)
}

/// An optional whole number above zero: unset or empty → `None`, anything else → an error that
/// names the variable.
fn positive<T>(get: &impl Fn(&str) -> Option<String>, key: &str) -> anyhow::Result<Option<T>>
where
    T: std::str::FromStr + Default + PartialOrd,
{
    let Some(value) = get(key).filter(|value| !value.trim().is_empty()) else {
        return Ok(None);
    };
    match value.trim().parse::<T>() {
        Ok(number) if number > T::default() => Ok(Some(number)),
        _ => Err(anyhow!("{key} must be a whole number above 0")),
    }
}

/// Whether the site is served on this machine only, as in the dev container. A server cannot
/// claim it by accident: the links in its e-mails and its `Origin` check would not work.
fn is_local(site: &PublicBaseUrl) -> bool {
    let host = site.as_str().split_once("://").map_or("", |(_, host)| host);
    ["localhost", "127.0.0.1", "[::1]"].iter().any(|local| {
        host.strip_prefix(local)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(':'))
    })
}

/// The photo bucket's settings: all five `S3_*` variables or none (`None`); some but not all set,
/// or an endpoint that is not an `http(s)://` URL, is an error naming them. No defaults.
fn photo_store(get: &impl Fn(&str) -> Option<String>) -> anyhow::Result<Option<S3Settings>> {
    const KEYS: [&str; 5] = [
        "S3_ENDPOINT",
        "S3_REGION",
        "S3_BUCKET",
        "S3_ACCESS_KEY_ID",
        "S3_SECRET_ACCESS_KEY",
    ];
    let values = KEYS.map(|key| {
        get(key)
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    });
    if values.iter().all(Option::is_none) {
        return Ok(None);
    }
    let missing: Vec<&str> = KEYS
        .iter()
        .zip(&values)
        .filter(|(_, value)| value.is_none())
        .map(|(key, _)| *key)
        .collect();
    if !missing.is_empty() {
        return Err(anyhow!(
            "the profile photo bucket needs all S3_* variables; missing: {}",
            missing.join(", ")
        ));
    }
    let [endpoint, region, bucket, access_key_id, secret_access_key] =
        values.map(Option::unwrap_or_default);
    let settings = S3Settings {
        endpoint,
        region,
        bucket,
        access_key_id,
        secret_access_key,
    };
    settings
        .check_endpoint()
        .map_err(|error| anyhow!("S3_ENDPOINT: {error}"))?;
    Ok(Some(settings))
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
