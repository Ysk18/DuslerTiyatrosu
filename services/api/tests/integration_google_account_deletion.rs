//! F3 for a Google-only account (WBS-17.3; plan `docs/testing/integration-tests.md`, "Flows
//! still to land", #151 row): an account made with Google sign-in, which has no password,
//! confirms `DELETE /api/auth/account` with a fresh Google ID token of its own Google account
//! (spec §6.1, auth-google). Then the same checks as `integration_account_deletion.rs` hold: no
//! area keeps the user's id except the report of the account itself (ADR 0020, SEC-ID-04); the
//! cinema, review and rating are gone; the queue keeps the name. Signing in with the same Google
//! account afterwards is refused for 30 days (SR-29), then makes a new, empty account.

mod common;

use axum::http::{Method, StatusCode};
use common::{TestApp, User, columns_holding, expect, expect_error};
use identity::testing::google_token;
use kernel::{Role, UserId};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const SUB: &str = "110169484474386276334";
const GMAIL: &str = "ece@gmail.test";
const DUNE: i64 = 438_631;
const ARRIVAL: i64 = 329_865;

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_deleted_google_only_account_leaves_no_data_in_any_area(db: PgPool) {
    let (app, keys) = TestApp::with_google(db);
    app.films(&[(DUNE, "Dune"), (ARRIVAL, "Arrival")]).await;
    let bob = app.user("bob").await;
    let deniz = app.user_with_role("deniz", Role::Moderator).await;

    // Ece joins with Google only (no password) and uses her cinema.
    let signed_in = app.google_sign_in(&keys, SUB, GMAIL).await;
    assert_eq!(signed_in["created"], true, "{signed_in}");
    assert_eq!(signed_in["user"]["has_password"], false, "{signed_in}");
    let name = signed_in["user"]["username"].as_str().unwrap().to_owned();
    let ece = User {
        id: UserId(signed_in["user"]["id"].as_str().unwrap().parse().unwrap()),
        name: name.clone(),
        token: signed_in["access_token"].as_str().unwrap().to_owned(),
    };
    let review = app.review(&ece, DUNE, "Quiet and huge.").await;
    app.rate(&ece, ARRIVAL, 5.0).await;
    let list = app.list(&ece, "Desert", &[DUNE]).await;
    for (uri, body) in [
        ("/api/profiles/me/favorites", json!({"films": [DUNE]})),
        (
            "/api/profiles/me/about",
            json!({"display_name": "Ece", "bio": "Desert films."}),
        ),
    ] {
        let answer = app.put(uri, ece.bearer(), Some(body)).await;
        assert!(answer.0.is_success(), "{uri}: {}", answer.1);
    }
    app.rate(&bob, DUNE, 3.0).await;
    for target in [
        json!({"kind": "review", "id": review}),
        json!({"kind": "user", "id": ece.id.0}),
    ] {
        let reported = app
            .post(
                "/api/reports",
                bob.bearer(),
                json!({"target": target, "reason": "spam"}),
            )
            .await;
        expect(&reported, StatusCode::NO_CONTENT);
    }
    app.block(&ece, &bob).await;

    // A Google token of another Google account does not confirm; nothing is deleted.
    let other = json!({"google_id_token": google_token(&keys, "999", "someone@gmail.test")});
    let refused = app
        .call(
            Method::DELETE,
            "/api/auth/account",
            ece.bearer(),
            Some(other),
        )
        .await;
    expect_error(&refused, StatusCode::UNPROCESSABLE_ENTITY, "validation");
    let lobby = app.get(&format!("/api/profiles/{name}"), None).await;
    expect(&lobby, StatusCode::OK);

    // Her own fresh Google token does.
    let confirm = json!({"google_id_token": google_token(&keys, SUB, GMAIL)});
    let deleted = app
        .call(
            Method::DELETE,
            "/api/auth/account",
            ece.bearer(),
            Some(confirm),
        )
        .await;
    expect(&deleted, StatusCode::NO_CONTENT);

    // No area keeps her id (her Google link included), except the report of her account.
    assert_eq!(
        columns_holding(&app.db, ece.id).await,
        ["moderation.queue_items.target_id"]
    );
    for uri in [
        format!("/api/profiles/{name}"),
        format!("/api/profiles/{name}/diary"),
        format!("/api/lists/{list}"),
    ] {
        let answer = app.get(&uri, bob.bearer()).await;
        expect_error(&answer, StatusCode::NOT_FOUND, "not_found");
    }
    let page = app.get(&format!("/api/films/{DUNE}/reviews"), None).await;
    assert_eq!(page.1["rating_count"], 1, "{}", page.1);
    assert_eq!(page.1["reviews"], json!([]), "{}", page.1);
    let me = app.get("/api/auth/me", ece.bearer()).await;
    expect_error(&me, StatusCode::UNAUTHORIZED, "unauthorized");
    for kind in ["review", "user"] {
        let queue = app
            .get(
                &format!("/api/moderation/queue?kind={kind}"),
                deniz.bearer(),
            )
            .await;
        expect(&queue, StatusCode::OK);
        let items = queue.1["items"].as_array().unwrap();
        assert_eq!(items.len(), 1, "{kind}: {items:?}");
        assert_eq!(items[0]["author_name"], name.as_str(), "{kind}: {items:?}");
        assert_eq!(items[0]["author_id"], Value::Null, "{kind}: {items:?}");
    }

    // The same Google account cannot sign up again for 30 days (SR-29, ADR 0036).
    let refused = app
        .post(
            "/api/auth/google",
            None,
            json!({ "id_token": google_token(&keys, SUB, GMAIL) }),
        )
        .await;
    expect_error(&refused, StatusCode::CONFLICT, "conflict");
    sqlx::query(
        "UPDATE identity.deletion_tombstones SET deleted_at = deleted_at - interval '31 days'",
    )
    .execute(&app.db)
    .await
    .unwrap();

    // Then it signs in again: a new, empty account, not the old one.
    let again = app.google_sign_in(&keys, SUB, GMAIL).await;
    assert_eq!(again["created"], true, "{again}");
    let new_id: Uuid = again["user"]["id"].as_str().unwrap().parse().unwrap();
    assert_ne!(new_id, ece.id.0);
    let new_name = again["user"]["username"].as_str().unwrap();
    let diary = app
        .get(&format!("/api/profiles/{new_name}/diary"), bob.bearer())
        .await;
    expect(&diary, StatusCode::OK);
    assert_eq!(diary.1["entries"], json!([]), "{}", diary.1);
}
