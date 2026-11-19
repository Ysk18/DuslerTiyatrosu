//! Test helpers for this crate's tests and other crates' tests (identity auth spec §11.6).
//! Enabled with the `test-util` feature: add
//! `identity = { workspace = true, features = ["test-util"] }` under `[dev-dependencies]`.

use std::sync::{Arc, Mutex};

use kernel::EventBus;
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};

use crate::{
    IdentityService,
    config::{Clock, IdentityConfig, PublicBaseUrl, SecretBytes},
    mail::MemoryMailer,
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
    let service = IdentityService::new(db, test_config(), mailer.clone(), EventBus::default());
    (service, mailer)
}
