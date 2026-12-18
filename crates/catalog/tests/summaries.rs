//! `CatalogService::summaries`: the batch lookup other areas use (FR-05.12), for example for
//! profile's yearly statistics (FR-08.8).

use catalog::{CatalogService, Director, FilmSummary};
use kernel::{FilmId, PersonId};
use sqlx::PgPool;

/// Inception with stored details and a director; Interstellar in the film list only.
async fn seed(db: &PgPool) {
    sqlx::raw_sql(
        "INSERT INTO catalog.genres (id, name) VALUES (28, 'Aksiyon'), (878, 'Bilim-Kurgu'), (18, 'Dram');
         INSERT INTO catalog.films (id, title, original_title, release_date, poster_path, genre_ids)
         VALUES (27205, 'Başlangıç', 'Inception', '2010-07-15', '/inception.jpg', '{878,28}'),
                (157336, 'Yıldızlararası', 'Interstellar', '2014-11-05', NULL, '{18,999}');
         INSERT INTO catalog.film_details (film_id, runtime_minutes, permanent) VALUES (27205, 148, true);
         INSERT INTO catalog.people (id, name) VALUES (525, 'Christopher Nolan'), (6193, 'Leonardo DiCaprio'),
                                                      (777, 'Second Director');
         INSERT INTO catalog.credits (id, film_id, person_id, kind, character, department, job, position)
         VALUES ('c-dir', 27205, 525, 'crew', NULL, 'Directing', 'Director', 0),
                ('c-dir2', 27205, 777, 'crew', NULL, 'Directing', 'Director', 1),
                ('c-cast', 27205, 6193, 'cast', 'Cobb', NULL, NULL, 0);",
    )
    .execute(db)
    .await
    .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn returns_list_data_and_the_stored_details(db: PgPool) {
    seed(&db).await;
    let summaries = CatalogService::new(db)
        .summaries(&[FilmId(27205), FilmId(157336)])
        .await
        .unwrap();

    assert_eq!(summaries.len(), 2);
    assert_eq!(
        summaries[&FilmId(27205)],
        FilmSummary {
            id: FilmId(27205),
            title: "Başlangıç".to_owned(),
            original_title: "Inception".to_owned(),
            release_year: Some(2010),
            poster_path: Some("/inception.jpg".to_owned()),
            genres: vec!["Bilim-Kurgu".to_owned(), "Aksiyon".to_owned()],
            runtime_minutes: Some(148),
            directors: vec![
                Director {
                    id: PersonId(525),
                    name: "Christopher Nolan".to_owned()
                },
                Director {
                    id: PersonId(777),
                    name: "Second Director".to_owned()
                },
            ],
            // No Turkish date stored: TMDB's primary date (BG-CAT-01).
            release_date: Some(time::macros::date!(2010 - 07 - 15)),
            turkish_date: false,
        }
    );

    // No stored details: list data only. An unknown genre id is skipped.
    let interstellar = &summaries[&FilmId(157336)];
    assert_eq!(interstellar.release_year, Some(2014));
    assert_eq!(interstellar.genres, vec!["Dram".to_owned()]);
    assert_eq!(interstellar.runtime_minutes, None);
    assert!(interstellar.directors.is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_whose_details_were_removed_keeps_its_list_data(db: PgPool) {
    seed(&db).await;
    sqlx::query("DELETE FROM catalog.film_details WHERE film_id = 27205")
        .execute(&db)
        .await
        .unwrap();

    let summaries = CatalogService::new(db)
        .summaries(&[FilmId(27205)])
        .await
        .unwrap();

    let inception = &summaries[&FilmId(27205)];
    assert_eq!(inception.title, "Başlangıç");
    assert_eq!(inception.poster_path.as_deref(), Some("/inception.jpg"));
    assert_eq!(inception.runtime_minutes, None);
    assert!(inception.directors.is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn leaves_out_unknown_ids_and_merges_repeated_ones(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);

    let summaries = service
        .summaries(&[FilmId(27205), FilmId(1), FilmId(27205)])
        .await
        .unwrap();
    assert_eq!(summaries.len(), 1);
    assert!(summaries.contains_key(&FilmId(27205)));

    assert!(service.summaries(&[]).await.unwrap().is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn reading_summaries_is_not_a_page_view(db: PgPool) {
    seed(&db).await;
    sqlx::query(
        "UPDATE catalog.film_details SET last_viewed_at = now() - interval '40 days'
         WHERE film_id = 27205",
    )
    .execute(&db)
    .await
    .unwrap();

    CatalogService::new(db.clone())
        .summaries(&[FilmId(27205)])
        .await
        .unwrap();

    let stale: bool = sqlx::query_scalar(
        "SELECT last_viewed_at < now() - interval '30 days' FROM catalog.film_details
         WHERE film_id = 27205",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert!(stale);
}
