//! `AccessPolicy` (identity auth spec §11.2): suspension and the defaults. Blocks are in
//! `blocks.rs`, privacy settings in `privacy.rs`, and every combination in `policy_table.rs`.

mod common;

use std::collections::HashSet;

use common::*;
use identity::{
    IdentityService, PrivacyLevel, Scope,
    testing::{self, log_in, register_and_verify, set_privacy, test_service},
};
use kernel::{Actor, AppError, Role, UserId};
use sqlx::PgPool;

struct World {
    svc: IdentityService,
    ada: Actor,
    baran: Actor,
    moderator: Actor,
}

async fn world(db: &PgPool) -> World {
    let (svc, mailer) = test_service(db.clone());
    for (email, name) in [
        ("ada@solaris.test", "ada"),
        ("baran@solaris.test", "baran"),
        ("mod@solaris.test", "moddy"),
    ] {
        register_and_verify(&svc, &mailer, email, name, PASSWORD).await;
    }
    sqlx::query("UPDATE identity.users SET role = 'moderator' WHERE username = 'moddy'")
        .execute(db)
        .await
        .unwrap();
    World {
        ada: log_in(&svc, "ada@solaris.test", PASSWORD).await,
        baran: log_in(&svc, "baran@solaris.test", PASSWORD).await,
        moderator: log_in(&svc, "mod@solaris.test", PASSWORD).await,
        svc,
    }
}

#[test]
fn there_are_six_privacy_sections() {
    assert_eq!(Scope::ALL.len(), 6);
    assert!(Scope::ALL.contains(&Scope::Watchlist));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn anyone_sees_a_normal_users_content(db: PgPool) {
    let w = world(&db).await;
    let policy = w.svc.policy();
    for scope in Scope::ALL {
        policy
            .ensure_can_view(Some(&w.baran), w.ada.id, scope)
            .await
            .unwrap();
        policy.ensure_can_view(None, w.ada.id, scope).await.unwrap();
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn suspended_owner_is_hidden_from_users_and_anonymous(db: PgPool) {
    let w = world(&db).await;
    suspend(&db, w.ada.id.0).await;
    let policy = w.svc.policy();
    for viewer in [Some(&w.baran), None] {
        let result = policy
            .ensure_can_view(viewer, w.ada.id, Scope::Reviews)
            .await;
        assert!(matches!(result, Err(AppError::NotFound)), "{result:?}");
    }
}

/// FR-02.4, decision 6: staff see a suspended user's content in the moderation and admin tools
/// only; browsing the site they are hidden from it like anyone.
#[sqlx::test(migrations = "../../db/migrations")]
async fn suspended_owner_is_visible_to_moderators_only_in_tools(db: PgPool) {
    let w = world(&db).await;
    suspend(&db, w.ada.id.0).await;
    let policy = w.svc.policy();
    policy
        .ensure_can_view_in_tools(&w.moderator, w.ada.id, Scope::Reviews)
        .await
        .unwrap();
    assert!(matches!(
        policy
            .ensure_can_view(Some(&w.moderator), w.ada.id, Scope::Reviews)
            .await,
        Err(AppError::NotFound)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn owner_sees_own_content_while_suspended(db: PgPool) {
    let w = world(&db).await;
    suspend(&db, w.ada.id.0).await;
    w.svc
        .policy()
        .ensure_can_view(Some(&w.ada), w.ada.id, Scope::Diary)
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn unknown_owner_is_not_found(db: PgPool) {
    let w = world(&db).await;
    let ghost = UserId(uuid::Uuid::now_v7());
    let result = w
        .svc
        .policy()
        .ensure_can_view(Some(&w.ada), ghost, Scope::Profile)
        .await;
    assert!(matches!(result, Err(AppError::NotFound)));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn visible_owners_filters_suspended_owners(db: PgPool) {
    let w = world(&db).await;
    suspend(&db, w.baran.id.0).await;
    let owners = [w.ada.id, w.baran.id, UserId(uuid::Uuid::now_v7())];
    let policy = w.svc.policy();

    let seen = policy
        .visible_owners(None, &owners, Scope::Lists)
        .await
        .unwrap();
    assert_eq!(seen, HashSet::from([w.ada.id]));
    let seen = policy
        .visible_owners(Some(&w.baran), &owners, Scope::Lists)
        .await
        .unwrap();
    assert_eq!(
        seen,
        HashSet::from([w.ada.id, w.baran.id]),
        "own content stays visible"
    );
    let seen = policy
        .visible_owners(Some(&w.moderator), &owners, Scope::Lists)
        .await
        .unwrap();
    assert_eq!(
        seen,
        HashSet::from([w.ada.id]),
        "staff browsing are hidden from suspended users too"
    );
    assert!(
        policy
            .visible_owners(None, &[], Scope::Lists)
            .await
            .unwrap()
            .is_empty()
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn is_suspended_is_real(db: PgPool) {
    let w = world(&db).await;
    let policy = w.svc.policy();
    assert!(!policy.is_suspended(w.ada.id).await.unwrap());
    suspend(&db, w.ada.id.0).await;
    assert!(policy.is_suspended(w.ada.id).await.unwrap());
}

/// `suspended_now` lists exactly the users with an active suspension, for aggregates that leave
/// them out in one query (a film's average rating, FR-08.7): not lifted, already started and
/// not ended.
#[sqlx::test(migrations = "../../db/migrations")]
async fn suspended_now_lists_only_active_suspensions(db: PgPool) {
    let w = world(&db).await;
    let policy = w.svc.policy();
    assert!(policy.suspended_now().await.unwrap().is_empty());

    suspend(&db, w.ada.id.0).await;
    for (user, sql) in [
        // Lifted, and another one that starts tomorrow.
        (
            w.baran.id,
            "INSERT INTO identity.suspensions (id, user_id, reason, lifted_at)
             VALUES ($1, $2, 'test', now())",
        ),
        (
            w.baran.id,
            "INSERT INTO identity.suspensions (id, user_id, reason, starts_at)
             VALUES ($1, $2, 'test', now() + interval '1 day')",
        ),
        // Ended an hour ago.
        (
            w.moderator.id,
            "INSERT INTO identity.suspensions (id, user_id, reason, starts_at, ends_at)
             VALUES ($1, $2, 'test', now() - interval '2 hours', now() - interval '1 hour')",
        ),
    ] {
        sqlx::query(sql)
            .bind(uuid::Uuid::now_v7())
            .bind(user.0)
            .execute(&db)
            .await
            .unwrap();
    }
    // A second active suspension of the same user still lists them once.
    suspend(&db, w.ada.id.0).await;

    assert_eq!(
        policy.suspended_now().await.unwrap(),
        HashSet::from([w.ada.id])
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn nobody_is_blocked_or_opted_out_yet(db: PgPool) {
    let w = world(&db).await;
    let policy = w.svc.policy();
    assert!(!policy.is_blocked(w.ada.id, w.baran.id).await.unwrap());
    policy
        .ensure_not_blocked(w.ada.id, w.baran.id)
        .await
        .unwrap();
    assert!(policy.blocked_with(w.ada.id).await.unwrap().is_empty());
    assert!(policy.twin_opt_outs().await.unwrap().is_empty());
    assert_eq!(w.moderator.role, Role::Moderator);
}

/// Each section reads its own level: with only section S `private`, S is hidden and every other
/// section stays visible (catches a wrong section-to-column mapping); a `private` profile hides
/// every section.
#[sqlx::test(migrations = "../../db/migrations")]
async fn each_section_reads_its_own_level(db: PgPool) {
    let w = world(&db).await;
    let policy = w.svc.policy();
    for hidden in Scope::ALL {
        let owner = testing::user(&db).await;
        set_privacy(&db, owner, hidden, PrivacyLevel::Private).await;
        for scope in Scope::ALL {
            let result = policy.ensure_can_view(Some(&w.baran), owner, scope).await;
            let expect_hidden = scope == hidden || hidden == Scope::Profile;
            assert_eq!(
                matches!(result, Err(AppError::NotFound)),
                expect_hidden,
                "{hidden:?} private, asked {scope:?}: {result:?}"
            );
            if !expect_hidden {
                result.unwrap();
            }
            assert_eq!(
                policy
                    .visible_owners(Some(&w.baran), &[owner], scope)
                    .await
                    .unwrap()
                    .is_empty(),
                expect_hidden
            );
        }
    }
}

/// An account that never verified its e-mail does not exist for the policy, as for blocking:
/// `NotFound` for everyone, staff in the tools included, and missing from lists.
#[sqlx::test(migrations = "../../db/migrations")]
async fn an_unverified_account_is_not_found(db: PgPool) {
    let w = world(&db).await;
    let ghost = UserId(uuid::Uuid::now_v7());
    sqlx::query(
        "INSERT INTO identity.users (id, email, username) VALUES ($1, 'ghost@solaris.test', 'ghost')",
    )
    .bind(ghost.0)
    .execute(&db)
    .await
    .unwrap();
    let policy = w.svc.policy();
    for viewer in [Some(&w.baran), None, Some(&w.moderator)] {
        assert!(matches!(
            policy.ensure_can_view(viewer, ghost, Scope::Profile).await,
            Err(AppError::NotFound)
        ));
    }
    assert!(matches!(
        policy
            .ensure_can_view_in_tools(&w.moderator, ghost, Scope::Reviews)
            .await,
        Err(AppError::NotFound)
    ));
    assert!(
        policy
            .visible_owners(None, &[ghost, w.ada.id], Scope::Lists)
            .await
            .unwrap()
            == HashSet::from([w.ada.id])
    );
}
