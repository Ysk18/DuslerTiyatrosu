//! `AppState::with_photo_store` puts profile photos in the S3 bucket from `S3_*` (issue #52);
//! `AppState::new` (tests, development) keeps them in memory.

use std::sync::Arc;

use api::AppState;
use identity::mail::MemoryMailer;
use profile::{S3Settings, photo_samples};
use sqlx::PgPool;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path_regex},
};

#[sqlx::test(migrator = "api::MIGRATOR")]
async fn photos_go_to_the_configured_bucket(db: PgPool) {
    let server = MockServer::start().await;
    Mock::given(method("PUT"))
        .and(path_regex(
            r"^/storage/v1/s3/profile-photos/[0-9a-f-]+\.png$",
        ))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;
    let state = AppState::with_photo_store(
        db.clone(),
        identity::testing::test_config(),
        Arc::new(MemoryMailer::default()),
        Some(S3Settings {
            endpoint: format!("{}/storage/v1/s3", server.uri()),
            region: "eu-central-1".into(),
            bucket: "profile-photos".into(),
            access_key_id: "key-id-for-tests".into(),
            secret_access_key: "secret-for-tests".into(),
        }),
    );
    let ada = identity::testing::user(&db).await;

    state
        .profile
        .set_photo(ada, &photo_samples::png(32, 32, "x"))
        .await
        .unwrap();
}
