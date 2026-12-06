//! F3: deleting an account reaches every area's data (WBS-17.3; plan
//! `docs/testing/integration-tests.md`; FR-01.7, ADR 0023). After `DELETE /api/auth/account`
//! the user's cinema, reviews and ratings are gone from every page, no table in any area still
//! holds the user's id, and a new account with the freed username starts empty.

mod common;

use axum::http::StatusCode;
use common::{PASSWORD, TestApp, User, expect, expect_error};
use kernel::{Actor, Role, SessionId, UserId};
use recommender::MatchRequestOutcome;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const DUNE: i64 = 438_631;
const ARRIVAL: i64 = 329_865;

/// Every `uuid` column of the area schemas that still holds `user`, as `schema.table.column`.
async fn columns_holding(db: &PgPool, user: UserId) -> Vec<String> {
    let columns: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT table_schema::text, table_name::text, column_name::text
         FROM information_schema.columns
         WHERE data_type = 'uuid'
           AND table_schema NOT IN ('pg_catalog', 'information_schema', 'public')
           AND table_schema NOT LIKE 'pg\\_%'
         ORDER BY 1, 2, 3",
    )
    .fetch_all(db)
    .await
    .unwrap();
    assert!(
        columns.len() > 10,
        "the area schemas are there: {columns:?}"
    );
    let mut holding = Vec::new();
    for (schema, table, column) in columns {
        // Identifiers from the catalogue of this test database, not from a client.
        let sql = format!(r#"SELECT count(*) FROM "{schema}"."{table}" WHERE "{column}" = $1"#);
        let count: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(user.0)
            .fetch_one(db)
            .await
            .unwrap();
        if count > 0 {
            holding.push(format!("{schema}.{table}.{column}"));
        }
    }
    holding
}

/// Ada uses every profile feature and reports Bob.
async fn ada_uses_everything(app: &TestApp, ada: &User, bob: &User) -> (String, String) {
    let review = app.review(ada, DUNE, "Quiet and huge.").await;
    app.rate(ada, ARRIVAL, 5.0).await;
    let added = app
        .put(&format!("/api/watchlist/{ARRIVAL}"), ada.bearer(), None)
        .await;
    expect(&added, StatusCode::NO_CONTENT);
    let list = app.list(ada, "Desert films", &[DUNE, ARRIVAL]).await;
    let favorites = app
        .put(
            "/api/profiles/me/favorites",
            ada.bearer(),
            Some(json!({"films": [DUNE]})),
        )
        .await;
    expect(&favorites, StatusCode::NO_CONTENT);
    let about = app
        .put(
            "/api/profiles/me/about",
            ada.bearer(),
            Some(json!({"display_name": "Ada L.", "bio": "Sci-fi only."})),
        )
        .await;
    expect(&about, StatusCode::OK);
    let photo = app
        .put_bytes(
            "/api/profiles/me/photo",
            ada.bearer(),
            profile::photo_samples::png(64, 64, "ada"),
        )
        .await;
    assert!(photo.is_success(), "{photo}");
    let privacy = app
        .patch(
            "/api/users/me/privacy",
            ada.bearer(),
            json!({"watchlist": "matches_only"}),
        )
        .await;
    expect(&privacy, StatusCode::OK);
    let reported = app
        .post(
            "/api/reports",
            ada.bearer(),
            json!({"target": {"kind": "user", "id": bob.id}, "reason": "spam"}),
        )
        .await;
    expect(&reported, StatusCode::NO_CONTENT);
    (review, list)
}

/// Ada and Bob rate ten more films, the recommender fits its model (a `user_vectors` row for
/// each) and Ada asks Bob for a match (a `match_requests` row). Matches have no route yet (#94),
/// so the request is a setup step through the service.
async fn ada_uses_the_recommender(app: &TestApp, ada: &User, bob: &User) {
    let titles: Vec<String> = (1..=10).map(|f| format!("Film {f}")).collect();
    let films: Vec<(i64, &str)> = (1..=10).zip(titles.iter().map(String::as_str)).collect();
    app.films(&films).await;
    for film in 1..=10 {
        app.rate(ada, film, if film <= 5 { 4.5 } else { 1.5 }).await;
        app.rate(bob, film, if film <= 5 { 4.0 } else { 2.0 }).await;
    }
    app.state.recommender.recompute_twins().await.unwrap();
    let actor = Actor {
        id: ada.id,
        role: Role::User,
        session: SessionId(Uuid::now_v7()),
    };
    let requested = app
        .state
        .recommender
        .request_match(&actor, bob.id)
        .await
        .unwrap();
    assert_eq!(requested, MatchRequestOutcome::Requested);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_deleted_account_leaves_no_data_in_any_area(db: PgPool) {
    let app = TestApp::new(db);
    app.films(&[(DUNE, "Dune"), (ARRIVAL, "Arrival")]).await;
    let ada = app.user("ada").await;
    let bob = app.user("bob").await;
    let deniz = app.user_with_role("deniz", Role::Moderator).await;
    app.rate(&bob, DUNE, 3.0).await;
    let (review, list) = ada_uses_everything(&app, &ada, &bob).await;
    ada_uses_the_recommender(&app, &ada, &bob).await;
    // Bob reports Ada's review and Ada herself before she leaves (before her block).
    for target in [
        json!({"kind": "review", "id": review}),
        json!({"kind": "user", "id": ada.id}),
    ] {
        let reported = app
            .post(
                "/api/reports",
                bob.bearer(),
                json!({"target": target, "reason": "spoiler"}),
            )
            .await;
        expect(&reported, StatusCode::NO_CONTENT);
    }
    app.block(&ada, &bob).await;
    let film = app.get(&format!("/api/films/{DUNE}/reviews"), None).await;
    assert_eq!(film.1["rating_count"], 2, "{}", film.1);
    let before = columns_holding(&app.db, ada.id).await;
    for column in [
        "profile.ratings.user_id",
        "recommender.user_vectors.user_id",
        "recommender.match_requests.requester_id",
        "moderation.queue_items.target_id",
    ] {
        assert!(
            before.iter().any(|held| held == column),
            "{column}: {before:?}"
        );
    }

    let deleted = app
        .call(
            axum::http::Method::DELETE,
            "/api/auth/account",
            ada.bearer(),
            Some(json!({"password": PASSWORD})),
        )
        .await;
    expect(&deleted, StatusCode::NO_CONTENT);

    // No area keeps her id, except the queue item that reports her account: a reported user
    // cannot erase the evidence by deleting the account (moderation design, ADR 0020, SEC-ID-04).
    assert_eq!(
        columns_holding(&app.db, ada.id).await,
        ["moderation.queue_items.target_id"]
    );

    // Her cinema, list and photo are gone; the film page no longer counts her.
    for uri in [
        "/api/profiles/ada".to_owned(),
        "/api/profiles/ada/diary".to_owned(),
        "/api/profiles/ada/photo".to_owned(),
        format!("/api/lists/{list}"),
    ] {
        let answer = app.get(&uri, bob.bearer()).await;
        expect_error(&answer, StatusCode::NOT_FOUND, "not_found");
    }
    let film = app.get(&format!("/api/films/{DUNE}/reviews"), None).await;
    expect(&film, StatusCode::OK);
    assert_eq!(film.1["rating_count"], 1, "{}", film.1);
    assert_eq!(film.1["average_rating"], 3.0, "{}", film.1);
    assert_eq!(film.1["reviews"], json!([]), "{}", film.1);

    // Her old token is dead.
    let me = app.get("/api/auth/me", ada.bearer()).await;
    expect_error(&me, StatusCode::UNAUTHORIZED, "unauthorized");

    // The queue items about her keep her name only (contract: `author_id` is `null`).
    for kind in ["review", "user"] {
        let page = app
            .get(
                &format!("/api/moderation/queue?kind={kind}"),
                deniz.bearer(),
            )
            .await;
        expect(&page, StatusCode::OK);
        let items = page.1["items"].as_array().unwrap();
        let hers: Vec<&Value> = items
            .iter()
            .filter(|item| item["author_name"] == "ada")
            .collect();
        assert_eq!(hers.len(), 1, "{kind}: {items:?}");
        assert_eq!(hers[0]["author_id"], Value::Null, "{kind}: {items:?}");
    }

    // Bob, whom she had blocked, sees the new "ada": an empty cinema, not the old one.
    let _new_ada = app.user("ada").await;
    let lobby = app.get("/api/profiles/ada", bob.bearer()).await;
    expect(&lobby, StatusCode::OK);
    assert_eq!(lobby.1["display_name"], Value::Null, "{}", lobby.1);
    assert_eq!(lobby.1["bio"], Value::Null, "{}", lobby.1);
    assert_eq!(lobby.1["photo_version"], Value::Null, "{}", lobby.1);
    assert_eq!(lobby.1["favorites"], json!([]), "{}", lobby.1);
    for (uri, field) in [
        ("/api/profiles/ada/diary", "entries"),
        ("/api/profiles/ada/watchlist", "films"),
        ("/api/profiles/ada/lists", "lists"),
    ] {
        let answer = app.get(uri, bob.bearer()).await;
        expect(&answer, StatusCode::OK);
        assert_eq!(answer.1[field], json!([]), "{uri}: {}", answer.1);
    }
}
