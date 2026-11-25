#![allow(dead_code, reason = "each test file uses a different subset")]

use std::net::IpAddr;

use identity::{IdentityService, RegisterInput};
use sqlx::PgPool;
use uuid::Uuid;

pub const PASSWORD: &str = "correct horse battery staple";

pub fn ip(last: u8) -> IpAddr {
    IpAddr::from([198, 51, 100, last])
}

pub fn input(email: &str, username: &str) -> RegisterInput {
    RegisterInput {
        email: email.to_owned(),
        username: username.to_owned(),
        password: PASSWORD.to_owned(),
        ip: ip(1),
    }
}

pub async fn user_count(db: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM identity.users")
        .fetch_one(db)
        .await
        .unwrap()
}

pub async fn is_verified(db: &PgPool, email: &str) -> bool {
    sqlx::query_scalar("SELECT email_verified_at IS NOT NULL FROM identity.users WHERE email = $1")
        .bind(email)
        .fetch_one(db)
        .await
        .unwrap()
}

pub async fn user_id(db: &PgPool, email: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM identity.users WHERE email = $1")
        .bind(email)
        .fetch_one(db)
        .await
        .unwrap()
}

pub async fn register(svc: &IdentityService, email: &str, username: &str) {
    svc.register(input(email, username)).await.unwrap();
}

pub fn login_input(email: &str, password: &str) -> identity::LoginInput {
    identity::LoginInput {
        email: email.to_owned(),
        password: password.to_owned(),
        user_agent: Some("tests".to_owned()),
        ip: ip(1),
    }
}

pub async fn suspend(db: &PgPool, user: Uuid) {
    sqlx::query("INSERT INTO identity.suspensions (id, user_id, reason) VALUES ($1, $2, 'test')")
        .bind(Uuid::now_v7())
        .bind(user)
        .execute(db)
        .await
        .unwrap();
}

/// Waits until at least `n` backends of this database wait for a lock (a race test has parked
/// its requests where it wants them). Panics after 10 seconds.
pub async fn wait_for_lock_waiters(db: &PgPool, n: i64) {
    for _ in 0..1000 {
        let waiting: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_stat_activity
              WHERE datname = current_database() AND wait_event_type = 'Lock'",
        )
        .fetch_one(db)
        .await
        .unwrap();
        if waiting >= n {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!("fewer than {n} backends waited for a lock");
}

/// Parks every new session row (login, hand-off redeem) inside its transaction until the
/// returned transaction ends: a trigger waits for an advisory lock that the transaction holds.
pub async fn park_session_inserts(db: &PgPool) -> sqlx::Transaction<'static, sqlx::Postgres> {
    sqlx::query(
        "CREATE FUNCTION identity.park_session_insert() RETURNS trigger
         LANGUAGE plpgsql SET search_path = '' AS $$
         BEGIN PERFORM pg_advisory_xact_lock(4242); RETURN NEW; END $$",
    )
    .execute(db)
    .await
    .unwrap();
    sqlx::query(
        "CREATE TRIGGER park_session_insert BEFORE INSERT ON identity.sessions
         FOR EACH ROW EXECUTE FUNCTION identity.park_session_insert()",
    )
    .execute(db)
    .await
    .unwrap();
    let mut holder = db.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock(4242)")
        .execute(&mut *holder)
        .await
        .unwrap();
    holder
}

/// Waits until `task` finished or at least `n` backends wait for a lock (2 seconds at most).
pub async fn finished_or_waiting<T>(db: &PgPool, task: &tokio::task::JoinHandle<T>, n: i64) {
    for _ in 0..200 {
        let waiting: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_stat_activity
              WHERE datname = current_database() AND wait_event_type = 'Lock'",
        )
        .fetch_one(db)
        .await
        .unwrap();
        if task.is_finished() || waiting >= n {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
}
