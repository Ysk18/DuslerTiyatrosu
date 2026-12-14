//! Release reminders (FR-06.7, FR-06.8; design
//! `docs/superpowers/specs/2026-11-25-catalog-upcoming-releases-design.md` §6): one
//! `ReleaseUpcoming` per film, on the day it is released, with a fixed "today".

use catalog::CatalogService;
use kernel::{DomainEvent, EventBus, FilmId};
use sqlx::PgPool;
use time::{Date, Month};
use tokio::sync::broadcast::{Receiver, error::TryRecvError};

fn day(d: u8) -> Date {
    Date::from_calendar_date(2026, Month::December, d).unwrap()
}

async fn film(db: &PgPool, id: i64, primary: Date, turkish: Option<Date>) {
    sqlx::query(
        "INSERT INTO catalog.films (id, title, original_title, release_date)
         VALUES ($1, 'Film', 'Film', $2)",
    )
    .bind(id)
    .bind(primary)
    .execute(db)
    .await
    .unwrap();
    if let Some(date) = turkish {
        sqlx::query(
            "INSERT INTO catalog.releases_tr (film_id, release_date, release_type)
             VALUES ($1, $2, 3)",
        )
        .bind(id)
        .bind(date)
        .execute(db)
        .await
        .unwrap();
    }
}

fn service(db: PgPool) -> (CatalogService, Receiver<DomainEvent>) {
    let events = EventBus::default();
    let receiver = events.subscribe();
    (CatalogService::new(db).with_events(events), receiver)
}

fn announced(receiver: &mut Receiver<DomainEvent>) -> Vec<FilmId> {
    let mut films = Vec::new();
    loop {
        match receiver.try_recv() {
            Ok(DomainEvent::ReleaseUpcoming { film }) => films.push(film),
            Ok(other) => panic!("unexpected event {other:?}"),
            Err(TryRecvError::Empty) => break,
            Err(error) => panic!("{error}"),
        }
    }
    films.sort_by_key(|film| film.0);
    films
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn announces_each_film_released_today(db: PgPool) {
    // Out today in Turkey.
    film(&db, 1, day(1), Some(day(10))).await;
    // No Turkish date: the primary date counts (FR-06.3).
    film(&db, 2, day(10), None).await;
    // Out today elsewhere, but its Turkish date is later.
    film(&db, 3, day(10), Some(day(12))).await;
    // Out yesterday.
    film(&db, 4, day(9), None).await;
    let (service, mut receiver) = service(db);

    let films = service.publish_release_reminders(day(10)).await.unwrap();

    assert_eq!(films, vec![FilmId(1), FilmId(2)]);
    assert_eq!(announced(&mut receiver), vec![FilmId(1), FilmId(2)]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_second_run_on_the_same_day_announces_nothing(db: PgPool) {
    // FR-06.8: checked every hour, at most one reminder per film.
    film(&db, 1, day(10), None).await;
    let (service, mut receiver) = service(db);

    service.publish_release_reminders(day(10)).await.unwrap();
    announced(&mut receiver);
    let films = service.publish_release_reminders(day(10)).await.unwrap();

    assert!(films.is_empty());
    assert!(announced(&mut receiver).is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_moved_date_is_announced_on_the_new_day(db: PgPool) {
    film(&db, 1, day(1), Some(day(10))).await;
    let (service, mut receiver) = service(db.clone());
    // The nightly sync moves the Turkish release by three days.
    sqlx::query("UPDATE catalog.releases_tr SET release_date = $1 WHERE film_id = 1")
        .bind(day(13))
        .execute(&db)
        .await
        .unwrap();

    assert!(
        service
            .publish_release_reminders(day(10))
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        service.publish_release_reminders(day(13)).await.unwrap(),
        vec![FilmId(1)]
    );
    assert_eq!(announced(&mut receiver), vec![FilmId(1)]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_is_announced_once_even_if_released_again(db: PgPool) {
    // FR-06.8: a date moved after the reminder does not send a second one.
    film(&db, 1, day(10), None).await;
    let (service, mut receiver) = service(db.clone());
    service.publish_release_reminders(day(10)).await.unwrap();
    sqlx::query("UPDATE catalog.films SET release_date = $1 WHERE id = 1")
        .bind(day(20))
        .execute(&db)
        .await
        .unwrap();

    assert!(
        service
            .publish_release_reminders(day(20))
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(announced(&mut receiver), vec![FilmId(1)]);
}
