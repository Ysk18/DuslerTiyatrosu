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
