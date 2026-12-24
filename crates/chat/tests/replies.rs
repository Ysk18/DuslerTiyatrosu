//! Replies that quote a message (BG-CHAT-11, SEC-CHAT-11). How a quote reads for one reader is
//! part of the HTTP answer: `services/api/tests/chat_http.rs`.

mod common;

use chat::{ItemContent, MessageSource, NewMessage, Reply, RoomCard, Spoiler, testing};
use common::*;
use kernel::{Actor, MessageId, MovieNightId, RoomId};
use moderation::ContentSource;
use sqlx::PgPool;
use uuid::Uuid;

/// The one answer to every reply that is refused, so it says nothing about the quoted message.
const REFUSED: &str = "You can't reply to this message.";

async fn say(h: &Harness, who: &Actor, room: RoomId, body: &str) -> MessageId {
    h.chat.send(who, room, text(body)).await.unwrap().id
}

/// `who` replying to `message` is refused, and nothing is stored.
async fn assert_refused(db: &PgPool, h: &Harness, who: &Actor, room: RoomId, message: MessageId) {
    let before = count(db, "SELECT count(*) FROM chat.messages").await;
    assert_invalid(h.chat.send(who, room, reply("yes", message)).await, REFUSED);
    assert_eq!(
        count(db, "SELECT count(*) FROM chat.messages").await,
        before
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_reply_quotes_its_message(db: PgPool) {
    let h = harness(&db);
    let (ada, deniz) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &ada, &[&deniz]).await;
    let question = say(&h, &ada, room, "Friday at nine?").await;
    let tagged = NewMessage {
        spoiler: Some(Spoiler { film: None }),
        ..text("He was dead all along")
    };
    let spoiler = h.chat.send(&ada, room, tagged).await.unwrap().id;

    let answer = reply("Works for me", question);
    let answer = h.chat.send(&deniz, room, answer).await.unwrap();
    let shocked = h.chat.send(&deniz, room, reply("No!", spoiler)).await;

    let quote = Reply {
        id: question,
        author: Some(ada.id),
        body: Some("Friday at nine?".into()),
        spoiler: false,
        deleted: false,
        removed: false,
    };
    assert_eq!(answer.reply, Some(quote));
    let shocked = shocked.unwrap();
    assert!(shocked.reply.as_ref().expect("a quote").spoiler);
    let history = h.chat.history(&ada, room, None).await.unwrap();
    assert_eq!(history[..2], [shocked, answer], "the same in the history");
    assert_eq!(history[3].reply, None, "a plain message quotes nothing");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_reply_to_another_rooms_message_is_refused(db: PgPool) {
    let h = harness(&db);
    let ada = user(&db).await;
    let room = private_room(&h.chat, &ada, &[]).await;
    let other = private_room(&h.chat, &ada, &[]).await;
    let elsewhere = say(&h, &ada, other, "elsewhere").await;

    assert_refused(&db, &h, &ada, room, elsewhere).await;
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_reply_to_a_card_a_deleted_or_a_removed_message_is_refused(db: PgPool) {
    let h = harness(&db);
    let ada = user(&db).await;
    let room = private_room(&h.chat, &ada, &[]).await;
    let night = RoomCard::MovieNight(MovieNightId(Uuid::now_v7()));
    let card = h.chat.post_card(ada.id, room, night).await.unwrap();
    let deleted = say(&h, &ada, room, "oops").await;
    h.chat.delete_message(&ada, room, deleted).await.unwrap();
    let removed = say(&h, &ada, room, "against the rules").await;
    let source = MessageSource::new(&h.chat);
    source.remove(removed.0).await.unwrap();

    for message in [card, deleted, removed] {
        assert_refused(&db, &h, &ada, room, message).await;
    }
}

/// The refusal must not tell the sender that the message exists: a blocked author's message and
/// an id nobody has answer with the same text.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_reply_to_a_hidden_authors_message_is_refused_like_an_unknown_one(db: PgPool) {
    let h = harness(&db);
    let (ada, bob, troll) = (user(&db).await, user(&db).await, user(&db).await);
    // cem runs the room: ada is a plain member (the room staff answer what they see, SR-16).
    let cem = user(&db).await;
    let room = private_room(&h.chat, &cem, &[&ada, &bob, &troll]).await;
    let bobs = say(&h, &bob, room, "from bob").await;
    let trolls = say(&h, &troll, room, "from the troll").await;
    identity::testing::block(&db, bob.id, ada.id).await;
    identity::testing::suspend(&db, troll.id).await;

    for message in [bobs, trolls, MessageId(Uuid::now_v7())] {
        assert_refused(&db, &h, &ada, room, message).await;
    }
}

/// The frame would carry the quoted text to everyone in the room, so a member blocked with the
/// quoted author gets no frame at all.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_member_blocked_with_the_quoted_author_does_not_get_the_reply_live(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (user(&db).await, user(&db).await);
    let (cem, deniz) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &ada, &[&bob, &cem, &deniz]).await;
    let bobs = say(&h, &bob, room, "from bob").await;
    identity::testing::block(&db, cem.id, bob.id).await;
    let (mut cems, mut denizs) = (h.connect(&cem), h.connect(&deniz));
    h.hub.join_room(cem.id, room);
    h.hub.join_room(deniz.id, room);

    h.chat.send(&ada, room, reply("yes", bobs)).await.unwrap();

    assert!(frames(&mut cems).is_empty(), "cem blocked bob");
    let received = frames(&mut denizs);
    assert_eq!(kinds(&received), ["chat.message"]);
    let quote = &received[0].data["reply_to"];
    assert_eq!(quote["state"], "text");
    assert_eq!(quote["preview"], "from bob");

    // A plain message of ada still reaches cem.
    say(&h, &ada, room, "hello").await;
    assert_eq!(kinds(&frames(&mut cems)), ["chat.message"]);
}

/// Staff may answer a suspended user's message, which the other members do not see: the frame is
/// for them.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_live_quote_of_a_suspended_author_is_unavailable(db: PgPool) {
    let h = harness(&db);
    let (ada, troll, moderator) = (user(&db).await, user(&db).await, staff(&db).await);
    let room = private_room(&h.chat, &ada, &[&troll, &moderator]).await;
    let trolls = say(&h, &troll, room, "from the troll").await;
    identity::testing::suspend(&db, troll.id).await;
    let mut phone = h.connect(&ada);
    h.hub.join_room(ada.id, room);

    let answer = reply("Not here, please", trolls);
    h.chat.send(&moderator, room, answer).await.unwrap();

    let received = frames(&mut phone);
    assert_eq!(kinds(&received), ["chat.message"]);
    let frame = &received[0].data;
    assert_eq!(frame["reply_to"]["state"], "unavailable");
    assert!(!frame.to_string().contains("from the troll"), "{frame}");
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_reply_survives_the_quoted_authors_account_deletion(db: PgPool) {
    let h = harness(&db);
    let (ada, bob) = (user(&db).await, user(&db).await);
    let room = private_room(&h.chat, &ada, &[&bob]).await;
    let conversation = testing::conversation(&h.chat, ada.id, bob.id).await;
    say(&h, &bob, conversation, "elsewhere").await;
    let bobs = say(&h, &bob, room, "from bob").await;
    let answer = h.chat.send(&ada, room, reply("yes", bobs)).await.unwrap();
    assert!(answer.reply.is_some());

    delete_account(&db, &h, &bob).await;

    let history = h.chat.history(&ada, room, None).await.unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].id, answer.id);
    assert_eq!(history[0].content, answer.content);
    assert!(matches!(history[0].content, ItemContent::Text { .. }));
    assert_eq!(history[0].reply, None, "now a plain message");
}
