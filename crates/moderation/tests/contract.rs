//! The moderation contract other areas build on: screening text, link fields and reports.
//! See `docs/superpowers/specs/2026-11-13-moderation-contract-design.md`.

use std::{collections::HashMap, sync::Arc};

use async_trait::async_trait;
use kernel::{Actor, AppError, Role, SessionId, UserId};
use moderation::{
    ContentKind, ContentRef, ContentSnapshot, ContentSource, ModerationService, NewReport,
    ReportReason,
};
use sqlx::PgPool;
use uuid::Uuid;

/// An owner area with fixed content. Items it does not hold are `NotFound`, as hidden ones are.
struct FakeSource {
    items: HashMap<Uuid, ContentSnapshot>,
}

#[async_trait]
impl ContentSource for FakeSource {
    async fn snapshot(&self, _viewer: &Actor, id: Uuid) -> Result<ContentSnapshot, AppError> {
        self.items.get(&id).cloned().ok_or(AppError::NotFound)
    }

    async fn remove(&self, _id: Uuid) -> Result<(), AppError> {
        Ok(())
    }
}

fn user() -> Actor {
    Actor {
        id: UserId(Uuid::now_v7()),
        role: Role::User,
        session: SessionId(Uuid::now_v7()),
    }
}

fn message(id: Uuid) -> ContentRef {
    ContentRef {
        kind: ContentKind::Message,
        id,
    }
}

fn report(target: ContentRef) -> NewReport {
    NewReport {
        target,
        reason: ReportReason::Spam,
        comment: None,
    }
}

/// A service whose `Message` source holds one message by `author`; returns its id.
fn with_message(db: PgPool, author: UserId) -> (ModerationService, Uuid) {
    let id = Uuid::now_v7();
    let source = FakeSource {
        items: HashMap::from([(
            id,
            ContentSnapshot {
                author,
                text: "cheap tickets at https://spam.example".into(),
            },
        )]),
    };
    let moderation = ModerationService::new(db);
    moderation.set_source(ContentKind::Message, Arc::new(source));
    (moderation, id)
}

// Screening (FR-15.1, FR-15.3)

#[sqlx::test(migrations = "../../db/migrations")]
async fn clean_text_passes_the_screen(db: PgPool) {
    let moderation = ModerationService::new(db);
    let result = moderation
        .screen(user().id, message(Uuid::now_v7()), "Loved the ending.")
        .await;
    assert!(result.is_ok(), "{result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn blocked_text_is_refused_with_a_validation_reason(db: PgPool) {
    let moderation = ModerationService::new(db);
    let result = moderation
        .screen(
            user().id,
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
async fn a_link_field_must_use_https(db: PgPool) {
    let moderation = ModerationService::new(db);
    assert!(moderation.check_link("https://tickets.example/1").is_ok());
    assert!(matches!(
        moderation.check_link("http://tickets.example/1"),
        Err(AppError::Validation(_))
    ));
}

// Reports (FR-02.8)

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_user_can_report_content_they_can_see(db: PgPool) {
    let (moderation, id) = with_message(db, UserId(Uuid::now_v7()));
    let result = moderation.report(&user(), report(message(id))).await;
    assert!(result.is_ok(), "{result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn reporting_content_the_reporter_cannot_see_is_not_found(db: PgPool) {
    let (moderation, _) = with_message(db, UserId(Uuid::now_v7()));
    let result = moderation
        .report(&user(), report(message(Uuid::now_v7())))
        .await;
    assert!(matches!(result, Err(AppError::NotFound)), "{result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn reporting_ones_own_content_is_refused(db: PgPool) {
    let reporter = user();
    let (moderation, id) = with_message(db, reporter.id);
    let result = moderation.report(&reporter, report(message(id))).await;
    assert!(matches!(result, Err(AppError::Validation(_))), "{result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_report_comment_is_at_most_500_characters(db: PgPool) {
    let (moderation, id) = with_message(db, UserId(Uuid::now_v7()));

    let mut ok = report(message(id));
    ok.comment = Some("ş".repeat(500));
    assert!(moderation.report(&user(), ok).await.is_ok());

    let mut too_long = report(message(id));
    too_long.comment = Some("ş".repeat(501));
    let result = moderation.report(&user(), too_long).await;
    assert!(matches!(result, Err(AppError::Validation(_))), "{result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_report_comment_follows_the_link_rule(db: PgPool) {
    let (moderation, id) = with_message(db, UserId(Uuid::now_v7()));

    let mut quoted = report(message(id));
    quoted.comment = Some("they keep posting https://spam.example".into());
    assert!(moderation.report(&user(), quoted).await.is_ok());

    let mut unsafe_link = report(message(id));
    unsafe_link.comment = Some("details at http://site.example".into());
    let result = moderation.report(&user(), unsafe_link).await;
    assert!(matches!(result, Err(AppError::Validation(_))), "{result:?}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_kind_without_a_source_is_an_internal_error(db: PgPool) {
    let moderation = ModerationService::new(db);
    let target = ContentRef {
        kind: ContentKind::Review,
        id: Uuid::now_v7(),
    };
    assert!(moderation.missing_sources().contains(&ContentKind::Review));
    let result = moderation.report(&user(), report(target)).await;
    assert!(matches!(result, Err(AppError::Internal(_))), "{result:?}");
}
