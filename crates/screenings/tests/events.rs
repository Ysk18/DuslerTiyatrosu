//! Film Event use cases (screenings design section 8 and A1–A2; FR-14.1–FR-14.4, FR-14.6,
//! FR-14.7). Each test gets a fresh database with every migration applied.

mod common;

use chat::{RoomKind, RoomRole, testing as rooms};
use common::*;
use kernel::{Actor, RoomId};
use screenings::{
    EventCancelReason, FilmEvent, FilmEventChange, MAX_PAGE, NewFilmEvent, ROOM_LIST_PAGE,
    ScreeningUser,
};
use sqlx::PgPool;
use time::Duration;

fn new_event(room: RoomId) -> NewFilmEvent {
    NewFilmEvent {
        room,
        film: MATRIX,
        starts_at: NOW + Duration::days(3),
        venue_name: "  Atlas 1948  ".into(),
        venue_address: "İstiklal Cd. 131, Beyoğlu".into(),
        festival_url: Some("https://film.iksv.org/en".into()),
        ticket_url: Some("https://www.biletix.com/etkinlik/atlas".into()),
        note: Some("Meet at the entrance at 19:30.".into()),
    }
}

fn change_of(event: &NewFilmEvent) -> FilmEventChange {
    FilmEventChange {
        starts_at: event.starts_at,
        venue_name: event.venue_name.clone(),
        venue_address: event.venue_address.clone(),
        festival_url: event.festival_url.clone(),
        ticket_url: event.ticket_url.clone(),
        note: event.note.clone(),
    }
}

/// Ada's private room with Bob and Cem, and an event Ada created in it.
struct Room {
    world: World,
    ada: Actor,
    bob: Actor,
    cem: Actor,
    room: RoomId,
}

impl Room {
    async fn new(db: PgPool) -> Self {
        let world = World::new(db).await;
        let ada = world.user("ada").await;
        let bob = world.user("bob").await;
        let cem = world.user("cem").await;
        let room = world.room(&ada, &[&bob, &cem]).await;
        Self {
            world,
            ada,
            bob,
            cem,
            room,
        }
    }
}

// E1: create (FR-14.1, FR-14.2)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_member_creates_an_event_with_its_card_and_is_the_first_one_going(db: PgPool) {
    let r = Room::new(db).await;

    let event = r
        .world
        .screenings
        .create_event(&r.bob, new_event(r.room))
        .await
        .unwrap();

    assert_eq!(event.room, r.room);
    assert_eq!(event.film.id, MATRIX);
    assert_eq!(event.created_by.as_ref().map(|u| u.id), Some(r.bob.id));
    assert_eq!(event.created_by_name, "bob");
    assert_eq!(event.venue_name, "Atlas 1948", "trimmed");
    assert_eq!(event.starts_at, NOW + Duration::days(3));
    assert_eq!(ids(&event.going), vec![r.bob.id]);
    assert_eq!(event.going_count, 1);
    assert!(event.me.going && !event.me.has_ticket);
    assert_eq!(event.cancelled, None);
    assert!(!event.changed);

    let cards: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM chat.messages WHERE card_kind = 'film_event' AND card_id = $1",
    )
    .bind(event.id.0)
    .fetch_one(&r.world.db)
    .await
    .unwrap();
    assert_eq!(cards, 1, "the card is in the room timeline (FR-11.15)");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_card_shows_the_films_title_year_and_poster(db: PgPool) {
    let r = Room::new(db).await;
    describe_film(&r.world.db, MATRIX, "1999-03-31", "/matrix.jpg").await;

    let event = r
        .world
        .screenings
        .create_event(&r.bob, new_event(r.room))
        .await
        .unwrap();
    let listed = r
        .world
        .screenings
        .room_events(&r.cem, r.room, 1)
        .await
        .unwrap()
        .items;

    for film in [&event.film, &listed[0].film] {
        assert_eq!(film.id, MATRIX);
        assert_eq!(film.title, "The Matrix");
        assert_eq!(film.release_year, Some(1999));
        assert_eq!(film.poster_path.as_deref(), Some("/matrix.jpg"));
        assert_eq!(film.runtime_minutes, None, "no stored details");
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn people_going_show_their_username_and_blue_tick(db: PgPool) {
    let r = Room::new(db).await;
    r.world.verify(&r.ada).await;
    let screenings = &r.world.screenings;
    let event = screenings
        .create_event(&r.bob, new_event(r.room))
        .await
        .unwrap();
    screenings.join_event(&r.ada, event.id).await.unwrap();

    let seen = screenings.film_event(&r.cem, event.id).await.unwrap();

    assert_eq!(
        seen.going,
        vec![
            ScreeningUser {
                id: r.bob.id,
                username: "bob".into(),
                verified: false,
                photo_version: None,
            },
            ScreeningUser {
                id: r.ada.id,
                username: "ada".into(),
                verified: true,
                photo_version: None,
            },
        ]
    );
    assert_eq!(seen.created_by.map(|u| u.username), Some("bob".into()));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_date_in_the_past_or_beyond_a_year_is_refused(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;

    for starts_at in [
        NOW - Duration::minutes(1),
        NOW + Duration::days(365) + Duration::minutes(1),
    ] {
        let input = NewFilmEvent {
            starts_at,
            ..new_event(r.room)
        };
        validation(screenings.create_event(&r.ada, input).await);
    }
    let input = NewFilmEvent {
        starts_at: NOW + Duration::days(365),
        ..new_event(r.room)
    };
    screenings.create_event(&r.ada, input).await.unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_missing_venue_an_http_link_and_a_bad_note_are_refused(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;

    let inputs = [
        NewFilmEvent {
            venue_name: "   ".into(),
            ..new_event(r.room)
        },
        NewFilmEvent {
            venue_address: String::new(),
            ..new_event(r.room)
        },
        NewFilmEvent {
            ticket_url: Some("http://tickets.example.com".into()),
            ..new_event(r.room)
        },
        NewFilmEvent {
            festival_url: Some("not a link".into()),
            ..new_event(r.room)
        },
        NewFilmEvent {
            note: Some("cheap tickets at http://spam.example.com".into()),
            ..new_event(r.room)
        },
        NewFilmEvent {
            note: Some("a".repeat(501)),
            ..new_event(r.room)
        },
    ];
    for input in inputs {
        validation(screenings.create_event(&r.ada, input).await);
    }
    let none: i64 = sqlx::query_scalar("SELECT count(*) FROM screenings.film_events")
        .fetch_one(&r.world.db)
        .await
        .unwrap();
    assert_eq!(none, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_outside_the_catalogue_is_refused(db: PgPool) {
    let r = Room::new(db).await;
    let input = NewFilmEvent {
        film: kernel::FilmId(999_999_999),
        ..new_event(r.room)
    };

    validation(r.world.screenings.create_event(&r.ada, input).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_event_cannot_be_created_in_a_private_conversation(db: PgPool) {
    let r = Room::new(db).await;
    let conversation = rooms::conversation(&r.world.chat, r.ada.id, r.bob.id).await;

    let message = validation(
        r.world
            .screenings
            .create_event(&r.ada, new_event(conversation))
            .await,
    );
    assert!(message.contains("private conversation"), "{message}");
}

// A1: visibility (FR-14.7, FR-02.5)

#[sqlx::test(migrations = "../../db/migrations")]
async fn for_a_non_member_the_room_and_its_events_do_not_exist(db: PgPool) {
    let r = Room::new(db).await;
    let eve = r.world.user("eve").await;
    let screenings = &r.world.screenings;
    let event = screenings
        .create_event(&r.ada, new_event(r.room))
        .await
        .unwrap();

    assert_not_found(screenings.create_event(&eve, new_event(r.room)).await);
    assert_not_found(screenings.film_event(&eve, event.id).await);
    assert_not_found(screenings.room_events(&eve, r.room, 1).await);
    assert_not_found(screenings.join_event(&eve, event.id).await);
    assert_not_found(screenings.cancel_event(&eve, event.id, None).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_member_who_left_and_a_closed_room_lose_the_events(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let event = screenings
        .create_event(&r.ada, new_event(r.room))
        .await
        .unwrap();

    rooms::remove(&r.world.chat, r.room, r.bob.id).await;
    assert_not_found(screenings.film_event(&r.bob, event.id).await);

    rooms::close(&r.world.chat, r.room).await;
    assert_not_found(screenings.film_event(&r.ada, event.id).await);
    assert_not_found(screenings.room_events(&r.ada, r.room, 1).await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_room_lists_its_events_latest_date_first(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let later = screenings
        .create_event(
            &r.ada,
            NewFilmEvent {
                starts_at: NOW + Duration::days(10),
                ..new_event(r.room)
            },
        )
        .await
        .unwrap();
    let sooner = screenings
        .create_event(&r.bob, new_event(r.room))
        .await
        .unwrap();
    let elsewhere = r.world.room(&r.cem, &[]).await;
    screenings
        .create_event(&r.cem, new_event(elsewhere))
        .await
        .unwrap();

    let ids: Vec<_> = screenings
        .room_events(&r.cem, r.room, 1)
        .await
        .unwrap()
        .items
        .into_iter()
        .map(|event| event.id)
        .collect();
    assert_eq!(ids, vec![later.id, sooner.id]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_room_lists_its_events_twenty_a_page(db: PgPool) {
    let r = Room::new(db.clone()).await;
    let screenings = &r.world.screenings;
    let mut latest_first = Vec::new();
    let creators = [&r.ada, &r.bob, &r.cem];
    for day in 0..=ROOM_LIST_PAGE as i64 {
        // A room holds 10 upcoming events and a user creates 10 an hour (SR-25): the earlier
        // ones move into the past, in order, and three members take turns.
        if day % 10 == 0 {
            sqlx::query(
                "UPDATE screenings.film_events SET starts_at = starts_at - interval '100 days'
                  WHERE room_id = $1",
            )
            .bind(r.room.0)
            .execute(&db)
            .await
            .unwrap();
        }
        let event = NewFilmEvent {
            starts_at: NOW + Duration::days(2 + day),
            ..new_event(r.room)
        };
        let creator = creators[day as usize % 3];
        latest_first.insert(0, screenings.create_event(creator, event).await.unwrap().id);
    }

    let first = screenings.room_events(&r.cem, r.room, 1).await.unwrap();
    let second = screenings.room_events(&r.cem, r.room, 2).await.unwrap();

    let ids = |events: &[FilmEvent]| events.iter().map(|e| e.id).collect::<Vec<_>>();
    assert_eq!((first.page, first.has_more), (1, true));
    assert_eq!(ids(&first.items), latest_first[..ROOM_LIST_PAGE]);
    assert_eq!((second.page, second.has_more), (2, false));
    assert_eq!(ids(&second.items), latest_first[ROOM_LIST_PAGE..]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_event_page_outside_one_to_a_thousand_is_refused(db: PgPool) {
    let r = Room::new(db).await;

    for page in [0, MAX_PAGE + 1] {
        validation(r.world.screenings.room_events(&r.cem, r.room, page).await);
    }
}

// E2: going (FR-14.3)

#[sqlx::test(migrations = "../../db/migrations")]
async fn members_join_and_leave_until_the_start_and_repeating_changes_nothing(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let event = screenings
        .create_event(&r.ada, new_event(r.room))
        .await
        .unwrap();

    screenings.join_event(&r.bob, event.id).await.unwrap();
    screenings.join_event(&r.bob, event.id).await.unwrap();
    let seen = screenings.film_event(&r.bob, event.id).await.unwrap();
    assert_eq!(ids(&seen.going), vec![r.ada.id, r.bob.id]);
    assert_eq!(seen.going_count, 2);
    assert!(seen.me.going);

    screenings.leave_event(&r.bob, event.id).await.unwrap();
    screenings.leave_event(&r.bob, event.id).await.unwrap();
    let seen = screenings.film_event(&r.bob, event.id).await.unwrap();
    assert_eq!(ids(&seen.going), vec![r.ada.id]);
    assert!(!seen.me.going);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn joining_or_leaving_after_the_start_is_refused(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let event = screenings
        .create_event(&r.ada, new_event(r.room))
        .await
        .unwrap();
    screenings.join_event(&r.bob, event.id).await.unwrap();

    r.world.advance(Duration::days(3));

    assert_conflict(screenings.join_event(&r.cem, event.id).await);
    assert_conflict(screenings.leave_event(&r.bob, event.id).await);
}

// E3: ticket (FR-14.4)

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_someone_going_can_mark_a_ticket_and_leaving_drops_it(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let event = screenings
        .create_event(&r.ada, new_event(r.room))
        .await
        .unwrap();

    assert_forbidden(screenings.set_ticket(&r.bob, event.id, true).await);

    screenings.join_event(&r.bob, event.id).await.unwrap();
    screenings.set_ticket(&r.bob, event.id, true).await.unwrap();
    assert!(
        screenings
            .film_event(&r.bob, event.id)
            .await
            .unwrap()
            .me
            .has_ticket
    );

    screenings.leave_event(&r.bob, event.id).await.unwrap();
    screenings.join_event(&r.bob, event.id).await.unwrap();
    assert!(
        !screenings
            .film_event(&r.bob, event.id)
            .await
            .unwrap()
            .me
            .has_ticket
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn ticket_cards_are_mine_ordered_by_date_and_gone_36_hours_after_the_start(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let later = screenings
        .create_event(
            &r.ada,
            NewFilmEvent {
                starts_at: NOW + Duration::days(5),
                ..new_event(r.room)
            },
        )
        .await
        .unwrap();
    let sooner = screenings
        .create_event(&r.ada, new_event(r.room))
        .await
        .unwrap();
    let without_ticket = screenings
        .create_event(&r.ada, new_event(r.room))
        .await
        .unwrap();
    for event in [&later, &sooner] {
        screenings.set_ticket(&r.ada, event.id, true).await.unwrap();
    }
    screenings
        .join_event(&r.bob, without_ticket.id)
        .await
        .unwrap();

    let ids =
        |cards: Vec<screenings::FilmEvent>| cards.into_iter().map(|c| c.id).collect::<Vec<_>>();
    assert_eq!(
        ids(screenings.tickets(&r.ada).await.unwrap()),
        vec![sooner.id, later.id]
    );
    assert!(
        screenings.tickets(&r.bob).await.unwrap().is_empty(),
        "only mine"
    );

    screenings
        .set_ticket(&r.ada, later.id, false)
        .await
        .unwrap();
    assert_eq!(
        ids(screenings.tickets(&r.ada).await.unwrap()),
        vec![sooner.id]
    );

    r.world.advance(Duration::days(3) + Duration::hours(35));
    assert_eq!(
        ids(screenings.tickets(&r.ada).await.unwrap()),
        vec![sooner.id]
    );
    r.world.advance(Duration::hours(1));
    assert!(screenings.tickets(&r.ada).await.unwrap().is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn ticket_cards_are_the_twenty_soonest(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    // A room holds 10 upcoming events and a user creates 10 an hour (SR-25): three rooms, one
    // creator each, and Ada goes to every event.
    let mut rooms = vec![r.room];
    for _ in 0..2 {
        rooms.push(r.world.room(&r.ada, &[&r.bob, &r.cem]).await);
    }
    let creators = [&r.ada, &r.bob, &r.cem];
    let mut soonest_first = Vec::new();
    for day in 0..21 {
        let event = NewFilmEvent {
            starts_at: NOW + Duration::days(2 + day),
            ..new_event(rooms[day as usize % 3])
        };
        let creator = creators[day as usize % 3];
        let event = screenings.create_event(creator, event).await.unwrap();
        if creator.id != r.ada.id {
            screenings.join_event(&r.ada, event.id).await.unwrap();
        }
        screenings.set_ticket(&r.ada, event.id, true).await.unwrap();
        soonest_first.push(event.id);
    }

    let cards: Vec<_> = screenings
        .tickets(&r.ada)
        .await
        .unwrap()
        .into_iter()
        .map(|card| card.id)
        .collect();
    assert_eq!(cards, soonest_first[..20]);
}

// E4: change and cancel (FR-14.6)

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_creator_and_room_moderators_change_an_event_and_others_may_not(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let input = new_event(r.room);
    let event = screenings
        .create_event(&r.bob, input.clone())
        .await
        .unwrap();
    let moved = FilmEventChange {
        starts_at: NOW + Duration::days(4),
        venue_name: "Kadıköy Sineması".into(),
        festival_url: None,
        ..change_of(&input)
    };

    // Cem is a plain member who did not create the event.
    assert_forbidden(
        screenings
            .change_event(&r.cem, event.id, moved.clone())
            .await,
    );
    assert_forbidden(screenings.cancel_event(&r.cem, event.id, None).await);

    // Bob created it, Ada owns the room, and Cem becomes a room moderator.
    rooms::set_role(&r.world.chat, r.room, r.cem.id, RoomRole::Moderator).await;
    for who in [&r.bob, &r.ada, &r.cem] {
        let changed = screenings
            .change_event(who, event.id, moved.clone())
            .await
            .unwrap();
        assert!(changed.changed);
        assert_eq!(changed.starts_at, NOW + Duration::days(4));
        assert_eq!(changed.venue_name, "Kadıköy Sineması");
        assert_eq!(changed.festival_url, None);
    }
}

/// SR-24 (#277): an event's texts and links are moderated as its creator's (the reports, the
/// removal, a suspension), so only the creator changes them; the room's owner and moderators
/// still move it and cancel it.
#[sqlx::test(migrations = "../../db/migrations")]
async fn only_the_creator_changes_an_events_texts_and_links(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let input = new_event(r.room);
    let event = screenings
        .create_event(&r.bob, input.clone())
        .await
        .unwrap();
    rooms::set_role(&r.world.chat, r.room, r.cem.id, RoomRole::Moderator).await;

    // Ada owns the room and Cem moderates it: they move the event, the texts as they are.
    for (who, days) in [(&r.ada, 4), (&r.cem, 5)] {
        let moved = FilmEventChange {
            starts_at: NOW + Duration::days(days),
            ..change_of(&input)
        };
        let changed = screenings.change_event(who, event.id, moved).await.unwrap();
        assert_eq!(changed.starts_at, NOW + Duration::days(days));
    }
    let rewrites = [
        FilmEventChange {
            note: Some("Bob says: bring cash only.".into()),
            ..change_of(&input)
        },
        FilmEventChange {
            venue_name: "Elsewhere".into(),
            ..change_of(&input)
        },
        FilmEventChange {
            venue_address: "Another street 1".into(),
            ..change_of(&input)
        },
        FilmEventChange {
            ticket_url: Some("https://tickets.example/other".into()),
            ..change_of(&input)
        },
        FilmEventChange {
            festival_url: None,
            ..change_of(&input)
        },
    ];
    for (who, rewrite) in [&r.ada, &r.cem]
        .into_iter()
        .flat_map(|who| rewrites.iter().map(move |rewrite| (who, rewrite)))
    {
        let refused = screenings
            .change_event(who, event.id, rewrite.clone())
            .await;
        assert!(
            matches!(&refused, Err(kernel::AppError::Validation(message)) if message.contains("Only the creator")),
            "{refused:?}"
        );
    }
    let seen = screenings.film_event(&r.cem, event.id).await.unwrap();
    assert_eq!(seen.note.as_deref(), Some("Meet at the entrance at 19:30."));

    let changed = screenings
        .change_event(&r.bob, event.id, rewrites[0].clone())
        .await
        .unwrap();
    assert_eq!(changed.note.as_deref(), Some("Bob says: bring cash only."));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_change_is_checked_like_a_new_event(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let input = new_event(r.room);
    let event = screenings
        .create_event(&r.ada, input.clone())
        .await
        .unwrap();

    for change in [
        FilmEventChange {
            starts_at: NOW - Duration::hours(1),
            ..change_of(&input)
        },
        FilmEventChange {
            ticket_url: Some("http://tickets.example.com".into()),
            ..change_of(&input)
        },
        FilmEventChange {
            venue_address: " ".into(),
            ..change_of(&input)
        },
    ] {
        validation(screenings.change_event(&r.ada, event.id, change).await);
    }
    assert!(
        !screenings
            .film_event(&r.ada, event.id)
            .await
            .unwrap()
            .changed
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_cancelled_event_refuses_joins_changes_and_tickets_and_leaves_the_cards(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let input = new_event(r.room);
    let event = screenings
        .create_event(&r.ada, input.clone())
        .await
        .unwrap();
    screenings.set_ticket(&r.ada, event.id, true).await.unwrap();

    let cancelled = screenings
        .cancel_event(&r.ada, event.id, None)
        .await
        .unwrap();
    assert_eq!(cancelled.cancelled, Some(EventCancelReason::Creator));

    assert_conflict(screenings.cancel_event(&r.ada, event.id, None).await);
    assert_conflict(screenings.join_event(&r.bob, event.id).await);
    assert_conflict(
        screenings
            .change_event(&r.ada, event.id, change_of(&input))
            .await,
    );
    assert!(screenings.tickets(&r.ada).await.unwrap().is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_moderator_cancelling_is_recorded_as_such(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let event = screenings
        .create_event(&r.bob, new_event(r.room))
        .await
        .unwrap();

    let cancelled = screenings
        .cancel_event(&r.ada, event.id, None)
        .await
        .unwrap();
    assert_eq!(cancelled.cancelled, Some(EventCancelReason::RoomModerator));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn nothing_changes_after_the_start(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let input = new_event(r.room);
    let event = screenings
        .create_event(&r.ada, input.clone())
        .await
        .unwrap();

    r.world.advance(Duration::days(3));

    assert_conflict(
        screenings
            .change_event(&r.ada, event.id, change_of(&input))
            .await,
    );
    assert_conflict(screenings.cancel_event(&r.ada, event.id, None).await);
}

// A2: blocks and suspension (FR-14.7, FR-02.6, FR-02.10)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspended_user_is_left_out_of_the_going_list_but_counted(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let event = screenings
        .create_event(&r.ada, new_event(r.room))
        .await
        .unwrap();
    screenings.join_event(&r.bob, event.id).await.unwrap();

    identity::testing::suspend(&r.world.db, r.bob.id).await;

    let seen = screenings.film_event(&r.cem, event.id).await.unwrap();
    assert_eq!(ids(&seen.going), vec![r.ada.id]);
    assert_eq!(seen.going_count, 2);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_blocked_user_is_hidden_from_the_going_list_of_the_user_who_blocked_them(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let event = screenings
        .create_event(&r.ada, new_event(r.room))
        .await
        .unwrap();
    screenings.join_event(&r.bob, event.id).await.unwrap();

    // Cem blocks Bob (FR-02.6).
    identity::testing::block(&r.world.db, r.cem.id, r.bob.id).await;
    let seen = screenings.film_event(&r.cem, event.id).await.unwrap();
    assert_eq!(ids(&seen.going), vec![r.ada.id]);
    assert_eq!(
        seen.going_count, 2,
        "counts stay the same for every viewer (A2)"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_public_room_works_like_a_private_one(db: PgPool) {
    let world = World::new(db).await;
    let ada = world.user("ada").await;
    let room = rooms::room(&world.chat, RoomKind::Public, ada.id, &[]).await;

    world
        .screenings
        .create_event(&ada, new_event(room))
        .await
        .unwrap();
}

/// A1 on Home: a ticket card shows only events of rooms the actor can see now. A private
/// conversation hidden by a block (chat, FR-11.12) sends no room event, so the participation
/// stays; the card must still go. Simulated here by taking the membership away without one.
#[sqlx::test(migrations = "../../db/migrations")]
async fn ticket_cards_skip_rooms_the_actor_can_no_longer_see(db: PgPool) {
    let r = Room::new(db.clone()).await;
    let screenings = &r.world.screenings;
    let event = screenings
        .create_event(&r.ada, new_event(r.room))
        .await
        .unwrap();
    screenings.set_ticket(&r.ada, event.id, true).await.unwrap();
    assert_eq!(screenings.tickets(&r.ada).await.unwrap().len(), 1);

    sqlx::query("DELETE FROM chat.members WHERE room_id = $1 AND user_id = $2")
        .bind(r.room.0)
        .bind(r.ada.id.0)
        .execute(&db)
        .await
        .unwrap();

    assert!(screenings.tickets(&r.ada).await.unwrap().is_empty());
}

// BG-SCR-05: the start before the latest move (UI-082; W-EVENT-02, M-EVENT-02)

#[sqlx::test(migrations = "../../db/migrations")]
async fn moving_an_event_keeps_its_previous_start(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let input = new_event(r.room);
    let event = screenings
        .create_event(&r.bob, input.clone())
        .await
        .unwrap();
    assert_eq!(event.previous_starts_at, None, "never moved");

    let changed = screenings
        .change_event(
            &r.bob,
            event.id,
            FilmEventChange {
                starts_at: NOW + Duration::days(4),
                ..change_of(&input)
            },
        )
        .await
        .unwrap();

    assert_eq!(changed.previous_starts_at, Some(NOW + Duration::days(3)));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn changing_only_the_venue_keeps_no_previous_start(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let input = new_event(r.room);
    let event = screenings
        .create_event(&r.bob, input.clone())
        .await
        .unwrap();
    let venue = FilmEventChange {
        venue_name: "Kadıköy Sineması".into(),
        ..change_of(&input)
    };

    let changed = screenings
        .change_event(&r.bob, event.id, venue.clone())
        .await
        .unwrap();
    assert!(changed.changed);
    assert_eq!(changed.previous_starts_at, None, "the start never moved");

    // Positive control: after a move, a venue-only change keeps that earlier start.
    screenings
        .change_event(
            &r.bob,
            event.id,
            FilmEventChange {
                starts_at: NOW + Duration::days(4),
                ..venue.clone()
            },
        )
        .await
        .unwrap();
    let again = screenings
        .change_event(
            &r.bob,
            event.id,
            FilmEventChange {
                starts_at: NOW + Duration::days(4),
                venue_name: "Atlas 1948".into(),
                ..venue
            },
        )
        .await
        .unwrap();
    assert_eq!(again.previous_starts_at, Some(NOW + Duration::days(3)));
}

// BG-SCR-06: who cancelled, and the creator's note (W-EVENT-02, M-EVENT-03)

const NOTE: &str = "The print did not arrive, sorry!";

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_cancelled_event_names_its_canceller_and_note(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let event = screenings
        .create_event(&r.bob, new_event(r.room))
        .await
        .unwrap();

    let cancelled = screenings
        .cancel_event(&r.bob, event.id, Some(NOTE))
        .await
        .unwrap();

    let seen = screenings.film_event(&r.cem, event.id).await.unwrap();
    for view in [cancelled, seen] {
        assert_eq!(view.cancelled_by.map(|u| u.id), Some(r.bob.id));
        assert_eq!(view.cancelled_by_name.as_deref(), Some("bob"));
        assert_eq!(view.cancel_note.as_deref(), Some(NOTE));
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_room_moderators_event_note_is_refused(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let event = screenings
        .create_event(&r.bob, new_event(r.room))
        .await
        .unwrap();

    let message = validation(screenings.cancel_event(&r.ada, event.id, Some(NOTE)).await);

    assert_eq!(message, "Only the creator can add a note.");
    let seen = screenings.film_event(&r.ada, event.id).await.unwrap();
    assert_eq!(seen.cancelled, None);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_blocked_room_moderator_event_canceller_is_hidden(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let event = screenings
        .create_event(&r.bob, new_event(r.room))
        .await
        .unwrap();
    screenings
        .cancel_event(&r.ada, event.id, None)
        .await
        .unwrap();

    identity::testing::block(&r.world.db, r.cem.id, r.ada.id).await;
    let hidden = screenings.film_event(&r.cem, event.id).await.unwrap();
    assert_eq!(
        (
            hidden.cancelled_by.map(|u| u.id),
            hidden.cancelled_by_name,
            hidden.cancel_note
        ),
        (None, None, None)
    );
    let shown = screenings.film_event(&r.bob, event.id).await.unwrap();
    assert_eq!(shown.cancelled_by.map(|u| u.id), Some(r.ada.id));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_blocked_creators_event_cancel_note_is_hidden_but_named(db: PgPool) {
    let r = Room::new(db).await;
    let screenings = &r.world.screenings;
    let event = screenings
        .create_event(&r.bob, new_event(r.room))
        .await
        .unwrap();
    screenings
        .cancel_event(&r.bob, event.id, Some(NOTE))
        .await
        .unwrap();

    identity::testing::block(&r.world.db, r.cem.id, r.bob.id).await;
    let blocked = screenings.film_event(&r.cem, event.id).await.unwrap();
    assert_eq!(blocked.cancelled_by_name.as_deref(), Some("bob"));
    assert_eq!(blocked.cancel_note, None);
    let shown = screenings.film_event(&r.ada, event.id).await.unwrap();
    assert_eq!(shown.cancel_note.as_deref(), Some(NOTE));
}
