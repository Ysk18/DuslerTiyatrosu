//! Profile photos (FR-07.4, SEC-PROF-06): upload, replace and remove; the lobby's photo version;
//! serving behind the lobby's privacy check; one stored file per user; the clean-up of files no
//! profile names, also after an account is deleted (SEC-ID-09).

mod common;

use std::{collections::HashMap, sync::Arc, time::Duration};

use common::new_user;
use identity::{
    PrivacyLevel, Scope,
    testing::{block, set_privacy, suspend},
};
use kernel::{Actor, AppError, EventBus, Role, SessionId, UserId};
use profile::{
    MAX_CONCURRENT_PHOTO_UPLOADS, MemoryPhotoStore, PHOTO_MAX_BYTES, ProfileService, photo_samples,
};
use sqlx::PgPool;
use uuid::Uuid;

fn service(db: &PgPool) -> (ProfileService, MemoryPhotoStore) {
    let store = MemoryPhotoStore::default();
    let service =
        common::profile_service(db, EventBus::default()).with_photo_store(Arc::new(store.clone()));
    (service, store)
}

async fn username(db: &PgPool, user: UserId) -> String {
    sqlx::query_scalar("SELECT username::text FROM identity.users WHERE id = $1")
        .bind(user)
        .fetch_one(db)
        .await
        .unwrap()
}

fn contains(haystack: &[u8], needle: &str) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle.as_bytes())
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_uploaded_photo_shows_in_the_lobby_without_its_metadata(db: PgPool) {
    let (service, _) = service(&db);
    let ada = new_user(&db).await;
    let name = username(&db, ada).await;

    // A new profile has no photo: the apps show the default image.
    assert_eq!(
        service.lobby(None, &name).await.unwrap().photo_version,
        None
    );

    let upload = photo_samples::jpeg(400, 400, "41.0082N 28.9784E");
    let version = service.set_photo(ada, &upload).await.unwrap();

    assert_eq!(
        service.lobby(None, &name).await.unwrap().photo_version,
        Some(version)
    );
    let photo = service.visible_photo(None, &name).await.unwrap();
    assert_eq!(photo.content_type, "image/jpeg");
    assert!(photo.bytes.len() < upload.len());
    assert!(
        !contains(&photo.bytes, "28.9784E"),
        "the GPS position is kept"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_new_photo_replaces_the_old_one_and_its_file(db: PgPool) {
    let (service, store) = service(&db);
    let ada = new_user(&db).await;
    let name = username(&db, ada).await;

    let first = service
        .set_photo(ada, &photo_samples::jpeg(100, 100, "x"))
        .await
        .unwrap();
    let second = service
        .set_photo(ada, &photo_samples::png(100, 100, "x"))
        .await
        .unwrap();

    assert_ne!(first, second, "the version changes with the photo");
    assert_eq!(
        service
            .visible_photo(None, &name)
            .await
            .unwrap()
            .content_type,
        "image/png"
    );
    assert_eq!(store.keys().len(), 1, "the old file is removed");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removed_photo_gives_the_default_image_back(db: PgPool) {
    let (service, store) = service(&db);
    let ada = new_user(&db).await;
    let name = username(&db, ada).await;
    service
        .set_photo(ada, &photo_samples::webp(100, 100, "x"))
        .await
        .unwrap();

    service.remove_photo(ada).await.unwrap();

    assert_eq!(
        service.lobby(None, &name).await.unwrap().photo_version,
        None
    );
    assert!(matches!(
        service.visible_photo(None, &name).await,
        Err(AppError::NotFound)
    ));
    assert!(store.keys().is_empty());
    // Removing again is harmless.
    service.remove_photo(ada).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_refused_upload_keeps_the_old_photo(db: PgPool) {
    let (service, store) = service(&db);
    let ada = new_user(&db).await;
    let name = username(&db, ada).await;
    let version = service
        .set_photo(ada, &photo_samples::png(100, 100, "x"))
        .await
        .unwrap();
    let mut huge = photo_samples::png(100, 100, "x");
    huge.resize(PHOTO_MAX_BYTES + 1, 0);

    for upload in [
        b"GIF89a....".to_vec(),
        huge,
        photo_samples::png(5000, 10, "x"),
    ] {
        assert!(matches!(
            service.set_photo(ada, &upload).await,
            Err(AppError::Validation(_))
        ));
    }

    assert_eq!(
        service.lobby(None, &name).await.unwrap().photo_version,
        Some(version)
    );
    assert_eq!(store.keys().len(), 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_photo_of_a_hidden_or_unknown_cinema_is_not_found(db: PgPool) {
    let (service, _) = service(&db);
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    let name = username(&db, ada).await;
    service
        .set_photo(ada, &photo_samples::png(100, 100, "x"))
        .await
        .unwrap();

    suspend(&db, ada).await;

    assert!(matches!(
        service.visible_photo(None, &name).await,
        Err(AppError::NotFound)
    ));
    // A user without a photo and an unknown name answer the same.
    let bob_name = username(&db, bob).await;
    for name in [bob_name.as_str(), "nobody_here"] {
        assert!(matches!(
            service.visible_photo(None, name).await,
            Err(AppError::NotFound)
        ));
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn uploads_are_limited_per_hour(db: PgPool) {
    let (service, _) = service(&db);
    let ada = new_user(&db).await;
    let photo = photo_samples::png(10, 10, "x");
    for _ in 0..10 {
        service.set_photo(ada, &photo).await.unwrap();
    }

    assert!(matches!(
        service.set_photo(ada, &photo).await,
        Err(AppError::RateLimited { .. })
    ));
}

/// SR-13: at most `MAX_CONCURRENT_PHOTO_UPLOADS` uploads are read at once on this server; one
/// more is `RateLimited` without using a photo slot, and a finished upload frees its place.
#[sqlx::test(migrations = "../../db/migrations")]
async fn concurrent_uploads_are_capped(db: PgPool) {
    let (service, _) = service(&db);
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    let photo = photo_samples::png(10, 10, "x");

    let started: Vec<_> = (0..MAX_CONCURRENT_PHOTO_UPLOADS)
        .map(|_| service.start_photo_upload(bob).unwrap())
        .collect();
    assert!(matches!(
        service.start_photo_upload(ada),
        Err(AppError::RateLimited { .. })
    ));
    assert!(matches!(
        service.set_photo(ada, &photo).await,
        Err(AppError::RateLimited { .. })
    ));

    // A finished upload frees its place.
    let mut started = started.into_iter();
    let first = started.next().unwrap();
    service.save_photo(first, &photo).await.unwrap();
    let upload = service.start_photo_upload(ada).unwrap();
    drop(started);
    service.save_photo(upload, &photo).await.unwrap();

    // The two refusals used none of ada's ten photos an hour: nine more pass.
    for _ in 0..9 {
        service.set_photo(ada, &photo).await.unwrap();
    }
    assert!(matches!(
        service.set_photo(ada, &photo).await,
        Err(AppError::RateLimited { .. })
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_clean_up_removes_files_no_profile_names(db: PgPool) {
    let (service, store) = service(&db);
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    service
        .set_photo(ada, &photo_samples::png(10, 10, "x"))
        .await
        .unwrap();
    service
        .set_photo(bob, &photo_samples::png(10, 10, "x"))
        .await
        .unwrap();

    // Bob deletes his account: the row goes with it (ON DELETE CASCADE), the file stays.
    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(bob)
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(store.keys().len(), 2);

    // Files younger than an hour are left alone (an upload may be writing its row).
    assert_eq!(service.sweep_photos().await.unwrap(), 0);

    store.age_all(Duration::from_secs(2 * 60 * 60));
    assert_eq!(service.sweep_photos().await.unwrap(), 1);

    assert_eq!(store.keys().len(), 1);
    let name = username(&db, ada).await;
    assert!(service.visible_photo(None, &name).await.is_ok());
}

fn actor(user: UserId, role: Role) -> Actor {
    Actor {
        id: user,
        role,
        session: SessionId(Uuid::now_v7()),
    }
}

/// BG-PROF-19, BG-CHAT-01: chat's photo versions are the lobby's, so the client loads the same
/// `GET /api/profiles/{username}/photo?v=…`.
#[sqlx::test(migrations = "../../db/migrations")]
async fn photo_versions_match_the_lobby_version(db: PgPool) {
    let (service, _) = service(&db);
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    let ada_version = service
        .set_photo(ada, &photo_samples::png(10, 10, "x"))
        .await
        .unwrap();
    let bob_version = service
        .set_photo(bob, &photo_samples::jpeg(10, 10, "x"))
        .await
        .unwrap();

    // Repeated ids are asked once.
    let versions = service
        .photo_versions(None, &[ada, bob, ada])
        .await
        .unwrap();

    assert_eq!(
        versions,
        HashMap::from([(ada, ada_version.clone()), (bob, bob_version)])
    );
    let lobby = service
        .lobby(None, &username(&db, ada).await)
        .await
        .unwrap();
    assert_eq!(lobby.photo_version, Some(ada_version));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn photo_versions_leave_out_users_without_a_photo(db: PgPool) {
    let (service, _) = service(&db);
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    let version = service
        .set_photo(ada, &photo_samples::png(10, 10, "x"))
        .await
        .unwrap();

    let versions = service
        .photo_versions(None, &[ada, bob, UserId(Uuid::now_v7())])
        .await
        .unwrap();

    assert_eq!(versions, HashMap::from([(ada, version)]));
    // An empty question is an empty answer.
    assert!(service.photo_versions(None, &[]).await.unwrap().is_empty());
}

/// Hiding test (SEC-PROF-13): a private profile's photo is left out for a stranger, an
/// anonymous viewer and staff browsing (no staff bypass, FR-02.4); the owner gets it.
#[sqlx::test(migrations = "../../db/migrations")]
async fn photo_versions_leave_out_a_private_profile_for_a_stranger_and_an_anonymous_viewer(
    db: PgPool,
) {
    let (service, _) = service(&db);
    let ada = new_user(&db).await;
    let stranger = actor(new_user(&db).await, Role::User);
    let moderator = actor(new_user(&db).await, Role::Moderator);
    let version = service
        .set_photo(ada, &photo_samples::png(10, 10, "x"))
        .await
        .unwrap();
    set_privacy(&db, ada, Scope::Profile, PrivacyLevel::Private).await;

    for viewer in [None, Some(&stranger), Some(&moderator)] {
        assert!(
            service
                .photo_versions(viewer, &[ada])
                .await
                .unwrap()
                .is_empty()
        );
    }
    let owner = actor(ada, Role::User);
    assert_eq!(
        service.photo_versions(Some(&owner), &[ada]).await.unwrap(),
        HashMap::from([(ada, version)])
    );
}

/// Hiding test (SEC-PROF-13): a block hides the photo whoever blocked whom.
#[sqlx::test(migrations = "../../db/migrations")]
async fn photo_versions_leave_out_blocked_users_in_both_directions(db: PgPool) {
    let (service, _) = service(&db);
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    let cem = new_user(&db).await;
    for user in [ada, bob, cem] {
        service
            .set_photo(user, &photo_samples::png(10, 10, "x"))
            .await
            .unwrap();
    }
    // Ada blocked Bob; Cem blocked Ada.
    block(&db, ada, bob).await;
    block(&db, cem, ada).await;

    let versions = service
        .photo_versions(Some(&actor(ada, Role::User)), &[bob, cem])
        .await
        .unwrap();
    assert!(versions.is_empty());
    let versions = service
        .photo_versions(Some(&actor(bob, Role::User)), &[ada, cem])
        .await
        .unwrap();
    assert_eq!(versions.keys().copied().collect::<Vec<_>>(), vec![cem]);
}

/// Hiding test (SEC-PROF-13): a suspended owner's photo is left out, also for staff browsing.
#[sqlx::test(migrations = "../../db/migrations")]
async fn photo_versions_leave_out_a_suspended_owner(db: PgPool) {
    let (service, _) = service(&db);
    let ada = new_user(&db).await;
    let admin = actor(new_user(&db).await, Role::Admin);
    service
        .set_photo(ada, &photo_samples::png(10, 10, "x"))
        .await
        .unwrap();
    suspend(&db, ada).await;

    for viewer in [None, Some(&admin)] {
        assert!(
            service
                .photo_versions(viewer, &[ada])
                .await
                .unwrap()
                .is_empty()
        );
    }
}

/// A `matches_only` profile photo is given to a match and to nobody else.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_matches_only_photo_is_given_to_a_match(db: PgPool) {
    let (service, matches) = common::profile_service_with_matches(&db, EventBus::default());
    let ada = new_user(&db).await;
    let twin = new_user(&db).await;
    let stranger = new_user(&db).await;
    let version = service
        .set_photo(ada, &photo_samples::png(10, 10, "x"))
        .await
        .unwrap();
    set_privacy(&db, ada, Scope::Profile, PrivacyLevel::MatchesOnly).await;
    matches.add(ada, twin);

    assert_eq!(
        service
            .photo_versions(Some(&actor(twin, Role::User)), &[ada])
            .await
            .unwrap(),
        HashMap::from([(ada, version)])
    );
    assert!(
        service
            .photo_versions(Some(&actor(stranger, Role::User)), &[ada])
            .await
            .unwrap()
            .is_empty()
    );
}

/// More than `MAX_LOOKUP_USERS` (200) distinct users is a caller bug, never a client input.
#[sqlx::test(migrations = "../../db/migrations")]
async fn photo_versions_refuse_more_than_200_users(db: PgPool) {
    let (service, _) = service(&db);
    let users: Vec<UserId> = (0..201).map(|_| UserId(Uuid::now_v7())).collect();

    assert!(matches!(
        service.photo_versions(None, &users).await,
        Err(AppError::Internal(_))
    ));
    // 200 distinct ids, each named twice, are within the bound.
    let twice: Vec<UserId> = users[..200].iter().chain(&users[..200]).copied().collect();
    assert!(service.photo_versions(None, &twice).await.is_ok());
}
