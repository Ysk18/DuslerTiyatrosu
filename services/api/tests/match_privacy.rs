//! The `matches_only` privacy level in the assembled app: `state.rs` binds recommender's match
//! lookup into identity (spec §11.2), so a mutual match sees a `matches_only` section and
//! nobody else does. Without the binding the level fails closed (everyone but the owner gets
//! `NotFound`).

use std::sync::Arc;

use api::AppState;
use identity::{PrivacyLevel, Scope, mail::MemoryMailer, testing};
use kernel::{Actor, AppError, Role, SessionId, UserId};
use sqlx::PgPool;
use uuid::Uuid;

fn actor(id: UserId) -> Actor {
    Actor {
        id,
        role: Role::User,
        session: SessionId(Uuid::now_v7()),
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_match_sees_a_matches_only_section(db: PgPool) {
    let state = AppState::new(
        db.clone(),
        testing::test_config(),
        Arc::new(MemoryMailer::default()),
    );
    let (ada, deniz, cem) = (
        testing::user(&db).await,
        testing::user(&db).await,
        testing::user(&db).await,
    );
    state
        .recommender
        .request_match(&actor(ada), deniz)
        .await
        .unwrap();
    state.recommender.approve(&actor(deniz), ada).await.unwrap();
    testing::set_privacy(&db, ada, Scope::Diary, PrivacyLevel::MatchesOnly).await;
    let policy = state.identity.policy();

    policy
        .ensure_can_view(Some(&actor(deniz)), ada, Scope::Diary)
        .await
        .unwrap();
    for viewer in [Some(actor(cem)), None] {
        assert!(matches!(
            policy
                .ensure_can_view(viewer.as_ref(), ada, Scope::Diary)
                .await,
            Err(AppError::NotFound)
        ));
    }
    assert_eq!(
        policy
            .visible_owners(Some(&actor(deniz)), &[ada, cem], Scope::Diary)
            .await
            .unwrap(),
        [ada, cem].into()
    );
    assert_eq!(
        policy
            .visible_owners(Some(&actor(cem)), &[ada, deniz], Scope::Diary)
            .await
            .unwrap(),
        [deniz].into()
    );
}
