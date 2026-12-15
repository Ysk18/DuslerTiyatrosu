//! The demo seed (WBS-17.4, R-05): `db/seed/*.sql` loads on a fresh database after the
//! migrations, as `yarn db:reset` does, and its ratings give the film twins the demo is built
//! around: the named accounts keep the taste groups of the recommender's demo ratings
//! (`crates/recommender/fixtures/demo_ratings.json`), and demo01..demo24 find their twins in
//! their own group.

use std::collections::{HashMap, HashSet};
use std::net::IpAddr;
use std::path::Path;

use std::sync::Arc;

use api::AppState;
use identity::{LoginInput, SuspensionOrigin, mail::MemoryMailer, testing};
use kernel::{Actor, AppError, FilmEventId, FilmId, MovieNightId, Role, RoomId, SessionId, UserId};
use profile::ProfileService;
use recommender::taste::TasteModel;
use sqlx::PgPool;
use uuid::Uuid;

/// Loads every seed file in name order, like `scripts/db-seed.sh`.
async fn load_seed(db: &PgPool) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../db/seed");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .expect("db/seed exists")
        .map(|entry| entry.expect("readable").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "sql"))
        .collect();
    files.sort();
    for file in files {
        let sql = std::fs::read_to_string(&file).expect("readable seed file");
        // The seed files are fixed text from the repository, not input.
        sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
            .execute(db)
            .await
            .unwrap_or_else(|error| panic!("{}: {error}", file.display()));
    }
}

fn id(text: &str) -> UserId {
    UserId(Uuid::parse_str(text).expect("valid id"))
}

/// The six accounts of `010_identity_users.sql` that have ratings.
fn named(username: &str) -> UserId {
    let n = ["ada", "baran", "cem", "deniz", "ece", "firat"]
        .iter()
        .position(|name| *name == username)
        .expect("a named demo account")
        + 3;
    id(&format!("01900000-0000-7000-8000-{n:012}"))
}

/// demo01..demo24: six per taste group (sci-fi, drama, horror, animation).
fn demo(n: usize) -> UserId {
    id(&format!("01900000-0000-7000-8000-{:012}", 100 + n))
}

/// chat01..chat12 of `092_chat_demo_acceptance_messages.sql` and `093_chat_demo_acceptance_rooms.sql`:
/// accounts of the chat acceptance
/// scenarios only, without ratings.
fn chat(n: usize) -> UserId {
    id(&format!("01900000-0000-7000-8000-{:012}", 200 + n))
}

fn group_of(user: UserId) -> Option<usize> {
    (1..=24).find(|&n| demo(n) == user).map(|n| (n - 1) / 6)
}

fn everyone() -> Vec<UserId> {
    let names = ["ada", "baran", "cem", "deniz", "ece", "firat"];
    names
        .iter()
        .map(|name| named(name))
        .chain((1..=24).map(demo))
        .collect()
}

/// The profile service as the app builds it.
fn profile(db: &PgPool) -> ProfileService {
    AppState::new(
        db.clone(),
        testing::test_config(),
        Arc::new(MemoryMailer::default()),
    )
    .profile
}

async fn ratings(db: &PgPool) -> HashMap<UserId, HashMap<FilmId, f32>> {
    profile(db).all_ratings().await.expect("ratings")
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn every_demo_account_has_ratings(db: PgPool) {
    load_seed(&db).await;
    let ratings = ratings(&db).await;
    for user in everyone() {
        let count = ratings.get(&user).map_or(0, HashMap::len);
        assert!(count >= 8, "{user:?} has {count} ratings");
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn every_rated_film_is_in_the_diary_and_the_watchlist_is_unwatched(db: PgPool) {
    load_seed(&db).await;
    let profile = profile(&db);
    let ratings = ratings(&db).await;
    for user in everyone() {
        let rated: HashSet<FilmId> = ratings[&user].keys().copied().collect();
        let diary = profile.diary(user, None, None).await.expect("diary");
        let logged: HashSet<FilmId> = diary.iter().map(|entry| entry.film).collect();
        assert_eq!(logged, rated, "{user:?}: the diary logs the rated films");
        for entry in diary.iter().filter(|entry| !entry.rewatch) {
            assert_eq!(entry.rating, Some(ratings[&user][&entry.film]), "{user:?}");
        }

        let watchlist = profile.watchlist(user).await.expect("watchlist");
        assert!(!watchlist.is_empty(), "{user:?} has an empty watchlist");
        assert!(
            watchlist.iter().all(|film| !rated.contains(film)),
            "{user:?}: a watchlist film is already rated"
        );
    }
}

/// The pairs `crates/recommender/tests/demo_twins.rs` checks on the recommender's demo ratings
/// stay the same with the 24 extra accounts.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_named_accounts_keep_their_first_twins(db: PgPool) {
    load_seed(&db).await;
    let model = TasteModel::fit(&ratings(&db).await);
    for (user, twin) in [
        ("ada", "deniz"),
        ("deniz", "ada"),
        ("baran", "cem"),
        ("cem", "baran"),
    ] {
        let first = model.twins(named(user))[0].user;
        assert_eq!(first, named(twin), "{user}'s first twin");
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn demo_accounts_find_their_first_twin_in_their_own_group(db: PgPool) {
    load_seed(&db).await;
    let model = TasteModel::fit(&ratings(&db).await);
    for n in 1..=24 {
        let user = demo(n);
        let twins = model.twins(user);
        assert!(!twins.is_empty(), "demo{n:02} has no twin");
        assert_eq!(
            group_of(twins[0].user),
            group_of(user),
            "demo{n:02}'s first twin is in another group"
        );
    }
}

/// `035_identity_demo_verification.sql`: deniz has the blue tick, and ece's and demo16's
/// applications wait for an admin (oldest first), so both the tick and Verification requests have
/// something to show, and the acceptance tests can reject one and approve the other.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_demo_has_a_verified_account_and_a_pending_application(db: PgPool) {
    load_seed(&db).await;
    let state = AppState::new(
        db.clone(),
        testing::test_config(),
        Arc::new(MemoryMailer::default()),
    );
    let (deniz, ece) = (named("deniz"), named("ece"));

    let verified = state
        .verification
        .is_verified(&[deniz, ece, named("ada")])
        .await
        .expect("verified users");
    assert_eq!(verified, HashSet::from([deniz]));

    let admin = Actor {
        id: id("01900000-0000-7000-8000-000000000001"),
        role: Role::Admin,
        session: SessionId(Uuid::now_v7()),
    };
    let pending = state
        .verification
        .pending(&admin, 0)
        .await
        .expect("pending applications");
    let applicants: Vec<UserId> = pending.iter().map(|app| app.user).collect();
    let demo16 = id("01900000-0000-7000-8000-000000000116");
    assert_eq!(applicants, vec![ece, demo16]);
}

/// `036_identity_demo_suspension.sql`: gizem (`010_identity_users.sql`) is suspended by the
/// Admin until lifted, so the suspended screen (M-AUTH-08, W-AUTH-09; FR-02.10) can be shown
/// without suspending anyone first. She has no ratings, so the taste groups above stay as they
/// are.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_demo_has_an_account_suspended_until_lifted(db: PgPool) {
    load_seed(&db).await;
    let state = AppState::new(
        db.clone(),
        testing::test_config(),
        Arc::new(MemoryMailer::default()),
    );
    let gizem = id("01900000-0000-7000-8000-000000000009");
    let login = |email: &str| LoginInput {
        email: email.to_owned(),
        password: "solaris-demo-2026".to_owned(),
        user_agent: None,
        ip: IpAddr::from([127, 0, 0, 1]),
    };

    let refused = state.identity.login(login("gizem@solaris.test")).await;
    assert!(
        matches!(refused, Err(AppError::AccountSuspended)),
        "gizem's login: {:?}",
        refused.err()
    );

    let admin = Actor {
        id: id("01900000-0000-7000-8000-000000000001"),
        role: Role::Admin,
        session: SessionId(Uuid::now_v7()),
    };
    let detail = state.admin.user(&admin, gizem).await.expect("gizem's page");
    let suspension = detail.suspension.expect("an active suspension");
    assert_eq!(suspension.ends_at, None, "suspended until lifted");
    assert_eq!(suspension.origin, Some(SuspensionOrigin::AdminPanel));
    assert_eq!(
        suspension.by.map(|by| by.name),
        Some("admin".to_owned()),
        "suspended by the Admin"
    );

    assert!(
        !ratings(&db).await.contains_key(&gizem),
        "gizem has ratings"
    );
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_demo_has_the_chat_rooms_of_the_acceptance_tests(db: PgPool) {
    load_seed(&db).await;
    let state = AppState::new(
        db.clone(),
        testing::test_config(),
        Arc::new(MemoryMailer::default()),
    );
    let user = |n: usize| Actor {
        id: demo(n),
        role: Role::User,
        session: SessionId(Uuid::now_v7()),
    };
    let lounge = kernel::RoomId(Uuid::parse_str("01900000-0000-7000-8000-00000000d001").unwrap());
    let club = kernel::RoomId(Uuid::parse_str("01900000-0000-7000-8000-00000000d002").unwrap());

    // demo09 finds the lounge in Discover, joins it and reads deniz's welcome.
    let found = state
        .chat
        .public_rooms(Some("Acceptance Lounge"), 0)
        .await
        .unwrap();
    assert_eq!(
        found.iter().map(|room| room.id).collect::<Vec<_>>(),
        [lounge]
    );
    assert_eq!(found[0].owner, named("deniz"));
    state.chat.join_public_room(&user(9), lounge).await.unwrap();
    let history = state.chat.history(&user(9), lounge, None).await.unwrap();
    assert_eq!(history.len(), 1);

    // demo10 joins the club with its invite code.
    let joined = state
        .chat
        .join_with_code(&user(10), IpAddr::from([127, 0, 0, 1]), "CHATRM27")
        .await
        .unwrap();
    assert_eq!(joined.room, club);
}

/// `092_chat_demo_acceptance_messages.sql` and `093_chat_demo_acceptance_rooms.sql`: chat01..chat12
/// are accounts of the chat acceptance
/// scenarios alone, since other scenarios rename, log out or delete demo accounts. Each logs in
/// with the demo password and has no ratings, so the taste groups above stay as they are.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_chat_acceptance_accounts_log_in_and_have_no_ratings(db: PgPool) {
    load_seed(&db).await;
    let state = AppState::new(
        db.clone(),
        testing::test_config(),
        Arc::new(MemoryMailer::default()),
    );
    let ratings = ratings(&db).await;
    for n in 1..=12 {
        let tokens = state
            .identity
            .login(LoginInput {
                email: format!("chat{n:02}@solaris.test"),
                password: "solaris-demo-2026".to_owned(),
                user_agent: None,
                // One address each: twelve logins from one address hit the login limit.
                ip: IpAddr::from([127, 0, 0, n as u8]),
            })
            .await
            .unwrap_or_else(|e| panic!("chat{n:02}'s login: {e:?}"));
        assert_eq!(UserId(tokens.user.id), chat(n));
        assert!(!ratings.contains_key(&chat(n)), "chat{n:02} has ratings");
    }
}

/// `092_chat_demo_acceptance_messages.sql`: the spoiler and private message scenarios
/// (`tests/acceptance`, features/chat/messages.feature).
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_demo_has_the_spoiler_and_the_matches_of_the_chat_acceptance_tests(db: PgPool) {
    load_seed(&db).await;
    let state = AppState::new(
        db.clone(),
        testing::test_config(),
        Arc::new(MemoryMailer::default()),
    );
    let user = |n: usize| Actor {
        id: chat(n),
        role: Role::User,
        session: SessionId(Uuid::now_v7()),
    };
    let screening =
        kernel::RoomId(Uuid::parse_str("01900000-0000-7000-8000-00000000d003").unwrap());

    // chat01 and chat02 read deniz's spoiler about Inception, the room's only message.
    for reader in [1, 2] {
        let history = state
            .chat
            .history(&user(reader), screening, None)
            .await
            .unwrap();
        assert_eq!(history.len(), 1, "chat0{reader}");
        assert_eq!(history[0].author, Some(named("deniz")));
        let chat::ItemContent::Text { spoiler, .. } = &history[0].content else {
            panic!("a text message: {:?}", history[0].content);
        };
        assert_eq!(spoiler.as_ref().and_then(|s| s.film), Some(FilmId(27205)));
    }

    // chat03 and chat05 open a new conversation with their match.
    for (from, to) in [(3, 4), (5, 6)] {
        let opened = state
            .chat
            .open_conversation(&user(from), chat(to))
            .await
            .unwrap();
        assert!(
            opened.created,
            "chat0{from} and chat0{to} had no conversation"
        );
    }
}

/// `092_chat_demo_acceptance_messages.sql`: the spoiler mark scenarios (FR-11.17). chat07
/// moderates Acceptance Spoiler Room and can mark deniz's first message; chat08 reads the second,
/// which chat07 marked already, veiled.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_demo_has_a_room_with_a_spoiler_mark_for_the_chat_acceptance_tests(db: PgPool) {
    load_seed(&db).await;
    let state = AppState::new(
        db.clone(),
        testing::test_config(),
        Arc::new(MemoryMailer::default()),
    );
    let user = |n: usize| Actor {
        id: chat(n),
        role: Role::User,
        session: SessionId(Uuid::now_v7()),
    };
    let room = kernel::RoomId(Uuid::parse_str("01900000-0000-7000-8000-00000000d004").unwrap());

    let moderator = state.chat.ensure_member(chat(7), room).await.unwrap();
    assert_eq!(moderator.role, chat::RoomRole::Moderator);

    let history = state.chat.history(&user(8), room, None).await.unwrap();
    let marks: Vec<(String, bool)> = history
        .iter()
        .map(|item| match &item.content {
            chat::ItemContent::Text { body, marked, .. } => (body.clone(), *marked),
            other => panic!("a text message: {other:?}"),
        })
        .collect();
    assert_eq!(
        marks,
        vec![
            ("Rosebud is the sled he had as a boy.".to_owned(), true),
            ("Bruce Willis was a ghost the whole time.".to_owned(), false),
        ]
    );
    assert!(
        history
            .iter()
            .all(|item| item.author == Some(named("deniz")))
    );
}

/// `093_chat_demo_acceptance_rooms.sql`: chat09 and chat10 see Acceptance Unread Room with deniz's
/// three messages unread until they open it (FR-11.14), and chat12 joins Acceptance Club with its
/// invite code (FR-11.3).
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_demo_has_unread_messages_and_a_club_for_the_app_room_scenarios(db: PgPool) {
    load_seed(&db).await;
    let state = AppState::new(
        db.clone(),
        testing::test_config(),
        Arc::new(MemoryMailer::default()),
    );
    let user = |n: usize| Actor {
        id: chat(n),
        role: Role::User,
        session: SessionId(Uuid::now_v7()),
    };
    let unread_room =
        kernel::RoomId(Uuid::parse_str("01900000-0000-7000-8000-00000000d005").unwrap());
    let club = kernel::RoomId(Uuid::parse_str("01900000-0000-7000-8000-00000000d002").unwrap());

    for reader in [9, 10] {
        let rooms = state.chat.my_rooms(&user(reader)).await.unwrap();
        let room = rooms
            .iter()
            .find(|room| room.id == unread_room)
            .unwrap_or_else(|| panic!("chat{reader:02} is in Acceptance Unread Room"));
        assert_eq!(room.unread, 3, "chat{reader:02}");
    }

    let joined = state
        .chat
        .join_with_code(&user(12), IpAddr::from([127, 0, 0, 1]), "CHATRM27")
        .await
        .unwrap();
    assert_eq!(joined.room, club);
}

/// `090_chat_demo_rooms.sql` and `095_screenings_demo_nights.sql`: the room of the Movie Night
/// and Film Event acceptance scenarios (`tests/acceptance`, features/screenings). demo04 owns it
/// and demo05 is a member; its night is decided (Inception) and starts weeks after the seed is
/// loaded, so the countdown and where to watch it show (FR-13.8, FR-13.9).
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_demo_has_a_room_with_a_decided_movie_night(db: PgPool) {
    load_seed(&db).await;
    let state = AppState::new(
        db.clone(),
        testing::test_config(),
        Arc::new(MemoryMailer::default()),
    );
    let room = RoomId(Uuid::parse_str("01900000-0000-7000-8000-00000000c001").expect("valid id"));
    let night_id =
        MovieNightId(Uuid::parse_str("01900000-0000-7000-8000-00000000c101").expect("valid id"));

    let owner = state
        .chat
        .ensure_member(demo(4), room)
        .await
        .expect("demo04 is in the room");
    assert_eq!(owner.role, chat::RoomRole::Owner);
    let member = state
        .chat
        .ensure_member(demo(5), room)
        .await
        .expect("demo05 is in the room");
    assert_eq!(member.role, chat::RoomRole::Member);

    let demo05 = Actor {
        id: demo(5),
        role: Role::User,
        session: SessionId(Uuid::now_v7()),
    };
    let night = state
        .screenings
        .movie_night(&demo05, night_id)
        .await
        .expect("demo05 sees the night");
    assert_eq!(night.room, room);
    assert_eq!(night.state, screenings::NightState::Scheduled);
    assert_eq!(night.winner.map(|film| film.id), Some(FilmId(27205)));
    assert!(
        night.starts_at > time::OffsetDateTime::now_utc() + time::Duration::days(7),
        "the night starts weeks after the seed: {}",
        night.starts_at
    );
    assert!(night.me.participant, "demo05 takes part");

    // #212 review: the result shows where to watch the winner, so Inception has a platform in
    // Turkey without asking TMDB.
    let page = state
        .catalog
        .film_page(FilmId(27205), Some("TR"), &catalog::FetchClient::default())
        .await
        .expect("Inception's page");
    let platforms = page
        .details
        .expect("Inception's details are seeded")
        .platforms;
    assert!(!platforms.is_empty(), "Inception has a platform in Turkey");

    // The night's card is in the room's timeline (FR-11.15).
    let timeline = state
        .chat
        .history(&demo05, room, None)
        .await
        .expect("demo05 reads the room");
    assert!(
        timeline.iter().any(|item| matches!(
            &item.content,
            chat::ItemContent::Card { card: chat::RoomCard::MovieNight(id) } if *id == night_id
        )),
        "the night's card is in the timeline"
    );

    // A voting night demo05 has not joined and an event demo05 is not going to, so the join and
    // going scenarios do not depend on the create scenarios (#212 review).
    let voting = state
        .screenings
        .movie_night(&demo05, MovieNightId(seed_id("c102")))
        .await
        .expect("demo05 sees the voting night");
    assert_eq!(voting.state, screenings::NightState::Voting);
    assert!(!voting.me.participant, "demo05 has not joined");
    assert!(
        !voting.candidates.is_empty(),
        "it has a candidate to vote on"
    );
    let event = state
        .screenings
        .film_event(&demo05, FilmEventId(seed_id("c301")))
        .await
        .expect("demo05 sees the event");
    assert!(!event.me.going, "demo05 is not going yet");
    assert!(event.starts_at > time::OffsetDateTime::now_utc() + time::Duration::days(7));
}

/// `096_notification_demo_acceptance.sql`: the notification acceptance scenarios
/// (`tests/acceptance`, features/notification). firat (web) and baran (app) each moderate one of
/// the chat acceptance rooms and have two unread notices, the newest opening that room.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_demo_has_the_notifications_of_the_acceptance_tests(db: PgPool) {
    load_seed(&db).await;
    let state = AppState::new(
        db.clone(),
        testing::test_config(),
        Arc::new(MemoryMailer::default()),
    );
    for (username, room) in [("firat", "d001"), ("baran", "d002")] {
        let actor = Actor {
            id: named(username),
            role: Role::User,
            session: SessionId(Uuid::now_v7()),
        };
        let page = state.notification.list(&actor, 1).await.unwrap();
        assert_eq!(page.unread, 2, "{username}");
        let kinds: Vec<&str> = page.items.iter().map(|item| item.kind.as_str()).collect();
        assert_eq!(kinds, ["room_moderator", "content_removed"], "{username}");
        assert_eq!(page.items[0].target_id, seed_id(room), "{username}");
        assert!(page.items.iter().all(|item| !item.read), "{username}");

        // The notice is true: they moderate that room.
        let role: String =
            sqlx::query_scalar("SELECT role FROM chat.members WHERE room_id = $1 AND user_id = $2")
                .bind(seed_id(room))
                .bind(named(username).0)
                .fetch_one(&db)
                .await
                .unwrap();
        assert_eq!(role, "moderator", "{username}");
    }
}

/// A hand-written seed id (`01900000-0000-7000-8000-00000000<suffix>`).
fn seed_id(suffix: &str) -> Uuid {
    Uuid::parse_str(&format!("01900000-0000-7000-8000-00000000{suffix}")).expect("valid id")
}
