//! Night and event subjects for notification's texts (BG-SCR-08, social.md BG-SOC-07): a
//! primary-key read in any state, removed and cancelled included, without an actor.

mod common;

use common::*;
use kernel::{Actor, FilmEventId, MovieNightId, RoomId};
use screenings::{EventSubject, NewFilmEvent, NewMovieNight, NightSubject, ScreeningSubjects};
use sqlx::PgPool;
use time::Duration;
use uuid::Uuid;

struct Room {
    world: World,
    ada: Actor,
    room: RoomId,
}

impl Room {
    async fn new(db: PgPool) -> Self {
        let world = World::new(db).await;
        let ada = world.user("ada").await;
        let bob = world.user("bob").await;
        let room = world.room(&ada, &[&bob]).await;
        Self { world, ada, room }
    }

    fn subjects(&self) -> ScreeningSubjects {
        ScreeningSubjects::new(self.world.db.clone())
    }

    async fn night(&self, title: Option<&str>) -> MovieNightId {
        self.world
            .screenings
            .create_night(
                &self.ada,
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

    async fn event(&self) -> FilmEventId {
        self.world
            .screenings
            .create_event(
                &self.ada,
                NewFilmEvent {
                    room: self.room,
                    film: MATRIX,
                    starts_at: NOW + Duration::days(3),
                    venue_name: "Atlas 1948".into(),
                    venue_address: "İstiklal Cd. 131".into(),
                    festival_url: None,
                    ticket_url: None,
                    note: None,
                },
            )
            .await
            .unwrap()
            .id
    }

    /// Moderation's removal sets `removed_at`; the subject ignores it.
    async fn remove(&self, sql: &'static str, id: Uuid) {
        sqlx::query(sql)
            .bind(id)
            .execute(&self.world.db)
            .await
            .unwrap();
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_night_subject_has_its_room_title_and_winner(db: PgPool) {
    let r = Room::new(db).await;
    let night = r.night(Some("Friday sci-fi")).await;

    assert_eq!(
        r.subjects().night_subject(night).await.unwrap(),
        Some(NightSubject {
            room: r.room,
            title: Some("Friday sci-fi".into()),
            winner: None,
        })
    );

    sqlx::query(
        "UPDATE screenings.movie_nights
            SET state = 'scheduled', winner_film_id = $2, ends_at = starts_at + interval '2 hours',
                winner_yes = 0, decision = 'pick'
          WHERE id = $1",
    )
    .bind(night.0)
    .bind(INCEPTION.0)
    .execute(&r.world.db)
    .await
    .unwrap();

    assert_eq!(
        r.subjects().night_subject(night).await.unwrap(),
        Some(NightSubject {
            room: r.room,
            title: Some("Friday sci-fi".into()),
            winner: Some(INCEPTION),
        })
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_cancelled_or_removed_night_still_has_a_subject(db: PgPool) {
    let r = Room::new(db).await;
    let cancelled = r.night(None).await;
    let removed = r.night(Some("Gone")).await;
    r.world
        .screenings
        .cancel_night(&r.ada, cancelled, None)
        .await
        .unwrap();
    r.remove(
        "UPDATE screenings.movie_nights SET removed_at = now() WHERE id = $1",
        removed.0,
    )
    .await;

    let subjects = r.subjects();
    assert_eq!(
        subjects.night_subject(cancelled).await.unwrap(),
        Some(NightSubject {
            room: r.room,
            title: None,
            winner: None,
        })
    );
    assert_eq!(
        subjects
            .night_subject(removed)
            .await
            .unwrap()
            .and_then(|subject| subject.title),
        Some("Gone".into())
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_event_subject_has_its_film_and_venue(db: PgPool) {
    let r = Room::new(db).await;
    let event = r.event().await;

    assert_eq!(
        r.subjects().event_subject(event).await.unwrap(),
        Some(EventSubject {
            room: r.room,
            film: MATRIX,
            venue_name: "Atlas 1948".into(),
        })
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_cancelled_or_removed_event_still_has_a_subject(db: PgPool) {
    let r = Room::new(db).await;
    let cancelled = r.event().await;
    let removed = r.event().await;
    r.world
        .screenings
        .cancel_event(&r.ada, cancelled, None)
        .await
        .unwrap();
    r.remove(
        "UPDATE screenings.film_events SET removed_at = now() WHERE id = $1",
        removed.0,
    )
    .await;

    for event in [cancelled, removed] {
        assert_eq!(
            r.subjects().event_subject(event).await.unwrap(),
            Some(EventSubject {
                room: r.room,
                film: MATRIX,
                venue_name: "Atlas 1948".into(),
            }),
            "{event}"
        );
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_unknown_id_has_no_subject(db: PgPool) {
    let subjects = ScreeningSubjects::new(db);

    assert_eq!(
        subjects
            .night_subject(MovieNightId(Uuid::now_v7()))
            .await
            .unwrap(),
        None
    );
    assert_eq!(
        subjects
            .event_subject(FilmEventId(Uuid::now_v7()))
            .await
            .unwrap(),
        None
    );
}
