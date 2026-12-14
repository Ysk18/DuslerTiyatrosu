//! Where profile photo files live (FR-07.4, issue #52). The database keeps only which object is a
//! user's photo (`profile.photos`); the file is in a [`PhotoStore`].
//!
//! - Staging and production: [`S3PhotoStore`], the private Supabase Storage bucket (ADR 0004),
//!   wired in `services/api` with `ProfileService::with_photo_store` when `S3_*` are set. The API
//!   reads a photo and serves it after the privacy check; no public or signed URL exists.
//! - Development and tests: [`MemoryPhotoStore`], the default. A restart forgets the files; the
//!   lobby then still names a photo, its `GET` answers `404` and the apps show the default image.

use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
    time::{Duration, Instant},
};

use async_trait::async_trait;
use axum::body::Bytes;
use kernel::AppError;

mod s3;
pub use s3::{S3PhotoStore, S3Settings};

/// Storage of photo files by key. Keys are chosen by the server (`<uuid>.<ext>`), never by users.
#[async_trait]
pub trait PhotoStore: Send + Sync {
    /// Stores `bytes` under `key`, replacing an object with that key.
    async fn put(&self, key: &str, content_type: &str, bytes: Bytes) -> Result<(), AppError>;

    /// The object under `key`, or `None`.
    async fn get(&self, key: &str) -> Result<Option<Bytes>, AppError>;

    /// Removes `key`; a missing key is fine.
    async fn delete(&self, key: &str) -> Result<(), AppError>;

    /// Keys of objects stored at least `age` ago, for the clean-up of objects no row names.
    async fn keys_older_than(&self, age: Duration) -> Result<Vec<String>, AppError>;
}

/// Photos in memory (development and tests).
#[derive(Clone, Default)]
pub struct MemoryPhotoStore {
    objects: Arc<RwLock<HashMap<String, (Instant, Bytes)>>>,
}

impl MemoryPhotoStore {
    /// Every key stored now, for tests.
    pub fn keys(&self) -> Vec<String> {
        let objects = self.objects.read().unwrap_or_else(|e| e.into_inner());
        objects.keys().cloned().collect()
    }

    /// Makes every stored object look `age` older, for tests of the clean-up.
    pub fn age_all(&self, age: Duration) {
        let mut objects = self.objects.write().unwrap_or_else(|e| e.into_inner());
        for (stored, _) in objects.values_mut() {
            *stored = stored.checked_sub(age).unwrap_or(*stored);
        }
    }
}

#[async_trait]
impl PhotoStore for MemoryPhotoStore {
    async fn put(&self, key: &str, _content_type: &str, bytes: Bytes) -> Result<(), AppError> {
        let mut objects = self.objects.write().unwrap_or_else(|e| e.into_inner());
        objects.insert(key.to_owned(), (Instant::now(), bytes));
        Ok(())
    }

    async fn get(&self, key: &str) -> Result<Option<Bytes>, AppError> {
        let objects = self.objects.read().unwrap_or_else(|e| e.into_inner());
        Ok(objects.get(key).map(|(_, bytes)| bytes.clone()))
    }

    async fn delete(&self, key: &str) -> Result<(), AppError> {
        let mut objects = self.objects.write().unwrap_or_else(|e| e.into_inner());
        objects.remove(key);
        Ok(())
    }

    async fn keys_older_than(&self, age: Duration) -> Result<Vec<String>, AppError> {
        let objects = self.objects.read().unwrap_or_else(|e| e.into_inner());
        Ok(objects
            .iter()
            .filter(|(_, (stored, _))| stored.elapsed() >= age)
            .map(|(key, _)| key.clone())
            .collect())
    }
}
