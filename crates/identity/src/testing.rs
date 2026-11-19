//! Test helpers for this crate's tests and other crates' tests (identity auth spec §11.6).
//! Enabled with the `test-util` feature: add
//! `identity = { workspace = true, features = ["test-util"] }` under `[dev-dependencies]`.

use std::sync::{Arc, Mutex};

use kernel::EventBus;
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};

use std::net::IpAddr;

use kernel::{Actor, ActorResolver, UserId};

use crate::{
    IdentityService, RegisterInput,
    config::{Clock, IdentityConfig, PublicBaseUrl, SecretBytes},
    mail::{Mail, MemoryMailer},
    store::users,
};

/// The public base URL of every test service.
pub const TEST_BASE_URL: &str = "http://localhost:8080";

/// A configuration for tests: a random 32-byte secret, `http://localhost:8080`, no proxies.
pub fn test_config() -> IdentityConfig {
    let secret: Vec<u8> = (0..2).flat_map(|_| uuid_bytes()).collect();
    IdentityConfig {
        jwt_secret: SecretBytes::new(secret).expect("32 bytes"),
        public_base_url: PublicBaseUrl::parse(TEST_BASE_URL).expect("valid url"),
        trusted_proxies: Vec::new(),
        google_client_ids: Vec::new(),
    }
}

fn uuid_bytes() -> [u8; 16] {
    sqlx::types::Uuid::now_v7().into_bytes()
}

/// A clock that only moves when told to.
#[derive(Clone)]
pub struct FixedClock(Arc<Mutex<OffsetDateTime>>);

impl FixedClock {
    pub fn new(now: OffsetDateTime) -> Self {
        Self(Arc::new(Mutex::new(now)))
    }

    pub fn advance(&self, secs: i64) {
        *self.0.lock().expect("clock lock") += Duration::seconds(secs);
    }
}

impl Default for FixedClock {
    fn default() -> Self {
        Self::new(OffsetDateTime::now_utc())
    }
}

impl Clock for FixedClock {
    fn now(&self) -> OffsetDateTime {
        *self.0.lock().expect("clock lock")
    }
}

/// A service with the test configuration and an in-memory mailer.
pub fn test_service(db: PgPool) -> (IdentityService, Arc<MemoryMailer>) {
    let mailer = Arc::new(MemoryMailer::default());
    (service_with_mailer(db, mailer.clone()), mailer)
}

/// A service with the test configuration and the given mailer.
pub fn service_with_mailer(db: PgPool, mailer: Arc<MemoryMailer>) -> IdentityService {
    IdentityService::new(db, test_config(), mailer, EventBus::default())
}

/// Logs in (a real session) and returns the `Actor` a handler would get for that token.
pub async fn log_in(svc: &IdentityService, email: &str, password: &str) -> Actor {
    let tokens = svc
        .login(crate::LoginInput {
            email: email.to_owned(),
            password: password.to_owned(),
            user_agent: None,
            ip: IpAddr::from([10, 0, 0, 1]),
        })
        .await
        .expect("login succeeds");
    svc.resolve(&tokens.access_token)
        .await
        .expect("the new token resolves")
}

/// Receives the events the service publishes from now on (`SessionsRevoked`, …).
pub fn subscribe(svc: &IdentityService) -> tokio::sync::broadcast::Receiver<kernel::DomainEvent> {
    svc.inner.events.subscribe()
}

/// The token of a link mail: the text after `#token=` up to the end of the word.
pub fn link_token(mail: &Mail) -> String {
    let start = mail
        .text
        .find("#token=")
        .expect("the mail contains a link with #token=")
        + "#token=".len();
    mail.text[start..]
        .split(|c: char| c.is_whitespace())
        .next()
        .unwrap_or_default()
        .to_owned()
}

/// Registers and verifies an account, as a user would, and returns its id. Each call uses its
/// own client IP, so a test can create many users without hitting the register limit.
pub async fn register_and_verify(
    svc: &IdentityService,
    mailer: &MemoryMailer,
    email: &str,
    username: &str,
    password: &str,
) -> UserId {
    let bytes = sqlx::types::Uuid::now_v7().into_bytes();
    let ip = IpAddr::from([10, bytes[13], bytes[14], bytes[15]]);
    svc.register(RegisterInput {
        email: email.to_owned(),
        username: username.to_owned(),
        password: password.to_owned(),
        ip,
    })
    .await
    .expect("registration succeeds");
    let mail = mailer
        .sent()
        .into_iter()
        .rev()
        .find(|mail| mail.to.eq_ignore_ascii_case(email.trim()) && mail.template == "verify")
        .expect("a verification mail was sent");
    svc.verify_email(&link_token(&mail))
        .await
        .expect("the link verifies");
    let mut conn = svc.inner.db.acquire().await.expect("a connection");
    let user = users::find_by_email(&mut conn, email.trim(), false)
        .await
        .expect("query")
        .expect("the user exists");
    user.user_id()
}
