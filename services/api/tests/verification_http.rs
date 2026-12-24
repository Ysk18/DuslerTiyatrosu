//! Verified accounts over HTTP (T-03, WBS-3.1; FR-03.1–FR-03.3, FR-03.5; SEC-VER-01, SEC-VER-03).
//! Design: `docs/superpowers/specs/2026-11-16-identity-verified-accounts-design.md` §5.
//! Requests without a token are covered by `protected_routes.rs`.

use std::{net::IpAddr, sync::Arc};

use api::AppState;
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use identity::{LoginInput, mail::MemoryMailer, testing};
use kernel::{DomainEvent, Role, UserId, VerificationDecision};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

const PASSWORD: &str = "correct horse battery staple";

struct TestApp {
    app: Router,
    state: AppState,
    mailer: Arc<MemoryMailer>,
}

impl TestApp {
    fn new(db: PgPool) -> Self {
        let mailer = Arc::new(MemoryMailer::default());
        let state = AppState::new(db, testing::test_config(), mailer.clone());
        Self {
            app: api::app(state.clone()),
            state,
            mailer,
        }
    }

    /// A verified account with `role`; returns its id and an access token.
    async fn user(&self, name: &str, role: Role) -> (UserId, String) {
        let email = format!("{name}@solaris.test");
        let id = testing::register_and_verify(
            &self.state.identity,
            &self.mailer,
            &email,
            name,
            PASSWORD,
        )
        .await;
        testing::set_role(&self.state.db, id, role).await;
        let tokens = self
            .state
            .identity
            .login(LoginInput {
                email,
                password: PASSWORD.into(),
                user_agent: None,
                ip: IpAddr::from([10, 0, 0, 1]),
            })
            .await
            .unwrap();
        (id, tokens.access_token)
    }

    async fn call(
        &self,
        method: &str,
        uri: &str,
        token: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut request = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::AUTHORIZATION, format!("Bearer {token}"));
        let body = match body {
            Some(value) => {
                request = request.header(header::CONTENT_TYPE, "application/json");
                Body::from(value.to_string())
            }
            None => Body::empty(),
        };
        let response = self
            .app
            .clone()
            .oneshot(request.body(body).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let value = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap()
        };
        (status, value)
    }

    /// `token`'s user applies with a valid form; returns the application id.
    async fn apply(&self, token: &str) -> String {
        let (status, body) = self
            .call(
                "POST",
                "/api/verification/applications",
                token,
                Some(form()),
            )
            .await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        body["id"].as_str().unwrap().to_owned()
    }

    async fn is_verified(&self, user: UserId) -> bool {
        self.state
            .verification
            .is_verified(&[user])
            .await
            .unwrap()
            .contains(&user)
    }
}

fn form() -> Value {
    json!({
        "account_type": "film_club",
        "description": "Kadraj is the student film club of the university since 2015.",
        "link": "https://kadraj.example.org"
    })
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn an_application_is_stored_as_pending_and_shown_to_the_applicant(db: PgPool) {
    let app = TestApp::new(db);
    let (_, club) = app.user("kadraj", Role::User).await;

    let (status, me) = app.call("GET", "/api/verification/me", &club, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me, json!({ "application": null }));

    let (status, sent) = app
        .call(
            "POST",
            "/api/verification/applications",
            &club,
            Some(form()),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{sent}");
    assert_eq!(sent["status"], "pending");
    assert_eq!(sent["account_type"], "film_club");

    let (status, me) = app.call("GET", "/api/verification/me", &club, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["application"]["id"], sent["id"]);
    assert_eq!(me["application"]["status"], "pending");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn an_invalid_form_names_the_field_and_stores_nothing(db: PgPool) {
    let app = TestApp::new(db);
    let (_, club) = app.user("kadraj", Role::User).await;

    // The message starts with the field it refuses (#458): the clients mark that field.
    for (bad, field) in [
        (
            json!({ "account_type": "film_club", "description": "too short", "link": "https://kadraj.example.org" }),
            "Description ",
        ),
        (
            json!({ "account_type": "film_club", "description": "Kadraj is the student film club of the university.\u{7}", "link": "https://kadraj.example.org" }),
            "Description ",
        ),
        (
            json!({ "account_type": "film_club", "description": "Kadraj is the student film club of the university.", "link": "http://kadraj.example.org" }),
            "Link ",
        ),
        (
            json!({ "account_type": "film_club", "description": "Kadraj is the student film club of the university.", "link": "https://real.org@evil.example" }),
            "Link ",
        ),
    ] {
        let (status, body) = app
            .call("POST", "/api/verification/applications", &club, Some(bad))
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
        assert_eq!(body["error"]["code"], "validation");
        let message = body["error"]["message"].as_str().unwrap();
        assert!(message.starts_with(field), "{message}");
    }
    let (_, me) = app.call("GET", "/api/verification/me", &club, None).await;
    assert_eq!(me, json!({ "application": null }));
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_second_application_while_one_is_pending_is_refused(db: PgPool) {
    let app = TestApp::new(db);
    let (_, club) = app.user("kadraj", Role::User).await;
    app.apply(&club).await;

    let (status, body) = app
        .call(
            "POST",
            "/api/verification/applications",
            &club,
            Some(form()),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn only_admins_reach_the_admin_routes(db: PgPool) {
    let app = TestApp::new(db);
    let (club_id, club) = app.user("kadraj", Role::User).await;
    let (_, moderator) = app.user("cem", Role::Moderator).await;
    let id = app.apply(&club).await;

    for token in [&club, &moderator] {
        for (method, uri, body) in [
            (
                "GET",
                "/api/admin/verification/applications".to_owned(),
                None,
            ),
            (
                "GET",
                format!("/api/admin/verification/applications/{id}"),
                None,
            ),
            (
                "POST",
                format!("/api/admin/verification/applications/{id}/approve"),
                None,
            ),
            (
                "POST",
                format!("/api/admin/verification/applications/{id}/reject"),
                Some(json!({})),
            ),
            // A body that does not parse still gets 403: the role is checked first.
            (
                "POST",
                format!("/api/admin/verification/applications/{id}/reject"),
                Some(json!("not a reject request")),
            ),
            (
                "POST",
                format!("/api/admin/users/{}/revoke-verification", club_id.0),
                None,
            ),
            // A revocation with its reason still gets 403 from a non-admin.
            (
                "POST",
                format!("/api/admin/users/{}/revoke-verification", club_id.0),
                Some(json!({"reason": "The club website no longer links to this account."})),
            ),
        ] {
            let (status, answer) = app.call(method, &uri, token, body).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{method} {uri}: {answer}");
        }
    }
    assert!(
        !app.is_verified(club_id).await,
        "a refused approval changed nothing"
    );
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn an_admin_approves_and_the_applicant_gets_the_blue_tick(db: PgPool) {
    let app = TestApp::new(db);
    let (club_id, club) = app.user("kadraj", Role::User).await;
    let (_, admin) = app.user("selin", Role::Admin).await;
    let id = app.apply(&club).await;

    let (status, list) = app
        .call("GET", "/api/admin/verification/applications", &admin, None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list["applications"].as_array().unwrap().len(), 1);
    assert_eq!(list["applications"][0]["id"], id.as_str());
    assert_eq!(list["applications"][0]["user"], club_id.0.to_string());

    let (status, one) = app
        .call(
            "GET",
            &format!("/api/admin/verification/applications/{id}"),
            &admin,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(one["description"], form()["description"]);

    let (status, decided) = app
        .call(
            "POST",
            &format!("/api/admin/verification/applications/{id}/approve"),
            &admin,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{decided}");
    assert_eq!(decided["status"], "approved");
    assert_eq!(decided["decided_by_name"], "selin");
    assert!(app.is_verified(club_id).await);

    // The applicant sees the decision, but not which admin made it (design §6).
    let (_, me) = app.call("GET", "/api/verification/me", &club, None).await;
    assert_eq!(me["application"]["status"], "approved");
    let fields = me["application"].as_object().unwrap();
    assert!(!fields.contains_key("decided_by"), "{me}");
    assert!(!fields.contains_key("decided_by_name"), "{me}");
    assert!(!fields.contains_key("user"), "{me}");

    // The list holds pending applications only.
    let (_, list) = app
        .call("GET", "/api/admin/verification/applications", &admin, None)
        .await;
    assert_eq!(list["applications"], json!([]));

    // A second decision changes nothing (V9).
    let (status, _) = app
        .call(
            "POST",
            &format!("/api/admin/verification/applications/{id}/reject"),
            &admin,
            Some(json!({})),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(app.is_verified(club_id).await);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_rejection_reason_reaches_the_applicant(db: PgPool) {
    let app = TestApp::new(db);
    let (club_id, club) = app.user("kadraj", Role::User).await;
    let (_, admin) = app.user("selin", Role::Admin).await;
    let id = app.apply(&club).await;

    let reason = "Please link the club's page on the university website.";
    let (status, decided) = app
        .call(
            "POST",
            &format!("/api/admin/verification/applications/{id}/reject"),
            &admin,
            Some(json!({ "reason": reason })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{decided}");
    assert!(!app.is_verified(club_id).await);

    let (_, me) = app.call("GET", "/api/verification/me", &club, None).await;
    assert_eq!(me["application"]["status"], "rejected");
    assert_eq!(me["application"]["rejection_reason"], reason);

    // After a rejection the user may apply again at once (V3).
    app.apply(&club).await;
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_too_long_rejection_reason_is_refused(db: PgPool) {
    let app = TestApp::new(db);
    let (_, club) = app.user("kadraj", Role::User).await;
    let (_, admin) = app.user("selin", Role::Admin).await;
    let id = app.apply(&club).await;

    let (status, _) = app
        .call(
            "POST",
            &format!("/api/admin/verification/applications/{id}/reject"),
            &admin,
            Some(json!({ "reason": "x".repeat(501) })),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (_, me) = app.call("GET", "/api/verification/me", &club, None).await;
    assert_eq!(me["application"]["status"], "pending");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn an_admin_cannot_decide_on_their_own_application(db: PgPool) {
    let app = TestApp::new(db);
    let (admin_id, admin) = app.user("selin", Role::Admin).await;
    let id = app.apply(&admin).await;

    let (status, _) = app
        .call(
            "POST",
            &format!("/api/admin/verification/applications/{id}/approve"),
            &admin,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert!(!app.is_verified(admin_id).await);
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_revoked_blue_tick_shows_as_revoked_and_the_user_may_apply_again(db: PgPool) {
    let app = TestApp::new(db);
    let (club_id, club) = app.user("kadraj", Role::User).await;
    let (_, admin) = app.user("selin", Role::Admin).await;
    let id = app.apply(&club).await;
    app.call(
        "POST",
        &format!("/api/admin/verification/applications/{id}/approve"),
        &admin,
        None,
    )
    .await;

    let revoke = format!("/api/admin/users/{}/revoke-verification", club_id.0);
    // The reason is required (W-ADMIN-07): no body, no reason or a blank one is 422 and the
    // tick stays.
    for body in [None, Some(json!({})), Some(json!({"reason": "  "}))] {
        let (status, answer) = app.call("POST", &revoke, &admin, body.clone()).await;
        assert_eq!(
            status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{body:?}: {answer}"
        );
        assert_eq!(answer["error"]["code"], "validation");
        assert!(app.is_verified(club_id).await, "{body:?} changed nothing");
    }
    let reason = json!({"reason": "The club website no longer links to this account."});
    let (status, _) = app
        .call("POST", &revoke, &admin, Some(reason.clone()))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(!app.is_verified(club_id).await);

    let (_, me) = app.call("GET", "/api/verification/me", &club, None).await;
    assert_eq!(me["application"]["status"], "revoked");
    assert_eq!(
        me["application"]["revocation_reason"],
        "The club website no longer links to this account."
    );
    assert!(me["application"]["revoked_at"].is_string());

    // Revoking a user who is not verified is not found (UC-03.2 E1).
    let (status, _) = app.call("POST", &revoke, &admin, Some(reason)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    app.apply(&club).await;
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn unknown_and_malformed_ids_are_not_found(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.user("selin", Role::Admin).await;
    let unknown = Uuid::now_v7();

    for (method, uri) in [
        (
            "GET",
            format!("/api/admin/verification/applications/{unknown}"),
        ),
        (
            "POST",
            format!("/api/admin/verification/applications/{unknown}/approve"),
        ),
        (
            "GET",
            "/api/admin/verification/applications/not-a-uuid".to_owned(),
        ),
        (
            "POST",
            "/api/admin/verification/applications/not-a-uuid/approve".to_owned(),
        ),
        (
            "POST",
            "/api/admin/users/not-a-uuid/revoke-verification".to_owned(),
        ),
    ] {
        let (status, body) = app.call(method, &uri, &admin, None).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{method} {uri}: {body}");
        assert_eq!(body["error"]["code"], "not_found");
    }
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_pending_list_is_paged(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.user("selin", Role::Admin).await;
    let (_, club) = app.user("kadraj", Role::User).await;
    app.apply(&club).await;

    let (status, second) = app
        .call(
            "GET",
            "/api/admin/verification/applications?page=1",
            &admin,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(second["applications"], json!([]));
    assert_eq!(second["page_size"], identity::PENDING_PAGE_SIZE);
}

/// BG-STAFF-01 (W-ADMIN-01 tile, W-ADMIN-08 "4 pending"): every page carries the total.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn pending_page_has_total(db: PgPool) {
    let app = TestApp::new(db);
    let (_, admin) = app.user("selin", Role::Admin).await;
    for name in ["kadraj", "moda", "beyoglu"] {
        let (_, club) = app.user(name, Role::User).await;
        app.apply(&club).await;
    }

    for page in [0, 1] {
        let (status, body) = app
            .call(
                "GET",
                &format!("/api/admin/verification/applications?page={page}"),
                &admin,
                None,
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["total"], 3, "page {page}: {body}");
    }
}

/// The applicant sets a display name on their cinema.
async fn name_the_cinema(app: &TestApp, token: &str, name: &str) {
    let (status, body) = app
        .call(
            "PUT",
            "/api/profiles/me/about",
            token,
            Some(json!({"display_name": name})),
        )
        .await;
    assert!(status.is_success(), "{status} {body}");
}

/// BG-STAFF-02 (W-ADMIN-08): the Admin sees the applicant's display name (profile's
/// `ProfileCardLookup`, wired in `state.rs`).
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn application_has_display_name(db: PgPool) {
    let app = TestApp::new(db);
    let (_, club) = app.user("modafilm", Role::User).await;
    let (_, admin) = app.user("selin", Role::Admin).await;
    name_the_cinema(&app, &club, "Moda Film Club").await;
    let id = app.apply(&club).await;

    let (_, list) = app
        .call("GET", "/api/admin/verification/applications", &admin, None)
        .await;
    assert_eq!(
        list["applications"][0]["display_name"], "Moda Film Club",
        "{list}"
    );
    let (_, one) = app
        .call(
            "GET",
            &format!("/api/admin/verification/applications/{id}"),
            &admin,
            None,
        )
        .await;
    assert_eq!(one["display_name"], "Moda Film Club", "{one}");
    assert_eq!(one["photo_version"], Value::Null, "no photo: {one}");
}

/// BG-STAFF-02, decision 7 (no staff bypass, SEC-PROF-13): a profile hidden from the Admin
/// gives no display name, as on browsing routes.
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_private_applicants_display_name_is_null(db: PgPool) {
    let app = TestApp::new(db);
    let (club_id, club) = app.user("modafilm", Role::User).await;
    let (_, admin) = app.user("selin", Role::Admin).await;
    name_the_cinema(&app, &club, "Moda Film Club").await;
    testing::set_privacy(
        &app.state.db,
        club_id,
        identity::Scope::Profile,
        identity::PrivacyLevel::Private,
    )
    .await;
    let id = app.apply(&club).await;

    let (status, list) = app
        .call("GET", "/api/admin/verification/applications", &admin, None)
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        list["applications"][0]["display_name"],
        Value::Null,
        "{list}"
    );
    let (_, one) = app
        .call(
            "GET",
            &format!("/api/admin/verification/applications/{id}"),
            &admin,
            None,
        )
        .await;
    assert_eq!(one["display_name"], Value::Null, "{one}");
    assert_eq!(one["photo_version"], Value::Null, "{one}");
}

/// BG-STAFF-02: the applicant's own status has no card fields (they know their own).
#[sqlx::test(migrator = "api::MIGRATOR")]
async fn my_status_has_no_display_name_field(db: PgPool) {
    let app = TestApp::new(db);
    let (_, club) = app.user("modafilm", Role::User).await;
    name_the_cinema(&app, &club, "Moda Film Club").await;
    app.apply(&club).await;

    let (status, me) = app.call("GET", "/api/verification/me", &club, None).await;
    assert_eq!(status, StatusCode::OK);
    let fields = me["application"].as_object().unwrap();
    assert!(!fields.contains_key("display_name"), "{me}");
    assert!(!fields.contains_key("photo_version"), "{me}");
}

/// Blocks `evil.example` and its subdomains in moderation's filter.
fn block_evil_domain(app: &TestApp) {
    app.state.moderation.set_filter(moderation::Filter::new(
        Vec::<(&str, moderation::WordAction)>::new(),
        ["evil.example"],
    ));
}

fn form_with_link(link: &str) -> Value {
    let mut form = form();
    form["link"] = json!(link);
    form
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_link_to_a_blocked_domain_is_refused(db: PgPool) {
    let app = TestApp::new(db);
    block_evil_domain(&app);
    let (_, club) = app.user("kadraj", Role::User).await;

    for link in ["https://evil.example/club", "https://www.evil.example"] {
        let (status, body) = app
            .call(
                "POST",
                "/api/verification/applications",
                &club,
                Some(form_with_link(link)),
            )
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{link}: {body}");
        assert_eq!(body["error"]["code"], "validation");
        // Named as the link's refusal, like identity's own (#458).
        assert_eq!(
            body["error"]["message"],
            "Link goes to a site that is blocked on Solaris."
        );
    }
    let (_, me) = app.call("GET", "/api/verification/me", &club, None).await;
    assert_eq!(me, json!({ "application": null }));

    // A similar name that is not a subdomain is not blocked.
    let (status, body) = app
        .call(
            "POST",
            "/api/verification/applications",
            &club,
            Some(form_with_link("https://notevil.example")),
        )
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_blocked_link_does_not_use_up_the_days_applications(db: PgPool) {
    let app = TestApp::new(db);
    block_evil_domain(&app);
    let (_, club) = app.user("kadraj", Role::User).await;

    // Like an invalid form, a refused link is fixed and sent again; the limit is 3 a day.
    for _ in 0..3 {
        let (status, _) = app
            .call(
                "POST",
                "/api/verification/applications",
                &club,
                Some(form_with_link("https://evil.example")),
            )
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }
    app.apply(&club).await;
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn a_decision_reaches_the_shared_event_bus(db: PgPool) {
    // `state.rs` gives verification the shared bus, so notification hears the decision.
    let app = TestApp::new(db);
    let (club_id, club) = app.user("kadraj", Role::User).await;
    let (_, admin) = app.user("selin", Role::Admin).await;
    let id = app.apply(&club).await;
    let mut events = app.state.events.subscribe();

    let (status, _) = app
        .call(
            "POST",
            &format!("/api/admin/verification/applications/{id}/approve"),
            &admin,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);

    let decided: Vec<_> = std::iter::from_fn(|| events.try_recv().ok())
        .filter(|event| matches!(event, DomainEvent::VerificationDecided { .. }))
        .collect();
    assert_eq!(
        decided,
        vec![DomainEvent::VerificationDecided {
            user: club_id,
            application: id.parse().unwrap(),
            decision: VerificationDecision::Approved,
            reason: None,
        }]
    );
}

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn the_applicant_finds_the_decision_in_their_notifications(db: PgPool) {
    // Verification publishes, `jobs::notify_from_events` hands it to notification (stage 3).
    let app = TestApp::new(db);
    let (_, club) = app.user("kadraj", Role::User).await;
    let (_, admin) = app.user("selin", Role::Admin).await;
    let id = app.apply(&club).await;
    api::jobs::notify_from_events(&app.state);

    let (status, _) = app
        .call(
            "POST",
            &format!("/api/admin/verification/applications/{id}/approve"),
            &admin,
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK);

    let list = tokio::time::timeout(std::time::Duration::from_secs(5), async {
        loop {
            let (_, list) = app.call("GET", "/api/notifications", &club, None).await;
            if list["items"]
                .as_array()
                .is_some_and(|items| !items.is_empty())
            {
                return list;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the notice arrives in time");
    let item = &list["items"][0];
    assert_eq!(item["kind"], "verification_approved");
    assert_eq!(item["text"], "Your application was approved");
    assert_eq!(item["actor"], Value::Null);
    assert_eq!(item["target_kind"], "verification");
    assert_eq!(item["target_id"], id.as_str());
    // The deciding Admin gets nothing.
    let (_, unread) = app
        .call("GET", "/api/notifications/unread", &admin, None)
        .await;
    assert_eq!(unread["unread"], 0);
}
