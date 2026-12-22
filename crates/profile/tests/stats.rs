//! Yearly statistics (FR-08.8): every figure of a seeded diary matches the value calculated by
//! hand, edits and deletes change them (FR-08.4), and the statistics follow their privacy
//! section (FR-02.3).

mod common;

use common::new_user;
use identity::{
    PrivacyLevel, Scope,
    testing::{block, set_privacy, suspend},
};
use kernel::{Actor, AppError, EventBus, FilmId, PersonId, Role, SessionId, UserId};
use profile::{DirectorCount, EntryChange, GenreCount, LogFilm, ProfileService, YearStats};
use sqlx::PgPool;
use uuid::Uuid;

const DUNE: FilmId = FilmId(438_631);
const ARRIVAL: FilmId = FilmId(329_865);
const STALKER: FilmId = FilmId(1398);
const VILLENEUVE: PersonId = PersonId(137_427);

const SCI_FI: i32 = 878;
const DRAMA: i32 = 18;
const ADVENTURE: i32 = 12;

/// A film with its genres and, when `runtime` is given, details with that runtime and the
/// director. Catalog's own tables, written here as catalog's import would.
async fn add_film(db: &PgPool, film: FilmId, title: &str, genres: &[i32], runtime: Option<i32>) {
    sqlx::query(
        "INSERT INTO catalog.genres (id, name)
         VALUES (878, 'Science Fiction'), (18, 'Drama'), (12, 'Adventure')
         ON CONFLICT (id) DO NOTHING",
    )
    .execute(db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title, genre_ids)
         VALUES ($1, $2, $2, $3)",
    )
    .bind(film)
    .bind(title)
    .bind(genres)
    .execute(db)
    .await
    .unwrap();
    let Some(runtime) = runtime else { return };
    sqlx::query("INSERT INTO catalog.film_details (film_id, runtime_minutes) VALUES ($1, $2)")
        .bind(film)
        .bind(runtime)
        .execute(db)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO catalog.people (id, name) VALUES ($1, 'Denis Villeneuve')
         ON CONFLICT (id) DO NOTHING",
    )
    .bind(VILLENEUVE)
    .execute(db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO catalog.credits (id, film_id, person_id, kind, department, job)
         VALUES ('director-' || $1, $1, $2, 'crew', 'Directing', 'Director')",
    )
    .bind(film)
    .bind(VILLENEUVE)
    .execute(db)
    .await
    .unwrap();
}

async fn setup(db: &PgPool) -> ProfileService {
    add_film(db, DUNE, "Dune", &[SCI_FI, ADVENTURE], Some(155)).await;
    add_film(db, ARRIVAL, "Arrival", &[SCI_FI, DRAMA], Some(116)).await;
    add_film(db, STALKER, "Stalker", &[DRAMA, SCI_FI], None).await;
    common::profile_service(db, EventBus::default())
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

async fn log(
    service: &ProfileService,
    user: UserId,
    film: FilmId,
    watched_on: &str,
    rating: Option<f32>,
    rewatch: bool,
) -> Uuid {
    service
        .log_film(
            user,
            LogFilm {
                film,
                watched_on: watched_on.to_owned(),
                rating,
                rewatch,
            },
        )
        .await
        .unwrap()
}

/// The seeded diary: Dune twice in 2025 (4 then 4.5 stars), Arrival in 2024 and in 2025
/// (3 stars), Stalker on the last day of 2025 without a rating. Returns the Stalker entry.
async fn seed_diary(service: &ProfileService, owner: UserId) -> Uuid {
    log(service, owner, DUNE, "2025-01-10", Some(4.0), false).await;
    log(service, owner, DUNE, "2025-03-05", Some(4.5), true).await;
    log(service, owner, ARRIVAL, "2024-12-31", None, false).await;
    log(service, owner, ARRIVAL, "2025-03-20", Some(3.0), true).await;
    log(service, owner, STALKER, "2025-12-31", None, false).await
}

async fn own_stats(service: &ProfileService, owner: UserId, name: &str, year: i32) -> YearStats {
    service
        .visible_stats(Some(&actor(owner, Role::User)), name, year)
        .await
        .unwrap()
}

fn ratings(pairs: &[(f32, u32)]) -> [u32; 10] {
    let mut ratings = [0; 10];
    for (stars, films) in pairs {
        ratings[(stars * 2.0) as usize - 1] = *films;
    }
    ratings
}

fn genre(name: &str, films: u32) -> GenreCount {
    GenreCount {
        name: name.to_owned(),
        films,
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn every_figure_matches_the_hand_calculated_value(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let name = username(&db, owner).await;
    seed_diary(&service, owner).await;

    let stats = own_stats(&service, owner, &name, 2025).await;

    let mut per_month = [0; 12];
    per_month[0] = 1; // Dune, 10 January
    per_month[2] = 2; // Dune and Arrival in March
    per_month[11] = 1; // Stalker, 31 December
    assert_eq!(
        stats,
        YearStats {
            year: 2025,
            films: 3,
            viewings: 4,
            // Dune twice (2 × 155) and Arrival once (116); Stalker's runtime is unknown.
            minutes: 2 * 155 + 116,
            viewings_without_runtime: 1,
            per_month,
            // Current ratings: Dune 4.5 (the newer viewing), Arrival 3; Stalker unrated.
            ratings: ratings(&[(4.5, 1), (3.0, 1)]),
            unrated_films: 1,
            genres: vec![
                genre("Science Fiction", 3),
                genre("Drama", 2),
                genre("Adventure", 1),
            ],
            directors: vec![DirectorCount {
                id: VILLENEUVE,
                name: "Denis Villeneuve".to_owned(),
                films: 2,
            }],
        }
    );

    // 2024 has only the first Arrival viewing, which has no rating of its own; the film's
    // current rating (3) still counts.
    let earlier = own_stats(&service, owner, &name, 2024).await;
    assert_eq!((earlier.films, earlier.viewings), (1, 1));
    assert_eq!(earlier.minutes, 116);
    assert_eq!(earlier.per_month[11], 1);
    assert_eq!(earlier.ratings, ratings(&[(3.0, 1)]));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_year_without_viewings_counts_zero(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let name = username(&db, owner).await;
    seed_diary(&service, owner).await;

    let stats = own_stats(&service, owner, &name, 1999).await;
    assert_eq!((stats.films, stats.viewings, stats.minutes), (0, 0, 0));
    assert!(stats.genres.is_empty() && stats.directors.is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn edits_deletes_and_rating_changes_update_the_statistics(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let name = username(&db, owner).await;
    let stalker = seed_diary(&service, owner).await;

    // Moving Stalker's viewing to 2024 moves it out of 2025.
    service
        .edit_entry(
            owner,
            stalker,
            EntryChange {
                watched_on: "2024-06-01".to_owned(),
                rating: None,
                rewatch: false,
            },
        )
        .await
        .unwrap();
    let stats = own_stats(&service, owner, &name, 2025).await;
    assert_eq!((stats.films, stats.viewings), (2, 3));
    assert_eq!(stats.per_month[11], 0);
    assert_eq!(stats.unrated_films, 0);
    assert_eq!(
        own_stats(&service, owner, &name, 2024).await.per_month[5],
        1
    );

    // Removing Dune's rating makes it unrated; a new rating moves it in the distribution.
    service.remove_rating(owner, DUNE).await.unwrap();
    let stats = own_stats(&service, owner, &name, 2025).await;
    assert_eq!(stats.ratings, ratings(&[(3.0, 1)]));
    assert_eq!(stats.unrated_films, 1);
    service.rate(owner, ARRIVAL, 5.0).await.unwrap();
    let stats = own_stats(&service, owner, &name, 2025).await;
    assert_eq!(stats.ratings, ratings(&[(5.0, 1)]));

    // Deleting the entry removes its viewing.
    service.delete_entry(owner, stalker).await.unwrap();
    let earlier = own_stats(&service, owner, &name, 2024).await;
    assert_eq!((earlier.films, earlier.viewings), (1, 1));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_years_a_watch_date_can_have_are_accepted(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let name = username(&db, owner).await;
    let viewer = actor(owner, Role::User);
    for year in [0, -1, 10_000] {
        assert!(matches!(
            service.visible_stats(Some(&viewer), &name, year).await,
            Err(AppError::Validation(_))
        ));
    }
    assert!(service.visible_stats(Some(&viewer), &name, 1).await.is_ok());
    assert!(
        service
            .visible_stats(Some(&viewer), &name, 9999)
            .await
            .is_ok()
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_unknown_username_is_not_found(db: PgPool) {
    let service = setup(&db).await;
    assert!(matches!(
        service.visible_stats(None, "nobody_here", 2025).await,
        Err(AppError::NotFound)
    ));
}

/// A suspended owner's statistics are hidden from visitors, anonymous viewers and staff browsing
/// the site (FR-02.10; FR-02.4: staff see hidden content only in the moderation and admin
/// tools), but not from themselves.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspended_owner_is_not_found_except_by_themselves(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let visitor = new_user(&db).await;
    let moderator = new_user(&db).await;
    let name = username(&db, owner).await;
    seed_diary(&service, owner).await;

    // Visible to a visitor while the owner is not suspended (every section is public by default).
    let visitor = actor(visitor, Role::User);
    assert_eq!(
        service
            .visible_stats(Some(&visitor), &name, 2025)
            .await
            .unwrap()
            .films,
        3
    );

    suspend(&db, owner).await;
    let moderator = actor(moderator, Role::Moderator);
    for viewer in [None, Some(&visitor), Some(&moderator)] {
        assert!(matches!(
            service.visible_stats(viewer, &name, 2025).await,
            Err(AppError::NotFound)
        ));
    }
    let stats = service
        .visible_stats(Some(&actor(owner, Role::User)), &name, 2025)
        .await
        .unwrap();
    assert_eq!(stats.films, 3);
}

/// FR-02.3, FR-02.4: with the owner's statistics level `private`, a guest and a user get
/// `NotFound`; with `matches only`, only a match sees them. The owner always does. A private
/// profile hides public statistics too (the stricter level applies).
#[sqlx::test(migrations = "../../db/migrations")]
async fn private_statistics_are_not_found_for_visitors(db: PgPool) {
    setup(&db).await; // the films
    let (service, matches) = common::profile_service_with_matches(&db, EventBus::default());
    let owner = new_user(&db).await;
    let name = username(&db, owner).await;
    seed_diary(&service, owner).await;
    let visitor = actor(new_user(&db).await, Role::User);
    let friend = actor(new_user(&db).await, Role::User);
    let own = actor(owner, Role::User);
    matches.add(owner, friend.id);

    for (scope, level, sees) in [
        (
            Scope::Stats,
            PrivacyLevel::Private,
            [false, false, false, true],
        ),
        (
            Scope::Stats,
            PrivacyLevel::MatchesOnly,
            [false, false, true, true],
        ),
        (Scope::Stats, PrivacyLevel::Public, [true, true, true, true]),
        (
            Scope::Profile,
            PrivacyLevel::Private,
            [false, false, false, true],
        ),
    ] {
        set_privacy(&db, owner, scope, level).await;
        for (viewer, sees) in [None, Some(&visitor), Some(&friend), Some(&own)]
            .into_iter()
            .zip(sees)
        {
            let result = service.visible_stats(viewer, &name, 2025).await;
            if sees {
                assert_eq!(result.unwrap().films, 3, "{scope:?} {level:?} {viewer:?}");
            } else {
                assert!(
                    matches!(result, Err(AppError::NotFound)),
                    "{scope:?} {level:?} {viewer:?}"
                );
            }
        }
    }
}

/// FR-02.6: while a block exists in either direction, `visible_stats` answers `NotFound`; after
/// the unblock the statistics are back.
#[sqlx::test(migrations = "../../db/migrations")]
async fn statistics_are_not_found_across_a_block(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let other = new_user(&db).await;
    let name = username(&db, owner).await;
    seed_diary(&service, owner).await;

    for (blocker, blocked) in [(owner, other), (other, owner)] {
        block(&db, blocker, blocked).await;
        assert!(matches!(
            service
                .visible_stats(Some(&actor(other, Role::User)), &name, 2025)
                .await,
            Err(AppError::NotFound)
        ));
        sqlx::query("DELETE FROM identity.blocks")
            .execute(&db)
            .await
            .unwrap();
        let stats = service
            .visible_stats(Some(&actor(other, Role::User)), &name, 2025)
            .await
            .unwrap();
        assert_eq!(stats.films, 3);
    }
}

/// Hiding test (BG-PROF-16, SEC-PROF-09): individual ratings are diary data, so a visitor who
/// may see the statistics but not the diary gets no "highest rated"; the owner does.
#[sqlx::test(migrations = "../../db/migrations")]
async fn top_rated_is_null_when_the_diary_is_hidden(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let name = username(&db, owner).await;
    seed_diary(&service, owner).await;

    let shown = service
        .visible_top_rated(None, &name, 2025)
        .await
        .unwrap()
        .unwrap();
    let ranked: Vec<(FilmId, f32)> = shown.iter().map(|top| (top.film.id, top.rating)).collect();
    assert_eq!(ranked, vec![(DUNE, 4.5), (ARRIVAL, 3.0)]);
    assert_eq!(shown[0].film.title, "Dune");

    set_privacy(&db, owner, Scope::Diary, PrivacyLevel::Private).await;
    assert_eq!(
        service.visible_top_rated(None, &name, 2025).await.unwrap(),
        None
    );
    let own = service
        .visible_top_rated(Some(&actor(owner, Role::User)), &name, 2025)
        .await
        .unwrap();
    assert_eq!(own.map(|films| films.len()), Some(2));

    // Hidden statistics hide the page itself.
    set_privacy(&db, owner, Scope::Stats, PrivacyLevel::Private).await;
    assert!(matches!(
        service.visible_top_rated(None, &name, 2025).await,
        Err(AppError::NotFound)
    ));
}

/// BG-PROF-16: films without a current rating are not ranked, and the year's films only.
#[sqlx::test(migrations = "../../db/migrations")]
async fn unrated_films_are_not_top_rated(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let name = username(&db, owner).await;
    log(&service, owner, STALKER, "2025-05-01", None, false).await;
    log(&service, owner, ARRIVAL, "2024-05-01", Some(5.0), false).await;

    let top = service
        .visible_top_rated(None, &name, 2025)
        .await
        .unwrap()
        .unwrap();

    assert!(top.is_empty());
}

/// SR-14, SEC-PROF-09: one request reads at most 3000 of the year's films (the most watched,
/// then the most recently watched), so a huge diary cannot make a stats request read without
/// end. Past the bound the film figures count those 3000 films; viewings per month still count
/// every viewing.
#[sqlx::test(migrations = "../../db/migrations")]
async fn statistics_read_at_most_3000_films_of_a_year(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let name = username(&db, owner).await;
    // Dune twice (kept: most watched), 2999 other films once in February, and Arrival once on
    // New Year's Day (left out: one viewing, watched first).
    log(&service, owner, DUNE, "2025-03-01", None, false).await;
    log(&service, owner, DUNE, "2025-03-02", None, true).await;
    log(&service, owner, ARRIVAL, "2025-01-01", None, false).await;
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title)
         SELECT id, 'F', 'F' FROM generate_series(100000, 102998) AS id",
    )
    .execute(&db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO profile.diary_entries (id, user_id, film_id, watched_on)
         SELECT gen_random_uuid(), $1, id, DATE '2025-02-01'
         FROM generate_series(100000, 102998) AS id",
    )
    .bind(owner)
    .execute(&db)
    .await
    .unwrap();

    let stats = own_stats(&service, owner, &name, 2025).await;
    assert_eq!(stats.films, 3000);
    assert_eq!(stats.viewings, 2 + 2999);
    assert_eq!(stats.minutes, 2 * 155);
    assert_eq!(stats.per_month[..3], [1, 2999, 2]);
    // Arrival's Drama is not counted; Dune's genres are.
    assert_eq!(
        stats.genres,
        vec![genre("Adventure", 1), genre("Science Fiction", 1)]
    );
}
