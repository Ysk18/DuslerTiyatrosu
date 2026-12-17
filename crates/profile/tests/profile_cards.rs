//! Profile cards for the staff tools (BG-STAFF-02, decision 7): the display name and photo
//! version of each user whose profile the viewer may see, with no staff bypass, agreeing with
//! `display_names` and `photo_versions` (SEC-PROF-13).

mod common;

use std::{collections::HashMap, sync::Arc};

use common::new_user;
use identity::{
    PrivacyLevel, ProfileCard, ProfileCards, Scope,
    testing::{block, set_privacy},
};
use kernel::{Actor, AppError, EventBus, Role, SessionId, UserId};
use profile::{MemoryPhotoStore, ProfileCardLookup, ProfileService, photo_samples};
use sqlx::PgPool;
use uuid::Uuid;

fn setup(db: &PgPool) -> (ProfileService, ProfileCardLookup) {
    let service = common::profile_service(db, EventBus::default())
        .with_photo_store(Arc::new(MemoryPhotoStore::default()));
    let (identity, _) = identity::testing::test_service(db.clone());
    (
        service,
        ProfileCardLookup::new(db.clone(), identity.policy()),
    )
}

fn actor(user: UserId, role: Role) -> Actor {
    Actor {
        id: user,
        role,
        session: SessionId(Uuid::now_v7()),
    }
}

/// Sets a display name by SQL (the `set_about` use case is not under test here).
async fn name(db: &PgPool, user: UserId, display_name: &str) {
    sqlx::query("INSERT INTO profile.about (user_id, display_name) VALUES ($1, $2)")
        .bind(user)
        .bind(display_name)
        .execute(db)
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn cards_have_display_name_and_photo_version(db: PgPool) {
    let (service, cards) = setup(&db);
    let admin = actor(new_user(&db).await, Role::Admin);
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    let cem = new_user(&db).await;
    name(&db, ada, "Ada").await;
    let version = service
        .set_photo(ada, &photo_samples::png(10, 10, "x"))
        .await
        .unwrap();
    name(&db, bob, "Bob").await;
    let cem_version = service
        .set_photo(cem, &photo_samples::png(10, 10, "x"))
        .await
        .unwrap();

    let answer = cards.cards(&admin, &[ada, bob, cem, ada]).await.unwrap();

    assert_eq!(
        answer,
        HashMap::from([
            (
                ada,
                ProfileCard {
                    display_name: Some("Ada".to_owned()),
                    photo_version: Some(version),
                }
            ),
            (
                bob,
                ProfileCard {
                    display_name: Some("Bob".to_owned()),
                    photo_version: None,
                }
            ),
            (
                cem,
                ProfileCard {
                    display_name: None,
                    photo_version: Some(cem_version),
                }
            ),
        ])
    );
}

/// A user with neither a display name nor a photo, and an unknown id, get no card: the tools
/// show the username.
#[sqlx::test(migrations = "../../db/migrations")]
async fn users_without_profile_are_left_out(db: PgPool) {
    let (_, cards) = setup(&db);
    let admin = actor(new_user(&db).await, Role::Admin);
    let ada = new_user(&db).await;

    let answer = cards
        .cards(&admin, &[ada, UserId(Uuid::now_v7())])
        .await
        .unwrap();

    assert!(answer.is_empty());
    assert!(cards.cards(&admin, &[]).await.unwrap().is_empty());
}

/// Hiding test (decision 7, SEC-PROF-13): an Admin and a Moderator get nothing for a private
/// profile; the staff tools then show the username, as on browsing routes.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_private_profile_gives_staff_no_card(db: PgPool) {
    let (service, cards) = setup(&db);
    let ada = new_user(&db).await;
    name(&db, ada, "Ada").await;
    service
        .set_photo(ada, &photo_samples::png(10, 10, "x"))
        .await
        .unwrap();
    set_privacy(&db, ada, Scope::Profile, PrivacyLevel::Private).await;

    for role in [Role::Admin, Role::Moderator] {
        let staff = actor(new_user(&db).await, role);
        assert!(cards.cards(&staff, &[ada]).await.unwrap().is_empty());
    }
}

/// Hiding test (SEC-PROF-13): a block in either direction leaves the card out.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_blocked_users_card_is_left_out(db: PgPool) {
    let (_, cards) = setup(&db);
    let admin = new_user(&db).await;
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    let cem = new_user(&db).await;
    for (user, display_name) in [(ada, "Ada"), (bob, "Bob"), (cem, "Cem")] {
        name(&db, user, display_name).await;
    }
    block(&db, admin, ada).await;
    block(&db, bob, admin).await;

    let answer = cards
        .cards(&actor(admin, Role::Admin), &[ada, bob, cem])
        .await
        .unwrap();

    assert_eq!(answer.keys().copied().collect::<Vec<_>>(), vec![cem]);
}

/// Decision 7: the three doors share one helper, so for the same viewer and users they never
/// disagree.
#[sqlx::test(migrations = "../../db/migrations")]
async fn cards_agree_with_display_names_and_photo_versions(db: PgPool) {
    let (service, cards) = setup(&db);
    let viewer = actor(new_user(&db).await, Role::Moderator);
    let mut users = Vec::new();
    for index in 0..6 {
        let user = new_user(&db).await;
        if index % 2 == 0 {
            name(&db, user, &format!("User {index}")).await;
        }
        if index % 3 == 0 {
            service
                .set_photo(user, &photo_samples::png(10, 10, "x"))
                .await
                .unwrap();
        }
        if index == 0 {
            set_privacy(&db, user, Scope::Profile, PrivacyLevel::Private).await;
        }
        if index == 4 {
            block(&db, user, viewer.id).await;
        }
        users.push(user);
    }

    let answer = cards.cards(&viewer, &users).await.unwrap();
    let names = service.display_names(Some(&viewer), &users).await.unwrap();
    let photos = service.photo_versions(Some(&viewer), &users).await.unwrap();

    let mut expected = HashMap::new();
    for user in &users {
        let card = ProfileCard {
            display_name: names.get(user).cloned(),
            photo_version: photos.get(user).cloned(),
        };
        if card.display_name.is_some() || card.photo_version.is_some() {
            expected.insert(*user, card);
        }
    }
    assert_eq!(answer, expected);
    // Users 2 (name) and 3 (photo) are visible and have something; 0 is private, 4 blocked,
    // 1 and 5 have neither.
    assert_eq!(answer.len(), 2);
}

/// More than `MAX_CARD_USERS` (100) distinct ids is a caller bug.
#[sqlx::test(migrations = "../../db/migrations")]
async fn more_than_100_ids_is_internal(db: PgPool) {
    let (_, cards) = setup(&db);
    let admin = actor(new_user(&db).await, Role::Admin);
    let users: Vec<UserId> = (0..101).map(|_| UserId(Uuid::now_v7())).collect();

    assert!(matches!(
        cards.cards(&admin, &users).await,
        Err(AppError::Internal(_))
    ));
    assert!(cards.cards(&admin, &users[..100]).await.is_ok());
}
