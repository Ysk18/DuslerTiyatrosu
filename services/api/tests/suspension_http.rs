//! A suspension takes effect on the next request (FR-02.2, FR-02.10): `IdentityService::suspend`
//! deletes no session, yet the suspended user's next API call answers
//! `403 account_suspended`. The suspend routes come with moderation (#124) and admin-api.

use std::net::IpAddr;
use std::sync::Arc;

use api::AppState;
use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use identity::{LoginInput, mail::MemoryMailer, testing};
use kernel::{Actor, Role, SessionId};
use serde_json::Value;
use sqlx::PgPool;
use time::{Duration, OffsetDateTime};
use tower::ServiceExt;
use uuid::Uuid;

const PASSWORD: &str = "correct horse battery staple";

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_next_request_of_a_suspended_user_is_403(db: PgPool) {
    let mailer = Arc::new(MemoryMailer::default());
    let state = AppState::new(db.clone(), testing::test_config(), mailer.clone());
    let ada = testing::register_and_verify(
        &state.identity,
        &mailer,
        "ada@solaris.test",
        "ada",
        PASSWORD,
    )
    .await;
    let token = state
        .identity
        .login(LoginInput {
            email: "ada@solaris.test".to_owned(),
            password: PASSWORD.to_owned(),
            user_agent: None,
            ip: IpAddr::from([10, 0, 0, 1]),
        })
        .await
        .unwrap()
        .access_token;
    let moderator = testing::user(&db).await;
    testing::set_role(&db, moderator, Role::Moderator).await;
    let moderator = Actor {
        id: moderator,
        role: Role::Moderator,
        session: SessionId(Uuid::now_v7()),
    };
    let identity = state.identity.clone();
    let app = api::app(state);
    let me = || {
        Request::get("/api/auth/me")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap()
    };
    assert_eq!(
        app.clone().oneshot(me()).await.unwrap().status(),
        StatusCode::OK
    );

    identity
        .suspend(
            &moderator,
            ada,
            "Spam.",
            Some(OffsetDateTime::now_utc() + Duration::days(7)),
        )
        .await
        .unwrap();

    let response = app.oneshot(me()).await.unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["error"]["code"], "account_suspended");
}
