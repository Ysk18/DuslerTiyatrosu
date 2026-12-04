//! Moderation can read and remove the content of the areas that registered their
//! `ContentSource` in `AppState::new` (moderation contract K5). A forgotten `set_source` makes
//! reports of that kind fail, so this test lists the kinds that must be registered.

use std::sync::Arc;

use api::AppState;
use identity::mail::MemoryMailer;
use moderation::ContentKind;
use sqlx::PgPool;

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn chat_and_profile_register_their_content_with_moderation(db: PgPool) {
    let state = AppState::new(
        db,
        identity::testing::test_config(),
        Arc::new(MemoryMailer::default()),
    );

    let missing = state.moderation.missing_sources();

    for kind in [
        ContentKind::Message,
        ContentKind::Room,
        ContentKind::User,
        ContentKind::Review,
        ContentKind::List,
    ] {
        assert!(!missing.contains(&kind), "{kind:?} has no source");
    }
}
