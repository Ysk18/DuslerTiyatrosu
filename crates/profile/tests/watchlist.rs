//! The watchlist (FR-08.6): films a user wants to watch, shown on their profile newest first
//! (FR-07.5), and read in bulk for the release reminders of T-06 (FR-06.7).
//! Each test gets a fresh database with every migration applied.

mod common;

use common::new_user;
use std::collections::HashSet;

use kernel::{AppError, EventBus, FilmId, UserId};
use profile::{ProfileService, WatchlistSort};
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

// ---- BG-PROF-04 and BG-PROF-05: release dates on cards, the Unreleased filter and the sort ----

const PAST: FilmId = FilmId(11);
const TODAY: FilmId = FilmId(12);
const SOON: FilmId = FilmId(13);
const UNDATED: FilmId = FilmId(14);
const LATER: FilmId = FilmId(15);

async fn username_of(db: &PgPool, user: UserId) -> String {
    sqlx::query_scalar("SELECT username::text FROM identity.users WHERE id = $1")
        .bind(user)
        .fetch_one(db)
        .await
        .unwrap()
}

/// A film with a primary release date `days` days from today in Istanbul (`None`: no date).
async fn dated_film(db: &PgPool, film: FilmId, title: &str, days: Option<i64>) {
    let date = days.map(|days| catalog::today_in_istanbul() + time::Duration::days(days));
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title, release_date) VALUES ($1, $2, $2, $3)",
    )
    .bind(film)
    .bind(title)
    .bind(date)
    .execute(db)
    .await
    .unwrap();
}

/// The Turkish release date of `film`, `days` days from today in Istanbul.
async fn turkish_date(db: &PgPool, film: FilmId, days: i64) {
    sqlx::query(
        "INSERT INTO catalog.releases_tr (film_id, release_date, release_type) VALUES ($1, $2, 3)",
    )
    .bind(film)
    .bind(catalog::today_in_istanbul() + time::Duration::days(days))
    .execute(db)
    .await
    .unwrap();
}

fn ids(page: &profile::Page<profile::FilmCard>) -> Vec<FilmId> {
    page.items.iter().map(|card| card.id).collect()
}

/// BG-PROF-04: a card carries the Turkish date when catalog knows one, else the worldwide date,
/// else none.
#[sqlx::test(migrations = "../../db/migrations")]
async fn watchlist_cards_carry_the_turkish_release_date_when_known(db: PgPool) {
    let profile = setup(&db).await;
    dated_film(&db, SOON, "Soon", Some(40)).await;
    turkish_date(&db, SOON, 30).await;
    dated_film(&db, LATER, "Later", Some(60)).await;
    dated_film(&db, UNDATED, "Undated", None).await;
    let deniz = new_user(&db).await;
    for film in [UNDATED, LATER, SOON] {
        profile.add_to_watchlist(deniz, film).await.unwrap();
    }
    let name = username_of(&db, deniz).await;

    let page = profile
        .visible_watchlist(None, &name, WatchlistSort::Added, false, 1)
        .await
        .unwrap();

    let today = catalog::today_in_istanbul();
    let format = |days: i64| (today + time::Duration::days(days)).to_string();
    let dates: Vec<(FilmId, Option<String>, bool)> = page
        .items
        .iter()
        .map(|card| (card.id, card.release_date.clone(), card.turkish_date))
        .collect();
    assert_eq!(
        dates,
        vec![
            (SOON, Some(format(30)), true),
            (LATER, Some(format(60)), false),
            (UNDATED, None, false),
        ]
    );
}

/// BG-PROF-05: Unreleased keeps only films released after today in Istanbul; a film released
/// today and a film without a date are not unreleased. `total` counts the filtered films.
#[sqlx::test(migrations = "../../db/migrations")]
async fn unreleased_keeps_only_films_after_today_in_istanbul(db: PgPool) {
    let profile = setup(&db).await;
    dated_film(&db, PAST, "Past", Some(-1)).await;
    dated_film(&db, TODAY, "Today", Some(0)).await;
    dated_film(&db, SOON, "Soon", Some(30)).await;
    dated_film(&db, UNDATED, "Undated", None).await;
    let deniz = new_user(&db).await;
    for film in [PAST, TODAY, SOON, UNDATED] {
        profile.add_to_watchlist(deniz, film).await.unwrap();
    }
    let name = username_of(&db, deniz).await;

    let page = profile
        .visible_watchlist(None, &name, WatchlistSort::Added, true, 1)
        .await
        .unwrap();

    assert_eq!(ids(&page), vec![SOON]);
    assert_eq!(page.total, 1);
    assert!(!page.has_more);
}

/// BG-PROF-05: the release sort puts the soonest first and films without a date last; equal
/// dates keep the most recently added first.
#[sqlx::test(migrations = "../../db/migrations")]
async fn release_sort_puts_undated_last(db: PgPool) {
    let profile = setup(&db).await;
    dated_film(&db, UNDATED, "Undated", None).await;
    dated_film(&db, LATER, "Later", Some(60)).await;
    dated_film(&db, SOON, "Soon", Some(90)).await;
    // The Turkish date wins over the worldwide one: Soon is in 20 days in Turkey.
    turkish_date(&db, SOON, 20).await;
    dated_film(&db, PAST, "Past", Some(60)).await;
    let deniz = new_user(&db).await;
    for film in [UNDATED, LATER, SOON, PAST] {
        profile.add_to_watchlist(deniz, film).await.unwrap();
    }
    let name = username_of(&db, deniz).await;

    let page = profile
        .visible_watchlist(None, &name, WatchlistSort::Release, false, 1)
        .await
        .unwrap();

    // Past and Later share a date: Past was added last, so it comes first.
    assert_eq!(ids(&page), vec![SOON, PAST, LATER, UNDATED]);
    assert_eq!(page.total, 4);
}

/// BG-PROF-05: a sort other than `added` or `release` is refused.
#[test]
fn a_bad_watchlist_sort_is_refused() {
    assert_eq!(WatchlistSort::parse(None).unwrap(), WatchlistSort::Added);
    assert_eq!(
        WatchlistSort::parse(Some("release")).unwrap(),
        WatchlistSort::Release
    );
    assert!(matches!(
        WatchlistSort::parse(Some("rating")),
        Err(AppError::Validation(message)) if message == "Sort the watchlist by `added` or `release`."
    ));
}

/// Hiding test (BG-PROF-05, SEC-PROF-02): the filters do not open a private watchlist.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_private_watchlist_stays_hidden_with_filters(db: PgPool) {
    let profile = setup(&db).await;
    dated_film(&db, SOON, "Soon", Some(30)).await;
    let deniz = new_user(&db).await;
    profile.add_to_watchlist(deniz, SOON).await.unwrap();
    let name = username_of(&db, deniz).await;
    identity::testing::set_privacy(
        &db,
        deniz,
        identity::Scope::Watchlist,
        identity::PrivacyLevel::Private,
    )
    .await;

    for (sort, unreleased) in [
        (WatchlistSort::Added, true),
        (WatchlistSort::Release, false),
        (WatchlistSort::Release, true),
    ] {
        assert!(matches!(
            profile
                .visible_watchlist(None, &name, sort, unreleased, 1)
                .await,
            Err(AppError::NotFound)
        ));
    }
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

    let first = service
        .visible_watchlist(None, &name, WatchlistSort::Added, false, 1)
        .await
        .unwrap();
    assert_eq!(
        (first.items.len(), first.has_more, first.total),
        (30, true, 31)
    );
    let second = service
        .visible_watchlist(None, &name, WatchlistSort::Added, false, 2)
        .await
        .unwrap();
    assert_eq!((second.items.len(), second.total), (1, 31));
}
