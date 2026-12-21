//! Every profile row belongs to an `identity.users` account (ADR 0020): deleting the account
//! removes the user's ratings, watchlist and diary (FR-01.19), and leaves other users' rows alone.

mod common;

use common::new_user;
use kernel::{EventBus, FilmId, UserId};
use profile::{LogFilm, ProfileService};
use sqlx::PgPool;

const DUNE: FilmId = FilmId(438_631);
const ARRIVAL: FilmId = FilmId(329_865);

async fn setup(db: &PgPool) -> ProfileService {
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title)
         VALUES ($1, 'Dune', 'Dune'), ($2, 'Arrival', 'Arrival')",
    )
    .bind(DUNE)
    .bind(ARRIVAL)
    .execute(db)
    .await
    .unwrap();
    common::profile_service(db, EventBus::default())
}

/// A rated diary entry for Dune (which also sets the current rating) and Arrival on the watchlist.
async fn fill_profile(profile: &ProfileService, user: UserId) {
    profile
        .log_film(
            user,
            LogFilm {
                film: DUNE,
                watched_on: "2024-05-01".to_owned(),
                rating: Some(4.5),
                rewatch: false,
            },
        )
        .await
        .unwrap();
    profile.add_to_watchlist(user, ARRIVAL).await.unwrap();
}

/// Deletes the account the way identity's account deletion does: the `identity.users` row.
async fn delete_account(db: &PgPool, user: UserId) {
    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(user.0)
        .execute(db)
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn deleting_an_account_removes_its_ratings_watchlist_and_diary(db: PgPool) {
    let profile = setup(&db).await;
    let (deniz, ada) = (new_user(&db).await, new_user(&db).await);
    fill_profile(&profile, deniz).await;
    fill_profile(&profile, ada).await;

    delete_account(&db, deniz).await;

    assert_eq!(profile.rating_of(deniz, DUNE).await.unwrap(), None);
    assert!(profile.watchlist(deniz).await.unwrap().is_empty());
    assert!(profile.diary(deniz, None, None).await.unwrap().is_empty());
    let all = profile.all_ratings().await.unwrap();
    assert!(!all.contains_key(&deniz));

    // Ada's profile is untouched.
    assert_eq!(profile.rating_of(ada, DUNE).await.unwrap(), Some(4.5));
    assert_eq!(profile.watchlist(ada).await.unwrap().len(), 1);
    assert_eq!(profile.diary(ada, None, None).await.unwrap().len(), 1);
    assert!(all.contains_key(&ada));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_row_for_a_user_without_an_account_is_refused(db: PgPool) {
    setup(&db).await;
    let ghost = uuid::Uuid::now_v7();

    for sql in [
        "INSERT INTO profile.ratings (user_id, film_id, half_stars) VALUES ($1, $2, 8)",
        "INSERT INTO profile.watchlist (user_id, film_id) VALUES ($1, $2)",
        "INSERT INTO profile.diary_entries (id, user_id, film_id, watched_on)
         VALUES (gen_random_uuid(), $1, $2, '2024-05-01')",
    ] {
        let result = sqlx::query(sql).bind(ghost).bind(DUNE).execute(&db).await;
        assert!(
            matches!(&result, Err(sqlx::Error::Database(e)) if e.is_foreign_key_violation()),
            "{sql}: {result:?}"
        );
    }
}

/// BG-PROF-14 (SEC-PROF-12): the Undo trash belongs to the account too.
#[sqlx::test(migrations = "../../db/migrations")]
async fn account_deletion_removes_the_trash(db: PgPool) {
    let profile = setup(&db).await;
    let (deniz, ada) = (new_user(&db).await, new_user(&db).await);
    fill_profile(&profile, deniz).await;
    fill_profile(&profile, ada).await;
    for user in [deniz, ada] {
        let entry = profile.diary(user, None, None).await.unwrap()[0].id;
        profile.delete_entry(user, entry).await.unwrap();
    }

    delete_account(&db, deniz).await;

    let left: Vec<uuid::Uuid> =
        sqlx::query_scalar("SELECT user_id FROM profile.deleted_diary_entries")
            .fetch_all(&db)
            .await
            .unwrap();
    assert_eq!(left, vec![ada.0]);
}
