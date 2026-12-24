//! Reviews of diary entries (FR-08.3): at most 5000 characters, a spoiler mark, the content
//! filter before storing; only the author changes them; a moderator's removal hides them
//! (FR-15.6) through the review source moderation uses (K5).

mod common;

use common::{BLOCKED_WORD, new_user};
use kernel::{Actor, AppError, EventBus, FilmId, Role, SessionId, UserId};
use profile::{LogFilm, ProfileService, Review};
use sqlx::PgPool;
use uuid::Uuid;

const DUNE: FilmId = FilmId(438_631);

async fn setup(db: &PgPool) -> ProfileService {
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title) VALUES ($1, 'Dune', 'Dune')",
    )
    .bind(DUNE)
    .execute(db)
    .await
    .unwrap();
    common::profile_service(db, EventBus::default())
}

async fn logged(service: &ProfileService, user: UserId) -> Uuid {
    service
        .log_film(
            user,
            LogFilm {
                film: DUNE,
                watched_on: "2026-11-01".to_owned(),
                rating: None,
                rewatch: false,
            },
        )
        .await
        .unwrap()
}

/// The review of the user's only entry, as their own diary shows it.
async fn review(service: &ProfileService, user: UserId) -> Option<Review> {
    service.diary(user, None, None).await.unwrap()[0]
        .review
        .clone()
}

async fn stored_reviews(db: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM profile.reviews")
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

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_review_is_written_trimmed_and_replaced(db: PgPool) {
    let service = setup(&db).await;
    let user = new_user(&db).await;
    let entry = logged(&service, user).await;
    assert_eq!(review(&service, user).await, None);

    service
        .write_review(user, entry, "  Sand, everywhere.  ", false)
        .await
        .unwrap();
    let first = review(&service, user).await.unwrap();
    assert_eq!(first.text, "Sand, everywhere.");
    assert!(!first.spoiler);

    service
        .write_review(user, entry, "Paul drinks the water.", true)
        .await
        .unwrap();
    let second = review(&service, user).await.unwrap();
    assert_eq!(second.id, first.id, "one review per entry");
    assert_eq!(second.text, "Paul drinks the water.");
    assert!(second.spoiler);
    assert_eq!(stored_reviews(&db).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn empty_too_long_or_blocked_reviews_store_nothing(db: PgPool) {
    let service = setup(&db).await;
    let user = new_user(&db).await;
    let entry = logged(&service, user).await;

    for text in [
        "   ".to_owned(),
        "a".repeat(5001),
        format!("This is {BLOCKED_WORD}."),
    ] {
        assert!(
            matches!(
                service.write_review(user, entry, &text, false).await,
                Err(AppError::Validation(_))
            ),
            "{} characters",
            text.len()
        );
    }
    assert_eq!(stored_reviews(&db).await, 0);

    service
        .write_review(user, entry, &"a".repeat(5000), false)
        .await
        .unwrap();
    assert_eq!(stored_reviews(&db).await, 1);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_the_author_writes_or_deletes_a_review(db: PgPool) {
    let service = setup(&db).await;
    let author = new_user(&db).await;
    let other = new_user(&db).await;
    let entry = logged(&service, author).await;
    service
        .write_review(author, entry, "Mine.", false)
        .await
        .unwrap();

    assert!(matches!(
        service.write_review(other, entry, "Not mine.", false).await,
        Err(AppError::NotFound)
    ));
    assert!(matches!(
        service.delete_review(other, entry).await,
        Err(AppError::NotFound)
    ));
    assert!(matches!(
        service
            .write_review(author, Uuid::now_v7(), "No entry.", false)
            .await,
        Err(AppError::NotFound)
    ));
    assert_eq!(review(&service, author).await.unwrap().text, "Mine.");

    service.delete_review(author, entry).await.unwrap();
    assert_eq!(review(&service, author).await, None);
    // Deleting again is fine: the entry is still there.
    service.delete_review(author, entry).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn deleting_the_entry_deletes_its_review(db: PgPool) {
    let service = setup(&db).await;
    let user = new_user(&db).await;
    let entry = logged(&service, user).await;
    service
        .write_review(user, entry, "Gone soon.", false)
        .await
        .unwrap();

    service.delete_entry(user, entry).await.unwrap();

    assert_eq!(stored_reviews(&db).await, 0);
}

/// FR-15.6 through moderation's source (K5): the snapshot shows the author and text; a removed
/// review disappears from the diary and cannot be written again.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_moderator_reads_and_removes_a_review(db: PgPool) {
    let service = setup(&db).await;
    let author = new_user(&db).await;
    let moderator = actor(new_user(&db).await, Role::Moderator);
    let entry = logged(&service, author).await;
    service
        .write_review(author, entry, "Reported text.", true)
        .await
        .unwrap();
    let id = review(&service, author).await.unwrap().id;
    let source = service.review_source();

    assert_eq!(
        source.snapshot(&moderator, id).await.unwrap(),
        (author, "Reported text.".to_owned())
    );

    source.remove(id).await.unwrap();
    source.remove(id).await.unwrap();

    assert_eq!(review(&service, author).await, None);
    assert!(matches!(
        source.snapshot(&moderator, id).await,
        Err(AppError::NotFound)
    ));
    assert!(matches!(
        service
            .write_review(author, entry, "Trying again.", false)
            .await,
        Err(AppError::Conflict(_))
    ));
    assert!(matches!(
        source.snapshot(&moderator, Uuid::now_v7()).await,
        Err(AppError::NotFound)
    ));
}

/// SR-37, SEC-PROF-04: the author cannot clear a moderator's removal by deleting the review
/// first. The delete answers as for an entry without a review (nothing new is told), the
/// removed row stays, the next write is still `Conflict`, and the review stays off the film
/// page and the diary.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removed_review_stays_removed_after_the_author_deletes_it(db: PgPool) {
    let service = setup(&db).await;
    let author = new_user(&db).await;
    let entry = logged(&service, author).await;
    service
        .write_review(author, entry, "Reported text.", false)
        .await
        .unwrap();
    let id = review(&service, author).await.unwrap().id;
    service.review_source().remove(id).await.unwrap();

    service.delete_review(author, entry).await.unwrap();
    assert!(matches!(
        service
            .write_review(author, entry, "Reported text.", false)
            .await,
        Err(AppError::Conflict(_))
    ));
    let removed: bool =
        sqlx::query_scalar("SELECT removed_at IS NOT NULL FROM profile.reviews WHERE id = $1")
            .bind(id)
            .fetch_one(&db)
            .await
            .unwrap();
    assert!(removed);
    assert_eq!(review(&service, author).await, None);
}

/// A reporter only gets a snapshot of a review they may see: a suspended author's review is
/// hidden from other users, but not from staff.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_snapshot_follows_the_privacy_check(db: PgPool) {
    let service = setup(&db).await;
    let author = new_user(&db).await;
    let reader = actor(new_user(&db).await, Role::User);
    let moderator = actor(new_user(&db).await, Role::Moderator);
    let entry = logged(&service, author).await;
    service
        .write_review(author, entry, "Visible until suspended.", false)
        .await
        .unwrap();
    let id = review(&service, author).await.unwrap().id;
    let source = service.review_source();
    assert!(source.snapshot(&reader, id).await.is_ok());

    identity::testing::suspend(&db, author).await;

    assert!(matches!(
        source.snapshot(&reader, id).await,
        Err(AppError::NotFound)
    ));
    assert!(source.snapshot(&moderator, id).await.is_ok());
}

/// FR-02.4, decision 6 of authz-policy: moderation's source is a staff tool, so a moderator or
/// an admin who reports a review gets its snapshot even when the author's reviews are private
/// or a block stands between them; a user does not.
#[sqlx::test(migrations = "../../db/migrations")]
async fn staff_get_the_snapshot_of_a_private_or_blocked_review(db: PgPool) {
    let service = setup(&db).await;
    let author = new_user(&db).await;
    let reader = actor(new_user(&db).await, Role::User);
    let moderator = actor(new_user(&db).await, Role::Moderator);
    let admin = actor(new_user(&db).await, Role::Admin);
    let entry = logged(&service, author).await;
    service
        .write_review(author, entry, "Hidden from readers.", false)
        .await
        .unwrap();
    let id = review(&service, author).await.unwrap().id;
    let source = service.review_source();
    identity::testing::set_privacy(
        &db,
        author,
        identity::Scope::Reviews,
        identity::PrivacyLevel::Private,
    )
    .await;
    identity::testing::block(&db, author, moderator.id).await;

    assert!(matches!(
        source.snapshot(&reader, id).await,
        Err(AppError::NotFound)
    ));
    for staff in [&moderator, &admin] {
        assert_eq!(
            source.snapshot(staff, id).await.unwrap(),
            (author, "Hidden from readers.".to_owned())
        );
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_visitor_sees_the_review_with_its_spoiler_mark(db: PgPool) {
    let service = setup(&db).await;
    let author = new_user(&db).await;
    let entry = logged(&service, author).await;
    service
        .write_review(author, entry, "The ending!", true)
        .await
        .unwrap();
    let username: String =
        sqlx::query_scalar("SELECT username::text FROM identity.users WHERE id = $1")
            .bind(author)
            .fetch_one(&db)
            .await
            .unwrap();

    let diary = service
        .visible_diary(None, &username, None, None, 1)
        .await
        .unwrap();

    let review = diary.items[0].entry.review.clone().unwrap();
    assert_eq!(review.text, "The ending!");
    assert!(review.spoiler);
}

/// BG-PROF-19: notification names the film of a review its author was told was removed.
#[sqlx::test(migrations = "../../db/migrations")]
async fn review_film_finds_a_removed_review(db: PgPool) {
    let service = setup(&db).await;
    let user = new_user(&db).await;
    let entry = logged(&service, user).await;
    service
        .write_review(user, entry, "Sand, everywhere.", false)
        .await
        .unwrap();
    let review: Uuid = sqlx::query_scalar("SELECT id FROM profile.reviews WHERE entry_id = $1")
        .bind(entry)
        .fetch_one(&db)
        .await
        .unwrap();

    assert_eq!(service.review_film(review).await.unwrap(), Some(DUNE));
    service.review_source().remove(review).await.unwrap();
    assert_eq!(service.review_film(review).await.unwrap(), Some(DUNE));
    assert_eq!(service.review_film(Uuid::now_v7()).await.unwrap(), None);
}
