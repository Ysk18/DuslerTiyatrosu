//! `IdentityService::usernames`: other areas store a username snapshot next to a user id
//! (ADR 0020) and show names without reading `identity.users`.

mod common;

use common::*;
use identity::testing::{register_and_verify, test_service};
use kernel::UserId;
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
