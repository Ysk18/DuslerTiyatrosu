//! `IdentityService::usernames`: other areas store a username snapshot next to a user id
//! (ADR 0020) and show names without reading `identity.users`. `user_id_by_username` is the
//! reverse, for links that carry a username (a visited cinema, FR-07.8).

mod common;

use common::*;
use identity::{
    RegisterInput,
    testing::{register_and_verify, test_service},
};
use kernel::{AppError, UserId};
use sqlx::PgPool;
use uuid::Uuid;

#[sqlx::test(migrations = "../../db/migrations")]
async fn known_ids_map_to_their_current_names(db: PgPool) {
    let (svc, mailer) = test_service(db);
    let ada = register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let bob = register_and_verify(&svc, &mailer, "bob@solaris.test", "bob", PASSWORD).await;
    let unknown = UserId(Uuid::now_v7());

    let names = svc.usernames(&[ada, bob, unknown, ada]).await.unwrap();

    assert_eq!(names.len(), 2);
    assert_eq!(names[&ada], "ada");
    assert_eq!(names[&bob], "bob");
    assert!(!names.contains_key(&unknown));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn no_ids_need_no_query(db: PgPool) {
    let (svc, _) = test_service(db);
    assert!(svc.usernames(&[]).await.unwrap().is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_username_finds_its_verified_account_in_any_case(db: PgPool) {
    let (svc, mailer) = test_service(db);
    let ada = register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;

    assert_eq!(svc.user_id_by_username("ada").await.unwrap(), ada);
    assert_eq!(svc.user_id_by_username("ADA").await.unwrap(), ada);
    assert_eq!(svc.user_id_by_username(" ada ").await.unwrap(), ada);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unknown_pending_or_impossible_names_are_not_found(db: PgPool) {
    let (svc, _) = test_service(db);
    svc.register(RegisterInput {
        email: "pending@solaris.test".to_owned(),
        username: "pending".to_owned(),
        password: PASSWORD.to_owned(),
        ip: "127.0.0.1".parse().unwrap(),
    })
    .await
    .unwrap();

    for name in ["nobody", "pending", "", "ab", &"a".repeat(31)] {
        assert!(
            matches!(svc.user_id_by_username(name).await, Err(AppError::NotFound)),
            "{name:?}"
        );
    }
}
