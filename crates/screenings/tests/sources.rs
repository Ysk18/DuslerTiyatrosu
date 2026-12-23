//! How moderation reads and removes Movie Nights and Film Events (screenings design M2;
//! moderation contract K5; FR-15.6). Room members and staff may read one; removing it cancels
//! it and hides it from everyone but staff.

mod common;

use std::sync::Arc;

use chat::RoomAccess;
use common::*;
use kernel::{Actor, Role};
use moderation::{
    ContentKind, ContentRef, ContentSource, ModerationService, NewReport, ReportReason,
};
use screenings::{FilmEventSource, MovieNightSource, NewFilmEvent, NewMovieNight, NightState};
use sqlx::PgPool;
use time::Duration;

struct Room {
    world: World,
    ada: Actor,
    bob: Actor,
    staff: Actor,
    eve: Actor,
    room: kernel::RoomId,
}

impl Room {
    async fn new(db: PgPool) -> Self {
        let world = World::new(db).await;
        let ada = world.user("ada").await;
        let bob = world.user("bob").await;
        let eve = world.user("eve").await;
        let staff = world.user("molly").await;
        identity::testing::set_role(&world.db, staff.id, Role::Moderator).await;
        let staff = Actor {
            role: Role::Moderator,
            ..staff
        };
        let room = world.room(&ada, &[&bob]).await;
        Self {
            world,
            ada,
            bob,
            staff,
            eve,
            room,
        }
    }

    fn nights(&self) -> MovieNightSource {
        MovieNightSource::new(self.world.db.clone(), RoomAccess::new(&self.world.chat))
    }

    fn events(&self) -> FilmEventSource {
        FilmEventSource::new(self.world.db.clone(), RoomAccess::new(&self.world.chat))
    }

    async fn night(&self, title: Option<&str>) -> kernel::MovieNightId {
        self.world
            .screenings
            .create_night(
                &self.bob,
                NewMovieNight {
                    room: self.room,
                    title: title.map(str::to_owned),
                    starts_at: NOW + Duration::days(2),
                    voting_deadline: NOW + Duration::days(1),
                },
            )
            .await
            .unwrap()
            .id
    }

    async fn event(&self) -> kernel::FilmEventId {
        self.world
            .screenings
            .create_event(
                &self.bob,
                NewFilmEvent {
                    room: self.room,
                    film: MATRIX,
                    starts_at: NOW + Duration::days(3),
                    venue_name: "Atlas 1948".into(),
                    venue_address: "İstiklal Cd. 131".into(),
                    festival_url: Some("https://film.iksv.org/en".into()),
                    ticket_url: None,
                    note: Some("Meet at the entrance.".into()),
                },
            )
            .await
            .unwrap()
            .id
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn members_and_staff_read_a_night_and_outsiders_do_not(db: PgPool) {
    let r = Room::new(db).await;
    let id = r.night(Some("Friday sci-fi")).await;
    let source = r.nights();

    for viewer in [&r.ada, &r.staff] {
        let snapshot = source.snapshot(viewer, id.0).await.unwrap();
        assert_eq!(snapshot.author, r.bob.id);
        assert_eq!(snapshot.text, "Friday sci-fi");
    }
    assert_not_found(source.snapshot(&r.eve, id.0).await);
    assert_not_found(source.snapshot(&r.ada, uuid::Uuid::now_v7()).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_events_texts_and_links_are_what_moderation_reads(db: PgPool) {
    let r = Room::new(db).await;
    let id = r.event().await;

    let snapshot = r.events().snapshot(&r.ada, id.0).await.unwrap();

    assert_eq!(snapshot.author, r.bob.id);
    assert_eq!(
        snapshot.text,
        "Atlas 1948\nİstiklal Cd. 131\nMeet at the entrance.\nhttps://film.iksv.org/en"
    );
    assert_not_found(r.events().snapshot(&r.eve, id.0).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removed_night_is_cancelled_and_hidden(db: PgPool) {
    let r = Room::new(db).await;
    let id = r.night(Some("Spam spam")).await;
    let source = r.nights();

    source.remove(id.0).await.unwrap();
    source.remove(id.0).await.unwrap();
    source.remove(uuid::Uuid::now_v7()).await.unwrap();

    let screenings = &r.world.screenings;
    assert_not_found(screenings.movie_night(&r.ada, id).await);
    assert!(
        screenings
            .room_nights(&r.ada, r.room, 1)
            .await
            .unwrap()
            .items
            .is_empty()
    );
    assert_not_found(source.snapshot(&r.staff, id.0).await);
    let (state, reason): (String, Option<String>) =
        sqlx::query_as("SELECT state, cancel_reason FROM screenings.movie_nights WHERE id = $1")
            .bind(id.0)
            .fetch_one(&r.world.db)
            .await
            .unwrap();
    assert_eq!(state, NightState::Cancelled.as_str());
    assert_eq!(reason.as_deref(), Some("moderation"));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn removing_a_night_or_an_event_tells_the_open_room(db: PgPool) {
    // Design J3: the members who have the room open reload it, with the id only. Removing
    // twice or something unknown tells nobody.
    let r = Room::new(db).await;
    let night = r.night(Some("Spam spam")).await;
    let event = r.event().await;
    let mut phone = r.world.watch(&r.ada, r.room);

    r.nights().remove(night.0).await.unwrap();
    r.events().remove(event.0).await.unwrap();
    r.nights().remove(night.0).await.unwrap();
    r.events().remove(event.0).await.unwrap();
    r.nights().remove(uuid::Uuid::now_v7()).await.unwrap();

    assert_eq!(
        frames(&mut phone),
        vec![
            (
                "screenings.night_updated".to_owned(),
                serde_json::json!({ "id": night.0 })
            ),
            (
                "screenings.event_updated".to_owned(),
                serde_json::json!({ "id": event.0 })
            ),
        ]
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removed_live_night_is_hidden_and_stays_live(db: PgPool) {
    // D2: a live night is never cancelled; moderation only hides it.
    let r = Room::new(db).await;
    let id = r.night(None).await;
    let screenings = &r.world.screenings;
    screenings.add_candidate(&r.bob, id, MATRIX).await.unwrap();
    screenings.vote(&r.bob, id, MATRIX, true).await.unwrap();
    screenings
        .run_due(NOW + Duration::days(2) + Duration::minutes(1))
        .await
        .unwrap();

    r.nights().remove(id.0).await.unwrap();

    let state: String =
        sqlx::query_scalar("SELECT state FROM screenings.movie_nights WHERE id = $1")
            .bind(id.0)
            .fetch_one(&r.world.db)
            .await
            .unwrap();
    assert_eq!(state, "live");
    assert_not_found(screenings.movie_night(&r.bob, id).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removed_event_is_cancelled_and_hidden(db: PgPool) {
    let r = Room::new(db).await;
    let id = r.event().await;

    r.events().remove(id.0).await.unwrap();
    r.events().remove(id.0).await.unwrap();

    let screenings = &r.world.screenings;
    assert_not_found(screenings.film_event(&r.ada, id).await);
    assert!(
        screenings
            .room_events(&r.ada, r.room, 1)
            .await
            .unwrap()
            .items
            .is_empty()
    );
    let reason: Option<String> =
        sqlx::query_scalar("SELECT cancel_reason FROM screenings.film_events WHERE id = $1")
            .bind(id.0)
            .fetch_one(&r.world.db)
            .await
            .unwrap();
    assert_eq!(reason.as_deref(), Some("moderation"));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_member_reports_a_night_through_moderation_and_an_outsider_cannot(db: PgPool) {
    let r = Room::new(db).await;
    let id = r.night(Some("Friday sci-fi")).await;
    let moderation = ModerationService::new(r.world.db.clone(), r.world.identity.clone());
    moderation.set_source(ContentKind::MovieNight, Arc::new(r.nights()));
    let report = || NewReport {
        target: ContentRef {
            kind: ContentKind::MovieNight,
            id: id.0,
        },
        reason: ReportReason::Spam,
        comment: None,
    };

    moderation.report(&r.ada, report()).await.unwrap();
    assert_not_found(moderation.report(&r.eve, report()).await);
}

// BG-SCR-06: the creator's cancel note is part of what moderation reads (SEC-SCR-10).

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_snapshot_holds_the_creators_cancel_note(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let night = r.night(Some("Friday sci-fi")).await;
    let event = r.event().await;
    screenings
        .cancel_night(&r.bob, night, Some("Half of us are sick"))
        .await
        .unwrap();
    screenings
        .cancel_event(&r.bob, event, Some("No print"))
        .await
        .unwrap();

    let snapshot = r.nights().snapshot(&r.staff, night.0).await.unwrap();
    assert_eq!(snapshot.author, r.bob.id);
    assert_eq!(snapshot.text, "Friday sci-fi\nHalf of us are sick");
    let snapshot = r.events().snapshot(&r.staff, event.0).await.unwrap();
    assert_eq!(snapshot.author, r.bob.id);
    assert!(snapshot.text.ends_with("\nNo print"), "{}", snapshot.text);
}

/// SR-02 (#422 review): a Movie Night of a private conversation copies nothing into the staff
/// queue: neither a flagged title nor a flagged cancel note, and the blocked-domain scan leaves
/// such a night alone (its link may be indexed from before). In a room both are queued.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_private_conversations_night_is_never_copied_into_the_queue(db: PgPool) {
    let r = Room::new(db).await;
    let moderation = &r.world.moderation;
    moderation.set_filter(moderation::Filter::new(
        [("rubbish", moderation::WordAction::Flag)],
        ["spam.example"],
    ));
    moderation.set_source(ContentKind::MovieNight, Arc::new(r.nights()));
    let conversation = chat::testing::conversation(&r.world.chat, r.ada.id, r.eve.id).await;
    let screenings = &r.world.screenings;
    let new_night = |room| NewMovieNight {
        room,
        title: Some("rubbish night".into()),
        starts_at: NOW + Duration::days(2),
        voting_deadline: NOW + Duration::days(1),
    };
    let private = screenings
        .create_night(&r.ada, new_night(conversation))
        .await
        .unwrap();
    screenings
        .cancel_night(
            &r.ada,
            private.id,
            Some("rubbish, see https://maps.example"),
        )
        .await
        .unwrap();
    let queued = |db: &sqlx::PgPool| {
        let db = db.clone();
        async move {
            let n: i64 = sqlx::query_scalar("SELECT count(*) FROM moderation.queue_items")
                .fetch_one(&db)
                .await
                .unwrap();
            n
        }
    };
    assert_eq!(
        queued(&r.world.db).await,
        0,
        "nothing of the conversation's night"
    );
    // The same title in a room is queued.
    screenings
        .create_night(&r.bob, new_night(r.room))
        .await
        .unwrap();
    assert_eq!(queued(&r.world.db).await, 1);

    // A link of the night indexed before this rule: the scan forgets it and queues nothing.
    // (Blocking a domain reloads the stored lists, so the flag word above is gone from here on.)
    sqlx::query(
        "INSERT INTO moderation.linked_content (target_kind, target_id, author_id, hosts)
         VALUES ('movie_night', $1, $2, ARRAY['spam.example'])",
    )
    .bind(private.id.0)
    .bind(r.ada.id.0)
    .execute(&r.world.db)
    .await
    .unwrap();
    moderation
        .block_domain(
            &r.staff,
            moderation::NewBlockedDomain {
                domain: "spam.example".into(),
            },
        )
        .await
        .unwrap();
    assert_eq!(moderation.scan_linked_content().await.unwrap(), 0);
    let indexed: i64 = sqlx::query_scalar("SELECT count(*) FROM moderation.linked_content")
        .fetch_one(&r.world.db)
        .await
        .unwrap();
    assert_eq!(indexed, 0);
    assert_eq!(queued(&r.world.db).await, 1, "the room's night only");
}

/// SR-19 (#272): an Admin's restore shows a removed night and event again; the removal's
/// cancellation stays.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_restored_night_and_event_are_shown_again_still_cancelled(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night(Some("Friday sci-fi")).await;
    let event = r.event().await;
    r.nights().remove(night.0).await.unwrap();
    r.events().remove(event.0).await.unwrap();

    r.nights().restore(night.0).await.unwrap();
    r.events().restore(event.0).await.unwrap();
    r.nights().restore(night.0).await.unwrap();

    let screenings = &r.world.screenings;
    let seen = screenings.movie_night(&r.ada, night).await.unwrap();
    assert_eq!(seen.state, NightState::Cancelled);
    let seen = screenings.film_event(&r.ada, event).await.unwrap();
    assert!(seen.cancelled.is_some());
}
