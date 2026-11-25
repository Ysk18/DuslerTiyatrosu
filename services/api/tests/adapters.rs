//! Adapters in `services/api` that connect same-layer areas (moderation contract, K1).

use api::adapters::ModerationTextScreen;
use kernel::{AppError, UserId};
use moderation::ModerationService;
use profile::{ProfileText, TextScreen};
use sqlx::PgPool;
use uuid::Uuid;

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn profile_texts_go_through_the_moderation_screen(db: PgPool) {
    let (identity, _) = identity::testing::test_service(db.clone());
    let screen = ModerationTextScreen::new(ModerationService::new(db, identity));
    let author = UserId(Uuid::now_v7());

    let bio = screen
        .screen(author, ProfileText::Profile(author), "Film lover.")
        .await;
    assert!(bio.is_ok(), "{bio:?}");

    let review = screen
        .screen(
            author,
            ProfileText::Review(Uuid::now_v7()),
            "watch it free at http://site.example",
        )
        .await;
    assert!(matches!(review, Err(AppError::Validation(_))), "{review:?}");

    let list = screen
        .screen(
            author,
            ProfileText::List(Uuid::now_v7()),
            "Rainy Sunday films",
        )
        .await;
    assert!(list.is_ok(), "{list:?}");
}
