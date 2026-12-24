//! The profile photos next to the people of a night (#483). Profile's privacy rule is tested
//! over HTTP (`services/api/tests/screenings_http.rs`); these tests check what screenings does
//! with the port's answer.

mod common;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use async_trait::async_trait;
use common::*;
use kernel::{Actor, AppError, UserId};
use screenings::{NewMovieNight, ScreeningPhotos};
use sqlx::PgPool;
use time::Duration;

/// Gives every user the same photo version, or fails; remembers who asked.
#[derive(Default)]
struct FakePhotos {
    fails: bool,
    viewers: Mutex<Vec<UserId>>,
}

#[async_trait]
impl ScreeningPhotos for FakePhotos {
    async fn photo_versions(
        &self,
        viewer: &Actor,
        users: &[UserId],
    ) -> Result<HashMap<UserId, String>, AppError> {
        self.viewers.lock().unwrap().push(viewer.id);
        if self.fails {
            return Err(AppError::internal("profile is down"));
        }
        Ok(users.iter().map(|user| (*user, "v1".to_owned())).collect())
    }
}

async fn night_with(photos: Arc<FakePhotos>, db: PgPool) -> (Actor, screenings::MovieNight) {
    let mut world = World::new(db).await;
    world.screenings = world.screenings.clone().with_photos(photos);
    let ada = world.user("ada").await;
    let bob = world.user("bob").await;
    let room = world.room(&ada, &[&bob]).await;
    let night = world
        .screenings
        .create_night(
            &ada,
            NewMovieNight {
                room,
                title: Some("Friday".into()),
                starts_at: NOW + Duration::days(2),
                voting_deadline: NOW + Duration::days(1),
            },
        )
        .await
        .unwrap();
    (ada, night)
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_people_carry_the_photo_the_port_gives_the_viewer(db: PgPool) {
    let photos = Arc::new(FakePhotos::default());

    let (ada, night) = night_with(photos.clone(), db).await;

    let creator = night.created_by.unwrap();
    assert_eq!(creator.photo_version.as_deref(), Some("v1"));
    assert!(
        night
            .participants
            .iter()
            .all(|user| user.photo_version.as_deref() == Some("v1"))
    );
    assert!(photos.viewers.lock().unwrap().iter().all(|v| *v == ada.id));
}

/// A photo is decoration: when profile cannot answer, the night still comes, with initials.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_failing_photo_port_leaves_the_photos_out(db: PgPool) {
    let photos = Arc::new(FakePhotos {
        fails: true,
        ..FakePhotos::default()
    });

    let (_, night) = night_with(photos, db).await;

    assert_eq!(night.created_by.unwrap().photo_version, None);
    assert!(night.participants.iter().all(|u| u.photo_version.is_none()));
}
