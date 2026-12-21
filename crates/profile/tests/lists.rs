//! Custom lists (FR-07.7, FR-07.8): create, add and remove films, reorder and delete; adding a
//! film twice is refused; texts pass the content filter; only the owner changes a list; visitors
//! need the Lists section; moderators read and remove lists (K5, FR-15.6).

mod common;

use common::{BLOCKED_WORD, new_user};
use identity::testing::suspend;
use kernel::{Actor, AppError, EventBus, FilmId, Role, SessionId, UserId};
use profile::{ListTexts, ProfileService};
use sqlx::PgPool;
use uuid::Uuid;

const A: FilmId = FilmId(1);
const B: FilmId = FilmId(2);
const C: FilmId = FilmId(3);
const D: FilmId = FilmId(4);
const E: FilmId = FilmId(5);

async fn setup(db: &PgPool) -> ProfileService {
    for film in 1..=5i64 {
        sqlx::query("INSERT INTO catalog.films (id, title, original_title) VALUES ($1, $2, $2)")
            .bind(film)
            .bind(format!("Film {film}"))
            .execute(db)
            .await
            .unwrap();
    }
    common::profile_service(db, EventBus::default())
}

fn texts(title: &str, description: Option<&str>) -> ListTexts {
    ListTexts {
        title: title.to_owned(),
        description: description.map(str::to_owned),
    }
}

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

async fn films_of(service: &ProfileService, list: Uuid) -> Vec<FilmId> {
    service
        .visible_list(None, list, 1)
        .await
        .unwrap()
        .films
        .items
        .into_iter()
        .map(|card| card.id)
        .collect()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_list_is_created_filled_reordered_and_shown(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let name = username(&db, owner).await;

    let list = service
        .create_list(owner, texts("  Rainy Sunday films ", Some("  Calm ones. ")))
        .await
        .unwrap();
    for film in [C, A, E, B, D] {
        service.add_to_list(owner, list, film).await.unwrap();
    }
    assert_eq!(films_of(&service, list).await, vec![C, A, E, B, D]);

    service.remove_from_list(owner, list, E).await.unwrap();
    service.remove_from_list(owner, list, E).await.unwrap();
    service
        .reorder_list(owner, list, &[A, B, C, D])
        .await
        .unwrap();
    assert_eq!(films_of(&service, list).await, vec![A, B, C, D]);
    service.add_to_list(owner, list, E).await.unwrap();
    assert_eq!(films_of(&service, list).await, vec![A, B, C, D, E]);

    let view = service.visible_list(None, list, 1).await.unwrap();
    assert_eq!(view.title, "Rainy Sunday films");
    assert_eq!(view.description.as_deref(), Some("Calm ones."));
    assert_eq!(view.username, name);

    let lists = service.visible_lists(None, &name, 1).await.unwrap();
    assert_eq!(lists.items.len(), 1);
    assert_eq!(lists.items[0].film_count, 5);
    let preview: Vec<FilmId> = lists.items[0].preview.iter().map(|c| c.id).collect();
    assert_eq!(preview, vec![A, B, C, D]);

    service
        .change_list(owner, list, texts("Sunday films", None))
        .await
        .unwrap();
    let view = service.visible_list(None, list, 1).await.unwrap();
    assert_eq!(view.title, "Sunday films");
    assert_eq!(view.description, None);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_is_on_a_list_once_and_must_exist(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let list = service.create_list(owner, texts("L", None)).await.unwrap();
    service.add_to_list(owner, list, A).await.unwrap();

    assert!(matches!(
        service.add_to_list(owner, list, A).await,
        Err(AppError::Conflict(_))
    ));
    assert!(matches!(
        service.add_to_list(owner, list, FilmId(999_999)).await,
        Err(AppError::NotFound)
    ));
    assert_eq!(films_of(&service, list).await, vec![A]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_reorder_must_hold_the_lists_films_exactly(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let list = service.create_list(owner, texts("L", None)).await.unwrap();
    for film in [A, B, C] {
        service.add_to_list(owner, list, film).await.unwrap();
    }

    for order in [vec![A, B], vec![A, B, B], vec![A, B, D]] {
        assert!(matches!(
            service.reorder_list(owner, list, &order).await,
            Err(AppError::Validation(_))
        ));
    }
    assert_eq!(films_of(&service, list).await, vec![A, B, C]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn bad_or_blocked_texts_store_nothing(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;

    for (title, description) in [
        ("  ".to_owned(), None),
        ("a".repeat(101), None),
        ("Fine".to_owned(), Some("d".repeat(1001))),
        (format!("My {BLOCKED_WORD} list"), None),
        ("Fine".to_owned(), Some(format!("All {BLOCKED_WORD}."))),
    ] {
        assert!(matches!(
            service
                .create_list(owner, texts(&title, description.as_deref()))
                .await,
            Err(AppError::Validation(_))
        ));
    }
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM profile.lists")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(count, 0);

    let list = service.create_list(owner, texts("Ok", None)).await.unwrap();
    assert!(matches!(
        service
            .change_list(owner, list, texts(BLOCKED_WORD, None))
            .await,
        Err(AppError::Validation(_))
    ));
    assert_eq!(
        service.visible_list(None, list, 1).await.unwrap().title,
        "Ok"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_the_owner_changes_a_list(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let other = new_user(&db).await;
    let list = service
        .create_list(owner, texts("Mine", None))
        .await
        .unwrap();
    service.add_to_list(owner, list, A).await.unwrap();

    assert!(matches!(
        service
            .change_list(other, list, texts("Theirs", None))
            .await,
        Err(AppError::NotFound)
    ));
    assert!(matches!(
        service.add_to_list(other, list, B).await,
        Err(AppError::NotFound)
    ));
    assert!(matches!(
        service.remove_from_list(other, list, A).await,
        Err(AppError::NotFound)
    ));
    assert!(matches!(
        service.reorder_list(other, list, &[A]).await,
        Err(AppError::NotFound)
    ));
    assert!(matches!(
        service.delete_list(other, list).await,
        Err(AppError::NotFound)
    ));
    assert_eq!(films_of(&service, list).await, vec![A]);

    service.delete_list(owner, list).await.unwrap();
    assert!(matches!(
        service.visible_list(None, list, 1).await,
        Err(AppError::NotFound)
    ));
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM profile.list_films")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(rows, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn lists_and_their_films_are_limited(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    for n in 0..100 {
        service
            .create_list(owner, texts(&format!("List {n}"), None))
            .await
            .unwrap();
    }
    assert!(matches!(
        service.create_list(owner, texts("One more", None)).await,
        Err(AppError::Validation(_))
    ));

    let other = new_user(&db).await;
    let full = service
        .create_list(other, texts("Full", None))
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title)
         SELECT 1000 + n, 'F', 'F' FROM generate_series(1, 500) AS n",
    )
    .execute(&db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO profile.list_films (list_id, film_id, position)
         SELECT $1, 1000 + n, n FROM generate_series(1, 500) AS n",
    )
    .bind(full)
    .execute(&db)
    .await
    .unwrap();
    assert!(matches!(
        service.add_to_list(other, full, A).await,
        Err(AppError::Validation(_))
    ));
}

/// FR-07.8: a hidden owner's lists are `NotFound` to visitors, in the list of lists and by id.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_hidden_owners_lists_are_not_found(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let visitor = actor(new_user(&db).await, Role::User);
    let moderator = actor(new_user(&db).await, Role::Moderator);
    let name = username(&db, owner).await;
    let list = service
        .create_list(owner, texts("Mine", None))
        .await
        .unwrap();
    suspend(&db, owner).await;

    // Staff browsing the site are visitors like anyone (FR-02.4); they see hidden lists only
    // through moderation's source (`a_moderator_reads_and_removes_a_list`).
    for viewer in [None, Some(&visitor), Some(&moderator)] {
        assert!(matches!(
            service.visible_lists(viewer, &name, 1).await,
            Err(AppError::NotFound)
        ));
        assert!(matches!(
            service.visible_list(viewer, list, 1).await,
            Err(AppError::NotFound)
        ));
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_moderator_reads_and_removes_a_list(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let moderator = actor(new_user(&db).await, Role::Moderator);
    let name = username(&db, owner).await;
    let list = service
        .create_list(owner, texts("Title", Some("Text.")))
        .await
        .unwrap();
    let source = service.list_source();

    assert_eq!(
        source.snapshot(&moderator, list).await.unwrap(),
        (owner, "Title\n\nText.".to_owned())
    );
    source.remove(list).await.unwrap();
    source.remove(list).await.unwrap();

    assert!(matches!(
        source.snapshot(&moderator, list).await,
        Err(AppError::NotFound)
    ));
    assert!(matches!(
        service.visible_list(None, list, 1).await,
        Err(AppError::NotFound)
    ));
    assert!(
        service
            .visible_lists(None, &name, 1)
            .await
            .unwrap()
            .items
            .is_empty()
    );
    assert!(matches!(
        service.change_list(owner, list, texts("Back", None)).await,
        Err(AppError::Conflict(_))
    ));
    assert!(matches!(
        service.add_to_list(owner, list, A).await,
        Err(AppError::Conflict(_))
    ));
    // The owner can still delete it.
    service.delete_list(owner, list).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_listed_film_stays_and_a_deleted_account_takes_its_lists(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let list = service.create_list(owner, texts("L", None)).await.unwrap();
    service.add_to_list(owner, list, A).await.unwrap();

    let deleted = sqlx::query("DELETE FROM catalog.films WHERE id = $1")
        .bind(A)
        .execute(&db)
        .await;
    assert!(
        deleted
            .err()
            .and_then(|error| error
                .as_database_error()
                .map(|e| e.is_foreign_key_violation()))
            .unwrap_or(false),
        "a film on a list cannot be deleted"
    );

    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(owner)
        .execute(&db)
        .await
        .unwrap();
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM profile.lists")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(left, 0);
}

/// BG-PROF-04 (W-LISTS-03): list rows name the film's directors in credit order; a film without
/// stored details has none.
#[sqlx::test(migrations = "../../db/migrations")]
async fn list_cards_name_the_directors_in_credit_order(db: PgPool) {
    let service = setup(&db).await;
    sqlx::query("INSERT INTO catalog.film_details (film_id) VALUES ($1)")
        .bind(A)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query("INSERT INTO catalog.people (id, name) VALUES (7, 'Lana'), (8, 'Lilly')")
        .execute(&db)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO catalog.credits (id, film_id, person_id, kind, department, job, position)
         VALUES ('d-8', $1, 8, 'crew', 'Directing', 'Director', 1),
                ('d-7', $1, 7, 'crew', 'Directing', 'Director', 0)",
    )
    .bind(A)
    .execute(&db)
    .await
    .unwrap();
    let owner = new_user(&db).await;
    let list = service
        .create_list(owner, texts("Siblings", None))
        .await
        .unwrap();
    service.add_to_list(owner, list, A).await.unwrap();
    service.add_to_list(owner, list, B).await.unwrap();

    let view = service.visible_list(None, list, 1).await.unwrap();

    let directors: Vec<(FilmId, Vec<(i64, String)>)> = view
        .films
        .items
        .iter()
        .map(|card| {
            let names = card
                .directors
                .iter()
                .map(|director| (director.id.0, director.name.clone()))
                .collect();
            (card.id, names)
        })
        .collect();
    assert_eq!(
        directors,
        vec![
            (A, vec![(7, "Lana".to_owned()), (8, "Lilly".to_owned())]),
            (B, vec![]),
        ]
    );
}

/// BG-PROF-03: the lists' total counts every list that is not removed.
#[sqlx::test(migrations = "../../db/migrations")]
async fn lists_total_counts_every_page(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let name = username(&db, owner).await;
    let mut last = None;
    for index in 0..32 {
        last = Some(
            service
                .create_list(owner, texts(&format!("List {index}"), None))
                .await
                .unwrap(),
        );
    }
    // One of the 32 is removed by a moderator: 31 are left.
    service.list_source().remove(last.unwrap()).await.unwrap();

    let first = service.visible_lists(None, &name, 1).await.unwrap();
    assert_eq!(
        (first.items.len(), first.has_more, first.total),
        (30, true, 31)
    );
    let second = service.visible_lists(None, &name, 2).await.unwrap();
    assert_eq!((second.items.len(), second.total), (1, 31));
}

/// BG-PROF-08: the film state lists the caller's own lists that hold the film, newest list
/// first; another user's list and a removed list are not listed.
#[sqlx::test(migrations = "../../db/migrations")]
async fn film_state_lists_the_callers_lists_that_hold_it(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let other = new_user(&db).await;
    let older = service
        .create_list(owner, texts("Older", None))
        .await
        .unwrap();
    let newer = service
        .create_list(owner, texts("Newer", None))
        .await
        .unwrap();
    let without = service
        .create_list(owner, texts("Without", None))
        .await
        .unwrap();
    let removed = service
        .create_list(owner, texts("Removed", None))
        .await
        .unwrap();
    let foreign = service
        .create_list(other, texts("Foreign", None))
        .await
        .unwrap();
    for list in [older, newer, removed] {
        service.add_to_list(owner, list, A).await.unwrap();
    }
    service.add_to_list(owner, without, B).await.unwrap();
    service.add_to_list(other, foreign, A).await.unwrap();
    service.list_source().remove(removed).await.unwrap();

    let state = service.film_state(owner, A).await.unwrap();

    assert_eq!(state.lists, vec![newer, older]);
    assert!(service.film_state(owner, C).await.unwrap().lists.is_empty());
}

/// Sets the list's `updated_at` far back, so the next change shows as a newer time.
async fn age_list(db: &PgPool, list: Uuid) -> time::OffsetDateTime {
    sqlx::query_scalar(
        "UPDATE profile.lists SET updated_at = '2000-01-01T00:00:00Z' WHERE id = $1
         RETURNING updated_at",
    )
    .bind(list)
    .fetch_one(db)
    .await
    .unwrap()
}

async fn updated_at(service: &ProfileService, list: Uuid) -> time::OffsetDateTime {
    service
        .visible_list(None, list, 1)
        .await
        .unwrap()
        .updated_at
}

/// BG-PROF-10: adding, reordering or removing films bumps the list's "updated" time; a
/// removal that removes nothing does not.
#[sqlx::test(migrations = "../../db/migrations")]
async fn adding_or_moving_a_film_updates_the_list_time(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let list = service
        .create_list(owner, texts("Title", None))
        .await
        .unwrap();
    let created = updated_at(&service, list).await;
    assert!(created > time::OffsetDateTime::UNIX_EPOCH);

    let old = age_list(&db, list).await;
    service.add_to_list(owner, list, A).await.unwrap();
    service.add_to_list(owner, list, B).await.unwrap();
    assert!(updated_at(&service, list).await > old);

    let old = age_list(&db, list).await;
    service.reorder_list(owner, list, &[B, A]).await.unwrap();
    assert!(updated_at(&service, list).await > old);

    let old = age_list(&db, list).await;
    service.remove_from_list(owner, list, A).await.unwrap();
    assert!(updated_at(&service, list).await > old);

    // Removing a film that is not on the list changes nothing.
    let old = age_list(&db, list).await;
    service.remove_from_list(owner, list, E).await.unwrap();
    assert_eq!(updated_at(&service, list).await, old);
}

/// BG-PROF-10: a list names its owner as the lobby does: display name, photo and tick.
#[sqlx::test(migrations = "../../db/migrations")]
async fn list_names_its_owner_with_display_name_and_photo(db: PgPool) {
    let service = setup(&db)
        .await
        .with_photo_store(std::sync::Arc::new(profile::MemoryPhotoStore::default()));
    let owner = new_user(&db).await;
    let name = username(&db, owner).await;
    let list = service
        .create_list(owner, texts("Title", None))
        .await
        .unwrap();
    let plain = service.visible_list(None, list, 1).await.unwrap();
    assert_eq!(
        (
            plain.owner,
            plain.username.as_str(),
            plain.owner_display_name,
            plain.owner_photo_version,
            plain.owner_verified
        ),
        (owner, name.as_str(), None, None, false)
    );

    sqlx::query("INSERT INTO profile.about (user_id, display_name) VALUES ($1, 'Ada')")
        .bind(owner)
        .execute(&db)
        .await
        .unwrap();
    let version = service
        .set_photo(owner, &profile::photo_samples::png(10, 10, "x"))
        .await
        .unwrap();
    let admin = new_user(&db).await;
    identity::testing::set_role(&db, admin, Role::Admin).await;
    let verification = identity::VerificationService::new(db.clone());
    let application = verification
        .apply(
            &actor(owner, Role::User),
            identity::ApplicationForm {
                account_type: identity::AccountType::Critic,
                description: "Film critic writing weekly reviews since 2019.".into(),
                link: "https://example.org/critic".into(),
            },
        )
        .await
        .unwrap();
    verification
        .approve(&actor(admin, Role::Admin), application.id)
        .await
        .unwrap();

    let view = service.visible_list(None, list, 1).await.unwrap();

    assert_eq!(view.owner_display_name.as_deref(), Some("Ada"));
    assert_eq!(view.owner_photo_version, Some(version));
    assert!(view.owner_verified);
}

/// Hiding test (BG-PROF-10, SEC-PROF-02): a list hidden by its owner's level reveals nothing
/// about the owner, not even their name.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_hidden_lists_owner_is_not_revealed(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let stranger = actor(new_user(&db).await, Role::User);
    sqlx::query("INSERT INTO profile.about (user_id, display_name) VALUES ($1, 'Ada')")
        .bind(owner)
        .execute(&db)
        .await
        .unwrap();
    let list = service
        .create_list(owner, texts("Title", None))
        .await
        .unwrap();
    identity::testing::set_privacy(
        &db,
        owner,
        identity::Scope::Lists,
        identity::PrivacyLevel::Private,
    )
    .await;

    for viewer in [None, Some(&stranger)] {
        assert!(matches!(
            service.visible_list(viewer, list, 1).await,
            Err(AppError::NotFound)
        ));
    }
    let own = service
        .visible_list(Some(&actor(owner, Role::User)), list, 1)
        .await
        .unwrap();
    assert_eq!(own.owner_display_name.as_deref(), Some("Ada"));
}

/// BG-PROF-11: one call adds, removes and orders the films.
#[sqlx::test(migrations = "../../db/migrations")]
async fn replacing_adds_removes_and_orders_at_once(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let list = service
        .create_list(owner, texts("Title", None))
        .await
        .unwrap();
    for film in [A, B, C] {
        service.add_to_list(owner, list, film).await.unwrap();
    }

    let old = age_list(&db, list).await;
    service
        .replace_list_films(owner, list, &[D, C, A])
        .await
        .unwrap();
    assert_eq!(films_of(&service, list).await, vec![D, C, A]);
    assert!(
        updated_at(&service, list).await > old,
        "the list time moves"
    );

    // An empty list clears it.
    service.replace_list_films(owner, list, &[]).await.unwrap();
    assert!(films_of(&service, list).await.is_empty());
}

/// BG-PROF-11: another user's list is `NotFound` and keeps its films.
#[sqlx::test(migrations = "../../db/migrations")]
async fn replacing_another_users_list_is_not_found(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let other = new_user(&db).await;
    let list = service
        .create_list(owner, texts("Title", None))
        .await
        .unwrap();
    service.add_to_list(owner, list, A).await.unwrap();

    for (user, id) in [(other, list), (owner, Uuid::now_v7())] {
        assert!(matches!(
            service.replace_list_films(user, id, &[B]).await,
            Err(AppError::NotFound)
        ));
    }
    assert_eq!(films_of(&service, list).await, vec![A]);
}

/// BG-PROF-11: a list removed by a moderator cannot be changed.
#[sqlx::test(migrations = "../../db/migrations")]
async fn replacing_a_removed_list_is_a_conflict(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let list = service
        .create_list(owner, texts("Title", None))
        .await
        .unwrap();
    service.list_source().remove(list).await.unwrap();

    assert!(matches!(
        service.replace_list_films(owner, list, &[A]).await,
        Err(AppError::Conflict(_))
    ));
}

/// BG-PROF-11: a film outside the catalogue is `NotFound`, and the list stays as it was.
#[sqlx::test(migrations = "../../db/migrations")]
async fn an_unknown_film_leaves_the_list_unchanged(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let list = service
        .create_list(owner, texts("Title", None))
        .await
        .unwrap();
    for film in [A, B] {
        service.add_to_list(owner, list, film).await.unwrap();
    }

    assert!(matches!(
        service
            .replace_list_films(owner, list, &[C, FilmId(999_999_999), A])
            .await,
        Err(AppError::NotFound)
    ));
    assert_eq!(films_of(&service, list).await, vec![A, B]);
    assert!(matches!(
        service.replace_list_films(owner, list, &[A, A]).await,
        Err(AppError::Validation(_))
    ));
}

/// BG-PROF-12: moving one film shifts the films between its old and new place, and keeps the
/// rest; moving it to its own place changes nothing.
#[sqlx::test(migrations = "../../db/migrations")]
async fn moving_one_film_keeps_the_others_in_order(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let other = new_user(&db).await;
    let list = service
        .create_list(owner, texts("Title", None))
        .await
        .unwrap();
    for film in [A, B, C, D, E] {
        service.add_to_list(owner, list, film).await.unwrap();
    }

    let old = age_list(&db, list).await;
    service.move_list_film(owner, list, D, 2).await.unwrap();
    assert_eq!(films_of(&service, list).await, vec![A, D, B, C, E]);
    assert!(
        updated_at(&service, list).await > old,
        "the list time moves"
    );
    service.move_list_film(owner, list, A, 5).await.unwrap();
    assert_eq!(films_of(&service, list).await, vec![D, B, C, E, A]);
    service.move_list_film(owner, list, C, 3).await.unwrap();
    assert_eq!(films_of(&service, list).await, vec![D, B, C, E, A]);

    assert!(matches!(
        service.move_list_film(owner, list, C, 6).await,
        Err(AppError::Validation(_))
    ));
    assert!(matches!(
        service.move_list_film(owner, list, FilmId(999), 1).await,
        Err(AppError::NotFound)
    ));
    assert!(matches!(
        service.move_list_film(other, list, C, 1).await,
        Err(AppError::NotFound)
    ));
    service.list_source().remove(list).await.unwrap();
    assert!(matches!(
        service.move_list_film(owner, list, C, 1).await,
        Err(AppError::Conflict(_))
    ));
}

/// BG-PROF-19: notification names the list its owner was told was removed.
#[sqlx::test(migrations = "../../db/migrations")]
async fn list_title_finds_a_removed_list(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let list = service
        .create_list(owner, texts("Night films", None))
        .await
        .unwrap();

    assert_eq!(
        service.list_title(list).await.unwrap().as_deref(),
        Some("Night films")
    );
    service.list_source().remove(list).await.unwrap();
    assert_eq!(
        service.list_title(list).await.unwrap().as_deref(),
        Some("Night films")
    );
    assert_eq!(service.list_title(Uuid::now_v7()).await.unwrap(), None);
}
