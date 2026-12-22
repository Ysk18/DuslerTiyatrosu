//! Configuration from the environment (identity auth spec §14, SEC-40): no defaults for secrets.

use std::collections::HashMap;

use api::{
    config::{Config, database_options},
    limits::{REQUEST_TIMEOUT, UPLOAD_TIMEOUT},
};
use sqlx::postgres::PgSslMode;

fn vars(overrides: &[(&str, Option<&str>)]) -> impl Fn(&str) -> Option<String> {
    let mut map: HashMap<String, String> = [
        ("DATABASE_URL", "postgres://localhost/solaris"),
        ("JWT_SECRET", "0123456789abcdef0123456789abcdef"),
        ("PUBLIC_BASE_URL", "http://localhost:8080"),
        ("SMTP_URL", "smtp://mailpit:1025"),
        ("MAIL_FROM", "no-reply@solaris.test"),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), v.to_owned()))
    .collect();
    for (key, value) in overrides {
        match value {
            Some(value) => map.insert((*key).to_owned(), (*value).to_owned()),
            None => map.remove(*key),
        };
    }
    move |key| map.get(key).cloned()
}

fn error(overrides: &[(&str, Option<&str>)]) -> String {
    match Config::from_vars(vars(overrides)) {
        Ok(_) => panic!("expected an error for {overrides:?}"),
        Err(error) => format!("{error:#}"),
    }
}

#[test]
fn complete_environment_is_accepted() {
    let config = Config::from_vars(vars(&[])).unwrap();
    assert_eq!(config.port, 3000);
    assert_eq!(config.mail_from, "no-reply@solaris.test");
    assert!(config.identity.trusted_proxies.is_empty());
}

#[test]
fn missing_jwt_secret_is_an_error() {
    assert!(error(&[("JWT_SECRET", None)]).contains("JWT_SECRET"));
}

#[test]
fn short_jwt_secret_is_an_error() {
    assert!(
        error(&[("JWT_SECRET", Some("0123456789abcdef0123456789abcde"))]).contains("JWT_SECRET")
    );
}

#[test]
fn mail_settings_are_required() {
    assert!(error(&[("SMTP_URL", None)]).contains("SMTP_URL"));
    assert!(error(&[("MAIL_FROM", None)]).contains("MAIL_FROM"));
    assert!(error(&[("PUBLIC_BASE_URL", None)]).contains("PUBLIC_BASE_URL"));
    assert!(error(&[("PUBLIC_BASE_URL", Some("localhost"))]).contains("PUBLIC_BASE_URL"));
}

#[test]
fn trusted_proxies_parse_cidrs() {
    let config = Config::from_vars(vars(&[(
        "TRUSTED_PROXIES",
        Some("10.0.0.0/8,172.16.0.0/12"),
    )]))
    .unwrap();
    assert_eq!(config.identity.trusted_proxies.len(), 2);
    assert!(error(&[("TRUSTED_PROXIES", Some("10.0.0.0/99"))]).contains("TRUSTED_PROXIES"));
}

#[test]
fn debug_output_hides_the_secret() {
    let config = Config::from_vars(vars(&[])).unwrap();
    let debug = format!("{config:?}");
    assert!(!debug.contains("0123456789abcdef"), "{debug}");
    assert!(
        !debug.contains("mailpit:1025"),
        "SMTP_URL may hold a password: {debug}"
    );
}

#[test]
fn request_limits_default_and_read_from_the_environment() {
    let defaults = Config::from_vars(vars(&[])).unwrap().request_limits;
    assert_eq!(defaults.per_ip_per_minute, 1200);
    assert_eq!(defaults.max_body_bytes, 64 * 1024);
    assert_eq!(defaults.timeout, REQUEST_TIMEOUT);
    assert_eq!(defaults.upload_timeout, UPLOAD_TIMEOUT);
    // An empty value (`KEY=` in an .env file) means "not set".
    let empty = Config::from_vars(vars(&[("API_RATE_LIMIT_PER_MINUTE", Some(" "))])).unwrap();
    assert_eq!(empty.request_limits.per_ip_per_minute, 1200);

    let config = Config::from_vars(vars(&[
        ("API_RATE_LIMIT_PER_MINUTE", Some("2400")),
        ("API_MAX_BODY_BYTES", Some("131072")),
        ("API_REQUEST_TIMEOUT_SECS", Some("10")),
    ]))
    .unwrap();
    assert_eq!(config.request_limits.per_ip_per_minute, 2400);
    assert_eq!(config.request_limits.max_body_bytes, 131_072);
    assert_eq!(
        config.request_limits.timeout,
        std::time::Duration::from_secs(10)
    );
    // ADR 0030: the upload time has no variable of its own.
    assert_eq!(config.request_limits.upload_timeout, UPLOAD_TIMEOUT);
}

#[test]
fn invalid_request_limits_refuse_to_start() {
    for key in [
        "API_RATE_LIMIT_PER_MINUTE",
        "API_MAX_BODY_BYTES",
        "API_REQUEST_TIMEOUT_SECS",
    ] {
        for value in ["0", "-1", "many", "1.5"] {
            assert!(
                error(&[(key, Some(value))]).contains(key),
                "{key}={value:?}"
            );
        }
    }
}

const S3_VARS: [(&str, Option<&str>); 5] = [
    (
        "S3_ENDPOINT",
        Some("https://ref.storage.supabase.co/storage/v1/s3"),
    ),
    ("S3_REGION", Some("eu-central-1")),
    ("S3_BUCKET", Some("profile-photos")),
    ("S3_ACCESS_KEY_ID", Some("key-id-for-tests")),
    ("S3_SECRET_ACCESS_KEY", Some("secret-for-tests")),
];

#[test]
fn photo_bucket_is_optional_and_read_whole() {
    // None set: photos stay in memory.
    assert!(Config::from_vars(vars(&[])).unwrap().photo_store.is_none());
    let empty: Vec<_> = S3_VARS.iter().map(|(key, _)| (*key, Some(" "))).collect();
    assert!(
        Config::from_vars(vars(&empty))
            .unwrap()
            .photo_store
            .is_none()
    );

    let settings = Config::from_vars(vars(&S3_VARS))
        .unwrap()
        .photo_store
        .unwrap();
    assert_eq!(
        settings.endpoint,
        "https://ref.storage.supabase.co/storage/v1/s3"
    );
    assert_eq!(settings.region, "eu-central-1");
    assert_eq!(settings.bucket, "profile-photos");
    assert_eq!(settings.access_key_id, "key-id-for-tests");
    assert_eq!(settings.secret_access_key, "secret-for-tests");
}

#[test]
fn a_partial_photo_bucket_names_the_missing_variables() {
    let mut partial = S3_VARS.to_vec();
    partial[1].1 = None;
    partial[4].1 = Some("");
    let message = error(&partial);
    assert!(message.contains("S3_REGION"), "{message}");
    assert!(message.contains("S3_SECRET_ACCESS_KEY"), "{message}");
    assert!(!message.contains("S3_BUCKET"), "{message}");
    // A missing variable says only its name, never the others' values.
    assert!(!message.contains("key-id-for-tests"), "{message}");
}

#[test]
fn the_photo_endpoint_must_be_an_http_url() {
    for endpoint in ["ref.storage.supabase.co", "ftp://host/s3", "https://"] {
        let mut vars_with = S3_VARS.to_vec();
        vars_with[0].1 = Some(endpoint);
        assert!(error(&vars_with).contains("S3_ENDPOINT"), "{endpoint}");
    }
}

#[test]
fn debug_output_hides_the_photo_bucket_keys() {
    let debug = format!("{:?}", Config::from_vars(vars(&S3_VARS)).unwrap());
    assert!(debug.contains("profile-photos"), "{debug}");
    assert!(!debug.contains("secret-for-tests"), "{debug}");
    assert!(!debug.contains("key-id-for-tests"), "{debug}");
}

/// Encryption alone does not stop someone on the network who answers as the database (SR-60).
#[test]
fn a_remote_database_must_prove_who_it_is() {
    for url in [
        "postgres://api:pw@aws-1-eu-north-1.pooler.supabase.com:5432/postgres",
        "postgres://api:pw@aws-1-eu-north-1.pooler.supabase.com:5432/postgres?sslmode=require",
        // The URL cannot weaken it, and `host` in the query counts.
        "postgres://api:pw@db.example.org/postgres?sslmode=disable",
        "postgres://api:pw@localhost/postgres?host=db.example.org",
    ] {
        let mode = database_options(url).unwrap().get_ssl_mode();
        assert!(matches!(mode, PgSslMode::VerifyFull), "{url}: {mode:?}");
    }
    // The dev container, CI and a local PostgreSQL have no certificate.
    for url in [
        "postgres://solaris:solaris@postgres:5432/solaris",
        "postgres://solaris:solaris@localhost:5432/solaris",
        "postgres://solaris:solaris@127.0.0.1/solaris",
        "postgres://solaris:solaris@[::1]/solaris",
    ] {
        let mode = database_options(url).unwrap().get_ssl_mode();
        assert!(matches!(mode, PgSslMode::Prefer), "{url}: {mode:?}");
    }
}

#[test]
fn an_invalid_database_url_stops_the_start_without_showing_the_password() {
    let error = error(&[("DATABASE_URL", Some("postgres://api:geheim@host:port/db"))]);
    assert!(error.contains("DATABASE_URL"), "{error}");
    assert!(!error.contains("geheim"), "{error}");
}

/// Photos in memory can fill a server's memory and are lost at a restart (SR-55).
#[test]
fn only_a_local_site_may_keep_photos_in_memory() {
    for site in [
        "http://localhost:8080",
        "http://127.0.0.1:8080",
        "http://[::1]:8080",
    ] {
        let config = Config::from_vars(vars(&[("PUBLIC_BASE_URL", Some(site))])).unwrap();
        assert!(config.photo_store.is_none(), "{site}");
    }
    for site in [
        "https://solaris.example.org",
        "https://localhost.example.org",
    ] {
        let error = error(&[("PUBLIC_BASE_URL", Some(site))]);
        assert!(error.contains("S3_ENDPOINT"), "{site}: {error}");
    }
}

/// The API migrates only a local database itself; on a server the `migrate` program does
/// (SEC-OPS-02).
#[test]
fn only_a_database_on_this_machine_is_local() {
    for (url, local) in [
        ("postgres://solaris:solaris@postgres:5432/solaris", true),
        ("postgres://solaris:solaris@localhost/solaris", true),
        ("postgres://api:pw@db.example.org/postgres", false),
        (
            "postgres://api:pw@localhost/postgres?host=db.example.org",
            false,
        ),
    ] {
        let options = database_options(url).unwrap();
        assert_eq!(api::config::is_local_database(&options), local, "{url}");
    }
}
