//! The dummy hash for unknown e-mails is ready before the first login (#69): otherwise the
//! first unknown-e-mail login pays for computing it and is slower than later ones. Its own test
//! binary, so no other test has touched the process-wide hash yet.

use identity::testing::{dummy_hash_ready, test_service};
use sqlx::postgres::PgPoolOptions;

#[tokio::test]
async fn building_the_service_prepares_the_dummy_hash() {
    let db = PgPoolOptions::new()
        .connect_lazy("postgres://unused@127.0.0.1:1/unused")
        .unwrap();
    assert!(!dummy_hash_ready());
    let _service = test_service(db);
    assert!(dummy_hash_ready());
}
