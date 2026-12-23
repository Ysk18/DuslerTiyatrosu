//! Account deletion across areas over HTTP (FR-01.19, FR-11.7; ADR 0023, SEC-ID-14): the state
//! wires chat's deletion step into identity, so deleting an owner hands their room over.

use std::net::IpAddr;
use std::sync::Arc;

use api::AppState;
use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use chat::{NewRoom, RoomKind, RoomRole};
use identity::{LoginInput, mail::MemoryMailer, testing};
use kernel::{Actor, ActorResolver};
use serde_json::json;
use sqlx::PgPool;
use tower::ServiceExt;

const PASSWORD: &str = "correct horse battery staple";

/// Registers and logs in `name`; returns its access token and its `Actor`.
async fn member(state: &AppState, mailer: &MemoryMailer, name: &str) -> (String, Actor) {
    let email = format!("{name}@solaris.test");
    testing::register_and_verify(&state.identity, mailer, &email, name, PASSWORD).await;
    let tokens = state
        .identity
        .login(LoginInput {
            email,
            password: PASSWORD.to_owned(),
            user_agent: None,
            ip: IpAddr::from([10, 0, 0, 1]),
        })
        .await
        .unwrap();
    let actor = state.identity.resolve(&tokens.access_token).await.unwrap();
    (tokens.access_token, actor)
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn deleting_an_owner_over_http_hands_the_room_over(db: PgPool) {
    let mailer = Arc::new(MemoryMailer::default());
    let state = AppState::new(db, testing::test_config(), mailer.clone());
    let (token, owner) = member(&state, &mailer, "ada").await;
    let (_, baran) = member(&state, &mailer, "baran").await;
    let room = state
        .chat
        .create_room(
            &owner,
            NewRoom {
                kind: RoomKind::Private,
                name: "Friday films".into(),
                description: None,
            },
        )
        .await
        .unwrap();
    let invite = state.chat.create_invite(&owner, room).await.unwrap();
    state
        .chat
        .join_with_code(&baran, std::net::Ipv4Addr::LOCALHOST.into(), &invite.code)
        .await
        .unwrap();

    let response = api::app(state.clone())
        .oneshot(
            Request::delete("/api/auth/account")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "password": PASSWORD }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let membership = state.chat.ensure_member(baran.id, room).await.unwrap();
    assert_eq!(membership.role, RoomRole::Owner);
    assert_eq!(state.chat.members(room).await.unwrap(), [baran.id]);
}

/// #424 review (SR-22, ADR 0020): deleting an account removes its link index rows, except those
/// of a Movie Night or a Film Event, which stay in their room and stay moderated. A profile's or
/// a review's row would otherwise keep the user's id and the sites they linked to for good.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn deleting_an_account_keeps_only_the_links_of_nights_and_events(db: PgPool) {
    let mailer = Arc::new(MemoryMailer::default());
    let state = AppState::new(db.clone(), testing::test_config(), mailer.clone());
    let (token, ada) = member(&state, &mailer, "ada").await;
    let event = uuid::Uuid::now_v7();
    for (kind, id) in [
        ("user", ada.id.0),
        ("review", uuid::Uuid::now_v7()),
        ("film_event", event),
    ] {
        sqlx::query(
            "INSERT INTO moderation.linked_content (target_kind, target_id, author_id, hosts)
             VALUES ($1, $2, $3, ARRAY['tickets.example'])",
        )
        .bind(kind)
        .bind(id)
        .bind(ada.id.0)
        .execute(&db)
        .await
        .unwrap();
    }

    let response = api::app(state.clone())
        .oneshot(
            Request::delete("/api/auth/account")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({ "password": PASSWORD }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let left: Vec<(String, uuid::Uuid, Option<uuid::Uuid>)> =
        sqlx::query_as("SELECT target_kind, target_id, author_id FROM moderation.linked_content")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(left, vec![("film_event".to_owned(), event, None)]);
}
