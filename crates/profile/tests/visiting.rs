//! Visiting a cinema (FR-07.1, FR-07.8, FR-08.5): the lobby, diary and watchlist of a username,
//! paged, with film cards, behind identity's privacy check; the caller's own film state; and the
//! write limit of the profile routes (SEC-PROF-01).

mod common;

use common::new_user;
use identity::{
    PrivacyLevel, Scope,
    testing::{set_privacy, suspend},
};
use kernel::{Actor, AppError, EventBus, FilmId, Role, SessionId, UserId};
use profile::{
    EntryChange, FilmCard, FilmState, LobbySections, LogFilm, ProfileService, WatchlistSort,
};
use sqlx::PgPool;
use uuid::Uuid;

const DUNE: FilmId = FilmId(438_631);
const ARRIVAL: FilmId = FilmId(329_865);
const STALKER: FilmId = FilmId(1398);

async fn add_film(db: &PgPool, film: FilmId, title: &str, year: Option<&str>) {
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title, release_date, poster_path)
         VALUES ($1, $2, $2, $3::date, '/' || $1 || '.jpg')",
    )
    .bind(film)
    .bind(title)
    .bind(year)
    .execute(db)
    .await
    .unwrap();
}

async fn setup(db: &PgPool) -> ProfileService {
    add_film(db, DUNE, "Dune", Some("2021-09-15")).await;
    add_film(db, ARRIVAL, "Arrival", Some("2016-11-10")).await;
    add_film(db, STALKER, "Stalker", None).await;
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

fn card(film: FilmId) -> FilmCard {
    // The worldwide date from `setup`: these films have no Turkish date (BG-PROF-04).
    let (title, year, date) = match film {
        DUNE => ("Dune", Some(2021), Some("2021-09-15")),
        ARRIVAL => ("Arrival", Some(2016), Some("2016-11-10")),
        _ => ("Stalker", None, None),
    };
    FilmCard {
        id: film,
        title: title.to_owned(),
        release_year: year,
        poster_path: Some(format!("/{}.jpg", film.0)),
        release_date: date.map(str::to_owned),
        turkish_date: false,
        directors: Vec::new(),
    }
}

fn log(film: FilmId, watched_on: &str) -> LogFilm {
    LogFilm {
        film,
        watched_on: watched_on.to_owned(),
        rating: None,
        rewatch: false,
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_lobby_shows_the_username_and_favorite_cards_in_order(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let name = username(&db, owner).await;
    service
        .set_favorites(owner, &[STALKER, DUNE])
        .await
        .unwrap();

    let lobby = service.lobby(None, &name.to_uppercase()).await.unwrap();

    assert_eq!(lobby.user, owner);
    assert_eq!(lobby.username, name);
    assert_eq!(lobby.favorites, vec![card(STALKER), card(DUNE)]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_unknown_username_is_not_found_in_every_section(db: PgPool) {
    let service = setup(&db).await;

    assert!(matches!(
        service.lobby(None, "nobody_here").await,
        Err(AppError::NotFound)
    ));
    assert!(matches!(
        service
            .visible_diary(None, "nobody_here", None, None, 1)
            .await,
        Err(AppError::NotFound)
    ));
    assert!(matches!(
        service
            .visible_watchlist(None, "nobody_here", WatchlistSort::Added, false, 1)
            .await,
        Err(AppError::NotFound)
    ));
}

/// The privacy check runs on every section (FR-07.8): a suspended owner is hidden from
/// visitors, anonymous viewers and staff browsing the site (FR-02.4, FR-02.10: staff see hidden
/// content only in the moderation and admin tools), but not from themselves.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_hidden_owner_is_not_found_except_by_themselves(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let visitor = new_user(&db).await;
    let moderator = new_user(&db).await;
    let name = username(&db, owner).await;
    service.add_to_watchlist(owner, DUNE).await.unwrap();
    service
        .log_film(owner, log(ARRIVAL, "2026-11-01"))
        .await
        .unwrap();
    suspend(&db, owner).await;

    let visitor = actor(visitor, Role::User);
    let moderator = actor(moderator, Role::Moderator);
    for viewer in [None, Some(&visitor), Some(&moderator)] {
        assert!(matches!(
            service.lobby(viewer, &name).await,
            Err(AppError::NotFound)
        ));
        assert!(matches!(
            service.visible_diary(viewer, &name, None, None, 1).await,
            Err(AppError::NotFound)
        ));
        assert!(matches!(
            service
                .visible_watchlist(viewer, &name, WatchlistSort::Added, false, 1)
                .await,
            Err(AppError::NotFound)
        ));
    }

    for viewer in [actor(owner, Role::User)] {
        assert!(service.lobby(Some(&viewer), &name).await.is_ok());
        let diary = service
            .visible_diary(Some(&viewer), &name, None, None, 1)
            .await
            .unwrap();
        assert_eq!(diary.items.len(), 1);
        let watchlist = service
            .visible_watchlist(Some(&viewer), &name, WatchlistSort::Added, false, 1)
            .await
            .unwrap();
        assert_eq!(watchlist.items, vec![card(DUNE)]);
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_visited_diary_has_film_cards_newest_first_and_is_filtered(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let name = username(&db, owner).await;
    service
        .log_film(owner, log(DUNE, "2025-12-31"))
        .await
        .unwrap();
    let rewatch = service
        .log_film(owner, log(ARRIVAL, "2026-01-05"))
        .await
        .unwrap();
    service
        .edit_entry(
            owner,
            rewatch,
            EntryChange {
                watched_on: "2026-01-05".to_owned(),
                rating: Some(4.5),
                rewatch: true,
            },
        )
        .await
        .unwrap();
    service
        .log_film(owner, log(ARRIVAL, "2026-02-01"))
        .await
        .unwrap();

    let all = service
        .visible_diary(None, &name, None, None, 1)
        .await
        .unwrap();
    let films: Vec<FilmId> = all.items.iter().map(|item| item.film.id).collect();
    assert_eq!(films, vec![ARRIVAL, ARRIVAL, DUNE]);
    assert_eq!(all.items[1].film, card(ARRIVAL));
    assert_eq!(all.items[1].entry.id, rewatch);
    assert_eq!(all.items[1].entry.rating, Some(4.5));
    assert!(all.items[1].entry.rewatch);
    assert!(!all.has_more);

    let january = service
        .visible_diary(None, &name, Some(2026), Some(1), 1)
        .await
        .unwrap();
    assert_eq!(january.items.len(), 1);
    assert_eq!(january.items[0].entry.id, rewatch);

    assert!(matches!(
        service.visible_diary(None, &name, None, Some(1), 1).await,
        Err(AppError::Validation(_))
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn lists_come_in_pages_of_thirty(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let name = username(&db, owner).await;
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
    assert_eq!(first.items.len(), 30);
    assert_eq!(first.items[0].entry.watched_on, "2026-01-31");
    assert!(first.has_more);

    let second = service
        .visible_diary(None, &name, None, None, 2)
        .await
        .unwrap();
    assert_eq!(second.page, 2);
    assert_eq!(second.items.len(), 1);
    assert_eq!(second.items[0].entry.watched_on, "2026-01-01");
    assert!(!second.has_more);

    for page in [0, 101] {
        assert!(matches!(
            service.visible_diary(None, &name, None, None, page).await,
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            service
                .visible_watchlist(None, &name, WatchlistSort::Added, false, page)
                .await,
            Err(AppError::Validation(_))
        ));
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_visited_watchlist_is_newest_first(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let name = username(&db, owner).await;
    for film in [DUNE, STALKER, ARRIVAL] {
        service.add_to_watchlist(owner, film).await.unwrap();
    }

    let page = service
        .visible_watchlist(None, &name, WatchlistSort::Added, false, 1)
        .await
        .unwrap();

    assert_eq!(page.items, vec![card(ARRIVAL), card(STALKER), card(DUNE)]);
    assert!(!page.has_more);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_film_state_is_the_callers_rating_watchlist_mark_and_log(db: PgPool) {
    let service = setup(&db).await;
    let user = new_user(&db).await;
    service.rate(user, DUNE, 3.5).await.unwrap();
    service.add_to_watchlist(user, ARRIVAL).await.unwrap();

    assert_eq!(
        service.film_state(user, DUNE).await.unwrap(),
        FilmState {
            rating: Some(3.5),
            on_watchlist: false,
            logged: false,
            viewings: 0,
            last_watched: None,
            last_entry_id: None,
            lists: Vec::new(),
        }
    );
    assert_eq!(
        service.film_state(user, ARRIVAL).await.unwrap(),
        FilmState {
            rating: None,
            on_watchlist: true,
            logged: false,
            viewings: 0,
            last_watched: None,
            last_entry_id: None,
            lists: Vec::new(),
        }
    );

    // A logged film is marked, so the Log dialog can pre-select "rewatch" (UC-08.1 A2); another
    // user's log of the same film does not count.
    let other = new_user(&db).await;
    service
        .log_film(other, log(DUNE, "2026-11-01"))
        .await
        .unwrap();
    assert!(!service.film_state(user, DUNE).await.unwrap().logged);
    service
        .log_film(user, log(DUNE, "2026-11-02"))
        .await
        .unwrap();
    assert!(service.film_state(user, DUNE).await.unwrap().logged);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn writes_are_limited_per_user(db: PgPool) {
    let service = setup(&db).await;
    let busy = new_user(&db).await;
    let other = new_user(&db).await;

    for _ in 0..60 {
        service.check_write_limit(busy).unwrap();
    }
    assert!(matches!(
        service.check_write_limit(busy),
        Err(AppError::RateLimited { .. })
    ));
    service.check_write_limit(other).unwrap();
}

/// BG-PROF-01: each lobby flag follows its own section's level for the viewer; the owner sees
/// every section.
#[sqlx::test(migrations = "../../db/migrations")]
async fn lobby_sections_follow_each_privacy_level(db: PgPool) {
    setup(&db).await;
    let (service, matches) = common::profile_service_with_matches(&db, EventBus::default());
    let owner = new_user(&db).await;
    let stranger = actor(new_user(&db).await, Role::User);
    let twin = actor(new_user(&db).await, Role::User);
    let name = username(&db, owner).await;
    set_privacy(&db, owner, Scope::Diary, PrivacyLevel::Private).await;
    set_privacy(&db, owner, Scope::Lists, PrivacyLevel::MatchesOnly).await;
    matches.add(owner, twin.id);

    let sections = service
        .lobby(Some(&stranger), &name)
        .await
        .unwrap()
        .sections;
    assert_eq!(
        sections,
        LobbySections {
            diary: false,
            reviews: true,
            lists: false,
            watchlist: true,
            stats: true,
        }
    );
    let sections = service.lobby(Some(&twin), &name).await.unwrap().sections;
    assert!(!sections.diary);
    assert!(sections.lists);
    let sections = service
        .lobby(Some(&actor(owner, Role::User)), &name)
        .await
        .unwrap()
        .sections;
    assert_eq!(
        sections,
        LobbySections {
            diary: true,
            reviews: true,
            lists: true,
            watchlist: true,
            stats: true,
        }
    );
}

/// Hiding test (BG-PROF-01, SEC-PROF-02): a hidden section's count is `None`, never a number.
#[sqlx::test(migrations = "../../db/migrations")]
async fn lobby_counts_are_null_for_hidden_sections(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let name = username(&db, owner).await;
    let entry = service
        .log_film(owner, log(DUNE, "2026-11-01"))
        .await
        .unwrap();
    service
        .write_review(owner, entry, "Sand.", false)
        .await
        .unwrap();
    set_privacy(&db, owner, Scope::Diary, PrivacyLevel::Private).await;
    set_privacy(&db, owner, Scope::Lists, PrivacyLevel::Private).await;

    let lobby = service.lobby(None, &name).await.unwrap();

    assert_eq!(lobby.film_count, None);
    assert_eq!(lobby.list_count, None);
    assert_eq!(lobby.review_count, Some(1));
    let own = service
        .lobby(Some(&actor(owner, Role::User)), &name)
        .await
        .unwrap();
    assert_eq!(
        (own.film_count, own.review_count, own.list_count),
        (Some(1), Some(1), Some(0))
    );
}

/// BG-PROF-01: a rewatch counts one film; removed reviews and lists are not counted.
#[sqlx::test(migrations = "../../db/migrations")]
async fn lobby_counts_count_distinct_films_and_skip_removed(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let name = username(&db, owner).await;
    let first = service
        .log_film(owner, log(DUNE, "2026-10-01"))
        .await
        .unwrap();
    service
        .log_film(owner, log(DUNE, "2026-11-01"))
        .await
        .unwrap();
    let other = service
        .log_film(owner, log(ARRIVAL, "2026-11-02"))
        .await
        .unwrap();
    service
        .write_review(owner, first, "Sand.", false)
        .await
        .unwrap();
    service
        .write_review(owner, other, "Heptapods.", false)
        .await
        .unwrap();
    let removed: Uuid = sqlx::query_scalar("SELECT id FROM profile.reviews WHERE entry_id = $1")
        .bind(other)
        .fetch_one(&db)
        .await
        .unwrap();
    service.review_source().remove(removed).await.unwrap();
    let kept = profile::ListTexts {
        title: "Kept".to_owned(),
        description: None,
    };
    let gone = profile::ListTexts {
        title: "Gone".to_owned(),
        description: None,
    };
    service.create_list(owner, kept).await.unwrap();
    let list = service.create_list(owner, gone).await.unwrap();
    service.list_source().remove(list).await.unwrap();

    let lobby = service.lobby(None, &name).await.unwrap();

    assert_eq!(
        (lobby.film_count, lobby.review_count, lobby.list_count),
        (Some(2), Some(1), Some(1))
    );
}

/// Hiding test (BG-PROF-15, SEC-PROF-02): an entry of a private diary is `NotFound`, like an
/// unknown id; its owner opens it.
#[sqlx::test(migrations = "../../db/migrations")]
async fn an_entry_of_a_private_diary_is_not_found(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let name = username(&db, owner).await;
    let stranger = actor(new_user(&db).await, Role::User);
    let moderator = actor(new_user(&db).await, Role::Moderator);
    let id = service
        .log_film(owner, log(DUNE, "2026-11-01"))
        .await
        .unwrap();

    let view = service.visible_entry(None, id).await.unwrap();
    assert_eq!((view.owner, view.username.as_str()), (owner, name.as_str()));
    assert_eq!(view.item.entry.id, id);
    assert_eq!(view.item.film, card(DUNE));

    set_privacy(&db, owner, Scope::Diary, PrivacyLevel::Private).await;
    for viewer in [None, Some(&stranger), Some(&moderator)] {
        assert!(matches!(
            service.visible_entry(viewer, id).await,
            Err(AppError::NotFound)
        ));
    }
    assert!(matches!(
        service.visible_entry(None, Uuid::now_v7()).await,
        Err(AppError::NotFound)
    ));
    let own = service
        .visible_entry(Some(&actor(owner, Role::User)), id)
        .await
        .unwrap();
    assert_eq!(own.item.entry.id, id);
}

/// Hiding test (BG-PROF-15): reviews are their own section, so a visible entry can hide its
/// review.
#[sqlx::test(migrations = "../../db/migrations")]
async fn an_entry_hides_its_review_when_reviews_are_private(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let id = service
        .log_film(owner, log(DUNE, "2026-11-01"))
        .await
        .unwrap();
    service
        .write_review(owner, id, "Sand.", true)
        .await
        .unwrap();
    let shown = service.visible_entry(None, id).await.unwrap();
    assert_eq!(
        shown.item.entry.review.map(|review| review.text),
        Some("Sand.".to_owned())
    );

    set_privacy(&db, owner, Scope::Reviews, PrivacyLevel::Private).await;

    let hidden = service.visible_entry(None, id).await.unwrap();
    assert_eq!(hidden.item.entry.review, None);
    let own = service
        .visible_entry(Some(&actor(owner, Role::User)), id)
        .await
        .unwrap();
    assert!(own.item.entry.review.is_some());
}

/// Hiding test (BG-PROF-15): a block hides the entry in both directions.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_blocked_viewer_cannot_open_an_entry(db: PgPool) {
    let service = setup(&db).await;
    let owner = new_user(&db).await;
    let blocked = new_user(&db).await;
    let blocker = new_user(&db).await;
    let id = service
        .log_film(owner, log(DUNE, "2026-11-01"))
        .await
        .unwrap();
    identity::testing::block(&db, owner, blocked).await;
    identity::testing::block(&db, blocker, owner).await;

    for viewer in [blocked, blocker] {
        assert!(matches!(
            service
                .visible_entry(Some(&actor(viewer, Role::User)), id)
                .await,
            Err(AppError::NotFound)
        ));
    }
}

/// Sets a display name by SQL (the `set_about` use case is not under test here).
async fn display_name(db: &PgPool, user: UserId, name: &str) {
    sqlx::query("INSERT INTO profile.about (user_id, display_name) VALUES ($1, $2)")
        .bind(user)
        .bind(name)
        .execute(db)
        .await
        .unwrap();
}

/// Hiding test (BG-PROF-19, SEC-PROF-13): a private profile's display name is absent for a
/// stranger, an anonymous viewer and staff browsing (no staff bypass, FR-02.4), and present
/// for the owner; users without a name are absent for everyone.
#[sqlx::test(migrations = "../../db/migrations")]
async fn display_names_leave_out_hidden_profiles(db: PgPool) {
    let service = setup(&db).await;
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    let cem = new_user(&db).await;
    display_name(&db, ada, "Ada").await;
    display_name(&db, bob, "Bob").await;
    identity::testing::set_privacy(
        &db,
        ada,
        identity::Scope::Profile,
        identity::PrivacyLevel::Private,
    )
    .await;
    let stranger = actor(new_user(&db).await, Role::User);
    let moderator = actor(new_user(&db).await, Role::Moderator);
    let admin = actor(new_user(&db).await, Role::Admin);

    for viewer in [None, Some(&stranger), Some(&moderator), Some(&admin)] {
        let names = service
            .display_names(viewer, &[ada, bob, cem, bob])
            .await
            .unwrap();
        assert_eq!(
            names,
            std::collections::HashMap::from([(bob, "Bob".to_owned())])
        );
    }
    let owner = actor(ada, Role::User);
    let names = service.display_names(Some(&owner), &[ada]).await.unwrap();
    assert_eq!(names.get(&ada).map(String::as_str), Some("Ada"));
    assert!(service.display_names(None, &[]).await.unwrap().is_empty());
}

/// The same bound as `photo_versions`: more than 200 distinct users is a caller bug.
#[sqlx::test(migrations = "../../db/migrations")]
async fn display_names_refuse_more_than_200_users(db: PgPool) {
    let service = setup(&db).await;
    let users: Vec<UserId> = (0..201).map(|_| UserId(Uuid::now_v7())).collect();

    assert!(matches!(
        service.display_names(None, &users).await,
        Err(AppError::Internal(_))
    ));
    assert!(service.display_names(None, &users[..200]).await.is_ok());
}
