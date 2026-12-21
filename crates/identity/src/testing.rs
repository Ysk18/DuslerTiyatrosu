//! Test helpers for this crate's tests and other crates' tests (identity auth spec §11.6).
//! Enabled with the `test-util` feature: add
//! `identity = { workspace = true, features = ["test-util"] }` under `[dev-dependencies]`.

mod google_keys;

pub use google_keys::{GoogleTestKeys, TEST_GOOGLE_CLIENT_ID};

use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use kernel::EventBus;
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};

use std::net::IpAddr;

use kernel::{Actor, ActorResolver, Role, UserId};

use crate::{
    IdentityService, PrivacyLevel, RegisterInput, RelationshipLookup, Scope,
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

/// Whether the dummy hash for unknown e-mails is computed (it should be once a service exists).
pub fn dummy_hash_ready() -> bool {
    crate::password::dummy_hash_ready()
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

/// The test configuration with Google sign-in enabled for [`TEST_GOOGLE_CLIENT_ID`].
pub fn google_test_config() -> IdentityConfig {
    IdentityConfig {
        google_client_ids: vec![TEST_GOOGLE_CLIENT_ID.to_owned()],
        ..test_config()
    }
}

/// A service with Google sign-in enabled; its keys come from the returned [`GoogleTestKeys`],
/// which also signs the tokens ([`google_sign_in`]).
pub fn google_test_service(db: PgPool) -> (IdentityService, Arc<MemoryMailer>, GoogleTestKeys) {
    let mailer = Arc::new(MemoryMailer::default());
    let keys = GoogleTestKeys::new();
    let svc = IdentityService::new(
        db,
        google_test_config(),
        mailer.clone(),
        EventBus::default(),
    )
    .with_google_keys(Arc::new(keys.clone()));
    (svc, mailer, keys)
}

/// A Google ID token for `subject` and `email`, issued now, as the client would send it.
pub fn google_token(keys: &GoogleTestKeys, subject: &str, email: &str) -> String {
    keys.sign(&GoogleTestKeys::claims(
        subject,
        email,
        OffsetDateTime::now_utc(),
    ))
}

/// Signs in with Google as a client would (a fresh token for `subject` and `email`).
pub async fn google_sign_in(
    svc: &IdentityService,
    keys: &GoogleTestKeys,
    subject: &str,
    email: &str,
) -> Result<crate::GoogleSignIn, kernel::AppError> {
    svc.google_sign_in(crate::GoogleSignInInput {
        id_token: google_token(keys, subject, email),
        user_agent: Some("tests".to_owned()),
        ip: IpAddr::from([10, 0, 0, 2]),
    })
    .await
}

/// The confirmation `DELETE /api/auth/account` needs for an account without a password (such
/// as [`user`]): a fresh Google ID token of its Google account, linked here first if it has
/// none. The service must have Google enabled ([`google_test_service`]); every
/// [`GoogleTestKeys`] signs with the same test keys.
pub async fn google_only_confirmation(
    svc: &IdentityService,
    actor: &Actor,
) -> crate::DeleteAccountInput {
    let subject = format!("test-google-{}", actor.id.0);
    sqlx::query(
        "INSERT INTO identity.oauth_identities (provider, subject, user_id, email, created_at)
         VALUES ('google', $1, $2, $1 || '@gmail.test', now())
         ON CONFLICT DO NOTHING",
    )
    .bind(&subject)
    .bind(actor.id.0)
    .execute(&svc.inner.db)
    .await
    .expect("link a test Google account");
    let email = format!("{subject}@gmail.test");
    crate::DeleteAccountInput {
        password: None,
        google_id_token: Some(google_token(&GoogleTestKeys::new(), &subject, &email)),
    }
}

/// Logs in (a real web session) and returns the `Actor` a handler would get for that token.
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

/// Logs in as the mobile app does (`X-Client: mobile`): the session may issue web hand-off codes.
pub async fn log_in_mobile(svc: &IdentityService, email: &str, password: &str) -> Actor {
    let tokens = svc
        .login_from(
            crate::SessionClient::Mobile,
            crate::LoginInput {
                email: email.to_owned(),
                password: password.to_owned(),
                user_agent: None,
                ip: IpAddr::from([10, 0, 0, 1]),
            },
        )
        .await
        .expect("login succeeds");
    svc.resolve(&tokens.access_token)
        .await
        .expect("the new token resolves")
}

/// Suspends `user` indefinitely by SQL, without the rules or a decider (the admin panel and the
/// moderation queue use `AdminService::suspend` / `IdentityService::suspend`). The suspension
/// starts a minute ago, so it is active for the system clock at once.
pub async fn suspend(db: &PgPool, user: UserId) {
    sqlx::query(
        "INSERT INTO identity.suspensions (id, user_id, reason, starts_at)
         VALUES ($1, $2, 'test suspension', now() - interval '1 minute')",
    )
    .bind(sqlx::types::Uuid::now_v7())
    .bind(user.0)
    .execute(db)
    .await
    .expect("insert a suspension");
}

/// Inserts a verified account without a password and returns its id: a row that other areas'
/// foreign keys to `identity.users` can reference (ADR 0020), without the password hashing and
/// the mail of `register_and_verify` (about 0.3 s per user in a debug build). Nobody can log in
/// as it; use `register_and_verify` when the test needs tokens.
pub async fn user(db: &PgPool) -> UserId {
    let id = sqlx::types::Uuid::now_v7();
    // The random tail of the v7 id: unique, and within the 3-30 characters of a username.
    let username = format!("t_{}", &id.simple().to_string()[8..]);
    sqlx::query(
        "INSERT INTO identity.users (id, email, username, email_verified_at)
         VALUES ($1, $2, $3, now())",
    )
    .bind(id)
    .bind(format!("{username}@solaris.test"))
    .bind(&username)
    .execute(db)
    .await
    .expect("insert a test user");
    UserId(id)
}

/// Stores a block of `blocked` by `blocker` directly (no rate limit, no event), as
/// `IdentityService::block` would. Blocking twice is fine.
pub async fn block(db: &PgPool, blocker: UserId, blocked: UserId) {
    sqlx::query(
        "INSERT INTO identity.blocks (blocker, blocked) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(blocker.0)
    .bind(blocked.0)
    .execute(db)
    .await
    .expect("insert a block");
}

/// Sets the level of one privacy section of `user` directly, as the privacy route would (no
/// rate limit).
pub async fn set_privacy(db: &PgPool, user: UserId, scope: Scope, level: PrivacyLevel) {
    let column = match scope {
        Scope::Profile => "profile",
        Scope::Diary => "diary",
        Scope::Reviews => "reviews",
        Scope::Lists => "lists",
        Scope::Watchlist => "watchlist",
        Scope::Stats => "stats",
    };
    // Only the constant column name is formatted in; the values are bind parameters.
    let sql = format!(
        "INSERT INTO identity.privacy_settings (user_id, {column}) VALUES ($1, $2::identity.privacy_level)
         ON CONFLICT (user_id) DO UPDATE SET {column} = $2::identity.privacy_level"
    );
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(user.0)
        .bind(level.as_db())
        .execute(db)
        .await
        .expect("set a privacy level");
}

/// Turns off "Use my ratings for film twins" for `user` directly (FR-02.12).
pub async fn opt_out_of_twins(db: &PgPool, user: UserId) {
    sqlx::query(
        "INSERT INTO identity.privacy_settings (user_id, use_ratings_for_twins) VALUES ($1, false)
         ON CONFLICT (user_id) DO UPDATE SET use_ratings_for_twins = false",
    )
    .bind(user.0)
    .execute(db)
    .await
    .expect("opt out of film twins");
}

/// A match lookup for tests: the pairs added are matched, in either order. Bind it with
/// `svc.bind_relationships(Arc::new(matches.clone()))`, then `add` pairs at any time (clones
/// share them).
#[derive(Clone, Default)]
pub struct Matches(Arc<Mutex<HashSet<(UserId, UserId)>>>);

impl Matches {
    /// Matches `a` and `b` (a mutual, approved match).
    pub fn add(&self, a: UserId, b: UserId) {
        self.0
            .lock()
            .expect("matches lock")
            .insert((a.min(b), a.max(b)));
    }
}

#[async_trait::async_trait]
impl RelationshipLookup for Matches {
    async fn are_matched(&self, a: UserId, b: UserId) -> Result<bool, kernel::AppError> {
        Ok(self
            .0
            .lock()
            .expect("matches lock")
            .contains(&(a.min(b), a.max(b))))
    }
}

/// Gives `user` a role directly by SQL, without the audit row `AdminService::change_role`
/// writes. Takes effect on the next request.
pub async fn set_role(db: &PgPool, user: UserId, role: Role) {
    let role = match role {
        Role::User => "user",
        Role::Moderator => "moderator",
        Role::Admin => "admin",
    };
    sqlx::query("UPDATE identity.users SET role = $2::identity.role WHERE id = $1")
        .bind(user.0)
        .bind(role)
        .execute(db)
        .await
        .expect("update the role");
}

/// Gives `user` the password `password` directly (argon2id, as register stores it), without
/// the strength rule, the limit, the session revocation or the mail of a password change.
pub async fn set_password(db: &PgPool, user: UserId, password: &str) {
    let hash = crate::password::hash_password(password.to_owned())
        .await
        .expect("hash the password");
    let mut conn = db.acquire().await.expect("a connection");
    users::set_password_hash(&mut conn, user.0, &hash, OffsetDateTime::now_utc())
        .await
        .expect("store the password");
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
    svc.verify_email(crate::VerifyEmailInput {
        token: link_token(&mail),
        password: password.to_owned(),
        ip,
    })
    .await
    .expect("the link verifies");
    let mut conn = svc.inner.db.acquire().await.expect("a connection");
    let user = users::find_by_email(&mut conn, email.trim(), false)
        .await
        .expect("query")
        .expect("the user exists");
    user.user_id()
}
