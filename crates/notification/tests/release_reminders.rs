//! Release-day reminders (FR-06.7, #220): catalog publishes `ReleaseUpcoming` on a film's
//! release day, and everyone with the film on their watchlist gets one notice that opens the
//! film. The watchlists and the title come through the `ReleaseWatchers` port, faked here.

mod common;

use std::sync::Arc;

use async_trait::async_trait;
use common::*;
use kernel::{Actor, AppError, DomainEvent, FilmId, UserId};
use notification::{NotificationKind, NotificationService, ReleaseWatchers, ReleasedFilm};
use serde_json::json;
use sqlx::PgPool;

const INCEPTION: FilmId = FilmId(27205);

/// Watchlists and titles as profile and catalog would give them; `None` for a film that is not
/// in the catalogue.
struct FakeWatchers(Option<ReleasedFilm>);

#[async_trait]
impl ReleaseWatchers for FakeWatchers {
    async fn released(&self, _film: FilmId) -> Result<Option<ReleasedFilm>, AppError> {
        Ok(self.0.clone())
    }
}

/// The service with `watchers` waiting for a film; Inception is in the catalogue, as a released
/// film always is.
async fn with_watchers(h: &Harness, watchers: &[&Actor]) -> NotificationService {
    film(&h.db, INCEPTION.0, "Inception").await;
    h.notifications
        .clone()
        .with_release_watchers(Arc::new(FakeWatchers(Some(ReleasedFilm {
            title: "Inception".into(),
            poster_path: Some("/inception.jpg".into()),
            watchers: watchers.iter().map(|actor| actor.id).collect(),
        }))))
}

async fn release(service: &NotificationService, film: FilmId) {
    service
        .handle_event(&DomainEvent::ReleaseUpcoming { film })
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn every_watcher_gets_one_reminder_that_opens_the_film(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    let service = with_watchers(&h, &[&ada, &bob]).await;

    release(&service, INCEPTION).await;

    for watcher in [&ada, &bob] {
        let items = h.list(watcher).await;
        assert_eq!(kinds(&items), vec![NotificationKind::ReleaseReminder]);
        let item = &items[0];
        assert_eq!(item.text, "Today in cinemas: Inception");
        assert_eq!(item.target_kind, "film");
        assert_eq!(item.film, Some(INCEPTION.0));
        assert_eq!(item.actor, None);
        assert!(!item.read);
        assert_eq!(h.unread(watcher).await, 1);
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_user_without_the_film_on_their_watchlist_gets_nothing(db: PgPool) {
    let h = harness(&db);
    let (ada, cem) = (h.account("ada").await, h.account("cem").await);
    let service = with_watchers(&h, &[&ada]).await;

    release(&service, INCEPTION).await;

    assert_eq!(h.list(&ada).await.len(), 1);
    assert!(h.list(&cem).await.is_empty());
    assert_eq!(h.unread(&cem).await, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_same_event_twice_leaves_one_reminder_even_after_it_was_read(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;
    let service = with_watchers(&h, &[&ada, &ada]).await;

    // A retry, or a second run of the hourly job: one notice (FR-12.6).
    release(&service, INCEPTION).await;
    release(&service, INCEPTION).await;
    let items = h.list(&ada).await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].count, 1);

    // Read, then the event again: it does not come back.
    h.notifications.mark_read(&ada, items[0].id).await.unwrap();
    release(&service, INCEPTION).await;
    assert_eq!(h.list(&ada).await.len(), 1);
    assert_eq!(h.unread(&ada).await, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn two_films_released_on_the_same_day_are_two_reminders(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;
    let service = with_watchers(&h, &[&ada]).await;

    let second = film(&db, 157_336, "Interstellar").await;
    release(&service, INCEPTION).await;
    release(&service, second).await;

    let films: Vec<Option<i64>> = h.list(&ada).await.iter().map(|item| item.film).collect();
    assert_eq!(films, vec![Some(157336), Some(INCEPTION.0)]);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_reminder_arrives_live_with_the_film_id(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;
    let service = with_watchers(&h, &[&ada]).await;
    let mut phone = h.connect(&ada);

    release(&service, INCEPTION).await;

    let received = frames(&mut phone);
    assert_eq!(received.len(), 1);
    assert_eq!(received[0].kind, "notification.created");
    let notification = &received[0].data["notification"];
    assert_eq!(notification["kind"], json!("release_reminder"));
    assert_eq!(notification["target_kind"], json!("film"));
    assert_eq!(notification["film"], json!(27205));
    assert_eq!(received[0].data["unread"], json!(1));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn other_notices_have_no_film(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    h.handle(DomainEvent::MatchRequested {
        requester: ada.id,
        target: bob.id,
    })
    .await;

    let item = &h.list(&bob).await[0];
    assert_eq!(item.film, None);
    let value = serde_json::to_value(item).unwrap();
    assert!(
        value.get("film").is_none(),
        "the field is left out: {value}"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_missing_from_the_catalogue_or_without_watchers_reminds_nobody(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;

    let missing = h
        .notifications
        .clone()
        .with_release_watchers(Arc::new(FakeWatchers(None)));
    release(&missing, INCEPTION).await;
    release(&with_watchers(&h, &[]).await, INCEPTION).await;
    // Without the port (as in a test service), the event is dropped.
    h.handle(DomainEvent::ReleaseUpcoming { film: INCEPTION })
        .await;

    assert!(h.list(&ada).await.is_empty());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_deleted_watcher_does_not_stop_the_others(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (h.account("ada").await, h.account("bob").await);
    let gone = Actor {
        id: UserId(uuid::Uuid::now_v7()),
        ..ada
    };
    let service = with_watchers(&h, &[&gone, &bob]).await;

    release(&service, INCEPTION).await;

    assert_eq!(h.list(&bob).await.len(), 1);
    assert!(h.list(&ada).await.is_empty());
}

/// BG-SOC-08: the row's leading image.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_reminder_carries_the_poster(db: PgPool) {
    let h = harness(&db);
    let ada = h.account("ada").await;
    let service = with_watchers(&h, &[&ada]).await;
    let mut phone = h.connect(&ada);

    release(&service, INCEPTION).await;

    let item = &h.list(&ada).await[0];
    assert_eq!(item.film, Some(INCEPTION.0));
    assert_eq!(item.poster_path.as_deref(), Some("/inception.jpg"));
    assert_eq!(
        frames(&mut phone)[0].data["notification"]["poster_path"],
        json!("/inception.jpg")
    );
}
