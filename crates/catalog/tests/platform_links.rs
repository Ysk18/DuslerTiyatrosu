//! `CatalogService::platform_links`: "Where to watch" of many films in one call, for
//! screenings' Movie Nights and Film Events (BG-CAT-13, for BG-SCR-07).

use catalog::{CatalogService, Platform, PlatformLink, WatchKind};
use kernel::{AppError, FilmId};
use sqlx::PgPool;

const INCEPTION: FilmId = FilmId(27205);
const INTERSTELLAR: FilmId = FilmId(157336);
/// Stored details, only a provider "Where to watch" does not show.
const OTHER_PROVIDER: FilmId = FilmId(155);
/// Stored details, no providers.
const NO_PROVIDERS: FilmId = FilmId(265177);
const NO_DETAILS: FilmId = FilmId(1001);
const UNKNOWN: FilmId = FilmId(999_999);

async fn seed(db: &PgPool) {
    sqlx::raw_sql(
        "INSERT INTO catalog.films (id, title, original_title) VALUES
             (27205, 'Başlangıç', 'Inception'), (157336, 'Yıldızlararası', 'Interstellar'),
             (155, 'Kara Şövalye', 'The Dark Knight'), (265177, 'Kış Uykusu', 'Kış Uykusu'),
             (1001, 'Az Bilinen', 'Little Known');
         INSERT INTO catalog.film_details (film_id, permanent) VALUES
             (27205, true), (157336, true), (155, true), (265177, true);
         INSERT INTO catalog.providers (id, name, logo_path, display_priority) VALUES
             (8, 'Netflix', '/netflix.png', 1), (2, 'Apple TV', '/apple.png', 4),
             (11, 'MUBI', '/mubi.png', 9), (341, 'BluTV', '/blu.png', 5);
         INSERT INTO catalog.film_providers (film_id, country, kind, provider_id) VALUES
             (27205, 'TR', 'stream', 11), (27205, 'TR', 'buy', 2), (27205, 'TR', 'rent', 2),
             (27205, 'TR', 'stream', 341), (27205, 'DE', 'stream', 8),
             (157336, 'TR', 'stream', 8), (155, 'TR', 'stream', 341);",
    )
    .execute(db)
    .await
    .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn platform_links_for_many_films_one_query(db: PgPool) {
    seed(&db).await;
    let links = CatalogService::new(db)
        .platform_links(&[INCEPTION, INTERSTELLAR, INCEPTION], Some("TR"))
        .await
        .unwrap();

    assert_eq!(links.len(), 2, "a repeated id gives one entry");
    assert_eq!(
        links[&INCEPTION],
        [
            PlatformLink {
                platform: Platform::AppleTv,
                search_url: "https://tv.apple.com/search?term=Ba%C5%9Flang%C4%B1%C3%A7".to_owned(),
                kinds: vec![WatchKind::Rent, WatchKind::Buy],
                logo_path: Some("/apple.png".to_owned()),
            },
            PlatformLink {
                platform: Platform::Mubi,
                search_url: "https://mubi.com/search/films?query=Ba%C5%9Flang%C4%B1%C3%A7"
                    .to_owned(),
                kinds: vec![WatchKind::Stream],
                logo_path: Some("/mubi.png".to_owned()),
            },
        ]
    );
    // Each film's own title and providers.
    assert_eq!(
        links[&INTERSTELLAR],
        [PlatformLink {
            platform: Platform::Netflix,
            search_url: "https://www.netflix.com/search?q=Y%C4%B1ld%C4%B1zlararas%C4%B1".to_owned(),
            kinds: vec![WatchKind::Stream],
            logo_path: Some("/netflix.png".to_owned()),
        }]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn country_none_is_turkey(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);

    let default = service.platform_links(&[INCEPTION], None).await.unwrap();
    let turkey = service
        .platform_links(&[INCEPTION], Some("TR"))
        .await
        .unwrap();
    assert_eq!(default[&INCEPTION].len(), 2);
    assert_eq!(default, turkey);

    let germany = service
        .platform_links(&[INCEPTION, INTERSTELLAR], Some("DE"))
        .await
        .unwrap();
    assert_eq!(germany.len(), 1);
    assert_eq!(germany[&INCEPTION][0].platform, Platform::Netflix);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn films_without_providers_left_out(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);

    let links = service
        .platform_links(
            &[
                OTHER_PROVIDER,
                NO_PROVIDERS,
                NO_DETAILS,
                UNKNOWN,
                INTERSTELLAR,
            ],
            None,
        )
        .await
        .unwrap();
    assert_eq!(links.keys().collect::<Vec<_>>(), [&INTERSTELLAR]);

    assert!(service.platform_links(&[], None).await.unwrap().is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn invalid_country_is_validation(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);
    for country in ["tr", "TUR", "1A"] {
        for films in [&[INCEPTION][..], &[]] {
            assert!(
                matches!(
                    service.platform_links(films, Some(country)).await,
                    Err(AppError::Validation(_))
                ),
                "{country} {films:?}"
            );
        }
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn over_1000_films_is_validation(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);

    let mut films: Vec<FilmId> = (1_000_001..=1_000_999).map(FilmId).collect();
    films.push(INTERSTELLAR);
    assert_eq!(films.len(), 1000);
    assert_eq!(service.platform_links(&films, None).await.unwrap().len(), 1);

    films.push(UNKNOWN);
    assert!(matches!(
        service.platform_links(&films, None).await,
        Err(AppError::Validation(_))
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn same_answer_as_the_film_page(db: PgPool) {
    seed(&db).await;
    let service = CatalogService::new(db);
    for country in [None, Some("DE")] {
        let page = service
            .film_page(INCEPTION, country, &catalog::FetchClient::default())
            .await
            .unwrap();
        let links = service.platform_links(&[INCEPTION], country).await.unwrap();
        assert_eq!(links[&INCEPTION], page.details.unwrap().platforms);
    }
}
