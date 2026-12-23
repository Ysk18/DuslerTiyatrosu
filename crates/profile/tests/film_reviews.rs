//! The film page's Solaris data (FR-08.7): the average rating matches the ratings, and the
//! reviews come newest first and paged, with their spoiler mark, without removed reviews or
//! reviews of authors hidden from the viewer.

mod common;

use common::new_user;
use identity::{
    PrivacyLevel, Scope,
    testing::{Matches, block, set_privacy, suspend},
};
use kernel::{Actor, AppError, EventBus, FilmId, Role, SessionId, UserId};
use profile::{FilmReview, LogFilm, ProfileService, photo_samples};
use sqlx::PgPool;
use uuid::Uuid;

const DUNE: FilmId = FilmId(438_631);
const ARRIVAL: FilmId = FilmId(329_865);

async fn add_films(db: &PgPool) {
    for (film, title) in [(DUNE, "Dune"), (ARRIVAL, "Arrival")] {
        sqlx::query("INSERT INTO catalog.films (id, title, original_title) VALUES ($1, $2, $2)")
            .bind(film)
            .bind(title)
            .execute(db)
            .await
            .unwrap();
    }
}

async fn setup(db: &PgPool) -> ProfileService {
    add_films(db).await;
    common::profile_service(db, EventBus::default())
}

/// With identity's `matches_only` level working through the returned `Matches`.
async fn setup_with_matches(db: &PgPool) -> (ProfileService, Matches) {
    add_films(db).await;
    common::profile_service_with_matches(db, EventBus::default())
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
    let hidden = new_user(&db).await;
    for i in 0..31 {
        let author = new_user(&db).await;
        reviewed(
            &service,
            author,
            DUNE,
            None,
            &format!("Visible {i}."),
            false,
        )
        .await;
        if i % 6 == 0 {
            let other = new_user(&db).await;
            reviewed(&service, other, DUNE, None, "Hidden.", false).await;
            suspend(&db, other).await;
        }
    }
    reviewed(&service, hidden, DUNE, None, "Hidden.", false).await;
    suspend(&db, hidden).await;

    let first = service.film_reviews(None, DUNE, 1).await.unwrap();
    assert_eq!(first.reviews.items.len(), 30);
    assert!(
        first
            .reviews
            .items
            .iter()
            .all(|r| r.text.starts_with("Visible"))
    );
    assert!(first.reviews.has_more);
    let second = service.film_reviews(None, DUNE, 2).await.unwrap();
    assert_eq!(texts(&second.reviews.items), vec!["Visible 0."]);
    assert!(!second.reviews.has_more);
}

/// SEC-PROF-11: with every privacy level of the only rater `private`, a guest and another user
/// still get that rating as the film's average, with `rating_count` 1.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_single_private_raters_rating_is_the_average(db: PgPool) {
    let service = setup(&db).await;
    let rater = new_user(&db).await;
    reviewed(&service, rater, DUNE, Some(2.5), "Private rater.", false).await;
    for scope in Scope::ALL {
        set_privacy(&db, rater, scope, PrivacyLevel::Private).await;
    }

    let visitor = actor(new_user(&db).await, Role::User);
    for viewer in [None, Some(&visitor)] {
        let page = service.film_reviews(viewer, DUNE, 1).await.unwrap();
        assert_eq!(page.average_rating, Some(2.5));
        assert_eq!(page.rating_count, 1);
        assert!(
            page.reviews.items.is_empty(),
            "the review itself is private"
        );
    }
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
    for i in 0..31 {
        let author = new_user(&db).await;
        reviewed(
            &service,
            author,
            DUNE,
            None,
            &format!("Viewing {i}."),
            false,
        )
        .await;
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

/// FR-02.10: a suspended author's reviews are hidden from guests, users and staff on the film
/// page (FR-02.4: staff see hidden content only in the moderation and admin tools).
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspended_authors_reviews_are_missing(db: PgPool) {
    let service = setup(&db).await;
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    reviewed(&service, ada, DUNE, Some(5.0), "Suspended author.", false).await;
    reviewed(&service, bob, DUNE, None, "Visible.", false).await;
    suspend(&db, ada).await;

    let visitor = actor(new_user(&db).await, Role::User);
    let moderator = actor(new_user(&db).await, Role::Moderator);
    for viewer in [None, Some(&visitor), Some(&moderator)] {
        let page = service.film_reviews(viewer, DUNE, 1).await.unwrap();
        assert_eq!(texts(&page.reviews.items), vec!["Visible."]);
        assert!(!page.reviews.has_more);
    }
}

/// FR-02.6, FR-08.7: while a block exists in either direction, neither user sees the other's
/// reviews on a film page, not even without their viewing (SEC-PROF-10): the whole review is
/// left out. Others still see both.
#[sqlx::test(migrations = "../../db/migrations")]
async fn reviews_of_a_blocked_user_are_missing(db: PgPool) {
    let service = setup(&db).await;
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    reviewed(&service, ada, DUNE, Some(4.0), "Ada's.", false).await;
    reviewed(&service, bob, DUNE, Some(2.0), "Bob's.", false).await;
    block(&db, ada, bob).await;

    let as_ada = service
        .film_reviews(Some(&actor(ada, Role::User)), DUNE, 1)
        .await
        .unwrap();
    assert_eq!(texts(&as_ada.reviews.items), vec!["Ada's."]);
    let as_bob = service
        .film_reviews(Some(&actor(bob, Role::User)), DUNE, 1)
        .await
        .unwrap();
    assert_eq!(texts(&as_bob.reviews.items), vec!["Bob's."]);
    let as_guest = service.film_reviews(None, DUNE, 1).await.unwrap();
    assert_eq!(texts(&as_guest.reviews.items), vec!["Bob's.", "Ada's."]);
}

/// SEC-PROF-10: the watch date, the log's rating and the rewatch mark belong to the diary, so the
/// film page shows them when the viewer may see the author's diary (every diary is public by
/// default; `a_private_diary_hides_the_viewing_of_a_public_review` covers the other levels).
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
/// private. A guest, another user and staff browsing the film page (FR-02.4, decision 6) get
/// the review's text and spoiler mark with `watched_on`, `rating` and `rewatch` `None`; with
/// the diary `matches only`, only a match gets them; the author always does.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_private_diary_hides_the_viewing_of_a_public_review(db: PgPool) {
    let (service, matches) = setup_with_matches(&db).await;
    let author = new_user(&db).await;
    reviewed(&service, author, DUNE, Some(4.5), "Public text.", true).await;
    set_privacy(&db, author, Scope::Diary, PrivacyLevel::Private).await;
    let visitor = actor(new_user(&db).await, Role::User);
    let moderator = actor(new_user(&db).await, Role::Moderator);
    let friend = actor(new_user(&db).await, Role::User);
    matches.add(author, friend.id);

    let viewing = |page: &profile::FilmReviews| {
        let review = &page.reviews.items[0];
        assert_eq!(review.text, "Public text.");
        assert!(review.spoiler);
        (review.watched_on.clone(), review.rating, review.rewatch)
    };
    let hidden = (None, None, None);
    let shown = (Some("2026-11-01".to_owned()), Some(4.5), Some(false));
    for viewer in [None, Some(&visitor), Some(&moderator), Some(&friend)] {
        let page = service.film_reviews(viewer, DUNE, 1).await.unwrap();
        assert_eq!(viewing(&page), hidden, "{viewer:?}");
    }

    set_privacy(&db, author, Scope::Diary, PrivacyLevel::MatchesOnly).await;
    for (viewer, expected) in [
        (None, &hidden),
        (Some(&visitor), &hidden),
        (Some(&moderator), &hidden),
        (Some(&friend), &shown),
        (Some(&actor(author, Role::User)), &shown),
    ] {
        let page = service.film_reviews(viewer, DUNE, 1).await.unwrap();
        assert_eq!(&viewing(&page), expected, "{viewer:?}");
    }
}

/// FR-02.3, FR-02.4, FR-08.7: with the author's reviews level `private`, a guest and a user do
/// not see them; with `matches only`, only a match does. The author always does. The rating
/// still counts in the average (SEC-PROF-11).
#[sqlx::test(migrations = "../../db/migrations")]
async fn private_reviews_are_missing_for_visitors(db: PgPool) {
    let (service, matches) = setup_with_matches(&db).await;
    let author = new_user(&db).await;
    reviewed(&service, author, DUNE, Some(3.0), "Mine only.", false).await;
    let visitor = actor(new_user(&db).await, Role::User);
    let friend = actor(new_user(&db).await, Role::User);
    let own = actor(author, Role::User);
    matches.add(author, friend.id);

    for (level, sees) in [
        (PrivacyLevel::Private, [false, false, false, true]),
        (PrivacyLevel::MatchesOnly, [false, false, true, true]),
    ] {
        set_privacy(&db, author, Scope::Reviews, level).await;
        for (viewer, sees) in [None, Some(&visitor), Some(&friend), Some(&own)]
            .into_iter()
            .zip(sees)
        {
            let page = service.film_reviews(viewer, DUNE, 1).await.unwrap();
            assert_eq!(
                page.reviews.items.len(),
                usize::from(sees),
                "{level:?}, {viewer:?}"
            );
            assert_eq!(page.rating_count, 1);
        }
    }
}

/// BG-PROF-17: always ten half-star buckets, 0.5 stars first, summing to the rating count.
#[sqlx::test(migrations = "../../db/migrations")]
async fn distribution_has_ten_buckets_and_sums_to_the_count(db: PgPool) {
    let service = setup(&db).await;
    let empty = service.film_reviews(None, DUNE, 1).await.unwrap();
    assert_eq!(empty.rating_distribution, [0; 10]);

    for stars in [0.5, 4.5, 4.5, 5.0] {
        let user = new_user(&db).await;
        service.rate(user, DUNE, stars).await.unwrap();
    }
    let other = new_user(&db).await;
    service.rate(other, ARRIVAL, 3.0).await.unwrap();

    let page = service.film_reviews(None, DUNE, 1).await.unwrap();

    assert_eq!(page.rating_distribution, [1, 0, 0, 0, 0, 0, 0, 0, 2, 1]);
    assert_eq!(
        page.rating_distribution.iter().sum::<i64>(),
        page.rating_count
    );
}

/// BG-PROF-17: the same population as the average, so a suspended rater is left out.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspended_raters_rating_is_not_in_the_distribution(db: PgPool) {
    let service = setup(&db).await;
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    service.rate(ada, DUNE, 5.0).await.unwrap();
    service.rate(bob, DUNE, 2.0).await.unwrap();
    suspend(&db, ada).await;

    let page = service.film_reviews(None, DUNE, 1).await.unwrap();

    assert_eq!(page.rating_distribution, [0, 0, 0, 1, 0, 0, 0, 0, 0, 0]);
    assert_eq!(page.rating_count, 1);
}

/// BG-PROF-18: each review names its author's id, display name (as the lobby shows it to the
/// viewer) and blue tick.
#[sqlx::test(migrations = "../../db/migrations")]
async fn reviews_carry_the_author_id_and_tick(db: PgPool) {
    let service = setup(&db).await;
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    reviewed(&service, ada, DUNE, Some(4.0), "Ada's.", false).await;
    reviewed(&service, bob, DUNE, None, "Bob's.", false).await;
    sqlx::query("INSERT INTO profile.about (user_id, display_name) VALUES ($1, 'Ada')")
        .bind(ada)
        .execute(&db)
        .await
        .unwrap();
    let admin = new_user(&db).await;
    identity::testing::set_role(&db, admin, Role::Admin).await;
    let verification = identity::VerificationService::new(db.clone());
    let application = verification
        .apply(
            &actor(bob, Role::User),
            identity::ApplicationForm {
                account_type: identity::AccountType::Critic,
                description: "Film critic writing weekly reviews since 2019.".into(),
                link: "https://example.org/critic".into(),
            },
        )
        .await
        .unwrap();
    verification
        .approve(&actor(admin, Role::Admin), application.id)
        .await
        .unwrap();

    let page = service.film_reviews(None, DUNE, 1).await.unwrap();

    let authors: Vec<(UserId, Option<&str>, bool)> = page
        .reviews
        .items
        .iter()
        .map(|review| {
            (
                review.author,
                review.display_name.as_deref(),
                review.verified,
            )
        })
        .collect();
    assert_eq!(authors, vec![(bob, None, true), (ada, Some("Ada"), false)]);
}

/// Hiding test (#431, FR-07.4, SEC-PROF-13): a review carries its author's photo version, `None`
/// without a photo. An author whose profile the viewer may not see gives neither a review nor a
/// photo: a hidden profile hides its reviews too.
#[sqlx::test(migrations = "../../db/migrations")]
async fn reviews_carry_the_photo_version_only_of_a_visible_profile(db: PgPool) {
    let (service, matches) = setup_with_matches(&db).await;
    let ada = new_user(&db).await;
    let bob = new_user(&db).await;
    let cem = new_user(&db).await;
    let mut versions = Vec::new();
    for user in [ada, bob, cem] {
        reviewed(&service, user, DUNE, None, "Seen.", false).await;
        versions.push(
            service
                .set_photo(user, &photo_samples::png(10, 10, "x"))
                .await
                .unwrap(),
        );
    }
    let [ada_photo, bob_photo, cem_photo] = versions.try_into().unwrap();
    // Dee has no photo; Bob's profile is for matches only and Cem's is private.
    let dee = new_user(&db).await;
    reviewed(&service, dee, DUNE, None, "Seen.", false).await;
    set_privacy(&db, bob, Scope::Profile, PrivacyLevel::MatchesOnly).await;
    set_privacy(&db, cem, Scope::Profile, PrivacyLevel::Private).await;
    let twin = new_user(&db).await;
    matches.add(bob, twin);
    // Ada blocked this one.
    let blocked = new_user(&db).await;
    block(&db, ada, blocked).await;

    let moderator = new_user(&db).await;
    let dees = (dee, None);
    let adas = (ada, Some(ada_photo));
    for (viewer, expected) in [
        (None, vec![dees.clone(), adas.clone()]),
        (
            Some(actor(moderator, Role::Moderator)),
            vec![dees.clone(), adas.clone()],
        ),
        (
            Some(actor(twin, Role::User)),
            vec![dees.clone(), (bob, Some(bob_photo)), adas.clone()],
        ),
        (
            Some(actor(cem, Role::User)),
            vec![dees.clone(), (cem, Some(cem_photo)), adas],
        ),
        (Some(actor(blocked, Role::User)), vec![dees]),
    ] {
        let page = service
            .film_reviews(viewer.as_ref(), DUNE, 1)
            .await
            .unwrap();
        let photos: Vec<(UserId, Option<String>)> = page
            .reviews
            .items
            .into_iter()
            .map(|review| (review.author, review.photo_version))
            .collect();
        assert_eq!(photos, expected, "{viewer:?}");
    }
}

/// Inserts `count` diary entries of `film` by `user`, each with a review, all newer than every
/// review written before (SR-12: SQL, not the service, for speed). Returns nothing: the texts
/// are `Flood 0.` (oldest) to `Flood {count - 1}.` (newest).
async fn flood(db: &PgPool, user: UserId, film: FilmId, count: i64) {
    sqlx::query(
        "WITH entries AS (
             INSERT INTO profile.diary_entries (id, user_id, film_id, watched_on)
             SELECT gen_random_uuid(), $1, $2, DATE '2026-11-02'
             FROM generate_series(1, $3)
             RETURNING id
         ), numbered AS (
             SELECT id, row_number() OVER (ORDER BY id) - 1 AS n FROM entries
         )
         INSERT INTO profile.reviews (id, entry_id, body, created_at)
         SELECT gen_random_uuid(), id, 'Flood ' || n || '.',
                clock_timestamp() + interval '1 minute' + n * interval '1 millisecond'
         FROM numbered",
    )
    .bind(user)
    .bind(film)
    .bind(count)
    .execute(db)
    .await
    .unwrap();
}

/// More reviews than the film page's window (100 pages of 30, plus one).
const MORE_THAN_THE_WINDOW: i64 = 100 * 30 + 1;

/// SR-12, SEC-PROF-10: an author with private reviews and more reviews of the film than the
/// window holds cannot push everyone else's reviews out of reach: the window takes one review
/// per author. The author still sees their own newest review.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_private_author_with_many_reviews_leaves_other_reviews_reachable(db: PgPool) {
    let service = setup(&db).await;
    let flooder = new_user(&db).await;
    let bob = new_user(&db).await;
    reviewed(&service, bob, DUNE, None, "Real.", false).await;
    set_privacy(&db, flooder, Scope::Reviews, PrivacyLevel::Private).await;
    flood(&db, flooder, DUNE, MORE_THAN_THE_WINDOW).await;

    let visitor = actor(new_user(&db).await, Role::User);
    for viewer in [None, Some(&visitor)] {
        let page = service.film_reviews(viewer, DUNE, 1).await.unwrap();
        assert_eq!(texts(&page.reviews.items), vec!["Real."], "{viewer:?}");
        assert!(!page.reviews.has_more);
    }
    let own = service
        .film_reviews(Some(&actor(flooder, Role::User)), DUNE, 1)
        .await
        .unwrap();
    assert_eq!(
        texts(&own.reviews.items),
        vec![
            format!("Flood {}.", MORE_THAN_THE_WINDOW - 1).as_str(),
            "Real."
        ]
    );
}

/// SR-12: the same for a suspended author, whose reviews nobody sees.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_suspended_author_with_many_reviews_leaves_other_reviews_reachable(db: PgPool) {
    let service = setup(&db).await;
    let flooder = new_user(&db).await;
    let bob = new_user(&db).await;
    reviewed(&service, bob, DUNE, None, "Real.", false).await;
    flood(&db, flooder, DUNE, MORE_THAN_THE_WINDOW).await;
    suspend(&db, flooder).await;

    let moderator = actor(new_user(&db).await, Role::Moderator);
    for viewer in [None, Some(&moderator)] {
        let page = service.film_reviews(viewer, DUNE, 1).await.unwrap();
        assert_eq!(texts(&page.reviews.items), vec!["Real."], "{viewer:?}");
        assert!(!page.reviews.has_more);
    }
}

/// SR-12: a public author with many reviews of the film takes one slot, their newest review,
/// so they cannot fill the pages with their own reviews either. Reviews of other films are
/// not involved.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_public_author_with_many_reviews_takes_one_slot(db: PgPool) {
    let service = setup(&db).await;
    let flooder = new_user(&db).await;
    let bob = new_user(&db).await;
    reviewed(&service, bob, DUNE, None, "Real.", false).await;
    reviewed(&service, bob, ARRIVAL, None, "Other film.", false).await;
    flood(&db, flooder, DUNE, 50).await;

    let page = service.film_reviews(None, DUNE, 1).await.unwrap();
    assert_eq!(texts(&page.reviews.items), vec!["Flood 49.", "Real."]);
    assert!(!page.reviews.has_more);
}
