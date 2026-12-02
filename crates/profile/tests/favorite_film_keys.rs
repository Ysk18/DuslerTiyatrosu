//! A film that users chose as a favorite cannot be deleted from the catalogue (issue #49): an
//! accidental delete fails loudly instead of wiping user data. Catalog deletes only films
//! without user data (the Coming Soon clean-up, T-06), so this blocks nothing in normal use.

mod common;

use common::new_user;
use kernel::{EventBus, FilmId};
use profile::ProfileService;
use sqlx::PgPool;

const DUNE: FilmId = FilmId(438_631);

async fn setup(db: &PgPool) -> ProfileService {
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title) VALUES ($1, 'Dune', 'Dune')",
    )
    .bind(DUNE)
    .execute(db)
    .await
    .unwrap();
    ProfileService::new(db.clone(), EventBus::default())
}

/// Tries to delete the film the way a faulty job or a manual delete would.
async fn delete_film(db: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM catalog.films WHERE id = $1")
        .bind(DUNE)
        .execute(db)
        .await
        .map(|_| ())
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_favorite_film_cannot_be_deleted(db: PgPool) {
    let profile = setup(&db).await;
    let deniz = new_user(&db).await;
    profile.set_favorites(deniz, &[DUNE]).await.unwrap();

    let result = delete_film(&db).await;

    assert!(
        matches!(&result, Err(sqlx::Error::Database(error)) if error.is_foreign_key_violation()),
        "got {result:?}"
    );
    assert_eq!(profile.favorites(deniz).await.unwrap(), vec![DUNE]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_without_user_data_can_still_be_deleted(db: PgPool) {
    setup(&db).await;

    delete_film(&db).await.unwrap();
}
