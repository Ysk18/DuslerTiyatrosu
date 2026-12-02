//! Favorite films (FR-07.2): at most four films from the catalogue, in the order the user chose.
//! Each test gets a fresh database with every migration applied.

mod common;

use common::new_user;
use kernel::{AppError, EventBus, FilmId};
use profile::ProfileService;
use sqlx::PgPool;

const DUNE: FilmId = FilmId(438_631);
const ARRIVAL: FilmId = FilmId(329_865);
const STALKER: FilmId = FilmId(1398);
const SOLARIS: FilmId = FilmId(593);
const HER: FilmId = FilmId(152_601);
const UNKNOWN_FILM: FilmId = FilmId(999_999_999);

/// Five films in the catalogue and a profile service.
async fn setup(db: &PgPool) -> ProfileService {
    for (film, title) in [
        (DUNE, "Dune"),
        (ARRIVAL, "Arrival"),
        (STALKER, "Stalker"),
        (SOLARIS, "Solaris"),
        (HER, "Her"),
    ] {
        sqlx::query("INSERT INTO catalog.films (id, title, original_title) VALUES ($1, $2, $2)")
            .bind(film)
            .bind(title)
            .execute(db)
            .await
            .unwrap();
    }
    ProfileService::new(db.clone(), EventBus::default())
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_new_user_has_no_favorites(db: PgPool) {
    let profile = setup(&db).await;

    assert_eq!(
        profile.favorites(new_user(&db).await).await.unwrap(),
        vec![]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn four_favorites_are_kept_in_the_chosen_order(db: PgPool) {
    let profile = setup(&db).await;
    let deniz = new_user(&db).await;

    profile
        .set_favorites(deniz, &[SOLARIS, STALKER, ARRIVAL, DUNE])
        .await
        .unwrap();

    assert_eq!(
        profile.favorites(deniz).await.unwrap(),
        vec![SOLARIS, STALKER, ARRIVAL, DUNE]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_new_order_replaces_the_old_one(db: PgPool) {
    let profile = setup(&db).await;
    let deniz = new_user(&db).await;
    profile
        .set_favorites(deniz, &[SOLARIS, STALKER, ARRIVAL, DUNE])
        .await
        .unwrap();

    profile
        .set_favorites(deniz, &[DUNE, SOLARIS, STALKER, ARRIVAL])
        .await
        .unwrap();

    assert_eq!(
        profile.favorites(deniz).await.unwrap(),
        vec![DUNE, SOLARIS, STALKER, ARRIVAL]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removed_favorite_disappears_and_the_others_keep_their_order(db: PgPool) {
    let profile = setup(&db).await;
    let deniz = new_user(&db).await;
    profile
        .set_favorites(deniz, &[SOLARIS, STALKER, ARRIVAL, DUNE])
        .await
        .unwrap();

    profile
        .set_favorites(deniz, &[SOLARIS, ARRIVAL, DUNE])
        .await
        .unwrap();

    assert_eq!(
        profile.favorites(deniz).await.unwrap(),
        vec![SOLARIS, ARRIVAL, DUNE]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_empty_list_removes_every_favorite(db: PgPool) {
    let profile = setup(&db).await;
    let deniz = new_user(&db).await;
    profile
        .set_favorites(deniz, &[SOLARIS, DUNE])
        .await
        .unwrap();

    profile.set_favorites(deniz, &[]).await.unwrap();

    assert_eq!(profile.favorites(deniz).await.unwrap(), vec![]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_fifth_favorite_is_refused_and_the_old_list_is_kept(db: PgPool) {
    let profile = setup(&db).await;
    let deniz = new_user(&db).await;
    profile
        .set_favorites(deniz, &[SOLARIS, STALKER, ARRIVAL, DUNE])
        .await
        .unwrap();

    let result = profile
        .set_favorites(deniz, &[SOLARIS, STALKER, ARRIVAL, DUNE, HER])
        .await;

    assert!(
        matches!(result, Err(AppError::Validation(_))),
        "got {result:?}"
    );
    assert_eq!(
        profile.favorites(deniz).await.unwrap(),
        vec![SOLARIS, STALKER, ARRIVAL, DUNE]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_same_film_twice_is_refused(db: PgPool) {
    let profile = setup(&db).await;

    let result = profile
        .set_favorites(new_user(&db).await, &[SOLARIS, DUNE, SOLARIS])
        .await;

    assert!(
        matches!(result, Err(AppError::Validation(_))),
        "got {result:?}"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_outside_the_catalogue_is_not_found_and_the_old_list_is_kept(db: PgPool) {
    let profile = setup(&db).await;
    let deniz = new_user(&db).await;
    profile
        .set_favorites(deniz, &[SOLARIS, DUNE])
        .await
        .unwrap();

    let result = profile.set_favorites(deniz, &[STALKER, UNKNOWN_FILM]).await;

    assert!(matches!(result, Err(AppError::NotFound)), "got {result:?}");
    assert_eq!(
        profile.favorites(deniz).await.unwrap(),
        vec![SOLARIS, DUNE],
        "the change is all or nothing"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn each_user_has_their_own_favorites(db: PgPool) {
    let profile = setup(&db).await;
    let (deniz, ada) = (new_user(&db).await, new_user(&db).await);

    profile
        .set_favorites(deniz, &[SOLARIS, DUNE])
        .await
        .unwrap();
    profile.set_favorites(ada, &[HER]).await.unwrap();

    assert_eq!(profile.favorites(deniz).await.unwrap(), vec![SOLARIS, DUNE]);
    assert_eq!(profile.favorites(ada).await.unwrap(), vec![HER]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_limit_of_four_lives_in_the_code_not_in_the_table(db: PgPool) {
    setup(&db).await;
    let deniz = new_user(&db).await;
    let insert = |position: i16| {
        sqlx::query(
            "INSERT INTO profile.favorites (user_id, position, film_id) VALUES ($1, $2, $3)",
        )
        .bind(deniz)
        .bind(position)
        .bind(i64::from(position) + 1_000)
    };
    for position in 1..=5 {
        sqlx::query("INSERT INTO catalog.films (id, title, original_title) VALUES ($1, 'x', 'x')")
            .bind(i64::from(position) + 1_000)
            .execute(&db)
            .await
            .unwrap();
    }

    insert(5).execute(&db).await.expect(
        "a fifth position is allowed by the table, so changing the limit needs no migration",
    );
    let zero = insert(0).execute(&db).await;
    assert!(
        matches!(&zero, Err(sqlx::Error::Database(error)) if error.is_check_violation()),
        "positions start at 1, got {zero:?}"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn deleting_an_account_removes_its_favorites(db: PgPool) {
    let profile = setup(&db).await;
    let (deniz, ada) = (new_user(&db).await, new_user(&db).await);
    profile
        .set_favorites(deniz, &[DUNE, ARRIVAL])
        .await
        .unwrap();
    profile.set_favorites(ada, &[STALKER]).await.unwrap();

    // Account deletion removes the identity.users row; the key cascades (ADR 0020, FR-01.19).
    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(deniz.0)
        .execute(&db)
        .await
        .unwrap();

    assert_eq!(profile.favorites(deniz).await.unwrap(), vec![]);
    assert_eq!(profile.favorites(ada).await.unwrap(), vec![STALKER]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_favorite_for_a_user_without_an_account_is_refused(db: PgPool) {
    setup(&db).await;
    let result = sqlx::query(
        "INSERT INTO profile.favorites (user_id, position, film_id) VALUES ($1, 1, $2)",
    )
    .bind(uuid::Uuid::now_v7())
    .bind(DUNE)
    .execute(&db)
    .await;
    assert!(
        matches!(&result, Err(sqlx::Error::Database(error)) if error.is_foreign_key_violation()),
        "got {result:?}"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn saving_twice_at_the_same_moment_keeps_one_whole_list(db: PgPool) {
    let profile = setup(&db).await;
    let deniz = new_user(&db).await;

    // A double tap: the same user saves at the same moment. Each save replaces the whole list,
    // so one of them wins and neither fails.
    let saves = (0..8).map(|i| {
        let profile = profile.clone();
        let films = if i % 2 == 0 {
            vec![DUNE, ARRIVAL]
        } else {
            vec![STALKER, SOLARIS, HER]
        };
        tokio::spawn(async move { profile.set_favorites(deniz, &films).await })
    });
    for save in saves.collect::<Vec<_>>() {
        save.await.unwrap().unwrap();
    }

    let list = profile.favorites(deniz).await.unwrap();
    assert!(
        list == vec![DUNE, ARRIVAL] || list == vec![STALKER, SOLARIS, HER],
        "{list:?}"
    );
}
