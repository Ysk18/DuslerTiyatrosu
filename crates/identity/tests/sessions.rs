//! Logout and "log out of all devices" (identity auth spec §7.2; SEC-64).

mod common;

use common::*;
use identity::testing::{register_and_verify, subscribe, test_service};
use kernel::{AppError, DomainEvent, UserId};
use sqlx::PgPool;

#[sqlx::test(migrations = "../../db/migrations")]
async fn logout_revokes_only_that_session(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let a = svc
        .login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();
    let b = svc
        .login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();
    let mut events = subscribe(&svc);

    svc.logout(Some(&a.refresh_token)).await.unwrap();

    assert!(matches!(
        svc.refresh(&a.refresh_token, ip(1)).await,
        Err(AppError::Unauthorized)
    ));
    svc.refresh(&b.refresh_token, ip(1)).await.unwrap();
    assert_eq!(
        events.try_recv().unwrap(),
        DomainEvent::SessionsRevoked {
            user: UserId(a.user.id),
            sessions: vec![a.session]
        }
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn logout_without_or_with_an_unknown_token_is_ok(db: PgPool) {
    let (svc, _) = test_service(db);
    let mut events = subscribe(&svc);
    svc.logout(None).await.unwrap();
    svc.logout(Some("unknown")).await.unwrap();
    assert!(events.try_recv().is_err(), "nothing was revoked");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn logout_twice_publishes_once(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let a = svc
        .login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();
    let mut events = subscribe(&svc);
    svc.logout(Some(&a.refresh_token)).await.unwrap();
    svc.logout(Some(&a.refresh_token)).await.unwrap();
    assert!(events.try_recv().is_ok());
    assert!(events.try_recv().is_err());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn logout_all_revokes_every_session_and_publishes_once(db: PgPool) {
    let (svc, mailer) = test_service(db.clone());
    register_and_verify(&svc, &mailer, "ada@solaris.test", "ada", PASSWORD).await;
    let a = svc
        .login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();
    let b = svc
        .login(login_input("ada@solaris.test", PASSWORD))
        .await
        .unwrap();
    let actor = kernel::ActorResolver::resolve(&svc, &a.access_token)
        .await
        .unwrap();
    let mut events = subscribe(&svc);

    svc.logout_all(&actor).await.unwrap();

    for tokens in [&a, &b] {
        assert!(svc.refresh(&tokens.refresh_token, ip(1)).await.is_err());
    }
    match events.try_recv().unwrap() {
        DomainEvent::SessionsRevoked { user, mut sessions } => {
            assert_eq!(user, actor.id);
            sessions.sort();
            let mut expected = vec![a.session, b.session];
            expected.sort();
            assert_eq!(sessions, expected);
        }
        other => panic!("unexpected {other:?}"),
    }
    assert!(events.try_recv().is_err());
}
