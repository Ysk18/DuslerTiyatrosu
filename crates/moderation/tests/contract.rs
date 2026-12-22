//! The moderation contract other areas build on: screening text, link fields and reports.
//! See `docs/superpowers/specs/2026-11-13-moderation-contract-design.md`.

mod common;

use common::*;
use kernel::{AppError, Role, UserId};
use moderation::{
    ContentKind, ContentRef, Filter, ModerationService, NewReport, ReportReason, WordAction,
};
use sqlx::PgPool;
use uuid::Uuid;

fn message(id: Uuid) -> ContentRef {
    ContentRef {
        kind: ContentKind::Message,
        id,
    }
}

fn spam(target: ContentRef) -> NewReport {
    report(target, ReportReason::Spam)
}

/// Screening needs no source and no stored user: a fresh service over identity.
fn service(db: PgPool) -> ModerationService {
    let (identity, _) = identity::testing::test_service(db.clone());
    ModerationService::new(db, identity)
}

fn anyone() -> UserId {
    UserId(Uuid::now_v7())
}

// Screening (FR-15.1, FR-15.3)

#[sqlx::test(migrations = "../../db/migrations")]
async fn clean_text_passes_the_screen(db: PgPool) {
    let result = service(db)
        .screen(anyone(), message(Uuid::now_v7()), "Loved the ending.")
        .await;
    assert!(result.is_ok(), "{result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn blocked_text_is_refused_with_a_validation_reason(db: PgPool) {
    let result = service(db)
        .screen(
            anyone(),
            message(Uuid::now_v7()),
            "join http://site.example",
        )
        .await;
    match result {
        Err(AppError::Validation(reason)) => assert!(reason.contains("https"), "{reason}"),
        other => panic!("expected a validation error, got {other:?}"),
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_text_check_refuses_only_blocked_text_and_follows_list_changes(db: PgPool) {
    let moderation = service(db);
    // Taken before the lists change: a moderator's later change must reach it (SEC-CAT-06).
    let check = moderation.text_check();
    assert!(check.allows("Kumar Sitesi"));

    moderation.set_filter(Filter::new(
        [("kumar", WordAction::Block), ("supheli", WordAction::Flag)],
        Vec::<&str>::new(),
    ));

    assert!(!check.allows("Kumar Sitesi"));
    // Flagged text has no author to queue for, so it is allowed.
    assert!(check.allows("Supheli Bir Film"));
    assert!(check.allows("Dune"));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_link_field_must_use_https(db: PgPool) {
    let moderation = service(db);
    assert!(moderation.check_link("https://tickets.example/1").is_ok());
    assert!(matches!(
        moderation.check_link("http://tickets.example/1"),
        Err(AppError::Validation(_))
    ));
}

// Reports (FR-02.8)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_user_can_report_content_they_can_see(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let bob = world.user("bob", Role::User).await;
    let target = world.message(&ada, "cheap tickets at https://spam.example");
    let result = world.moderation.report(&bob, spam(target)).await;
    assert!(result.is_ok(), "{result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn reporting_content_the_reporter_cannot_see_is_not_found(db: PgPool) {
    let world = World::new(db);
    let bob = world.user("bob", Role::User).await;
    let result = world
        .moderation
        .report(&bob, spam(message(Uuid::now_v7())))
        .await;
    assert!(matches!(result, Err(AppError::NotFound)), "{result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn reporting_ones_own_content_is_refused(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let target = world.message(&ada, "mine");
    let result = world.moderation.report(&ada, spam(target)).await;
    assert!(matches!(result, Err(AppError::Validation(_))), "{result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_report_comment_is_at_most_500_characters(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let bob = world.user("bob", Role::User).await;
    let target = world.message(&ada, "x");

    let mut too_long = spam(target);
    too_long.comment = Some("ş".repeat(501));
    let result = world.moderation.report(&bob, too_long).await;
    assert!(matches!(result, Err(AppError::Validation(_))), "{result:?}");

    let mut ok = spam(target);
    ok.comment = Some("ş".repeat(500));
    assert!(world.moderation.report(&bob, ok).await.is_ok());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_report_comment_follows_the_link_rule(db: PgPool) {
    let world = World::new(db);
    let ada = world.user("ada", Role::User).await;
    let bob = world.user("bob", Role::User).await;
    let target = world.message(&ada, "x");

    let mut unsafe_link = spam(target);
    unsafe_link.comment = Some("details at http://site.example".into());
    let result = world.moderation.report(&bob, unsafe_link).await;
    assert!(matches!(result, Err(AppError::Validation(_))), "{result:?}");

    let mut quoted = spam(target);
    quoted.comment = Some("they keep posting https://spam.example".into());
    assert!(world.moderation.report(&bob, quoted).await.is_ok());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_kind_without_a_source_is_an_internal_error(db: PgPool) {
    let world = World::new(db.clone());
    let bob = world.user("bob", Role::User).await;
    let moderation = ModerationService::new(db, world.identity.clone());
    let target = ContentRef {
        kind: ContentKind::Review,
        id: Uuid::now_v7(),
    };
    assert!(moderation.missing_sources().contains(&ContentKind::Review));
    let result = moderation.report(&bob, spam(target)).await;
    assert!(matches!(result, Err(AppError::Internal(_))), "{result:?}");
}
