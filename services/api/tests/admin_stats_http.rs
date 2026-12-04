//! FR-04.7 acceptance through the wired application (ADR 0026): with seeded records, every
//! count of `GET /api/admin/statistics` equals the number of seeded records.

use std::net::IpAddr;
use std::sync::Arc;

use api::AppState;
use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use identity::{LoginInput, mail::MemoryMailer, testing};
use kernel::Role;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

const PASSWORD: &str = "correct horse battery staple";

/// Seeds the records of every area by SQL: 4 logged films, 2 reviews (and a removed one),
/// 2 rooms (and a conversation, a closed room and a removed one), 2 Movie Nights and 1 Film Event (and a
/// removed one of each), 3 reports on one item.
async fn seed(db: &PgPool, user: Uuid) {
    let statements = [
        "INSERT INTO catalog.films (id, title, original_title) VALUES (1, 'Stalker', 'Stalker')",
        "INSERT INTO profile.diary_entries (id, user_id, film_id, watched_on)
         SELECT gen_random_uuid(), $1, 1, current_date FROM generate_series(1, 4)",
        "INSERT INTO profile.reviews (id, entry_id, body, removed_at)
         SELECT gen_random_uuid(), id, 'Slow and quiet.',
                CASE WHEN row_number() OVER (ORDER BY id) = 3 THEN now() END
           FROM profile.diary_entries WHERE user_id = $1 LIMIT 3",
        "INSERT INTO chat.rooms (id, kind, name, closed_at, removed_at) VALUES
            (gen_random_uuid(), 'public', 'Horror Thursdays', NULL, NULL),
            (gen_random_uuid(), 'private', 'Slow Cinema Club', NULL, NULL),
            (gen_random_uuid(), 'direct', NULL, NULL, NULL),
            (gen_random_uuid(), 'private', 'Empty now', now(), NULL),
            (gen_random_uuid(), 'public', 'Betting tips', now(), now())",
        "INSERT INTO screenings.movie_nights
                (id, room_id, created_by_name, starts_at, voting_deadline, removed_at)
         SELECT gen_random_uuid(), gen_random_uuid(), 'ada', now() + interval '2 days',
                now() + interval '1 day', CASE WHEN n = 3 THEN now() END
           FROM generate_series(1, 3) n",
        "INSERT INTO screenings.film_events
                (id, room_id, created_by_name, film_id, starts_at, venue_name, venue_address,
                 removed_at)
         SELECT gen_random_uuid(), gen_random_uuid(), 'ada', 1, now() + interval '2 days',
                'Moda Hall', 'Moda, Istanbul', CASE WHEN n = 2 THEN now() END
           FROM generate_series(1, 2) n",
        "INSERT INTO moderation.queue_items (id, kind, target_id, author_name, text)
         VALUES ('00000000-0000-7000-8000-000000000001', 'message', gen_random_uuid(),
                 'spammer', 'Win big')",
        "INSERT INTO moderation.reports (id, item_id, reporter_name, reason, text)
         SELECT gen_random_uuid(), '00000000-0000-7000-8000-000000000001', 'r' || n, 'spam',
                'Win big'
           FROM generate_series(1, 3) n",
    ];
    for statement in statements {
        let query = sqlx::query(statement);
        let query = if statement.contains("$1") {
            query.bind(user)
        } else {
            query
        };
        query.execute(db).await.unwrap();
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn every_count_equals_the_seeded_records(db: PgPool) {
    let mailer = Arc::new(MemoryMailer::default());
    let state = AppState::new(db.clone(), testing::test_config(), mailer.clone());
    let admin = testing::register_and_verify(
        &state.identity,
        &mailer,
        "boss@solaris.test",
        "boss",
        PASSWORD,
    )
    .await;
    testing::set_role(&db, admin, Role::Admin).await;
    let token = state
        .identity
        .login(LoginInput {
            email: "boss@solaris.test".to_owned(),
            password: PASSWORD.to_owned(),
            user_agent: None,
            ip: IpAddr::from([10, 0, 0, 1]),
        })
        .await
        .unwrap()
        .access_token;
    let ada = testing::user(&db).await;
    seed(&db, ada.0).await;

    let response = api::app(state)
        .oneshot(
            Request::get("/api/admin/statistics")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        body,
        json!({
            "users": 2,
            "logged_films": 4,
            "reviews": 2,
            "rooms": 2,
            "movie_nights": 2,
            "film_events": 1,
            "reports": 3,
        })
    );
}
