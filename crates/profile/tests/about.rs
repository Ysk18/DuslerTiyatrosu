//! Display name and bio (FR-07.1, FR-07.3, UC-07.1): set, replaced and shown in the lobby;
//! trimmed, with an empty bio as none; the limits of 50 and 300 characters; the content filter
//! sees both texts and a refusal keeps the previous ones; a hidden profile is `NotFound` with its
//! texts (FR-07.8); deleting the account removes them (ADR 0020); a moderator's removal clears
//! name, bio and photo file together (K5, `ContentKind::User`).

mod common;

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use catalog::CatalogService;
use common::{BLOCKED_WORD, new_user};
use identity::testing::suspend;
use kernel::{Actor, AppError, EventBus, Role, SessionId, UserId};
use profile::{About, MemoryPhotoStore, ProfileService, ProfileText, TextScreen, photo_samples};
use sqlx::PgPool;
use uuid::Uuid;

async fn username(db: &PgPool, user: UserId) -> String {
    sqlx::query_scalar("SELECT username::text FROM identity.users WHERE id = $1")
        .bind(user)
        .fetch_one(db)
        .await
        .unwrap()
}

fn actor(user: UserId, role: Role) -> Actor {
    Actor {
        id: user,
        role,
        session: SessionId(Uuid::now_v7()),
    }
}

fn about(display_name: &str, bio: Option<&str>) -> About {
    About {
        display_name: Some(display_name.to_owned()),
        bio: bio.map(str::to_owned),
    }
}

/// The lobby's display name and bio as `viewer` sees them.
async fn lobby_texts(
    service: &ProfileService,
    viewer: Option<&Actor>,
    name: &str,
) -> (Option<String>, Option<String>) {
    let lobby = service.lobby(viewer, name).await.unwrap();
    (lobby.display_name, lobby.bio)
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_display_name_and_bio_show_in_the_lobby_for_visitors(db: PgPool) {
    let service = common::profile_service(&db, EventBus::default());
    let ada = new_user(&db).await;
    let visitor = actor(new_user(&db).await, Role::User);
    let name = username(&db, ada).await;

    // A new profile has neither: the apps show the username alone.
    assert_eq!(lobby_texts(&service, None, &name).await, (None, None));
    assert_eq!(service.about(ada).await.unwrap(), None);

    let saved = service
        .set_about(
            ada,
            Some("  Ada Lovelace "),
            Some("  Night films.\nTea after.  "),
        )
        .await
        .unwrap();
    assert_eq!(
        saved,
        about("Ada Lovelace", Some("Night films.\nTea after."))
    );
    assert_eq!(service.about(ada).await.unwrap(), Some(saved.clone()));

    let expected = (
        Some("Ada Lovelace".to_owned()),
        Some("Night films.\nTea after.".to_owned()),
    );
    assert_eq!(lobby_texts(&service, None, &name).await, expected);
    assert_eq!(lobby_texts(&service, Some(&visitor), &name).await, expected);

    // Both are replaced together; a blank bio removes it.
    let saved = service
        .set_about(ada, Some("Ada"), Some("   "))
        .await
        .unwrap();
    assert_eq!(saved, about("Ada", None));
    assert_eq!(
        lobby_texts(&service, Some(&visitor), &name).await,
        (Some("Ada".to_owned()), None)
    );
    service
        .set_about(ada, Some("Ada"), Some("Back again."))
        .await
        .unwrap();
    service.set_about(ada, Some("Ada"), None).await.unwrap();
    assert_eq!(service.about(ada).await.unwrap(), Some(about("Ada", None)));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn names_up_to_50_and_bios_up_to_300_characters_are_saved(db: PgPool) {
    let service = common::profile_service(&db, EventBus::default());
    let ada = new_user(&db).await;
    // Two-byte letters: the limits count characters, also in the table's checks.
    let name_50 = "ğ".repeat(50);
    let bio_300 = "ş".repeat(300);
    service
        .set_about(ada, Some(&name_50), Some(&bio_300))
        .await
        .unwrap();
    let kept = Some(about(&name_50, Some(&bio_300)));
    assert_eq!(service.about(ada).await.unwrap(), kept);

    for (name, bio) in [
        ("ğ".repeat(51), None),
        ("Ada".to_owned(), Some("ş".repeat(301))),
        ("Ada\nLovelace".to_owned(), None),
    ] {
        assert!(
            matches!(
                service.set_about(ada, Some(&name), bio.as_deref()).await,
                Err(AppError::Validation(_))
            ),
            "{name:?} {bio:?}"
        );
        assert_eq!(
            service.about(ada).await.unwrap(),
            kept,
            "the old texts stay"
        );
    }
}

/// FR-07.3, UC-07.1 E2: a text blocked by the filter is not saved, and the previous texts stay.
#[sqlx::test(migrations = "../../db/migrations")]
async fn texts_blocked_by_the_filter_store_nothing(db: PgPool) {
    let service = common::profile_service(&db, EventBus::default());
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    service
        .set_about(ada, Some("Ada"), Some("Night films."))
        .await
        .unwrap();

    for (name, bio) in [
        (format!("Ada {BLOCKED_WORD}"), None),
        ("Ada".to_owned(), Some(format!("All {BLOCKED_WORD}."))),
    ] {
        assert!(matches!(
            service.set_about(ada, Some(&name), bio.as_deref()).await,
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            service.set_about(bob, Some(&name), bio.as_deref()).await,
            Err(AppError::Validation(_))
        ));
    }
    assert_eq!(
        service.about(ada).await.unwrap(),
        Some(about("Ada", Some("Night films.")))
    );
    assert_eq!(service.about(bob).await.unwrap(), None, "nothing stored");
}

/// A screen that records what it was asked, to prove both texts reach the filter as the
/// author's profile (moderation's `ContentKind::User`).
#[derive(Default)]
struct RecordingScreen {
    calls: Mutex<Vec<(UserId, ProfileText, String)>>,
}

#[async_trait]
impl TextScreen for RecordingScreen {
    async fn screen(
        &self,
        author: UserId,
        target: ProfileText,
        text: &str,
    ) -> Result<(), AppError> {
        self.calls
            .lock()
            .unwrap()
            .push((author, target, text.to_owned()));
        Ok(())
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_filter_checks_the_name_and_the_bio_as_the_profile(db: PgPool) {
    let screen = Arc::new(RecordingScreen::default());
    let (identity, _) = identity::testing::test_service(db.clone());
    let service = ProfileService::new(
        db.clone(),
        EventBus::default(),
        identity,
        identity::VerificationService::new(db.clone()),
        CatalogService::new(db.clone()),
        screen.clone(),
    );
    let ada = new_user(&db).await;

    service
        .set_about(ada, Some(" Ada "), Some(" Night films. "))
        .await
        .unwrap();
    service.set_about(ada, Some("Ada"), None).await.unwrap();

    assert_eq!(
        *screen.calls.lock().unwrap(),
        vec![
            (
                ada,
                ProfileText::Profile(ada),
                "Ada\n\nNight films.".to_owned()
            ),
            (ada, ProfileText::Profile(ada), "Ada".to_owned()),
        ]
    );
}

/// FR-07.8: the texts belong to the lobby, so a hidden profile hides them with it.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_hidden_profile_and_its_texts_are_not_found(db: PgPool) {
    let service = common::profile_service(&db, EventBus::default());
    let owner = new_user(&db).await;
    let visitor = actor(new_user(&db).await, Role::User);
    let moderator = actor(new_user(&db).await, Role::Moderator);
    let name = username(&db, owner).await;
    service
        .set_about(owner, Some("Owner"), Some("A bio."))
        .await
        .unwrap();
    suspend(&db, owner).await;

    // Staff browsing the site are visitors like anyone (FR-02.4); moderation reads the texts
    // through its source.
    for viewer in [None, Some(&visitor), Some(&moderator)] {
        assert!(matches!(
            service.lobby(viewer, &name).await,
            Err(AppError::NotFound)
        ));
    }
    let owner = actor(owner, Role::User);
    assert_eq!(
        lobby_texts(&service, Some(&owner), &name).await,
        (Some("Owner".to_owned()), Some("A bio.".to_owned())),
        "the owner still sees their profile"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn deleting_the_account_removes_the_texts(db: PgPool) {
    let service = common::profile_service(&db, EventBus::default());
    let ada = new_user(&db).await;
    service
        .set_about(ada, Some("Ada"), Some("A bio."))
        .await
        .unwrap();

    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(ada)
        .execute(&db)
        .await
        .unwrap();

    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM profile.about")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(rows, 0);
}

/// K5 for `ContentKind::User`: removing a profile clears the name, the bio, the photo row and
/// its stored file, for that user only.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_moderators_removal_clears_name_bio_and_photo_and_an_admin_restores_them(db: PgPool) {
    let photos = MemoryPhotoStore::default();
    let service = common::profile_service(&db, EventBus::default())
        .with_photo_store(Arc::new(photos.clone()));
    let source = service.about_source();
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    for user in [ada, bob] {
        service
            .set_about(user, Some("Name"), Some("Bio."))
            .await
            .unwrap();
        service
            .set_photo(user, &photo_samples::png(32, 32, "x"))
            .await
            .unwrap();
    }

    source.remove(ada.0).await.unwrap();
    source.remove(ada.0).await.unwrap();

    assert_eq!(service.about(ada).await.unwrap(), None);
    let name = username(&db, ada).await;
    assert_eq!(
        service.lobby(None, &name).await.unwrap().photo_version,
        None
    );
    // SR-19: the file is kept for an Admin's restore, and the clean-up leaves it alone.
    assert_eq!(photos.keys().len(), 2, "ada's file is kept");
    assert_eq!(
        service.about(bob).await.unwrap(),
        Some(about("Name", Some("Bio.")))
    );

    source.restore(ada.0).await.unwrap();
    // Nothing is kept any more, and the second restore says so (#425 review).
    assert!(source.restore(ada.0).await.is_err());

    assert_eq!(
        service.about(ada).await.unwrap(),
        Some(about("Name", Some("Bio.")))
    );
    assert!(
        service
            .lobby(None, &name)
            .await
            .unwrap()
            .photo_version
            .is_some()
    );
    assert_eq!(photos.keys().len(), 2);
}

/// SR-19: a restore never overwrites what the user set after the removal; a photo that does not
/// come back loses its file.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_restore_keeps_what_the_user_set_since(db: PgPool) {
    let photos = MemoryPhotoStore::default();
    let service = common::profile_service(&db, EventBus::default())
        .with_photo_store(Arc::new(photos.clone()));
    let source = service.about_source();
    let ada = new_user(&db).await;
    service
        .set_about(ada, Some("Old"), Some("Old bio."))
        .await
        .unwrap();
    service
        .set_photo(ada, &photo_samples::png(32, 32, "old"))
        .await
        .unwrap();
    source.remove(ada.0).await.unwrap();
    service.set_about(ada, Some("New"), None).await.unwrap();
    service
        .set_photo(ada, &photo_samples::png(32, 32, "new"))
        .await
        .unwrap();

    source.restore(ada.0).await.unwrap();

    // The new name stays; the bio the user left empty comes back (#425 review).
    assert_eq!(
        service.about(ada).await.unwrap(),
        Some(about("New", Some("Old bio.")))
    );
    assert_eq!(
        photos.keys().len(),
        1,
        "the old file is gone, the new one stays"
    );
}

/// BG-PROF-06: a bio needs no display name; the lobby then shows the username alone.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_bio_without_a_display_name_is_saved(db: PgPool) {
    let service = common::profile_service(&db, EventBus::default());
    let ada = new_user(&db).await;
    let name = username(&db, ada).await;
    service
        .set_about(ada, Some("Ada"), Some("Night films."))
        .await
        .unwrap();

    for display_name in [None, Some("   ")] {
        let saved = service
            .set_about(ada, display_name, Some(" Night films. "))
            .await
            .unwrap();
        let expected = About {
            display_name: None,
            bio: Some("Night films.".to_owned()),
        };
        assert_eq!(saved, expected);
        assert_eq!(service.about(ada).await.unwrap(), Some(expected));
        assert_eq!(
            lobby_texts(&service, None, &name).await,
            (None, Some("Night films.".to_owned()))
        );
    }
}

/// BG-PROF-06: clearing both texts removes the row, as for a user who never set them.
#[sqlx::test(migrations = "../../db/migrations")]
async fn clearing_both_removes_the_row(db: PgPool) {
    let service = common::profile_service(&db, EventBus::default());
    let ada = new_user(&db).await;
    let name = username(&db, ada).await;
    service
        .set_about(ada, Some("Ada"), Some("Night films."))
        .await
        .unwrap();

    let saved = service.set_about(ada, Some(" "), None).await.unwrap();

    assert_eq!(
        saved,
        About {
            display_name: None,
            bio: None
        }
    );
    assert_eq!(service.about(ada).await.unwrap(), None);
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM profile.about WHERE user_id = $1")
        .bind(ada)
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(rows, 0);
    assert_eq!(lobby_texts(&service, None, &name).await, (None, None));
    // Clearing again is fine.
    service.set_about(ada, None, None).await.unwrap();
}

/// BG-PROF-06: the filter screens only what is set; nothing set means no screen call.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_filter_screens_only_the_bio_when_no_name(db: PgPool) {
    let screen = Arc::new(RecordingScreen::default());
    let (identity, _) = identity::testing::test_service(db.clone());
    let service = ProfileService::new(
        db.clone(),
        EventBus::default(),
        identity,
        identity::VerificationService::new(db.clone()),
        CatalogService::new(db.clone()),
        screen.clone(),
    );
    let ada = new_user(&db).await;

    service
        .set_about(ada, None, Some(" Night films. "))
        .await
        .unwrap();
    service.set_about(ada, Some(""), None).await.unwrap();

    assert_eq!(
        *screen.calls.lock().unwrap(),
        vec![(ada, ProfileText::Profile(ada), "Night films.".to_owned())]
    );
}

/// #425 review: a restore puts back each field the user has not set since (a new display name
/// keeps the old bio coming back), and a restore with no copy left says so.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_restore_fills_each_empty_field_and_refuses_when_nothing_is_kept(db: PgPool) {
    let service = common::profile_service(&db, EventBus::default());
    let source = service.about_source();
    let ada = new_user(&db).await;
    service
        .set_about(ada, Some("Old"), Some("Old bio."))
        .await
        .unwrap();
    source.remove(ada.0).await.unwrap();
    service.set_about(ada, Some("New"), None).await.unwrap();

    source.restore(ada.0).await.unwrap();

    assert_eq!(
        service.about(ada).await.unwrap(),
        Some(about("New", Some("Old bio.")))
    );
    let again = source.restore(ada.0).await;
    assert!(
        matches!(again, Err(kernel::AppError::Conflict(_))),
        "{again:?}"
    );
}
