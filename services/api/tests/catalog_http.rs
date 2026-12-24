//! The catalog routes over HTTP (WBS-5.2): anonymous, JSON answers, and `404` / `422` in the
//! error contract.

use std::sync::Arc;

use api::AppState;
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

async fn get(db: &PgPool, uri: &str) -> (StatusCode, Value) {
    let state = AppState::new(
        db.clone(),
        identity::testing::test_config(),
        Arc::new(identity::mail::MemoryMailer::default()),
    );
    let response = api::app(state)
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

async fn seed(db: &PgPool) {
    sqlx::raw_sql(
        "INSERT INTO catalog.genres (id, name) VALUES (878, 'Bilim-Kurgu');
         INSERT INTO catalog.films (id, title, original_title, release_date, genre_ids, popularity)
         VALUES (27205, 'Başlangıç', 'Inception', '2010-07-15', '{878}', 80);
         INSERT INTO catalog.film_details (film_id, overview, permanent)
         VALUES (27205, 'Rüya hırsızı Cobb...', true);
         INSERT INTO catalog.people (id, name) VALUES (525, 'Christopher Nolan');
         INSERT INTO catalog.credits (id, film_id, person_id, kind, department, job)
         VALUES ('d1', 27205, 525, 'crew', 'Directing', 'Director');
         INSERT INTO catalog.providers (id, name) VALUES (8, 'Netflix');
         INSERT INTO catalog.film_providers (film_id, country, kind, provider_id)
         VALUES (27205, 'TR', 'stream', 8);",
    )
    .execute(db)
    .await
    .unwrap();
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_routes_answer_without_a_token(db: PgPool) {
    seed(&db).await;

    let (status, body) = get(&db, "/api/films?q=incep&genre=878&year_from=2010").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["films"][0]["id"], 27205);
    assert_eq!(body["films"][0]["genres"][0], "Bilim-Kurgu");
    assert_eq!(body["page"], 1);
    assert_eq!(body["has_more"], false);

    let (status, body) = get(&db, "/api/people?q=nolan&role=actor").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_array().unwrap().len(), 0);
    let (status, body) = get(&db, "/api/people?q=nolan").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body[0]["name"], "Christopher Nolan");

    let (status, body) = get(&db, "/api/films/27205").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["film"]["directors"][0]["id"], 525);
    assert_eq!(body["details"]["overview"], "Rüya hırsızı Cobb...");
    assert_eq!(body["details"]["platforms"][0]["key"], "netflix");
    assert_eq!(
        body["details"]["platforms"][0]["search_url"],
        "https://www.netflix.com/search?q=Ba%C5%9Flang%C4%B1%C3%A7"
    );

    let (status, body) = get(&db, "/api/films/27205?country=DE").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["details"]["platforms"], serde_json::json!([]));

    let (status, body) = get(&db, "/api/people/525").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["directed"][0]["original_title"], "Inception");

    let (status, body) = get(&db, "/api/genres").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body[0]["name"], "Bilim-Kurgu");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn bad_ids_are_not_found_and_bad_parameters_are_validation_errors(db: PgPool) {
    seed(&db).await;

    for uri in [
        "/api/films/42",
        "/api/films/abc",
        "/api/films/-1",
        "/api/people/42",
    ] {
        let (status, body) = get(&db, uri).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(body["error"]["code"], "not_found", "{uri}");
    }

    for uri in [
        "/api/films?page=0",
        "/api/films?year_from=abc",
        "/api/films?genre=x",
        "/api/films/27205?country=tr",
        "/api/people",
        "/api/people?q=",
        // BG-CAT-03/04/05: closed values only.
        "/api/films?sort=random",
        "/api/films?genre_match=some",
        "/api/people?q=nolan&role=writer",
    ] {
        let (status, body) = get(&db, uri).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{uri}");
        assert_eq!(body["error"]["code"], "validation", "{uri}");
    }
}

/// "Coming Soon" over HTTP (FR-06.2–FR-06.5): public, in the error contract, and a film is
/// listed on its release day in Istanbul and gone the next day.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_upcoming_list_answers_without_a_token(db: PgPool) {
    let today = catalog::today_in_istanbul();
    let yesterday = today.previous_day().unwrap();
    let next_week = today.saturating_add(time::Duration::days(7));
    for (id, date) in [(1_i64, today), (2, yesterday), (3, next_week)] {
        sqlx::query(
            "INSERT INTO catalog.films (id, title, original_title, release_date, genre_ids)
             VALUES ($1, 'Film', 'Film', $2, '{878}')",
        )
        .bind(id)
        .bind(date)
        .execute(&db)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO catalog.upcoming_films (film_id, listed, added_by_sync, last_listed_on)
             VALUES ($1, true, true, $2)",
        )
        .bind(id)
        .bind(today)
        .execute(&db)
        .await
        .unwrap();
    }

    let (status, body) = get(&db, "/api/releases/upcoming?genre=878").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["films"][0]["id"], 1);
    assert_eq!(body["films"][0]["release_date"], today.to_string());
    assert_eq!(body["films"][0]["turkish_date"], false);
    assert_eq!(body["films"][1]["id"], 3);
    assert_eq!(body["films"].as_array().unwrap().len(), 2);
    assert_eq!(body["page"], 1);
    assert_eq!(body["has_more"], false);

    let (status, body) = get(&db, "/api/releases/upcoming?page=0").await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["error"]["code"], "validation");
}

// --- `upcoming` on the film page (BG-CAT-01, W-FILM-01, UI-044) ----------------------------

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn upcoming_is_false_on_release_day_and_after(db: PgPool) {
    let today = catalog::today_in_istanbul();
    for (id, date, upcoming) in [
        (1, Some(today + time::Duration::days(30)), true),
        (2, Some(today), false),
        (3, Some(today - time::Duration::days(1)), false),
        (4, None, false),
    ] {
        sqlx::query(
            "INSERT INTO catalog.films (id, title, original_title, release_date)
             VALUES ($1, 'Film', 'Film', $2)",
        )
        .bind(id)
        .bind(date)
        .execute(&db)
        .await
        .unwrap();
        let (status, body) = get(&db, &format!("/api/films/{id}")).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["film"]["upcoming"], upcoming, "{date:?}");
        assert_eq!(
            body["film"]["release_date"],
            date.map_or(Value::Null, |date| Value::String(date.to_string()))
        );
    }
}

/// The film page of a film that is not out says when it comes (FR-06.3); other films do not.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_film_page_names_an_upcoming_release(db: PgPool) {
    seed(&db).await;
    let (_, body) = get(&db, "/api/films/27205").await;
    assert!(body["upcoming"].is_null());

    let date = catalog::today_in_istanbul().saturating_add(time::Duration::days(7));
    sqlx::query("UPDATE catalog.films SET release_date = $1 WHERE id = 27205")
        .bind(date)
        .execute(&db)
        .await
        .unwrap();
    let (status, body) = get(&db, "/api/films/27205").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["upcoming"]["release_date"], date.to_string());
    assert_eq!(body["upcoming"]["turkish_date"], false);
    assert_eq!(body["upcoming"]["released"], false);
}
