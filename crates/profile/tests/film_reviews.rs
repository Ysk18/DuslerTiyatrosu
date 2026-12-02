//! The film page's Solaris data (FR-08.7): the average rating matches the ratings, and the
//! reviews come newest first and paged, with their spoiler mark, without removed reviews or
//! reviews of authors hidden from the viewer.

mod common;

use common::new_user;
use identity::testing::suspend;
use kernel::{Actor, AppError, EventBus, FilmId, Role, SessionId, UserId};
use profile::{FilmReview, LogFilm, ProfileService};
use sqlx::PgPool;
use uuid::Uuid;

const DUNE: FilmId = FilmId(438_631);
const ARRIVAL: FilmId = FilmId(329_865);

async fn setup(db: &PgPool) -> ProfileService {
    for (film, title) in [(DUNE, "Dune"), (ARRIVAL, "Arrival")] {
        sqlx::query("INSERT INTO catalog.films (id, title, original_title) VALUES ($1, $2, $2)")
            .bind(film)
            .bind(title)
            .execute(db)
            .await
            .unwrap();
    }
    common::profile_service(db, EventBus::default())
}

fn actor(user: UserId, role: Role) -> Actor {
    Actor {
        id: user,
        role,
        session: SessionId(Uuid::now_v7()),
    }
}

/// Logs `film` for `user` with `rating` and a review; returns the review's id.
async fn reviewed(
    service: &ProfileService,
    user: UserId,
    film: FilmId,
    rating: Option<f32>,
    text: &str,
    spoiler: bool,
) -> Uuid {
    let entry = service
        .log_film(
            user,
            LogFilm {
                film,
                watched_on: "2026-11-01".to_owned(),
                rating,
                rewatch: false,
            },
        )
        .await
        .unwrap();
    service
        .write_review(user, entry, text, spoiler)
        .await
        .unwrap();
    service.diary(user, None, None).await.unwrap()[0]
        .review
        .as_ref()
        .unwrap()
        .id
}

fn texts(reviews: &[FilmReview]) -> Vec<&str> {
    reviews.iter().map(|review| review.text.as_str()).collect()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_average_matches_the_current_ratings(db: PgPool) {
    let service = setup(&db).await;
    let (ada, bob, cem) = (
        new_user(&db).await,
        new_user(&db).await,
        new_user(&db).await,
    );
    service.rate(ada, DUNE, 4.5).await.unwrap();
    service.rate(bob, DUNE, 3.0).await.unwrap();
    service.rate(cem, DUNE, 2.0).await.unwrap();
    // A replaced rating counts with its new value only.
    service.rate(cem, DUNE, 1.0).await.unwrap();
    service.rate(ada, ARRIVAL, 5.0).await.unwrap();

    let page = service.film_reviews(None, DUNE, 1).await.unwrap();
    // (4.5 + 3 + 1) / 3 = 2.8333… stars.
    assert_eq!(page.average_rating, Some(2.83));
    assert_eq!(page.rating_count, 3);
    assert!(page.reviews.items.is_empty());
}

/// SEC-PROF-11 (accepted, user decision): every rating counts, whatever the rater's privacy, so
/// a single rating is the average, and every viewer gets the same average: the rater, another
/// user, a moderator and a guest.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_single_raters_rating_is_the_average_for_every_viewer(db: PgPool) {
    let service = setup(&db).await;
    let rater = new_user(&db).await;
    reviewed(&service, rater, DUNE, Some(3.5), "Only rater.", false).await;

    let visitor = actor(new_user(&db).await, Role::User);
    let moderator = actor(new_user(&db).await, Role::Moderator);
    let own = actor(rater, Role::User);
    for viewer in [None, Some(&visitor), Some(&moderator), Some(&own)] {
        let page = service.film_reviews(viewer, DUNE, 1).await.unwrap();
        assert_eq!(page.average_rating, Some(3.5));
        assert_eq!(page.rating_count, 1);
    }
}

/// FR-08.7 (user decision): a suspended user's rating leaves the average and the count, for
/// every viewer, staff included, and comes back when the suspension ends.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspended_raters_rating_does_not_count(db: PgPool) {
    let service = setup(&db).await;
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    service.rate(ada, DUNE, 5.0).await.unwrap();
    service.rate(bob, DUNE, 2.0).await.unwrap();
    assert_eq!(
        service
            .film_reviews(None, DUNE, 1)
            .await
            .unwrap()
            .average_rating,
        Some(3.5)
    );

    suspend(&db, ada).await;
    let moderator = actor(new_user(&db).await, Role::Moderator);
    let bob_actor = actor(bob, Role::User);
    for viewer in [None, Some(moderator), Some(bob_actor)] {
        let page = service
            .film_reviews(viewer.as_ref(), DUNE, 1)
            .await
            .unwrap();
        assert_eq!(page.average_rating, Some(2.0));
        assert_eq!(page.rating_count, 1);
    }

    // The only rater suspended: no average at all.
    suspend(&db, bob).await;
    let page = service.film_reviews(None, DUNE, 1).await.unwrap();
    assert_eq!((page.average_rating, page.rating_count), (None, 0));

    sqlx::query("UPDATE identity.suspensions SET lifted_at = now()")
        .execute(&db)
        .await
        .unwrap();
    let page = service.film_reviews(None, DUNE, 1).await.unwrap();
    assert_eq!((page.average_rating, page.rating_count), (Some(3.5), 2));
}

/// Hidden reviews among the newest do not leave holes: every page is full of visible reviews
/// and `has_more` stays exact (the window is filtered before it is cut into pages).
#[sqlx::test(migrations = "../../db/migrations")]
async fn hidden_reviews_leave_no_holes_in_the_pages(db: PgPool) {
    let service = setup(&db).await;
    let ada = new_user(&db).await;
    let hidden = new_user(&db).await;
    for i in 0..31 {
        reviewed(&service, ada, DUNE, None, &format!("Visible {i}."), false).await;
        if i % 6 == 0 {
            reviewed(&service, hidden, DUNE, None, "Hidden.", false).await;
        }
    }
    suspend(&db, hidden).await;

    let first = service.film_reviews(None, DUNE, 1).await.unwrap();
    assert_eq!(first.reviews.items.len(), 30);
    assert!(first.reviews.items.iter().all(|r| r.author == ada));
    assert!(first.reviews.has_more);
    let second = service.film_reviews(None, DUNE, 2).await.unwrap();
    assert_eq!(texts(&second.reviews.items), vec!["Visible 0."]);
    assert!(!second.reviews.has_more);
}

#[test]
#[ignore = "needs identity's AccessPolicy (authz-policy): no privacy levels are stored yet"]
fn a_single_private_raters_rating_is_the_average() {
    // SEC-PROF-11: with every privacy level of the only rater `private`, a guest and another
    // user still get that rating as the film's average, with `rating_count` 1.
    todo!()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_film_without_ratings_has_no_average(db: PgPool) {
    let service = setup(&db).await;
    let page = service.film_reviews(None, DUNE, 1).await.unwrap();
    assert_eq!(page.average_rating, None);
    assert_eq!(page.rating_count, 0);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn reviews_come_newest_first_with_author_rating_and_spoiler_mark(db: PgPool) {
    let service = setup(&db).await;
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    let first = reviewed(&service, ada, DUNE, Some(4.0), "First.", false).await;
    reviewed(&service, bob, DUNE, None, "The ending!", true).await;
    reviewed(&service, ada, ARRIVAL, None, "Another film.", false).await;

    let page = service.film_reviews(None, DUNE, 1).await.unwrap();
    assert_eq!(texts(&page.reviews.items), vec!["The ending!", "First."]);
    let newest = &page.reviews.items[0];
    assert!(newest.spoiler);
    assert_eq!(newest.author, bob);
    assert_eq!(newest.rating, None);
    let oldest = &page.reviews.items[1];
    assert_eq!(oldest.id, first);
    assert!(!oldest.spoiler);
    assert_eq!(oldest.rating, Some(4.0));
    assert_eq!(oldest.watched_on.as_deref(), Some("2026-11-01"));
    let name: String =
        sqlx::query_scalar("SELECT username::text FROM identity.users WHERE id = $1")
            .bind(ada)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(oldest.username, name);
    assert!(!page.reviews.has_more);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn reviews_come_in_pages_of_thirty(db: PgPool) {
    let service = setup(&db).await;
    let ada = new_user(&db).await;
    for i in 0..31 {
        reviewed(&service, ada, DUNE, None, &format!("Viewing {i}."), false).await;
    }

    let first = service.film_reviews(None, DUNE, 1).await.unwrap();
    assert_eq!(first.reviews.items.len(), 30);
    assert!(first.reviews.has_more);
    assert_eq!(first.reviews.items[0].text, "Viewing 30.");
    let second = service.film_reviews(None, DUNE, 2).await.unwrap();
    assert_eq!(texts(&second.reviews.items), vec!["Viewing 0."]);
    assert!(!second.reviews.has_more);

    for page in [0, 101] {
        assert!(matches!(
            service.film_reviews(None, DUNE, page).await,
            Err(AppError::Validation(_))
        ));
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_unknown_film_is_not_found(db: PgPool) {
    let service = setup(&db).await;
    assert!(matches!(
        service.film_reviews(None, FilmId(1), 1).await,
        Err(AppError::NotFound)
    ));
}

/// FR-15.6: a removed review is shown to nobody, staff and the author included.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_removed_review_is_missing(db: PgPool) {
    let service = setup(&db).await;
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    let removed = reviewed(&service, ada, DUNE, None, "Spam.", false).await;
    reviewed(&service, bob, DUNE, None, "Kept.", false).await;
    service.review_source().remove(removed).await.unwrap();

    let moderator = actor(new_user(&db).await, Role::Moderator);
    for viewer in [None, Some(actor(ada, Role::User)), Some(moderator)] {
        let page = service
            .film_reviews(viewer.as_ref(), DUNE, 1)
            .await
            .unwrap();
        assert_eq!(texts(&page.reviews.items), vec!["Kept."]);
    }
}

/// FR-02.10: a suspended author's reviews are hidden from guests and users, not from staff.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspended_authors_reviews_are_missing(db: PgPool) {
    let service = setup(&db).await;
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    reviewed(&service, ada, DUNE, Some(5.0), "Suspended author.", false).await;
    reviewed(&service, bob, DUNE, None, "Visible.", false).await;
    suspend(&db, ada).await;

    let visitor = actor(new_user(&db).await, Role::User);
    for viewer in [None, Some(&visitor)] {
        let page = service.film_reviews(viewer, DUNE, 1).await.unwrap();
        assert_eq!(texts(&page.reviews.items), vec!["Visible."]);
        assert!(!page.reviews.has_more);
    }
    let moderator = actor(new_user(&db).await, Role::Moderator);
    let page = service
        .film_reviews(Some(&moderator), DUNE, 1)
        .await
        .unwrap();
    assert_eq!(page.reviews.items.len(), 2);
}

#[test]
#[ignore = "needs identity's AccessPolicy (authz-policy): blocks are not stored yet"]
fn reviews_of_a_blocked_user_are_missing() {
    // FR-02.6, FR-08.7: while a block exists in either direction, neither user sees the
    // other's reviews on a film page, not even without their viewing (SEC-PROF-10): the whole
    // review is left out. `film_reviews` already filters with `visible_owners` and
    // `blocked_with`, so no profile change.
    todo!()
}

/// SEC-PROF-10: the watch date, the log's rating and the rewatch mark belong to the diary, so the
/// film page shows
/// them when the viewer may see the author's diary. Until authz-policy every diary is visible
/// to guests and users, except a suspended author's, whose reviews are hidden anyway.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_review_shows_its_viewing_when_the_diary_is_visible(db: PgPool) {
    let service = setup(&db).await;
    let ada = new_user(&db).await;
    reviewed(&service, ada, DUNE, Some(4.5), "Loved it.", false).await;

    let visitor = actor(new_user(&db).await, Role::User);
    let moderator = actor(new_user(&db).await, Role::Moderator);
    for viewer in [None, Some(&visitor), Some(&moderator)] {
        let page = service.film_reviews(viewer, DUNE, 1).await.unwrap();
        let review = &page.reviews.items[0];
        assert_eq!(review.watched_on.as_deref(), Some("2026-11-01"));
        assert_eq!(review.rating, Some(4.5));
        assert_eq!(review.rewatch, Some(false));
    }
}

/// SEC-PROF-10: the author always sees the date, rating and rewatch mark of their own review,
/// whatever their
/// own diary level.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_author_sees_the_viewing_of_their_own_review(db: PgPool) {
    let service = setup(&db).await;
    let ada = new_user(&db).await;
    reviewed(&service, ada, DUNE, Some(3.0), "Mine.", false).await;

    let author = actor(ada, Role::User);
    let page = service.film_reviews(Some(&author), DUNE, 1).await.unwrap();
    let review = &page.reviews.items[0];
    assert_eq!(review.text, "Mine.");
    assert_eq!(review.watched_on.as_deref(), Some("2026-11-01"));
    assert_eq!(review.rating, Some(3.0));
    assert_eq!(review.rewatch, Some(false));
}

/// SEC-PROF-10 (Akif's review on #113, Q1): the author's reviews are public and their diary
/// private.
#[test]
#[ignore = "needs identity's AccessPolicy (authz-policy): no privacy levels are stored yet"]
fn a_private_diary_hides_the_viewing_of_a_public_review() {
    // With reviews `public` and diary `private`, a guest and another user get the review's text
    // and spoiler mark with `watched_on`, `rating` and `rewatch` `None`; with diary `matches only`, only a
    // match gets them; the author and staff always do. `film_reviews` already asks
    // `visible_owners(viewer, authors, Scope::Diary)` once for the page's authors.
    todo!()
}

#[test]
#[ignore = "needs identity's AccessPolicy (authz-policy): no privacy levels are stored yet"]
fn private_reviews_are_missing_for_visitors() {
    // FR-02.3, FR-02.4, FR-08.7: with the author's reviews level `private`, a guest and a user
    // do not see them; with `matches only`, only a match does. The author always does.
    todo!()
}
