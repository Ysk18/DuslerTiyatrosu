//! The S3 photo store (issue #52, SEC-PROF-06) against a faked S3 HTTP server: path-style URLs
//! under the endpoint's prefix, SigV4 headers, the answers it accepts, the listing for the
//! clean-up, and the keys never showing in `Debug`.

mod common;

use std::{sync::Arc, time::Duration};

use axum::body::Bytes;
use common::new_user;
use kernel::{AppError, EventBus, UserId};
use profile::{PhotoStore, S3PhotoStore, S3Settings, photo_samples};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{header, method, path, query_param, query_param_is_missing},
};

const PREFIX: &str = "/storage/v1/s3";
const BUCKET: &str = "profile-photos";
const KEY_ID: &str = "test-key-id";
const SECRET: &str = "test-secret-not-real";

fn settings(server: &MockServer) -> S3Settings {
    S3Settings {
        endpoint: format!("{}{PREFIX}", server.uri()),
        region: "eu-central-1".into(),
        bucket: BUCKET.into(),
        access_key_id: KEY_ID.into(),
        secret_access_key: SECRET.into(),
    }
}

fn store(server: &MockServer) -> S3PhotoStore {
    S3PhotoStore::new(settings(server))
}

fn object_path(key: &str) -> String {
    format!("{PREFIX}/{BUCKET}/{key}")
}

#[tokio::test]
async fn put_sends_a_signed_path_style_request() {
    let server = MockServer::start().await;
    let body = Bytes::from_static(b"photo bytes");
    let body_hash = hex::encode(Sha256::digest(&body));
    Mock::given(method("PUT"))
        .and(path(object_path("0190a1b2.webp")))
        .and(header("content-type", "image/webp"))
        .and(header("x-amz-content-sha256", body_hash.as_str()))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;

    store(&server)
        .put("0190a1b2.webp", "image/webp", body.clone())
        .await
        .unwrap();

    let requests = server.received_requests().await.unwrap();
    let request = &requests[0];
    assert_eq!(request.body, body.to_vec());
    let date = request.headers["x-amz-date"].to_str().unwrap();
    assert_eq!(date.len(), 16, "YYYYMMDD'T'HHMMSS'Z': {date}");
    let authorization = request.headers["authorization"].to_str().unwrap();
    let credential = format!(
        "AWS4-HMAC-SHA256 Credential={KEY_ID}/{}/eu-central-1/s3/aws4_request, ",
        &date[..8]
    );
    assert!(authorization.starts_with(&credential), "{authorization}");
    assert!(
        authorization.contains("SignedHeaders=content-type;host;x-amz-content-sha256;x-amz-date, "),
        "{authorization}"
    );
    let signature = authorization.split("Signature=").nth(1).unwrap();
    assert_eq!(signature.len(), 64);
    assert!(signature.chars().all(|c| c.is_ascii_hexdigit()));
    assert!(!authorization.contains(SECRET));
}

#[tokio::test]
async fn get_gives_the_bytes_none_when_missing_and_fails_on_errors() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(object_path("here.jpg")))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(b"jpeg".to_vec()))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(object_path("gone.jpg")))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(object_path("nokey.jpg")))
        .respond_with(
            ResponseTemplate::new(400)
                .set_body_string("<Error><Code>NoSuchKey</Code><Message>x</Message></Error>"),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(object_path("denied.jpg")))
        .respond_with(
            ResponseTemplate::new(403).set_body_string("<Error><Code>AccessDenied</Code></Error>"),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(object_path("broken.jpg")))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;
    let store = store(&server);

    assert_eq!(
        store.get("here.jpg").await.unwrap(),
        Some(Bytes::from_static(b"jpeg"))
    );
    assert_eq!(store.get("gone.jpg").await.unwrap(), None);
    assert_eq!(store.get("nokey.jpg").await.unwrap(), None);
    assert!(matches!(
        store.get("denied.jpg").await,
        Err(AppError::Internal(_))
    ));
    assert!(matches!(
        store.get("broken.jpg").await,
        Err(AppError::Internal(_))
    ));
}

#[tokio::test]
async fn delete_accepts_204_and_404_but_not_errors() {
    let server = MockServer::start().await;
    for (key, status) in [("a.png", 204), ("b.png", 404), ("c.png", 500)] {
        Mock::given(method("DELETE"))
            .and(path(object_path(key)))
            .respond_with(ResponseTemplate::new(status))
            .expect(1)
            .mount(&server)
            .await;
    }
    let store = store(&server);

    store.delete("a.png").await.unwrap();
    store.delete("b.png").await.unwrap();
    assert!(store.delete("c.png").await.is_err());
}

#[tokio::test]
async fn listing_follows_pages_and_keeps_only_old_keys() {
    let server = MockServer::start().await;
    let first = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><ListBucketResult>\
        <IsTruncated>true</IsTruncated>\
        <Contents><Key>old-1.jpg</Key><LastModified>2020-01-01T00:00:00.000Z</LastModified></Contents>\
        <Contents><Key>new-1.jpg</Key><LastModified>2999-01-01T00:00:00.000Z</LastModified></Contents>\
        <NextContinuationToken>page/2=</NextContinuationToken></ListBucketResult>";
    let second = "<ListBucketResult><IsTruncated>false</IsTruncated>\
        <Contents><Key>old-2.webp</Key><LastModified>2021-06-01T12:00:00.000Z</LastModified></Contents>\
        <Contents><Key>new-2.webp</Key><LastModified>2999-01-01T00:00:00.000Z</LastModified></Contents>\
        </ListBucketResult>";
    Mock::given(method("GET"))
        .and(path(format!("{PREFIX}/{BUCKET}")))
        .and(query_param("list-type", "2"))
        .and(query_param_is_missing("continuation-token"))
        .respond_with(ResponseTemplate::new(200).set_body_string(first))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("{PREFIX}/{BUCKET}")))
        .and(query_param("list-type", "2"))
        .and(query_param("continuation-token", "page/2="))
        .respond_with(ResponseTemplate::new(200).set_body_string(second))
        .expect(1)
        .mount(&server)
        .await;

    let mut keys = store(&server)
        .keys_older_than(Duration::from_secs(60 * 60))
        .await
        .unwrap();
    keys.sort();

    assert_eq!(keys, ["old-1.jpg", "old-2.webp"]);
}

#[test]
fn debug_hides_both_keys() {
    let settings = S3Settings {
        endpoint: "https://ref.storage.supabase.co/storage/v1/s3".into(),
        region: "eu-central-1".into(),
        bucket: BUCKET.into(),
        access_key_id: KEY_ID.into(),
        secret_access_key: SECRET.into(),
    };
    let printed = format!("{settings:?}");
    assert!(!printed.contains(SECRET), "{printed}");
    assert!(!printed.contains(KEY_ID), "{printed}");
    assert!(printed.contains("[redacted]"));
    assert!(printed.contains("/storage/v1/s3"));
}

async fn username(db: &PgPool, user: UserId) -> String {
    sqlx::query_scalar("SELECT username::text FROM identity.users WHERE id = $1")
        .bind(user)
        .fetch_one(db)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_profile_photo_goes_through_the_bucket(db: PgPool) {
    let server = MockServer::start().await;
    Mock::given(method("PUT"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;
    let service = common::profile_service(&db, EventBus::default())
        .with_photo_store(Arc::new(store(&server)));
    let ada = new_user(&db).await;
    let name = username(&db, ada).await;

    service
        .set_photo(ada, &photo_samples::png(64, 64, "x"))
        .await
        .unwrap();

    // The bucket answers with what was uploaded, at the same path.
    let put = server.received_requests().await.unwrap().remove(0);
    assert!(put.url.path().starts_with(&format!("{PREFIX}/{BUCKET}/")));
    assert!(put.url.path().ends_with(".png"));
    Mock::given(method("GET"))
        .and(path(put.url.path()))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(put.body.clone()))
        .expect(1)
        .mount(&server)
        .await;

    let photo = service.visible_photo(None, &name).await.unwrap();
    assert_eq!(photo.content_type, "image/png");
    assert_eq!(photo.bytes.to_vec(), put.body);
}
