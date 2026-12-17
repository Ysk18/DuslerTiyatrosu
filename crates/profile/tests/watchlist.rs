//! The watchlist (FR-08.6): films a user wants to watch, shown on their profile newest first
//! (FR-07.5), and read in bulk for the release reminders of T-06 (FR-06.7).
//! Each test gets a fresh database with every migration applied.

mod common;

use common::new_user;
use std::collections::HashSet;

use kernel::{AppError, EventBus, FilmId, UserId};
use profile::ProfileService;
use sqlx::PgPool;

const DUNE: FilmId = FilmId(438_631);
const ARRIVAL: FilmId = FilmId(329_865);
const STALKER: FilmId = FilmId(1398);
const UNKNOWN_FILM: FilmId = FilmId(999_999_999);

/// Three films in the catalogue and a profile service.
async fn setup(db: &PgPool) -> ProfileService {
    for (film, title) in [(DUNE, "Dune"), (ARRIVAL, "Arrival"), (STALKER, "Stalker")] {
        sqlx::query("INSERT INTO catalog.films (id, title, original_title) VALUES ($1, $2, $2)")
            .bind(film)
            .bind(title)
            .execute(db)
            .await
            .unwrap();
    }
    common::profile_service(db, EventBus::default())
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_new_user_has_an_empty_watchlist(db: PgPool) {
    let profile = setup(&db).await;

    assert_eq!(
        profile.watchlist(new_user(&db).await).await.unwrap(),
        vec![]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn added_films_are_listed_newest_first(db: PgPool) {
    let profile = setup(&db).await;
    let deniz = new_user(&db).await;

    profile.add_to_watchlist(deniz, DUNE).await.unwrap();
    profile.add_to_watchlist(deniz, STALKER).await.unwrap();
    profile.add_to_watchlist(deniz, ARRIVAL).await.unwrap();

    assert_eq!(
        profile.watchlist(deniz).await.unwrap(),
        vec![ARRIVAL, STALKER, DUNE]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn adding_a_film_again_keeps_it_once_in_its_place(db: PgPool) {
    let profile = setup(&db).await;
    let deniz = new_user(&db).await;
    profile.add_to_watchlist(deniz, DUNE).await.unwrap();
    profile.add_to_watchlist(deniz, ARRIVAL).await.unwrap();

    profile.add_to_watchlist(deniz, DUNE).await.unwrap();

    assert_eq!(profile.watchlist(deniz).await.unwrap(), vec![ARRIVAL, DUNE]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removed_film_is_gone_and_removing_again_is_harmless(db: PgPool) {
    let profile = setup(&db).await;
    let deniz = new_user(&db).await;
    profile.add_to_watchlist(deniz, DUNE).await.unwrap();
    profile.add_to_watchlist(deniz, ARRIVAL).await.unwrap();

    profile.remove_from_watchlist(deniz, DUNE).await.unwrap();
    profile.remove_from_watchlist(deniz, DUNE).await.unwrap();

    assert_eq!(profile.watchlist(deniz).await.unwrap(), vec![ARRIVAL]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_outside_the_catalogue_is_not_found(db: PgPool) {
    let profile = setup(&db).await;

    let result = profile
        .add_to_watchlist(new_user(&db).await, UNKNOWN_FILM)
        .await;

    assert!(matches!(result, Err(AppError::NotFound)), "got {result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn is_on_watchlist_tells_whether_a_film_was_added(db: PgPool) {
    let profile = setup(&db).await;
    let deniz = new_user(&db).await;
    profile.add_to_watchlist(deniz, DUNE).await.unwrap();

    assert!(profile.is_on_watchlist(deniz, DUNE).await.unwrap());
    assert!(!profile.is_on_watchlist(deniz, ARRIVAL).await.unwrap());
    assert!(
        !profile
            .is_on_watchlist(new_user(&db).await, DUNE)
            .await
            .unwrap()
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn each_user_has_their_own_watchlist(db: PgPool) {
    let profile = setup(&db).await;
    let (deniz, ada) = (new_user(&db).await, new_user(&db).await);

    profile.add_to_watchlist(deniz, DUNE).await.unwrap();
    profile.add_to_watchlist(ada, ARRIVAL).await.unwrap();
    profile.remove_from_watchlist(ada, DUNE).await.unwrap();

    assert_eq!(profile.watchlist(deniz).await.unwrap(), vec![DUNE]);
    assert_eq!(profile.watchlist(ada).await.unwrap(), vec![ARRIVAL]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn watchers_lists_who_waits_for_each_of_the_given_films(db: PgPool) {
    let profile = setup(&db).await;
    let (deniz, ada, cem) = (
        new_user(&db).await,
        new_user(&db).await,
        new_user(&db).await,
    );
    profile.add_to_watchlist(deniz, DUNE).await.unwrap();
    profile.add_to_watchlist(ada, DUNE).await.unwrap();
    profile.add_to_watchlist(ada, ARRIVAL).await.unwrap();
    profile.add_to_watchlist(cem, STALKER).await.unwrap();

    let watchers: HashSet<(UserId, FilmId)> = profile
        .watchers(&[DUNE, ARRIVAL])
        .await
        .unwrap()
        .into_iter()
        .collect();

    assert_eq!(
        watchers,
        HashSet::from([(deniz, DUNE), (ada, DUNE), (ada, ARRIVAL)]),
        "only the given films, and nobody who does not wait for them"
    );
    assert_eq!(profile.watchers(&[]).await.unwrap(), vec![]);
}

/// BG-PROF-03: the watchlist's total counts every film on it.
#[sqlx::test(migrations = "../../db/migrations")]
async fn watchlist_total_counts_every_page(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let name: String =
        sqlx::query_scalar("SELECT username::text FROM identity.users WHERE id = $1")
            .bind(owner)
            .fetch_one(&db)
            .await
            .unwrap();
    for id in 1..=31 {
        sqlx::query("INSERT INTO catalog.films (id, title, original_title) VALUES ($1, 'F', 'F')")
            .bind(10_000 + id)
            .execute(&db)
            .await
            .unwrap();
        service
            .add_to_watchlist(owner, FilmId(10_000 + id))
            .await
            .unwrap();
    }

    let first = service.visible_watchlist(None, &name, 1).await.unwrap();
    assert_eq!(
        (first.items.len(), first.has_more, first.total),
        (30, true, 31)
    );
    let second = service.visible_watchlist(None, &name, 2).await.unwrap();
    assert_eq!((second.items.len(), second.total), (1, 31));
}
