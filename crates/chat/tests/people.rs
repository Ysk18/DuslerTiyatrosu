//! Profile photos on the names of chat's answers (BG-CHAT-01, SEC-CHAT-10). The HTTP answers are
//! tested in `services/api/tests/chat_http.rs`; here the live frames, which go to a whole room.

mod common;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chat::ChatPhotos;
use common::*;
use kernel::{Actor, AppError, UserId};
use sqlx::PgPool;

/// Gives every user the same photo version and remembers who asked.
#[derive(Default)]
struct FakePhotos {
    viewers: Mutex<Vec<Option<UserId>>>,
}

#[async_trait]
impl ChatPhotos for FakePhotos {
    async fn photo_versions(
        &self,
        viewer: Option<&Actor>,
        users: &[UserId],
    ) -> Result<HashMap<UserId, String>, AppError> {
        self.viewers.lock().unwrap().push(viewer.map(|v| v.id));
        Ok(users.iter().map(|user| (*user, "v1".into())).collect())
    }
}

/// A frame goes to every member at once, so it may carry only what anyone may see: the port is
/// asked for the anonymous viewer, never for the sender.
#[sqlx::test(migrations = "../../db/migrations")]
async fn live_frames_ask_for_the_anonymous_view(db: PgPool) {
    let h = harness(&db);
    let photos = Arc::new(FakePhotos::default());
    let chat = h.chat.clone().with_photos(photos.clone());
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let room = private_room(&chat, &ada, &[&deniz]).await;
    let mut socket = h.connect(&deniz);
    chat.subscribe_rooms(&deniz, socket.id()).await.unwrap();

    chat.send(&ada, room, text("hello")).await.unwrap();

    let frames = frames(&mut socket);
    assert_eq!(kinds(&frames), ["chat.message"]);
    assert_eq!(frames[0].data["author"]["photo_version"], "v1");
    assert_eq!(*photos.viewers.lock().unwrap(), [None]);
}
