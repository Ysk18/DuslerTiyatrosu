//! The accounts migration (identity auth spec §5): constraints, cascades and the `SET NULL` +
//! name snapshot rule for records about other people (ADR 0020).

use sqlx::PgPool;
use uuid::Uuid;

async fn insert_user(db: &PgPool, email: &str, username: &str, role: &str) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO identity.users (id, email, username, password_hash, role, email_verified_at)
         VALUES ($1, $2, $3, 'phc', $4::identity.role, now())",
    )
    .bind(id)
    .bind(email)
    .bind(username)
    .bind(role)
    .execute(db)
    .await
    .unwrap();
    id
}

async fn count(db: &PgPool, table: &str, user: Uuid) -> i64 {
    let sql = match table {
        "refresh_tokens" => "SELECT count(*) FROM identity.refresh_tokens r
                             JOIN identity.sessions s ON s.id = r.session_id WHERE s.user_id = $1"
            .to_owned(),
        other => format!("SELECT count(*) FROM identity.{other} WHERE user_id = $1"),
    };
    // `table` comes from the fixed list in the tests below.
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(user)
        .fetch_one(db)
        .await
        .unwrap()
}

/// 32 random bytes, the size of a SHA-256 token hash.
fn hash() -> Vec<u8> {
    [Uuid::now_v7().into_bytes(), Uuid::now_v7().into_bytes()].concat()
}

async fn fill(db: &PgPool, user: Uuid, by: Uuid) {
    let session = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO identity.sessions (id, user_id, expires_at) VALUES ($1, $2, now() + interval '90 days')",
    )
    .bind(session)
    .bind(user)
    .execute(db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO identity.refresh_tokens (id, session_id, token_hash, expires_at)
         VALUES ($1, $2, $3, now() + interval '30 days')",
    )
    .bind(Uuid::now_v7())
    .bind(session)
    .bind(hash())
    .execute(db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO identity.email_tokens (id, user_id, kind, token_hash, expires_at)
         VALUES ($1, $2, 'verify_email', $3, now() + interval '1 day')",
    )
    .bind(Uuid::now_v7())
    .bind(user)
    .bind(hash())
    .execute(db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO identity.suspensions (id, user_id, reason, suspended_by, suspended_by_name)
         VALUES ($1, $2, 'spam', $3, 'admin')",
    )
    .bind(Uuid::now_v7())
    .bind(user)
    .bind(by)
    .execute(db)
    .await
    .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn migrations_create_the_accounts_schema(db: PgPool) {
    let admin = insert_user(&db, "admin@solaris.test", "admin", "admin").await;
    let ada = insert_user(&db, "Ada@Solaris.test", "ada", "user").await;
    fill(&db, ada, admin).await;

    for table in ["sessions", "refresh_tokens", "email_tokens", "suspensions"] {
        assert_eq!(count(&db, table, ada).await, 1, "{table}");
    }

    // E-mail and username are unique regardless of case (citext).
    let duplicate = sqlx::query(
        "INSERT INTO identity.users (id, email, username) VALUES ($1, 'ada@SOLARIS.TEST', 'other')",
    )
    .bind(Uuid::now_v7())
    .execute(&db)
    .await
    .unwrap_err();
    assert_eq!(
        duplicate.as_database_error().unwrap().code().as_deref(),
        Some("23505")
    );
    let duplicate = sqlx::query(
        "INSERT INTO identity.users (id, email, username) VALUES ($1, 'x@solaris.test', 'ada')",
    )
    .bind(Uuid::now_v7())
    .execute(&db)
    .await
    .unwrap_err();
    assert_eq!(
        duplicate.as_database_error().unwrap().code().as_deref(),
        Some("23505")
    );

    // Deleting the user removes everything that belongs to them.
    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(ada)
        .execute(&db)
        .await
        .unwrap();
    for table in ["sessions", "refresh_tokens", "email_tokens", "suspensions"] {
        assert_eq!(count(&db, table, ada).await, 0, "{table}");
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn records_about_others_keep_the_name_of_a_deleted_user(db: PgPool) {
    let admin = insert_user(&db, "admin@solaris.test", "admin", "admin").await;
    let ada = insert_user(&db, "ada@solaris.test", "ada", "user").await;
    fill(&db, ada, admin).await;

    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(admin)
        .execute(&db)
        .await
        .unwrap();

    let (by, name): (Option<Uuid>, Option<String>) = sqlx::query_as(
        "SELECT suspended_by, suspended_by_name FROM identity.suspensions WHERE user_id = $1",
    )
    .bind(ada)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(by, None);
    assert_eq!(name.as_deref(), Some("admin"));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn every_foreign_key_column_is_indexed(db: PgPool) {
    // db/CLAUDE.md: deleting a user looks up every row that points at it.
    let unindexed: Vec<String> = sqlx::query_scalar(
        "SELECT c.conrelid::regclass::text || '.' || a.attname
           FROM pg_constraint c
           JOIN pg_attribute a ON a.attrelid = c.conrelid AND a.attnum = c.conkey[1]
          WHERE c.contype = 'f'
            AND c.connamespace = 'identity'::regnamespace
            AND NOT EXISTS (
                SELECT 1 FROM pg_index i
                 WHERE i.indrelid = c.conrelid AND i.indkey[0] = c.conkey[1])",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    assert!(
        unindexed.is_empty(),
        "unindexed foreign keys: {unindexed:?}"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn usernames_are_stored_lowercase_only(db: PgPool) {
    // citext's `~` matches case-insensitively; the CHECK must compare the text itself.
    let result = sqlx::query(
        "INSERT INTO identity.users (id, email, username) VALUES ($1, 'x@solaris.test', 'ADA')",
    )
    .bind(Uuid::now_v7())
    .execute(&db)
    .await
    .unwrap_err();
    assert_eq!(
        result.as_database_error().unwrap().code().as_deref(),
        Some("23514")
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_user_starts_in_turkey_and_the_country_is_two_capital_letters(db: PgPool) {
    // FR-05.10: Turkey by default; the CHECK backs the domain rule (#75).
    let ada = insert_user(&db, "ada@solaris.test", "ada", "user").await;
    let country: String = sqlx::query_scalar("SELECT country FROM identity.users WHERE id = $1")
        .bind(ada)
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(country, "TR");
    for bad in ["de", "DEU", "D", ""] {
        let result = sqlx::query("UPDATE identity.users SET country = $2 WHERE id = $1")
            .bind(ada)
            .bind(bad)
            .execute(&db)
            .await
            .unwrap_err();
        assert_eq!(
            result.as_database_error().unwrap().code().as_deref(),
            Some("23514"),
            "{bad:?}"
        );
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_google_identity_belongs_to_one_user_and_goes_with_it(db: PgPool) {
    let ada = insert_user(&db, "ada@solaris.test", "ada", "user").await;
    let baran = insert_user(&db, "baran@solaris.test", "baran", "user").await;
    let link = |user: Uuid, provider: &'static str, subject: &'static str| {
        let db = db.clone();
        async move {
            sqlx::query(
                "INSERT INTO identity.oauth_identities (provider, subject, user_id, email, created_at)
                 VALUES ($1, $2, $3, 'g@gmail.test', now())",
            )
            .bind(provider)
            .bind(subject)
            .bind(user)
            .execute(&db)
            .await
        }
    };
    link(ada, "google", "1").await.unwrap();
    // One Solaris account per Google account, one Google account per Solaris account.
    let code = |result: Result<_, sqlx::Error>| {
        result
            .unwrap_err()
            .as_database_error()
            .unwrap()
            .code()
            .map(|code| code.into_owned())
    };
    assert_eq!(
        code(link(baran, "google", "1").await).as_deref(),
        Some("23505")
    );
    assert_eq!(
        code(link(ada, "google", "2").await).as_deref(),
        Some("23505")
    );
    // Only known providers.
    assert_eq!(
        code(link(baran, "github", "3").await).as_deref(),
        Some("23514")
    );

    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(ada)
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(count(&db, "oauth_identities", ada).await, 0);
}

async fn insert_passkey(db: &PgPool, user: Uuid, credential_id: &[u8]) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO identity.passkeys (id, user_id, credential_id, passkey, name)
         VALUES ($1, $2, $3, '{}'::jsonb, 'MacBook Pro')",
    )
    .bind(Uuid::now_v7())
    .bind(user)
    .bind(credential_id)
    .execute(db)
    .await
    .map(drop)
}

async fn insert_challenge(db: &PgPool, user: Option<Uuid>, kind: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO identity.webauthn_challenges (id, user_id, kind, state, expires_at)
         VALUES ($1, $2, $3, '{}'::jsonb, now() + interval '5 minutes')",
    )
    .bind(Uuid::now_v7())
    .bind(user)
    .bind(kind)
    .execute(db)
    .await
    .map(drop)
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn passkeys_and_challenges_go_with_the_account(db: PgPool) {
    // auth-passkey (spec §5, §31): a passkey and a registration challenge are the user's own data.
    let ada = insert_user(&db, "ada@solaris.test", "ada", "user").await;
    insert_passkey(&db, ada, b"credential-1").await.unwrap();
    insert_challenge(&db, Some(ada), "register").await.unwrap();
    // A login challenge belongs to nobody yet.
    insert_challenge(&db, None, "login").await.unwrap();
    assert_eq!(count(&db, "passkeys", ada).await, 1);
    assert_eq!(count(&db, "webauthn_challenges", ada).await, 1);

    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(ada)
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(count(&db, "passkeys", ada).await, 0);
    assert_eq!(count(&db, "webauthn_challenges", ada).await, 0);
    let login_challenges: i64 =
        sqlx::query_scalar("SELECT count(*) FROM identity.webauthn_challenges")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(login_challenges, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_credential_belongs_to_one_passkey_and_kinds_and_names_are_checked(db: PgPool) {
    let ada = insert_user(&db, "ada@solaris.test", "ada", "user").await;
    let bob = insert_user(&db, "bob@solaris.test", "bob", "user").await;
    insert_passkey(&db, ada, b"credential-1").await.unwrap();
    let duplicate = insert_passkey(&db, bob, b"credential-1").await.unwrap_err();
    assert_eq!(
        duplicate.as_database_error().unwrap().code().as_deref(),
        Some("23505")
    );

    let other_kind = insert_challenge(&db, None, "reset").await.unwrap_err();
    assert_eq!(
        other_kind.as_database_error().unwrap().code().as_deref(),
        Some("23514")
    );
    for name in ["", &"x".repeat(65)] {
        let bad = sqlx::query(
            "INSERT INTO identity.passkeys (id, user_id, credential_id, passkey, name)
             VALUES ($1, $2, $3, '{}'::jsonb, $4)",
        )
        .bind(Uuid::now_v7())
        .bind(ada)
        .bind(Uuid::now_v7().into_bytes().as_slice())
        .bind(name)
        .execute(&db)
        .await
        .unwrap_err();
        assert_eq!(
            bad.as_database_error().unwrap().code().as_deref(),
            Some("23514"),
            "{name:?}"
        );
    }
}
