//! Passkeys (identity auth spec §31; FR-01.16, UC-01.2 A2, UC-01.5 A3; SEC-68, SEC-ID-26…):
//! registration from settings, discoverable login without an e-mail, the ceremony's single-use
//! challenge, origin and RP binding, user verification, the counter, names, limits and removal.
//! A software authenticator (`identity::testing::TestAuthenticator`) plays the browser.

mod common;

use std::sync::Arc;

use common::*;
use identity::{
    IdentityService, PasskeyInfo, PasskeyLoginInput, PasskeyRegistrationInput, SessionClient,
    config::{IdentityConfig, PublicBaseUrl},
    mail::MemoryMailer,
    testing::{FixedClock, TestAuthenticator, log_in, register_and_verify, test_config},
};
use kernel::{Actor, AppError, EventBus};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

/// Google Password Manager's AAGUID (the passkey provider list in `domain.rs`).
const GOOGLE_PASSWORD_MANAGER: [u8; 16] = [
    0xea, 0x9b, 0x8d, 0x66, 0x4d, 0x01, 0x1d, 0x21, 0x3c, 0xe4, 0xb6, 0xb4, 0x8c, 0xb5, 0x75, 0xd4,
];

struct Fixture {
    svc: IdentityService,
    mailer: Arc<MemoryMailer>,
    clock: FixedClock,
}

fn fixture(db: &PgPool) -> Fixture {
    let mailer = Arc::new(MemoryMailer::default());
    let clock = FixedClock::default();
    let svc = IdentityService::new(
        db.clone(),
        test_config(),
        mailer.clone(),
        EventBus::default(),
    )
    .with_clock(Arc::new(clock.clone()));
    Fixture { svc, mailer, clock }
}

impl Fixture {
    async fn user(&self, name: &str) -> Actor {
        let email = format!("{name}@solaris.test");
        register_and_verify(&self.svc, &self.mailer, &email, name, PASSWORD).await;
        log_in(&self.svc, &email, PASSWORD).await
    }

    /// Adds a passkey of `auth` to `actor`'s account, named `name` (or the default).
    async fn add(
        &self,
        actor: &Actor,
        auth: &mut TestAuthenticator,
        name: Option<&str>,
    ) -> Result<PasskeyInfo, AppError> {
        let challenge = self.svc.start_passkey_registration(actor).await?;
        let credential = auth.register(&challenge.options);
        self.svc
            .finish_passkey_registration(
                actor,
                PasskeyRegistrationInput {
                    challenge_id: challenge.challenge_id,
                    credential,
                    name: name.map(str::to_owned),
                },
            )
            .await
    }

    /// A login challenge answered by `auth`: the input of `finish_passkey_login`.
    async fn login_input(&self, auth: &mut TestAuthenticator) -> PasskeyLoginInput {
        let challenge = self.svc.start_passkey_login(ip(1)).await.unwrap();
        PasskeyLoginInput {
            challenge_id: challenge.challenge_id,
            credential: auth.login(&challenge.options),
            user_agent: Some("Firefox".to_owned()),
            ip: ip(1),
        }
    }

    async fn log_in_with(&self, auth: &mut TestAuthenticator) -> Result<Uuid, AppError> {
        let input = self.login_input(auth).await;
        self.svc
            .finish_passkey_login(input)
            .await
            .map(|tokens| tokens.user.id)
    }
}

async fn sessions(db: &PgPool, user: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM identity.sessions WHERE user_id = $1")
        .bind(user)
        .fetch_one(db)
        .await
        .unwrap()
}

/// `result` is the error `pattern` (`AppError` has no `PartialEq`).
macro_rules! assert_err {
    ($result:expr, $pattern:pat) => {{
        let result = $result;
        assert!(
            matches!(result, Err($pattern)),
            "expected {}, got {:?}",
            stringify!($pattern),
            result.as_ref().err()
        );
    }};
}

fn input_with(challenge: Uuid, credential: Value) -> PasskeyRegistrationInput {
    PasskeyRegistrationInput {
        challenge_id: challenge,
        credential,
        name: None,
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn registers_and_logs_in_without_an_email(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    let mut auth = TestAuthenticator::new();

    let added = f.add(&ada, &mut auth, Some("MacBook Pro")).await.unwrap();
    assert_eq!(added.name, "MacBook Pro");
    assert_eq!(added.last_used_at, None);
    assert_eq!(f.svc.me(&ada).await.unwrap().passkey_count, 1);

    // The login challenge names nobody: the browser picks the passkey.
    let input = f.login_input(&mut auth).await;
    let tokens = f.svc.finish_passkey_login(input).await.unwrap();
    assert_eq!(tokens.user.id, ada.id.0);
    assert_eq!(tokens.user.passkey_count, 1);
    // A real session: the access token resolves.
    use kernel::ActorResolver;
    assert_eq!(
        f.svc.resolve(&tokens.access_token).await.unwrap().id,
        ada.id
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn registration_asks_for_a_discoverable_credential_with_user_verification(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    let mut auth = TestAuthenticator::new();
    f.add(&ada, &mut auth, None).await.unwrap();

    let options = f
        .svc
        .start_passkey_registration(&ada)
        .await
        .unwrap()
        .options;
    let public_key = &options["publicKey"];
    assert_eq!(public_key["rp"]["id"], "localhost");
    assert_eq!(public_key["rp"]["name"], "Solaris");
    assert_eq!(public_key["user"]["name"], "ada@solaris.test");
    assert_eq!(public_key["user"]["displayName"], "@ada");
    assert_eq!(public_key["attestation"], "none");
    let selection = &public_key["authenticatorSelection"];
    assert_eq!(selection["residentKey"], "required");
    assert_eq!(selection["requireResidentKey"], true);
    assert_eq!(selection["userVerification"], "required");
    // The passkey already added is excluded, so the browser does not add it twice.
    let excluded = public_key["excludeCredentials"].as_array().unwrap();
    assert_eq!(excluded.len(), 1);

    let login = f.svc.start_passkey_login(ip(1)).await.unwrap().options;
    assert_eq!(login["publicKey"]["userVerification"], "required");
    assert!(
        login["publicKey"]["allowCredentials"]
            .as_array()
            .is_none_or(Vec::is_empty),
        "{login}"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_challenge_is_single_use(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    let mut auth = TestAuthenticator::new();
    f.add(&ada, &mut auth, None).await.unwrap();

    let input = f.login_input(&mut auth).await;
    let replay = PasskeyLoginInput {
        challenge_id: input.challenge_id,
        credential: input.credential.clone(),
        user_agent: None,
        ip: ip(1),
    };
    f.svc.finish_passkey_login(input).await.unwrap();
    assert_err!(
        f.svc.finish_passkey_login(replay).await,
        AppError::Unauthorized
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_replayed_registration_adds_nothing(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    let mut auth = TestAuthenticator::new();
    let challenge = f.svc.start_passkey_registration(&ada).await.unwrap();
    let credential = auth.register(&challenge.options);
    f.svc
        .finish_passkey_registration(&ada, input_with(challenge.challenge_id, credential.clone()))
        .await
        .unwrap();
    assert!(matches!(
        f.svc
            .finish_passkey_registration(&ada, input_with(challenge.challenge_id, credential))
            .await,
        Err(AppError::Validation(_))
    ));
    assert_eq!(f.svc.passkeys(&ada).await.unwrap().len(), 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_expired_challenge_is_refused(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    let mut auth = TestAuthenticator::new();
    let challenge = f.svc.start_passkey_registration(&ada).await.unwrap();
    let credential = auth.register(&challenge.options);
    f.clock.advance(5 * 60 + 1);
    assert!(matches!(
        f.svc
            .finish_passkey_registration(&ada, input_with(challenge.challenge_id, credential))
            .await,
        Err(AppError::Validation(_))
    ));
    assert!(f.svc.passkeys(&ada).await.unwrap().is_empty());

    f.add(&ada, &mut auth, None).await.unwrap();
    let input = f.login_input(&mut auth).await;
    f.clock.advance(5 * 60 + 1);
    assert_err!(
        f.svc.finish_passkey_login(input).await,
        AppError::Unauthorized
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_login_challenge_cannot_finish_a_registration(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    let mut auth = TestAuthenticator::new();
    let login = f.svc.start_passkey_login(ip(1)).await.unwrap();
    let registration = f.svc.start_passkey_registration(&ada).await.unwrap();
    let credential = auth.register(&registration.options);
    assert!(matches!(
        f.svc
            .finish_passkey_registration(&ada, input_with(login.challenge_id, credential))
            .await,
        Err(AppError::Validation(_))
    ));

    // And a registration challenge cannot finish a login.
    f.add(&ada, &mut auth, None).await.unwrap();
    let registration = f.svc.start_passkey_registration(&ada).await.unwrap();
    let mut input = f.login_input(&mut auth).await;
    input.challenge_id = registration.challenge_id;
    assert_err!(
        f.svc.finish_passkey_login(input).await,
        AppError::Unauthorized
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn another_users_registration_challenge_is_refused(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    let bob = f.user("bob").await;
    let mut auth = TestAuthenticator::new();
    let challenge = f.svc.start_passkey_registration(&ada).await.unwrap();
    let credential = auth.register(&challenge.options);

    assert!(matches!(
        f.svc
            .finish_passkey_registration(
                &bob,
                input_with(challenge.challenge_id, credential.clone())
            )
            .await,
        Err(AppError::Validation(_))
    ));
    assert!(f.svc.passkeys(&bob).await.unwrap().is_empty());
    // Bob's try did not use up Ada's challenge.
    f.svc
        .finish_passkey_registration(&ada, input_with(challenge.challenge_id, credential))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_wrong_origin_is_refused(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    let mut phished = TestAuthenticator::new().with_origin("https://solaris-login.example");
    assert!(matches!(
        f.add(&ada, &mut phished, None).await,
        Err(AppError::Validation(_))
    ));

    let mut auth = TestAuthenticator::new();
    f.add(&ada, &mut auth, None).await.unwrap();
    for origin in ["https://solaris-login.example", "http://localhost:3000"] {
        auth.set_origin(origin);
        assert_err!(f.log_in_with(&mut auth).await, AppError::Unauthorized);
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_wrong_rp_id_is_refused(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    let mut other_site = TestAuthenticator::new().with_rp_id("example.com");
    assert!(matches!(
        f.add(&ada, &mut other_site, None).await,
        Err(AppError::Validation(_))
    ));

    let mut auth = TestAuthenticator::new();
    f.add(&ada, &mut auth, None).await.unwrap();
    auth.set_rp_id("example.com");
    assert_err!(f.log_in_with(&mut auth).await, AppError::Unauthorized);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn without_user_verification_is_refused(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    let mut auth = TestAuthenticator::new();
    auth.set_user_verification(false);
    assert!(matches!(
        f.add(&ada, &mut auth, None).await,
        Err(AppError::Validation(_))
    ));

    auth.set_user_verification(true);
    f.add(&ada, &mut auth, None).await.unwrap();
    auth.set_user_verification(false);
    assert_err!(f.log_in_with(&mut auth).await, AppError::Unauthorized);
}

#[sqlx::test(migrations = "../../db/migrations")]
#[tracing_test::traced_test]
async fn a_counter_that_goes_back_is_refused_and_logged_without_secrets(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    let mut auth = TestAuthenticator::new();
    let added = f.add(&ada, &mut auth, None).await.unwrap();
    f.log_in_with(&mut auth).await.unwrap(); // counter 1
    f.log_in_with(&mut auth).await.unwrap(); // counter 2

    // A clone of the authenticator still at 1 sends 2 again.
    auth.set_counter(1);
    let input = f.login_input(&mut auth).await;
    let credential = input.credential.to_string();
    let sessions_before = sessions(&db, ada.id.0).await;
    assert_err!(
        f.svc.finish_passkey_login(input).await,
        AppError::Unauthorized
    );
    assert_eq!(sessions(&db, ada.id.0).await, sessions_before);
    assert!(logs_contain("passkey counter went backwards"));
    assert!(logs_contain(&added.id.to_string()));
    assert!(!logs_contain(&credential));
    assert!(!logs_contain("ada@solaris.test"));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_synced_passkey_that_always_counts_zero_keeps_working(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    let mut auth = TestAuthenticator::new().without_counter();
    f.add(&ada, &mut auth, None).await.unwrap();
    for _ in 0..2 {
        assert_eq!(f.log_in_with(&mut auth).await.unwrap(), ada.id.0);
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_unknown_passkey_is_unauthorized(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    // Made for this site, but its registration never finished: the server does not know it.
    let mut unknown = TestAuthenticator::new();
    let challenge = f.svc.start_passkey_registration(&ada).await.unwrap();
    unknown.register(&challenge.options);
    assert_err!(f.log_in_with(&mut unknown).await, AppError::Unauthorized);

    // The same answer as a bad signature: nothing tells the two apart.
    let mut auth = TestAuthenticator::new();
    f.add(&ada, &mut auth, None).await.unwrap();
    let mut input = f.login_input(&mut auth).await;
    input.credential["response"]["signature"] = Value::from("MEQCIDtV");
    assert_err!(
        f.svc.finish_passkey_login(input).await,
        AppError::Unauthorized
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_user_handle_of_another_account_is_refused(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    let bob = f.user("bob").await;
    let mut auth = TestAuthenticator::new();
    f.add(&ada, &mut auth, None).await.unwrap();
    auth.present_as(bob.id.0);
    assert_err!(f.log_in_with(&mut auth).await, AppError::Unauthorized);
    assert_eq!(sessions(&db, bob.id.0).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn suspended_user_gets_account_suspended_and_no_session(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    let mut auth = TestAuthenticator::new();
    f.add(&ada, &mut auth, None).await.unwrap();
    suspend(&db, ada.id.0).await;
    // The fixture starts at the database's `now()`; the service's clock is fixed (CLAUDE.md).
    f.clock.advance(60);
    let before = sessions(&db, ada.id.0).await;
    assert_err!(f.log_in_with(&mut auth).await, AppError::AccountSuspended);
    assert_eq!(sessions(&db, ada.id.0).await, before);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_mobile_login_is_an_app_session(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    let mut auth = TestAuthenticator::new();
    f.add(&ada, &mut auth, None).await.unwrap();
    let input = f.login_input(&mut auth).await;
    let tokens = f
        .svc
        .finish_passkey_login_from(SessionClient::Mobile, input)
        .await
        .unwrap();
    let client: String = sqlx::query_scalar("SELECT client FROM identity.sessions WHERE id = $1")
        .bind(tokens.session.0)
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(client, "mobile");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removed_passkey_no_longer_logs_in(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    let mut auth = TestAuthenticator::new();
    let added = f.add(&ada, &mut auth, None).await.unwrap();
    f.svc.remove_passkey(&ada, added.id).await.unwrap();
    assert_eq!(f.svc.me(&ada).await.unwrap().passkey_count, 0);
    assert_err!(f.log_in_with(&mut auth).await, AppError::Unauthorized);
    // Removing it again: it is gone.
    assert_err!(
        f.svc.remove_passkey(&ada, added.id).await,
        AppError::NotFound
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn others_passkeys_are_not_found(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    let bob = f.user("bob").await;
    let added = f
        .add(&ada, &mut TestAuthenticator::new(), None)
        .await
        .unwrap();
    assert_err!(
        f.svc.rename_passkey(&bob, added.id, "Mine").await,
        AppError::NotFound
    );
    assert_err!(
        f.svc.remove_passkey(&bob, added.id).await,
        AppError::NotFound
    );
    assert!(f.svc.passkeys(&bob).await.unwrap().is_empty());
    assert_eq!(f.svc.passkeys(&ada).await.unwrap()[0].name, added.name);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn names_are_trimmed_and_checked(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    let added = f
        .add(&ada, &mut TestAuthenticator::new(), Some("  Pixel 8 "))
        .await
        .unwrap();
    assert_eq!(added.name, "Pixel 8");

    for bad in ["", "   ", "Pixel\u{7}8", &"x".repeat(65)] {
        assert!(
            matches!(
                f.svc.rename_passkey(&ada, added.id, bad).await,
                Err(AppError::Validation(_))
            ),
            "{bad:?}"
        );
    }
    let long = "é".repeat(64);
    assert_eq!(
        f.svc
            .rename_passkey(&ada, added.id, &long)
            .await
            .unwrap()
            .name,
        long
    );
    // A bad name at registration adds nothing.
    assert!(matches!(
        f.add(&ada, &mut TestAuthenticator::new(), Some("\n")).await,
        Err(AppError::Validation(_))
    ));
    assert_eq!(f.svc.passkeys(&ada).await.unwrap().len(), 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_default_name_is_the_provider_or_passkey(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    let google = f
        .add(
            &ada,
            &mut TestAuthenticator::new().with_aaguid(GOOGLE_PASSWORD_MANAGER),
            None,
        )
        .await
        .unwrap();
    assert_eq!(google.name, "Google Password Manager");
    assert_eq!(google.provider.as_deref(), Some("Google Password Manager"));

    let unknown = f
        .add(&ada, &mut TestAuthenticator::new(), None)
        .await
        .unwrap();
    assert_eq!(unknown.name, "Passkey");
    assert_eq!(unknown.provider, None);

    // Newest first.
    let names: Vec<_> = f
        .svc
        .passkeys(&ada)
        .await
        .unwrap()
        .into_iter()
        .map(|passkey| passkey.id)
        .collect();
    assert_eq!(names, [unknown.id, google.id]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn at_most_ten_passkeys(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    for n in 0..9u8 {
        sqlx::query(
            "INSERT INTO identity.passkeys (id, user_id, credential_id, passkey, name)
             VALUES (gen_random_uuid(), $1, $2, '{}'::jsonb, 'Old')",
        )
        .bind(ada.id.0)
        .bind(vec![n; 16])
        .execute(&db)
        .await
        .unwrap();
    }
    // Two ceremonies started at nine: only one may finish.
    let mut first = TestAuthenticator::new();
    let mut second = TestAuthenticator::new();
    let a = f.svc.start_passkey_registration(&ada).await.unwrap();
    let b = f.svc.start_passkey_registration(&ada).await.unwrap();
    let a_credential = first.register(&a.options);
    let b_credential = second.register(&b.options);
    f.svc
        .finish_passkey_registration(&ada, input_with(a.challenge_id, a_credential))
        .await
        .unwrap();
    assert!(matches!(
        f.svc
            .finish_passkey_registration(&ada, input_with(b.challenge_id, b_credential))
            .await,
        Err(AppError::Conflict(_))
    ));
    assert!(matches!(
        f.svc.start_passkey_registration(&ada).await,
        Err(AppError::Conflict(_))
    ));
    assert_eq!(f.svc.me(&ada).await.unwrap().passkey_count, 10);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn login_start_is_rate_limited(db: PgPool) {
    let f = fixture(&db);
    for _ in 0..30 {
        f.svc.start_passkey_login(ip(7)).await.unwrap();
    }
    assert!(matches!(
        f.svc.start_passkey_login(ip(7)).await,
        Err(AppError::RateLimited { .. })
    ));
    // Another address has its own budget.
    f.svc.start_passkey_login(ip(8)).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn registration_start_is_rate_limited(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    for _ in 0..10 {
        f.svc.start_passkey_registration(&ada).await.unwrap();
    }
    assert!(matches!(
        f.svc.start_passkey_registration(&ada).await,
        Err(AppError::RateLimited { .. })
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn renames_and_removals_are_rate_limited(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    let added = f
        .add(&ada, &mut TestAuthenticator::new(), None)
        .await
        .unwrap();
    for n in 0..30 {
        f.svc
            .rename_passkey(&ada, added.id, &format!("Laptop {n}"))
            .await
            .unwrap();
    }
    assert!(matches!(
        f.svc.remove_passkey(&ada, added.id).await,
        Err(AppError::RateLimited { .. })
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn logout_all_keeps_passkeys(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    let mut auth = TestAuthenticator::new();
    f.add(&ada, &mut auth, None).await.unwrap();
    f.svc.logout_all(&ada).await.unwrap();
    assert_eq!(f.log_in_with(&mut auth).await.unwrap(), ada.id.0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_login_is_recorded_as_last_used(db: PgPool) {
    let f = fixture(&db);
    let ada = f.user("ada").await;
    let mut auth = TestAuthenticator::new();
    f.add(&ada, &mut auth, None).await.unwrap();
    f.clock.advance(60);
    f.log_in_with(&mut auth).await.unwrap();
    let listed = &f.svc.passkeys(&ada).await.unwrap()[0];
    let used = listed.last_used_at.expect("recorded");
    assert!(used > listed.created_at);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn passkeys_are_off_for_an_ip_host(db: PgPool) {
    // WebAuthn refuses IP addresses as relying party ids.
    let config = IdentityConfig {
        public_base_url: PublicBaseUrl::parse("http://127.0.0.1:8080").unwrap(),
        ..test_config()
    };
    let mailer = Arc::new(MemoryMailer::default());
    let svc = IdentityService::new(db.clone(), config, mailer.clone(), EventBus::default());
    assert!(!svc.passkeys_enabled());
    assert!(fixture(&db).svc.passkeys_enabled());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let ada = log_in(&svc, "ada@solaris.test", PASSWORD).await;

    assert_err!(svc.start_passkey_login(ip(1)).await, AppError::NotFound);
    assert_err!(
        svc.start_passkey_registration(&ada).await,
        AppError::NotFound
    );
    assert_err!(svc.passkeys(&ada).await, AppError::NotFound);
}
