//! The watch diary (FR-08.1, FR-08.4, FR-08.5, FR-08.6): one entry per viewing, newest first,
//! filtered by year and month; logging a film takes it off the watchlist.
//! Each test gets a fresh database with every migration applied.

mod common;

use common::new_user;
use kernel::{AppError, DomainEvent, EventBus, FilmId};
use profile::{DiaryEntry, EntryChange, LogFilm, ProfileService};
use sqlx::PgPool;
use tokio::sync::broadcast::error::TryRecvError;
use uuid::Uuid;

const DUNE: FilmId = FilmId(438_631);
const ARRIVAL: FilmId = FilmId(329_865);
const STALKER: FilmId = FilmId(1398);
const UNKNOWN_FILM: FilmId = FilmId(999_999_999);

/// Three films in the catalogue and a profile service with its own event bus.
async fn setup(db: &PgPool) -> (ProfileService, EventBus) {
    for (film, title) in [(DUNE, "Dune"), (ARRIVAL, "Arrival"), (STALKER, "Stalker")] {
        sqlx::query("INSERT INTO catalog.films (id, title, original_title) VALUES ($1, $2, $2)")
            .bind(film)
            .bind(title)
            .execute(db)
            .await
            .unwrap();
    }
    let events = EventBus::default();
    (common::profile_service(db, events.clone()), events)
}

/// A date relative to today in UTC, as `YYYY-MM-DD`.
async fn days_from_today(db: &PgPool, days: i32) -> String {
    sqlx::query_scalar("SELECT ((now() AT TIME ZONE 'UTC')::date + $1)::text")
        .bind(days)
        .fetch_one(db)
        .await
        .unwrap()
}

fn log(film: FilmId, watched_on: &str) -> LogFilm {
    LogFilm {
        film,
        watched_on: watched_on.to_owned(),
        rating: None,
        rewatch: false,
    }
}

fn films(entries: &[DiaryEntry]) -> Vec<FilmId> {
    entries.iter().map(|entry| entry.film).collect()
}

fn is_validation<T: std::fmt::Debug>(result: &Result<T, AppError>) -> bool {
    matches!(result, Err(AppError::Validation(_)))
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_logged_film_is_in_the_diary_with_its_details(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let deniz = new_user(&db).await;

    let id = profile
        .log_film(
            deniz,
            LogFilm {
                film: DUNE,
                watched_on: "2026-11-01".to_owned(),
                rating: Some(4.5),
                rewatch: true,
            },
        )
        .await
        .unwrap();

    let diary = profile.diary(deniz, None, None).await.unwrap();
    assert_eq!(
        diary,
        vec![DiaryEntry {
            id,
            film: DUNE,
            watched_on: "2026-11-01".to_owned(),
            rating: Some(4.5),
            rewatch: true,
            review: None,
        }]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_rating_in_a_log_becomes_the_current_rating(db: PgPool) {
    let (profile, events) = setup(&db).await;
    let mut received = events.subscribe();
    let deniz = new_user(&db).await;

    let mut first = log(DUNE, "2026-10-01");
    first.rating = Some(3.0);
    profile.log_film(deniz, first).await.unwrap();
    let mut second = log(DUNE, "2026-11-01");
    second.rating = Some(4.5);
    second.rewatch = true;
    profile.log_film(deniz, second).await.unwrap();

    assert_eq!(profile.rating_of(deniz, DUNE).await.unwrap(), Some(4.5));
    assert_eq!(profile.diary(deniz, None, None).await.unwrap().len(), 2);
    let logged = DomainEvent::RatingLogged {
        user: deniz,
        film: DUNE,
    };
    assert_eq!(received.try_recv().unwrap(), logged);
    assert_eq!(received.try_recv().unwrap(), logged);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_log_without_a_rating_keeps_the_current_rating(db: PgPool) {
    let (profile, events) = setup(&db).await;
    let deniz = new_user(&db).await;
    profile.rate(deniz, DUNE, 4.0).await.unwrap();
    let mut received = events.subscribe();

    profile
        .log_film(deniz, log(DUNE, "2026-11-01"))
        .await
        .unwrap();

    assert_eq!(profile.rating_of(deniz, DUNE).await.unwrap(), Some(4.0));
    let diary = profile.diary(deniz, None, None).await.unwrap();
    assert_eq!(diary[0].rating, None);
    assert!(matches!(received.try_recv(), Err(TryRecvError::Empty)));
}

fn rated(film: FilmId, watched_on: &str, stars: f32) -> LogFilm {
    LogFilm {
        rating: Some(stars),
        ..log(film, watched_on)
    }
}

fn change(watched_on: &str, rating: Option<f32>) -> EntryChange {
    EntryChange {
        watched_on: watched_on.to_owned(),
        rating,
        rewatch: false,
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_back_dated_log_keeps_the_rating_of_a_newer_viewing(db: PgPool) {
    let (profile, events) = setup(&db).await;
    let deniz = new_user(&db).await;
    profile
        .log_film(deniz, rated(DUNE, "2026-11-01", 5.0))
        .await
        .unwrap();
    let mut received = events.subscribe();

    profile
        .log_film(deniz, rated(DUNE, "2025-06-01", 2.0))
        .await
        .unwrap();

    assert_eq!(profile.rating_of(deniz, DUNE).await.unwrap(), Some(5.0));
    let diary = profile.diary(deniz, None, None).await.unwrap();
    assert_eq!(
        diary[1].rating,
        Some(2.0),
        "the old viewing keeps its own rating"
    );
    assert!(
        matches!(received.try_recv(), Err(TryRecvError::Empty)),
        "the current rating did not change"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn editing_an_older_viewing_keeps_the_rating_of_a_newer_one(db: PgPool) {
    let (profile, events) = setup(&db).await;
    let deniz = new_user(&db).await;
    let first = profile
        .log_film(deniz, rated(DUNE, "2026-10-01", 3.0))
        .await
        .unwrap();
    profile
        .log_film(deniz, rated(DUNE, "2026-11-01", 5.0))
        .await
        .unwrap();
    let mut received = events.subscribe();

    profile
        .edit_entry(deniz, first, change("2026-10-01", Some(3.5)))
        .await
        .unwrap();

    assert_eq!(profile.rating_of(deniz, DUNE).await.unwrap(), Some(5.0));
    let diary = profile.diary(deniz, None, None).await.unwrap();
    assert_eq!(
        diary[1].rating,
        Some(3.5),
        "the edited viewing has its new rating"
    );
    assert!(matches!(received.try_recv(), Err(TryRecvError::Empty)));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn editing_the_newest_rated_viewing_changes_the_current_rating(db: PgPool) {
    let (profile, events) = setup(&db).await;
    let deniz = new_user(&db).await;
    let first = profile
        .log_film(deniz, rated(DUNE, "2026-10-01", 3.0))
        .await
        .unwrap();
    profile
        .log_film(deniz, log(DUNE, "2026-11-01"))
        .await
        .unwrap();
    let mut received = events.subscribe();

    profile
        .edit_entry(deniz, first, change("2026-10-01", Some(4.0)))
        .await
        .unwrap();

    assert_eq!(
        profile.rating_of(deniz, DUNE).await.unwrap(),
        Some(4.0),
        "a newer viewing without a rating does not hold the current rating"
    );
    assert_eq!(
        received.try_recv().unwrap(),
        DomainEvent::RatingLogged {
            user: deniz,
            film: DUNE
        }
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn moving_a_viewing_to_the_newest_date_makes_its_rating_current(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let deniz = new_user(&db).await;
    let first = profile
        .log_film(deniz, rated(DUNE, "2026-10-01", 3.0))
        .await
        .unwrap();
    profile
        .log_film(deniz, rated(DUNE, "2026-10-15", 5.0))
        .await
        .unwrap();

    profile
        .edit_entry(deniz, first, change("2026-11-01", Some(3.0)))
        .await
        .unwrap();

    assert_eq!(profile.rating_of(deniz, DUNE).await.unwrap(), Some(3.0));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn logging_a_film_takes_it_off_the_watchlist(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let deniz = new_user(&db).await;
    profile.add_to_watchlist(deniz, DUNE).await.unwrap();
    profile.add_to_watchlist(deniz, ARRIVAL).await.unwrap();

    profile
        .log_film(deniz, log(DUNE, "2026-11-01"))
        .await
        .unwrap();

    assert_eq!(profile.watchlist(deniz).await.unwrap(), vec![ARRIVAL]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_date_up_to_tomorrow_is_accepted_and_a_later_one_is_refused(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let deniz = new_user(&db).await;
    let today = days_from_today(&db, 0).await;
    let tomorrow = days_from_today(&db, 1).await;
    let later = days_from_today(&db, 2).await;

    profile.log_film(deniz, log(DUNE, &today)).await.unwrap();
    // A user east of UTC (Turkey is UTC+3) can already be on the next day.
    profile
        .log_film(deniz, log(ARRIVAL, &tomorrow))
        .await
        .unwrap();
    let result = profile.log_film(deniz, log(STALKER, &later)).await;

    assert!(is_validation(&result), "got {result:?}");
    assert_eq!(profile.diary(deniz, None, None).await.unwrap().len(), 2);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_malformed_date_is_refused(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let deniz = new_user(&db).await;

    for date in [
        "",
        "yesterday",
        "2026-13-01",
        "2026-02-30",
        "01.11.2026",
        "2026-11-01T20:00",
    ] {
        let result = profile.log_film(deniz, log(DUNE, date)).await;
        assert!(
            is_validation(&result),
            "{date:?} must be refused, got {result:?}"
        );
    }
    assert_eq!(profile.diary(deniz, None, None).await.unwrap(), vec![]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_refused_log_changes_nothing(db: PgPool) {
    let (profile, events) = setup(&db).await;
    let deniz = new_user(&db).await;
    profile.add_to_watchlist(deniz, DUNE).await.unwrap();
    profile.rate(deniz, DUNE, 2.0).await.unwrap();
    let mut received = events.subscribe();

    let mut bad_rating = log(DUNE, "2026-11-01");
    bad_rating.rating = Some(7.0);
    let bad_rating = profile.log_film(deniz, bad_rating).await;
    let unknown_film = profile
        .log_film(deniz, log(UNKNOWN_FILM, "2026-11-01"))
        .await;

    assert!(is_validation(&bad_rating), "got {bad_rating:?}");
    assert!(
        matches!(unknown_film, Err(AppError::NotFound)),
        "got {unknown_film:?}"
    );
    assert_eq!(profile.diary(deniz, None, None).await.unwrap(), vec![]);
    assert_eq!(profile.watchlist(deniz).await.unwrap(), vec![DUNE]);
    assert_eq!(profile.rating_of(deniz, DUNE).await.unwrap(), Some(2.0));
    assert!(matches!(received.try_recv(), Err(TryRecvError::Empty)));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_diary_shows_the_newest_viewing_first(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let deniz = new_user(&db).await;
    profile
        .log_film(deniz, log(DUNE, "2026-09-15"))
        .await
        .unwrap();
    profile
        .log_film(deniz, log(STALKER, "2026-11-02"))
        .await
        .unwrap();
    profile
        .log_film(deniz, log(ARRIVAL, "2026-10-20"))
        .await
        .unwrap();
    // Two films on the same day: the one logged last comes first.
    profile
        .log_film(deniz, log(DUNE, "2026-11-02"))
        .await
        .unwrap();

    let diary = profile.diary(deniz, None, None).await.unwrap();

    assert_eq!(films(&diary), vec![DUNE, STALKER, ARRIVAL, DUNE]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_diary_can_be_filtered_by_year_and_month(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let deniz = new_user(&db).await;
    for (film, date) in [
        (DUNE, "2025-11-05"),
        (ARRIVAL, "2026-10-20"),
        (STALKER, "2026-11-02"),
        (DUNE, "2026-11-10"),
    ] {
        profile.log_film(deniz, log(film, date)).await.unwrap();
    }

    let year = profile.diary(deniz, Some(2026), None).await.unwrap();
    let month = profile.diary(deniz, Some(2026), Some(11)).await.unwrap();
    let empty = profile.diary(deniz, Some(2024), None).await.unwrap();

    assert_eq!(films(&year), vec![DUNE, STALKER, ARRIVAL]);
    assert_eq!(films(&month), vec![DUNE, STALKER]);
    assert_eq!(empty, vec![]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_month_needs_a_year_and_must_exist(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let deniz = new_user(&db).await;

    assert!(is_validation(&profile.diary(deniz, None, Some(11)).await));
    assert!(is_validation(
        &profile.diary(deniz, Some(2026), Some(0)).await
    ));
    assert!(is_validation(
        &profile.diary(deniz, Some(2026), Some(13)).await
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_entry_can_be_edited_by_its_owner(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let deniz = new_user(&db).await;
    let id = profile
        .log_film(deniz, log(DUNE, "2026-11-01"))
        .await
        .unwrap();

    profile
        .edit_entry(
            deniz,
            id,
            EntryChange {
                watched_on: "2026-10-31".to_owned(),
                rating: Some(5.0),
                rewatch: true,
            },
        )
        .await
        .unwrap();

    let diary = profile.diary(deniz, None, None).await.unwrap();
    assert_eq!(
        diary,
        vec![DiaryEntry {
            id,
            film: DUNE,
            watched_on: "2026-10-31".to_owned(),
            rating: Some(5.0),
            rewatch: true,
            review: None,
        }]
    );
    assert_eq!(
        profile.rating_of(deniz, DUNE).await.unwrap(),
        Some(5.0),
        "a rating given in an edit becomes the current rating"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_edit_follows_the_same_rules_as_a_log(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let deniz = new_user(&db).await;
    let id = profile
        .log_film(deniz, log(DUNE, "2026-11-01"))
        .await
        .unwrap();
    let later = days_from_today(&db, 2).await;
    let change = |watched_on: &str, rating| EntryChange {
        watched_on: watched_on.to_owned(),
        rating,
        rewatch: false,
    };

    assert!(is_validation(
        &profile.edit_entry(deniz, id, change(&later, None)).await
    ));
    assert!(is_validation(
        &profile
            .edit_entry(deniz, id, change("2026-02-30", None))
            .await
    ));
    assert!(is_validation(
        &profile
            .edit_entry(deniz, id, change("2026-11-01", Some(0.3)))
            .await
    ));
    assert_eq!(
        profile.diary(deniz, None, None).await.unwrap()[0].watched_on,
        "2026-11-01"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_entry_can_be_deleted_and_the_current_rating_stays(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let deniz = new_user(&db).await;
    let mut entry = log(DUNE, "2026-11-01");
    entry.rating = Some(4.0);
    let id = profile.log_film(deniz, entry).await.unwrap();

    profile.delete_entry(deniz, id).await.unwrap();

    assert_eq!(profile.diary(deniz, None, None).await.unwrap(), vec![]);
    assert_eq!(profile.rating_of(deniz, DUNE).await.unwrap(), Some(4.0));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn another_users_or_a_missing_entry_is_not_found(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let (deniz, cem) = (new_user(&db).await, new_user(&db).await);
    let id = profile
        .log_film(deniz, log(DUNE, "2026-11-01"))
        .await
        .unwrap();
    let change = EntryChange {
        watched_on: "2026-10-01".to_owned(),
        rating: None,
        rewatch: false,
    };

    let edit = profile.edit_entry(cem, id, change.clone()).await;
    let delete = profile.delete_entry(cem, id).await;
    let missing = profile
        .edit_entry(deniz, Uuid::now_v7(), change.clone())
        .await;
    let delete_missing = profile.delete_entry(deniz, Uuid::now_v7()).await;

    for result in [edit, delete, missing, delete_missing] {
        assert!(matches!(result, Err(AppError::NotFound)), "got {result:?}");
    }
    assert_eq!(
        profile.diary(deniz, None, None).await.unwrap()[0].watched_on,
        "2026-11-01",
        "the owner's entry is unchanged"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn each_user_has_their_own_diary(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let (deniz, ada) = (new_user(&db).await, new_user(&db).await);

    profile
        .log_film(deniz, log(DUNE, "2026-11-01"))
        .await
        .unwrap();
    profile
        .log_film(ada, log(ARRIVAL, "2026-11-01"))
        .await
        .unwrap();

    assert_eq!(
        films(&profile.diary(deniz, None, None).await.unwrap()),
        vec![DUNE]
    );
    assert_eq!(
        films(&profile.diary(ada, None, None).await.unwrap()),
        vec![ARRIVAL]
    );
}

async fn username_of(db: &PgPool, user: kernel::UserId) -> String {
    sqlx::query_scalar("SELECT username::text FROM identity.users WHERE id = $1")
        .bind(user)
        .fetch_one(db)
        .await
        .unwrap()
}

/// BG-PROF-03: the diary's total counts every entry, not just the page's.
#[sqlx::test(migrations = "../../db/migrations")]
async fn diary_total_counts_every_page(db: PgPool) {
    let (service, _) = setup(&db).await;
    let owner = new_user(&db).await;
    let name = username_of(&db, owner).await;
    for day in 1..=31 {
        service
            .log_film(owner, log(STALKER, &format!("2026-01-{day:02}")))
            .await
            .unwrap();
    }

    let first = service
        .visible_diary(None, &name, None, None, 1)
        .await
        .unwrap();
    assert_eq!(
        (first.items.len(), first.has_more, first.total),
        (30, true, 31)
    );
    let beyond = service
        .visible_diary(None, &name, None, None, 3)
        .await
        .unwrap();
    assert!(beyond.items.is_empty());
    assert_eq!(beyond.total, 31);
}

/// BG-PROF-03: the total uses the page's year and month filter.
#[sqlx::test(migrations = "../../db/migrations")]
async fn diary_total_follows_the_month_filter(db: PgPool) {
    let (service, _) = setup(&db).await;
    let owner = new_user(&db).await;
    let name = username_of(&db, owner).await;
    for day in ["2026-10-01", "2026-11-01", "2026-11-02", "2025-11-03"] {
        service.log_film(owner, log(DUNE, day)).await.unwrap();
    }

    let november = service
        .visible_diary(None, &name, Some(2026), Some(11), 1)
        .await
        .unwrap();
    assert_eq!(november.total, 2);
    let year = service
        .visible_diary(None, &name, Some(2026), None, 1)
        .await
        .unwrap();
    assert_eq!(year.total, 3);
    let all = service
        .visible_diary(None, &name, None, None, 1)
        .await
        .unwrap();
    assert_eq!(all.total, 4);
}

/// BG-PROF-08: the film state counts the viewings and names the latest one, also when a log is
/// back-dated after it.
#[sqlx::test(migrations = "../../db/migrations")]
async fn film_state_counts_viewings_and_names_the_latest_entry(db: PgPool) {
    let (service, _) = setup(&db).await;
    let user = new_user(&db).await;
    let empty = service.film_state(user, DUNE).await.unwrap();
    assert_eq!(
        (empty.viewings, empty.last_watched, empty.last_entry_id),
        (0, None, None)
    );

    let newer = service
        .log_film(user, log(DUNE, "2026-11-03"))
        .await
        .unwrap();
    // Logged later, watched earlier: not the latest viewing.
    service
        .log_film(user, log(DUNE, "2026-10-01"))
        .await
        .unwrap();
    service
        .log_film(user, log(ARRIVAL, "2026-11-20"))
        .await
        .unwrap();

    let state = service.film_state(user, DUNE).await.unwrap();
    assert!(state.logged);
    assert_eq!(state.viewings, 2);
    assert_eq!(state.last_watched.as_deref(), Some("2026-11-03"));
    assert_eq!(state.last_entry_id, Some(newer));
    // An unknown film answers zeros, as before.
    let unknown = service.film_state(user, UNKNOWN_FILM).await.unwrap();
    assert_eq!((unknown.viewings, unknown.last_entry_id), (0, None));
}

/// BG-PROF-13: twelve months, January first, counting entries (a rewatch counts again).
#[sqlx::test(migrations = "../../db/migrations")]
async fn diary_months_count_entries_per_month(db: PgPool) {
    let (service, _) = setup(&db).await;
    let owner = new_user(&db).await;
    let name = username_of(&db, owner).await;
    for (film, day) in [
        (DUNE, "2026-01-05"),
        (DUNE, "2026-01-20"),
        (ARRIVAL, "2026-03-01"),
        (STALKER, "2026-12-01"),
        (STALKER, "2025-12-31"),
    ] {
        service.log_film(owner, log(film, day)).await.unwrap();
    }

    let months = service
        .visible_diary_months(None, &name, 2026)
        .await
        .unwrap();

    assert_eq!(months, [2, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
    assert_eq!(
        service
            .visible_diary_months(None, &name, 2024)
            .await
            .unwrap(),
        [0; 12]
    );
}

/// Hiding test (BG-PROF-13, SEC-PROF-02): the month counts are the diary's index, so they
/// follow the diary's level, not the statistics'.
#[sqlx::test(migrations = "../../db/migrations")]
async fn diary_months_follow_the_diary_level_not_the_stats_level(db: PgPool) {
    use identity::{PrivacyLevel, Scope, testing::set_privacy};
    let (service, _) = setup(&db).await;
    let owner = new_user(&db).await;
    let name = username_of(&db, owner).await;
    service
        .log_film(owner, log(DUNE, "2026-02-01"))
        .await
        .unwrap();

    set_privacy(&db, owner, Scope::Diary, PrivacyLevel::Private).await;
    assert!(matches!(
        service.visible_diary_months(None, &name, 2026).await,
        Err(AppError::NotFound)
    ));

    set_privacy(&db, owner, Scope::Diary, PrivacyLevel::Public).await;
    set_privacy(&db, owner, Scope::Stats, PrivacyLevel::Private).await;
    let months = service
        .visible_diary_months(None, &name, 2026)
        .await
        .unwrap();
    assert_eq!(months[1], 1);
}

/// Moves the trash row of `entry` `minutes` back in time.
async fn age_trash(db: &PgPool, entry: Uuid, minutes: i32) {
    sqlx::query(
        "UPDATE profile.deleted_diary_entries
         SET deleted_at = now() - make_interval(mins => $2) WHERE id = $1",
    )
    .bind(entry)
    .bind(minutes)
    .execute(db)
    .await
    .unwrap();
}

async fn trash_rows(db: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM profile.deleted_diary_entries")
        .fetch_one(db)
        .await
        .unwrap()
}

/// BG-PROF-14: Undo brings the entry back with the same id, date, rating and review, in its old
/// place in the diary; the current rating was never touched.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_deleted_entry_comes_back_with_its_id_and_review(db: PgPool) {
    let (service, _) = setup(&db).await;
    let user = new_user(&db).await;
    let id = service
        .log_film(user, rated(DUNE, "2026-11-01", 4.0))
        .await
        .unwrap();
    service
        .write_review(user, id, "Sand, everywhere.", true)
        .await
        .unwrap();
    service
        .log_film(user, log(ARRIVAL, "2026-10-01"))
        .await
        .unwrap();
    let before = service.diary(user, None, None).await.unwrap();

    service.delete_entry(user, id).await.unwrap();
    assert_eq!(
        films(&service.diary(user, None, None).await.unwrap()),
        [ARRIVAL]
    );
    // Deleting again is `NotFound`: the entry is in the trash, not in the diary.
    assert!(matches!(
        service.delete_entry(user, id).await,
        Err(AppError::NotFound)
    ));

    service.restore_entry(user, id).await.unwrap();

    assert_eq!(service.diary(user, None, None).await.unwrap(), before);
    assert_eq!(service.rating_of(user, DUNE).await.unwrap(), Some(4.0));
    assert_eq!(trash_rows(&db).await, 0);
    // Restoring twice: nothing is left to restore.
    assert!(matches!(
        service.restore_entry(user, id).await,
        Err(AppError::NotFound)
    ));
}

/// BG-PROF-14: Undo works for 10 minutes only.
#[sqlx::test(migrations = "../../db/migrations")]
async fn restore_after_the_window_is_not_found(db: PgPool) {
    let (service, _) = setup(&db).await;
    let user = new_user(&db).await;
    let id = service
        .log_film(user, log(DUNE, "2026-11-01"))
        .await
        .unwrap();
    service.delete_entry(user, id).await.unwrap();
    age_trash(&db, id, 11).await;

    assert!(matches!(
        service.restore_entry(user, id).await,
        Err(AppError::NotFound)
    ));
    assert!(service.diary(user, None, None).await.unwrap().is_empty());
}

/// Hiding test (BG-PROF-14, SEC-PROF-12): only the owner restores; another user's entry is
/// `NotFound`, like an unknown id.
#[sqlx::test(migrations = "../../db/migrations")]
async fn restoring_another_users_entry_is_not_found(db: PgPool) {
    let (service, _) = setup(&db).await;
    let owner = new_user(&db).await;
    let other = new_user(&db).await;
    let id = service
        .log_film(owner, log(DUNE, "2026-11-01"))
        .await
        .unwrap();
    service.delete_entry(owner, id).await.unwrap();

    for (user, entry) in [(other, id), (owner, Uuid::now_v7())] {
        assert!(matches!(
            service.restore_entry(user, entry).await,
            Err(AppError::NotFound)
        ));
    }
    assert!(service.diary(other, None, None).await.unwrap().is_empty());
    service.restore_entry(owner, id).await.unwrap();
}

/// SEC-PROF-12: Undo never bypasses moderation; a removed review comes back removed.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removed_review_stays_removed_after_restore(db: PgPool) {
    let (service, _) = setup(&db).await;
    let user = new_user(&db).await;
    let id = service
        .log_film(user, log(DUNE, "2026-11-01"))
        .await
        .unwrap();
    service
        .write_review(user, id, "Sand, everywhere.", false)
        .await
        .unwrap();
    let review: Uuid = sqlx::query_scalar("SELECT id FROM profile.reviews WHERE entry_id = $1")
        .bind(id)
        .fetch_one(&db)
        .await
        .unwrap();
    service.review_source().remove(review).await.unwrap();

    service.delete_entry(user, id).await.unwrap();
    service.restore_entry(user, id).await.unwrap();

    let removed: Option<bool> =
        sqlx::query_scalar("SELECT removed_at IS NOT NULL FROM profile.reviews WHERE id = $1")
            .bind(review)
            .fetch_optional(&db)
            .await
            .unwrap();
    assert_eq!(removed, Some(true));
    assert_eq!(
        service.diary(user, None, None).await.unwrap()[0].review,
        None
    );
    assert!(matches!(
        service.write_review(user, id, "Again.", false).await,
        Err(AppError::Conflict(_))
    ));
}

/// SEC-PROF-12: a moderator who removes the review while its entry is in the Undo trash wins;
/// the restored review stays removed and hidden from others (review on #362).
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_review_removed_while_in_the_trash_stays_removed_after_restore(db: PgPool) {
    let (service, _) = setup(&db).await;
    let user = new_user(&db).await;
    let id = service
        .log_film(user, log(DUNE, "2026-11-01"))
        .await
        .unwrap();
    service
        .write_review(user, id, "Sand, everywhere.", false)
        .await
        .unwrap();
    let review: Uuid = sqlx::query_scalar("SELECT id FROM profile.reviews WHERE entry_id = $1")
        .bind(id)
        .fetch_one(&db)
        .await
        .unwrap();

    service.delete_entry(user, id).await.unwrap();
    service.review_source().remove(review).await.unwrap();
    service.restore_entry(user, id).await.unwrap();

    let removed: Option<bool> =
        sqlx::query_scalar("SELECT removed_at IS NOT NULL FROM profile.reviews WHERE id = $1")
            .bind(review)
            .fetch_optional(&db)
            .await
            .unwrap();
    assert_eq!(removed, Some(true));
    let reviews = service.film_reviews(None, DUNE, 1).await.unwrap();
    assert!(reviews.reviews.items.is_empty());
    assert_eq!(
        service.diary(user, None, None).await.unwrap()[0].review,
        None
    );
}

/// BG-PROF-14: the hourly purge forgets trash rows older than the window and keeps newer ones.
#[sqlx::test(migrations = "../../db/migrations")]
async fn purge_forgets_old_trash_only(db: PgPool) {
    let (service, _) = setup(&db).await;
    let user = new_user(&db).await;
    let old = service
        .log_film(user, log(DUNE, "2026-11-01"))
        .await
        .unwrap();
    let recent = service
        .log_film(user, log(ARRIVAL, "2026-11-02"))
        .await
        .unwrap();
    service.delete_entry(user, old).await.unwrap();
    service.delete_entry(user, recent).await.unwrap();
    age_trash(&db, old, 11).await;

    assert_eq!(service.purge_deleted_entries().await.unwrap(), 1);

    assert_eq!(trash_rows(&db).await, 1);
    service.restore_entry(user, recent).await.unwrap();
    assert_eq!(service.purge_deleted_entries().await.unwrap(), 0);
}

/// BG-PROF-14 (review on #362): two deletes of one entry without a review at the same time give
/// one success and one `NotFound`, never an internal error from the trash row's primary key.
///
/// The test holds the entry's row lock so both deletes reach the trash insert before either
/// commits: the first copies the entry and waits on the lock, the second waits on the first's
/// trash row. Then the lock is released.
#[sqlx::test(migrations = "../../db/migrations")]
async fn two_deletes_at_once_give_one_success_and_one_not_found(db: PgPool) {
    let (service, _) = setup(&db).await;
    let user = new_user(&db).await;
    let id = service
        .log_film(user, log(DUNE, "2026-11-01"))
        .await
        .unwrap();

    let mut hold = db.begin().await.unwrap();
    sqlx::query("SELECT id FROM profile.diary_entries WHERE id = $1 FOR UPDATE")
        .bind(id)
        .execute(&mut *hold)
        .await
        .unwrap();
    let release = async {
        // Both deletes are waiting on a lock: one on the entry, one on the trash row.
        loop {
            let waiting: i64 = sqlx::query_scalar(
                "SELECT count(*) FROM pg_stat_activity
                 WHERE datname = current_database() AND wait_event_type = 'Lock'",
            )
            .fetch_one(&db)
            .await
            .unwrap();
            if waiting >= 2 {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        hold.rollback().await.unwrap();
    };

    let (first, second, ()) = tokio::join!(
        service.delete_entry(user, id),
        service.delete_entry(user, id),
        release
    );

    let mut results = [first, second];
    results.sort_by_key(Result::is_err);
    assert!(matches!(results[0], Ok(())), "got {results:?}");
    assert!(
        matches!(results[1], Err(AppError::NotFound)),
        "got {results:?}"
    );
    assert_eq!(trash_rows(&db).await, 1);
    service.restore_entry(user, id).await.unwrap();
}

/// Nobody has seen a film before its first release, in Turkey or anywhere (FR-08.1, FR-08.2).
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_that_is_not_released_yet_is_refused(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let ada = new_user(&db).await;
    sqlx::query("UPDATE catalog.films SET release_date = current_date + 30 WHERE id = $1")
        .bind(DUNE)
        .execute(&db)
        .await
        .unwrap();

    let refused = profile
        .log_film(ada, log(DUNE, &days_from_today(&db, 0).await))
        .await;
    assert!(
        matches!(refused, Err(AppError::Validation(_))),
        "{refused:?}"
    );

    sqlx::query("UPDATE catalog.films SET release_date = current_date - 30 WHERE id = $1")
        .bind(DUNE)
        .execute(&db)
        .await
        .unwrap();
    profile
        .log_film(ada, log(DUNE, &days_from_today(&db, 0).await))
        .await
        .unwrap();
}

/// Inserts `count` diary entries of Dune for `user`, created `hours_ago` hours ago (SQL, for
/// speed).
async fn past_logs(db: &PgPool, user: kernel::UserId, count: i64, hours_ago: i32) {
    sqlx::query(
        "INSERT INTO profile.diary_entries (id, user_id, film_id, watched_on, created_at)
         SELECT gen_random_uuid(), $1, $2, DATE '2026-11-01',
                now() - make_interval(hours => $4)
         FROM generate_series(1, $3)",
    )
    .bind(user)
    .bind(DUNE)
    .bind(count)
    .bind(hours_ago)
    .execute(db)
    .await
    .unwrap();
}

/// SR-14, SEC-PROF-03: a user logs at most 200 films in 24 hours, so a diary (and the reads
/// over it) cannot grow without end. The 201st is `RateLimited` and stores nothing; logs older
/// than 24 hours do not count, and other users are not affected.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_user_logs_at_most_200_films_a_day(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let deniz = new_user(&db).await;
    let other = new_user(&db).await;
    past_logs(&db, deniz, 500, 25).await;
    past_logs(&db, deniz, 199, 1).await;

    profile
        .log_film(deniz, log(ARRIVAL, "2026-11-01"))
        .await
        .unwrap();
    let refused = profile.log_film(deniz, log(STALKER, "2026-11-01")).await;
    match refused {
        Err(AppError::RateLimited { retry_after_secs }) => {
            assert!(
                (1..=24 * 60 * 60).contains(&retry_after_secs),
                "{retry_after_secs}"
            );
        }
        other => panic!("expected RateLimited, got {other:?}"),
    }
    let stalker: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM profile.diary_entries WHERE user_id = $1 AND film_id = $2",
    )
    .bind(deniz)
    .bind(STALKER)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(stalker, 0);
    profile
        .log_film(other, log(STALKER, "2026-11-01"))
        .await
        .unwrap();
}

/// SR-14: an entry in the Undo trash still counts toward the day's 200 logs, so deleting
/// entries and restoring them later cannot push the diary past the cap.
#[sqlx::test(migrations = "../../db/migrations")]
async fn deleted_entries_still_count_toward_the_daily_cap(db: PgPool) {
    let (profile, _) = setup(&db).await;
    let deniz = new_user(&db).await;
    past_logs(&db, deniz, 199, 1).await;
    let entry = profile
        .log_film(deniz, log(ARRIVAL, "2026-11-01"))
        .await
        .unwrap();
    profile.delete_entry(deniz, entry).await.unwrap();

    assert!(matches!(
        profile.log_film(deniz, log(STALKER, "2026-11-01")).await,
        Err(AppError::RateLimited { .. })
    ));
}
