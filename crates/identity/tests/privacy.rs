//! Privacy settings (FR-02.3, FR-02.12, UC-02.1): one level for the whole profile and one for
//! each section, all `public` for a new account, and "Use my ratings for film twins", on by
//! default and one-way (`twin_opt_outs`).

use std::sync::Arc;

use identity::{
    IdentityService, PreviewViewer, PrivacyChange, PrivacyLevel, PrivacyPreview, PrivacySettings,
    Scope,
    testing::{self, test_service},
};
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

async fn service(db: &PgPool) -> IdentityService {
    test_service(db.clone()).0
}

const DEFAULTS: PrivacySettings = PrivacySettings {
    profile: PrivacyLevel::Public,
    diary: PrivacyLevel::Public,
    reviews: PrivacyLevel::Public,
    lists: PrivacyLevel::Public,
    watchlist: PrivacyLevel::Public,
    stats: PrivacyLevel::Public,
    use_ratings_for_twins: true,
};

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_new_account_is_public_everywhere_and_shares_ratings(db: PgPool) {
    let svc = service(&db).await;
    let ada = testing::user(&db).await;

    let settings = svc.privacy(&actor(ada)).await.unwrap();

    assert_eq!(settings, DEFAULTS);
    for scope in Scope::ALL {
        assert_eq!(settings.level(scope), PrivacyLevel::Public, "{scope:?}");
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_partial_update_changes_only_the_given_fields(db: PgPool) {
    let svc = service(&db).await;
    let ada = testing::user(&db).await;

    let changed = svc
        .change_privacy(
            &actor(ada),
            PrivacyChange {
                diary: Some(PrivacyLevel::MatchesOnly),
                ..PrivacyChange::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(
        changed,
        PrivacySettings {
            diary: PrivacyLevel::MatchesOnly,
            ..DEFAULTS
        }
    );

    let changed = svc
        .change_privacy(
            &actor(ada),
            PrivacyChange {
                profile: Some(PrivacyLevel::Private),
                stats: Some(PrivacyLevel::Private),
                use_ratings_for_twins: Some(false),
                ..PrivacyChange::default()
            },
        )
        .await
        .unwrap();
    let expected = PrivacySettings {
        profile: PrivacyLevel::Private,
        diary: PrivacyLevel::MatchesOnly,
        stats: PrivacyLevel::Private,
        use_ratings_for_twins: false,
        ..DEFAULTS
    };
    assert_eq!(changed, expected);
    assert_eq!(svc.privacy(&actor(ada)).await.unwrap(), expected);
    assert_eq!(
        svc.privacy(&actor(testing::user(&db).await)).await.unwrap(),
        DEFAULTS,
        "other users keep theirs"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_empty_change_changes_nothing(db: PgPool) {
    let svc = service(&db).await;
    let ada = testing::user(&db).await;
    testing::set_privacy(&db, ada, Scope::Reviews, PrivacyLevel::Private).await;

    let settings = svc
        .change_privacy(&actor(ada), PrivacyChange::default())
        .await
        .unwrap();

    assert_eq!(
        settings,
        PrivacySettings {
            reviews: PrivacyLevel::Private,
            ..DEFAULTS
        }
    );
}

/// FR-02.12: one-way. The set lists exactly the users who turned the setting off, and a user
/// leaves it when they turn it on again.
#[sqlx::test(migrations = "../../db/migrations")]
async fn twin_opt_outs_lists_only_users_who_turned_it_off(db: PgPool) {
    let svc = service(&db).await;
    let ada = testing::user(&db).await;
    let baran = testing::user(&db).await;
    let cem = testing::user(&db).await;
    let policy = svc.policy();
    assert!(policy.twin_opt_outs().await.unwrap().is_empty());

    let off = PrivacyChange {
        use_ratings_for_twins: Some(false),
        ..PrivacyChange::default()
    };
    svc.change_privacy(&actor(ada), off).await.unwrap();
    testing::opt_out_of_twins(&db, baran).await;
    // A privacy change that leaves the setting alone keeps the user in.
    svc.change_privacy(
        &actor(cem),
        PrivacyChange {
            lists: Some(PrivacyLevel::Private),
            ..PrivacyChange::default()
        },
    )
    .await
    .unwrap();

    assert_eq!(
        policy.twin_opt_outs().await.unwrap(),
        [ada, baran].into_iter().collect()
    );

    svc.change_privacy(
        &actor(ada),
        PrivacyChange {
            use_ratings_for_twins: Some(true),
            ..PrivacyChange::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(
        policy.twin_opt_outs().await.unwrap(),
        [baran].into_iter().collect()
    );
}

/// 60 changes an hour per user.
#[sqlx::test(migrations = "../../db/migrations")]
async fn privacy_changes_are_rate_limited(db: PgPool) {
    let svc = service(&db).await;
    let ada = testing::user(&db).await;
    for _ in 0..60 {
        svc.change_privacy(&actor(ada), PrivacyChange::default())
            .await
            .unwrap();
    }
    assert!(matches!(
        svc.change_privacy(&actor(ada), PrivacyChange::default())
            .await,
        Err(AppError::RateLimited { .. })
    ));
    // Reading is not limited.
    svc.privacy(&actor(ada)).await.unwrap();
}

/// Deleting the account removes its settings (the key cascades).
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_deleted_account_takes_its_settings_along(db: PgPool) {
    let svc = service(&db).await;
    let ada = testing::user(&db).await;
    testing::opt_out_of_twins(&db, ada).await;

    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(ada.0)
        .execute(&db)
        .await
        .unwrap();

    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM identity.privacy_settings")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(rows, 0);
    assert!(svc.policy().twin_opt_outs().await.unwrap().is_empty());
}

// --- preview my cinema (BG-ID-06, W-PRIVACY-01, M-PRIVACY-02, UI-015; SEC-03) -----------------

#[sqlx::test(migrations = "../../db/migrations")]
async fn preview_follows_the_stored_levels(db: PgPool) {
    let svc = service(&db).await;
    let ada = testing::user(&db).await;
    testing::set_privacy(&db, ada, Scope::Diary, PrivacyLevel::MatchesOnly).await;
    testing::set_privacy(&db, ada, Scope::Stats, PrivacyLevel::Private).await;

    let visitor = svc
        .privacy_preview(&actor(ada), PreviewViewer::Visitor)
        .await
        .unwrap();
    assert_eq!(
        visitor,
        PrivacyPreview {
            viewer: PreviewViewer::Visitor,
            profile: true,
            diary: false,
            reviews: true,
            lists: true,
            watchlist: true,
            stats: false,
        }
    );
    let matched = svc
        .privacy_preview(&actor(ada), PreviewViewer::Match)
        .await
        .unwrap();
    assert!(matched.diary);
    assert!(!matched.stats);

    testing::set_privacy(&db, ada, Scope::Profile, PrivacyLevel::Private).await;
    let hidden = svc
        .privacy_preview(&actor(ada), PreviewViewer::Match)
        .await
        .unwrap();
    assert!(!hidden.profile && !hidden.reviews && !hidden.diary);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn preview_agrees_with_access_policy(db: PgPool) {
    let svc = service(&db).await;
    let matches = testing::Matches::default();
    svc.bind_relationships(Arc::new(matches.clone()));
    let owner = testing::user(&db).await;
    let stranger = testing::user(&db).await;
    let twin = testing::user(&db).await;
    matches.add(owner, twin);
    let levels = [
        PrivacyLevel::Public,
        PrivacyLevel::MatchesOnly,
        PrivacyLevel::Private,
    ];

    for profile in levels {
        for section in levels {
            testing::set_privacy(&db, owner, Scope::Profile, profile).await;
            for scope in Scope::ALL.into_iter().filter(|s| *s != Scope::Profile) {
                testing::set_privacy(&db, owner, scope, section).await;
            }
            for (viewer, as_who) in [
                (PreviewViewer::Visitor, None),
                (PreviewViewer::LoggedIn, Some(actor(stranger))),
                (PreviewViewer::Match, Some(actor(twin))),
            ] {
                let shown = svc.privacy_preview(&actor(owner), viewer).await.unwrap();
                for scope in Scope::ALL {
                    let allowed = svc
                        .policy()
                        .ensure_can_view(as_who.as_ref(), owner, scope)
                        .await
                        .is_ok();
                    let previewed = match scope {
                        Scope::Profile => shown.profile,
                        Scope::Diary => shown.diary,
                        Scope::Reviews => shown.reviews,
                        Scope::Lists => shown.lists,
                        Scope::Watchlist => shown.watchlist,
                        Scope::Stats => shown.stats,
                    };
                    assert_eq!(
                        previewed, allowed,
                        "{profile:?} {section:?} {viewer:?} {scope:?}"
                    );
                }
            }
        }
    }
}
