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
