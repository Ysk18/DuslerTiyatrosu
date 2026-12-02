//! Profile photos (FR-07.4, SEC-PROF-06): upload, replace and remove; the lobby's photo version;
//! serving behind the lobby's privacy check; one stored file per user; the clean-up of files no
//! profile names, also after an account is deleted (SEC-ID-09).

mod common;

use std::{sync::Arc, time::Duration};

use common::new_user;
use identity::testing::suspend;
use kernel::{AppError, EventBus, UserId};
use profile::{MemoryPhotoStore, PHOTO_MAX_BYTES, ProfileService, photo_samples};
use sqlx::PgPool;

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
