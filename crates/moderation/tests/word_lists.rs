//! Word lists, blocked domains and flag-only mode stored in the database and applied to new
//! content at once (FR-15.1–FR-15.3, FR-15.9; word lists design). Staff manage the lists; only
//! an Admin changes the mode (SEC-MOD-05).

mod common;

use common::*;
use kernel::{AppError, Role};
use moderation::{
    ContentKind, ContentRef, Filter, FlagMatch, MatchHow, ModerationService, NewBlockedDomain,
    NewWord, WordAction, WordList,
};
use sqlx::PgPool;
use uuid::Uuid;

fn word(list: WordList, word: &str, action: WordAction) -> NewWord {
    NewWord {
        list,
        word: word.into(),
        action,
    }
}

fn review() -> ContentRef {
    ContentRef {
        kind: ContentKind::Review,
        id: Uuid::now_v7(),
    }
}

fn validation<T: std::fmt::Debug>(result: Result<T, AppError>) -> String {
    match result {
        Err(AppError::Validation(message)) => message,
        other => panic!("expected Validation, got {other:?}"),
    }
}

fn conflict<T: std::fmt::Debug>(result: Result<T, AppError>) -> String {
    match result {
        Err(AppError::Conflict(message)) => message,
        other => panic!("expected Conflict, got {other:?}"),
    }
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn an_added_word_applies_to_new_content_at_once(db: PgPool) {
    let w = World::new(db);
    let deniz = w.user("deniz", Role::Moderator).await;
    let ada = w.user("ada", Role::User).await;
    w.moderation
        .screen(ada.id, review(), "Free tickets here")
        .await
        .unwrap();

    let entry = w
        .moderation
        .add_word(&deniz, word(WordList::En, "free tickets", WordAction::Flag))
        .await
        .unwrap();
    w.moderation
        .add_word(&deniz, word(WordList::Tr, "kumar", WordAction::Block))
        .await
        .unwrap();

    assert_eq!(entry.word, "free tickets");
    assert_eq!(entry.added_by, Some(deniz.id.0));
    assert_eq!(entry.added_by_name, "deniz");
    // Flagged texts are stored and queued; blocked ones are refused.
    w.moderation
        .screen(ada.id, review(), "FREE-tickets!")
        .await
        .unwrap();
    validation(w.moderation.screen(ada.id, review(), "Kumar oyna").await);
    let queue = w
        .moderation
        .queue(&deniz, Default::default())
        .await
        .unwrap();
    assert_eq!(
        queue.items.len(),
        1,
        "only the text after the change is queued"
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_word_already_on_the_list_in_another_case_is_a_conflict(db: PgPool) {
    let w = World::new(db);
    let deniz = w.user("deniz", Role::Moderator).await;
    w.moderation
        .add_word(&deniz, word(WordList::En, "casino", WordAction::Flag))
        .await
        .unwrap();

    let message = conflict(
        w.moderation
            .add_word(&deniz, word(WordList::En, "Casino", WordAction::Block))
            .await,
    );

    assert_eq!(
        message,
        "\"casino\" is already on the English list (Flag). Matching ignores case, so \"Casino\" is the same word."
    );
    // The other list is another list.
    w.moderation
        .add_word(&deniz, word(WordList::Tr, "Casino", WordAction::Block))
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_word_can_change_its_action_and_be_removed(db: PgPool) {
    let w = World::new(db);
    let mia = w.user("mia", Role::Admin).await;
    let ada = w.user("ada", Role::User).await;
    let entry = w
        .moderation
        .add_word(&mia, word(WordList::En, "spoilerbait", WordAction::Flag))
        .await
        .unwrap();

    let changed = w
        .moderation
        .change_word(&mia, entry.id, WordAction::Block)
        .await
        .unwrap();
    assert_eq!(changed.action, WordAction::Block);
    validation(w.moderation.screen(ada.id, review(), "spoilerbait").await);

    w.moderation.remove_word(&mia, entry.id).await.unwrap();
    w.moderation.remove_word(&mia, entry.id).await.unwrap();
    w.moderation
        .screen(ada.id, review(), "spoilerbait")
        .await
        .unwrap();
    assert!(
        w.moderation
            .word_list(&mia, WordList::En)
            .await
            .unwrap()
            .entries
            .is_empty()
    );
    assert!(matches!(
        w.moderation
            .change_word(&mia, entry.id, WordAction::Flag)
            .await,
        Err(AppError::NotFound)
    ));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn the_list_comes_newest_first_with_who_added_each_entry(db: PgPool) {
    let w = World::new(db);
    let deniz = w.user("deniz", Role::Moderator).await;
    for entry in ["casino", "bet now", "crypto giveaway"] {
        w.moderation
            .add_word(&deniz, word(WordList::En, entry, WordAction::Flag))
            .await
            .unwrap();
    }

    let list = w.moderation.word_list(&deniz, WordList::En).await.unwrap();

    let words: Vec<&str> = list.entries.iter().map(|e| e.word.as_str()).collect();
    assert_eq!(words, ["crypto giveaway", "bet now", "casino"]);
    assert_eq!(list.list, WordList::En);
    assert!(list.entries.iter().all(|e| e.added_by_name == "deniz"));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_blocked_domain_and_its_subdomains_are_refused_at_once(db: PgPool) {
    let w = World::new(db);
    let deniz = w.user("deniz", Role::Moderator).await;
    let ada = w.user("ada", Role::User).await;

    let blocked = w
        .moderation
        .block_domain(
            &deniz,
            NewBlockedDomain {
                domain: "*.Tix-Free.example".into(),
            },
        )
        .await
        .unwrap();

    assert_eq!(blocked.domain, "tix-free.example");
    assert!(
        w.moderation
            .check_link("https://www.tix-free.example/a")
            .is_err()
    );
    validation(
        w.moderation
            .screen(ada.id, review(), "see https://tix-free.example")
            .await,
    );
    conflict(
        w.moderation
            .block_domain(
                &deniz,
                NewBlockedDomain {
                    domain: "tix-free.example".into(),
                },
            )
            .await,
    );
    let message = validation(
        w.moderation
            .block_domain(
                &deniz,
                NewBlockedDomain {
                    domain: "https://betking.example/promo".into(),
                },
            )
            .await,
    );
    assert_eq!(
        message,
        "Enter a domain like example.com, without https:// or a path."
    );

    w.moderation
        .unblock_domain(&deniz, "tix-free.example")
        .await
        .unwrap();
    w.moderation
        .check_link("https://www.tix-free.example/a")
        .unwrap();
    assert!(
        w.moderation
            .blocked_domains(&deniz)
            .await
            .unwrap()
            .entries
            .is_empty()
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_new_service_loads_the_stored_lists_and_mode(db: PgPool) {
    // After a restart the API reads the lists again (FR-15.9).
    let w = World::new(db.clone());
    let mia = w.user("mia", Role::Admin).await;
    let ada = w.user("ada", Role::User).await;
    w.moderation
        .add_word(&mia, word(WordList::En, "casino", WordAction::Block))
        .await
        .unwrap();
    w.moderation
        .block_domain(
            &mia,
            NewBlockedDomain {
                domain: "tix-free.example".into(),
            },
        )
        .await
        .unwrap();

    let restarted = ModerationService::new(db, w.identity.clone());
    restarted.screen(ada.id, review(), "casino").await.unwrap();
    restarted.load_filter().await.unwrap();

    validation(restarted.screen(ada.id, review(), "casino").await);
    assert!(restarted.check_link("https://tix-free.example").is_err());
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn only_an_admin_turns_flag_only_mode_on_and_then_nothing_is_refused(db: PgPool) {
    let w = World::new(db);
    let mia = w.user("mia", Role::Admin).await;
    let deniz = w.user("deniz", Role::Moderator).await;
    let ada = w.user("ada", Role::User).await;
    w.moderation
        .add_word(&mia, word(WordList::En, "casino", WordAction::Block))
        .await
        .unwrap();

    assert!(matches!(
        w.moderation.set_flag_only(&deniz, true).await,
        Err(AppError::Forbidden)
    ));
    assert!(!w.moderation.settings(&deniz).await.unwrap().flag_only);

    let on = w.moderation.set_flag_only(&mia, true).await.unwrap();
    assert!(on.flag_only);
    assert_eq!(on.changed_by_name.as_deref(), Some("mia"));
    assert!(w.moderation.settings(&deniz).await.unwrap().flag_only);
    // Blocked words are published and flagged instead (FR-15.2).
    w.moderation
        .screen(ada.id, review(), "casino")
        .await
        .unwrap();
    assert_eq!(
        w.moderation
            .queue(&deniz, Default::default())
            .await
            .unwrap()
            .items
            .len(),
        1
    );

    w.moderation.set_flag_only(&mia, false).await.unwrap();
    validation(w.moderation.screen(ada.id, review(), "casino").await);
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn users_neither_read_nor_change_the_lists(db: PgPool) {
    let w = World::new(db);
    let ada = w.user("ada", Role::User).await;
    let forbidden = |result: Result<(), AppError>| {
        assert!(matches!(result, Err(AppError::Forbidden)), "{result:?}");
    };

    forbidden(w.moderation.word_list(&ada, WordList::En).await.map(|_| ()));
    forbidden(
        w.moderation
            .add_word(&ada, word(WordList::En, "casino", WordAction::Block))
            .await
            .map(|_| ()),
    );
    forbidden(
        w.moderation
            .change_word(&ada, Uuid::now_v7(), WordAction::Block)
            .await
            .map(|_| ()),
    );
    forbidden(w.moderation.remove_word(&ada, Uuid::now_v7()).await);
    forbidden(w.moderation.blocked_domains(&ada).await.map(|_| ()));
    forbidden(
        w.moderation
            .block_domain(
                &ada,
                NewBlockedDomain {
                    domain: "tix-free.example".into(),
                },
            )
            .await
            .map(|_| ()),
    );
    forbidden(w.moderation.unblock_domain(&ada, "tix-free.example").await);
    forbidden(w.moderation.settings(&ada).await.map(|_| ()));
    forbidden(w.moderation.set_flag_only(&ada, true).await.map(|_| ()));
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_list_holds_at_most_2000_entries(db: PgPool) {
    // W4: the filter stays small and a list loads in one answer.
    let w = World::new(db.clone());
    let deniz = w.user("deniz", Role::Moderator).await;
    sqlx::query(
        "INSERT INTO moderation.word_entries (id, list, word, word_key, action, added_by_name)
         SELECT gen_random_uuid(), 'en', 'w' || n, 'w' || n, 'flag', 'seed'
           FROM generate_series(1, 2000) AS n",
    )
    .execute(&db)
    .await
    .unwrap();

    conflict(
        w.moderation
            .add_word(&deniz, word(WordList::En, "spam more", WordAction::Flag))
            .await,
    );
    w.moderation
        .add_word(&deniz, word(WordList::Tr, "bir tane", WordAction::Flag))
        .await
        .unwrap();
}

/// SR-50 (#303): every change to the lists and the mode leaves a record of who made it, so
/// turning blocking off entry by entry is not silent. Removing what is not there adds none.
#[sqlx::test(migrations = "../../db/migrations")]
async fn every_list_change_is_recorded_with_who_made_it(db: PgPool) {
    let w = World::new(db.clone());
    let deniz = w.user("deniz", Role::Moderator).await;
    let ilker = w.user("ilker", Role::Admin).await;

    let entry = w
        .moderation
        .add_word(&deniz, word(WordList::Tr, "Kumar", WordAction::Block))
        .await
        .unwrap();
    w.moderation
        .change_word(&deniz, entry.id, WordAction::Flag)
        .await
        .unwrap();
    w.moderation.remove_word(&deniz, entry.id).await.unwrap();
    w.moderation.remove_word(&deniz, entry.id).await.unwrap();
    w.moderation
        .block_domain(
            &deniz,
            NewBlockedDomain {
                domain: "BetKing.example".into(),
            },
        )
        .await
        .unwrap();
    w.moderation
        .unblock_domain(&deniz, "betking.example")
        .await
        .unwrap();
    w.moderation
        .unblock_domain(&deniz, "betking.example")
        .await
        .unwrap();
    w.moderation.set_flag_only(&ilker, true).await.unwrap();

    type Row = (
        String,
        Option<Uuid>,
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<bool>,
    );
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT change, actor_id, actor_name, list, word, from_action, action, domain, flag_only
           FROM moderation.list_changes ORDER BY changed_at, id",
    )
    .fetch_all(&db)
    .await
    .unwrap();
    let s = |text: &str| Some(text.to_owned());
    let by_deniz = |change: &str| (change.to_owned(), Some(deniz.id.0), "deniz".to_owned());
    let word_row = |change: &str, from: Option<String>, to: Option<String>| {
        let (change, id, name) = by_deniz(change);
        (change, id, name, s("tr"), s("Kumar"), from, to, None, None)
    };
    let domain_row = |change: &str| {
        let (change, id, name) = by_deniz(change);
        (
            change,
            id,
            name,
            None,
            None,
            None,
            None,
            s("betking.example"),
            None,
        )
    };
    assert_eq!(
        rows,
        vec![
            word_row("word_added", None, s("block")),
            word_row("word_changed", s("block"), s("flag")),
            word_row("word_removed", s("flag"), None),
            domain_row("domain_blocked"),
            domain_row("domain_unblocked"),
            (
                "flag_only_changed".to_owned(),
                Some(ilker.id.0),
                "ilker".to_owned(),
                None,
                None,
                None,
                None,
                None,
                Some(true),
            ),
        ]
    );
}

/// The record outlives the staff account that made the change (ADR 0020).
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_list_change_keeps_the_name_after_the_account_is_deleted(db: PgPool) {
    let w = World::new(db.clone());
    let deniz = w.user("deniz", Role::Moderator).await;
    w.moderation
        .add_word(&deniz, word(WordList::En, "casino", WordAction::Block))
        .await
        .unwrap();

    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(deniz.id.0)
        .execute(&db)
        .await
        .unwrap();

    let (actor, name): (Option<Uuid>, String) =
        sqlx::query_as("SELECT actor_id, actor_name FROM moderation.list_changes")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!((actor, name.as_str()), (None, "deniz"));
}

/// #422 review: an entry added before the common-word guard cannot be changed either; it can
/// only be removed.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_common_entry_from_before_the_guard_is_not_changed(db: PgPool) {
    let w = World::new(db.clone());
    let deniz = w.user("deniz", Role::Moderator).await;
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO moderation.word_entries (id, list, word, word_key, action, added_by_name)
         VALUES ($1, 'tr', 'bir', 'bir', 'flag', 'seed')",
    )
    .bind(id)
    .execute(&db)
    .await
    .unwrap();

    let refused = w
        .moderation
        .change_word(&deniz, id, WordAction::Block)
        .await;
    assert!(validation(refused).contains("too common"));
    w.moderation.remove_word(&deniz, id).await.unwrap();
}

/// #467: a filter flag says which entry matched, from which list, how and with what action
/// (W-MOD-01.item-open: `English list · matched "i****t" (whole word) · Flag`). The match is
/// stored with the flag, so a later change of the list does not rewrite it.
#[sqlx::test(migrations = "../../db/migrations")]
async fn a_flag_names_the_matched_entry_and_keeps_it_after_the_list_changes(db: PgPool) {
    let w = World::new(db);
    let deniz = w.user("deniz", Role::Moderator).await;
    let ada = w.user("ada", Role::User).await;
    let idiot = w
        .moderation
        .add_word(&deniz, word(WordList::En, "idiot", WordAction::Flag))
        .await
        .unwrap();
    let tickets = w
        .moderation
        .add_word(&deniz, word(WordList::Tr, "bedava bilet", WordAction::Flag))
        .await
        .unwrap();
    w.moderation
        .screen(ada.id, review(), "You IDIOT, bedava bilet here, idiot!")
        .await
        .unwrap();
    let item = w
        .moderation
        .queue(&deniz, Default::default())
        .await
        .unwrap()
        .items[0]
        .id;
    let expected = vec![
        FlagMatch {
            list: Some(WordList::En),
            entry: "idiot".into(),
            how: MatchHow::WholeWord,
            action: WordAction::Flag,
        },
        FlagMatch {
            list: Some(WordList::Tr),
            entry: "bedava bilet".into(),
            how: MatchHow::Phrase,
            action: WordAction::Flag,
        },
    ];
    let matches = async || {
        w.moderation.queue_item(&deniz, item).await.unwrap().flags[0]
            .matches
            .clone()
    };
    assert_eq!(
        matches().await,
        expected,
        "each entry once, in the text's order"
    );

    w.moderation
        .change_word(&deniz, idiot.id, WordAction::Block)
        .await
        .unwrap();
    w.moderation.remove_word(&deniz, tickets.id).await.unwrap();

    assert_eq!(
        matches().await,
        expected,
        "the stored match, not the list now"
    );
}

/// #467: a flag stored before matches were kept names no entry.
#[sqlx::test(migrations = "../../db/migrations")]
async fn an_older_flag_names_no_entry(db: PgPool) {
    let w = World::new(db);
    let deniz = w.user("deniz", Role::Moderator).await;
    let ada = w.user("ada", Role::User).await;
    w.moderation
        .add_word(&deniz, word(WordList::En, "idiot", WordAction::Flag))
        .await
        .unwrap();
    w.moderation
        .screen(ada.id, review(), "idiot")
        .await
        .unwrap();
    let item = w
        .moderation
        .queue(&deniz, Default::default())
        .await
        .unwrap()
        .items[0]
        .id;
    sqlx::query(
        "INSERT INTO moderation.flags (id, item_id, reasons, text)
         VALUES ($1, $2, ARRAY['flagged_word'], 'idiot')",
    )
    .bind(Uuid::now_v7())
    .bind(item)
    .execute(&w.db)
    .await
    .unwrap();

    let flags = w.moderation.queue_item(&deniz, item).await.unwrap().flags;
    assert_eq!(flags.len(), 2);
    assert!(flags[1].matches.is_empty(), "{:?}", flags[1].matches);
}

/// #467: when a form is on two lists, the match names the entry that decided the verdict: a
/// block wins over a flag, as in `Filter::check`. Links and spam patterns name no entry.
#[test]
fn a_match_names_the_entry_that_decides() {
    let filter = Filter::from_lists(
        [
            (WordList::En, "casino", WordAction::Flag),
            (WordList::Tr, "Casino", WordAction::Block),
        ],
        ["spam.example"],
    )
    .flag_only(true);

    let found = filter.matches("CASINO night at https://spam.example");

    assert_eq!(
        found,
        vec![FlagMatch {
            list: Some(WordList::Tr),
            entry: "Casino".into(),
            how: MatchHow::WholeWord,
            action: WordAction::Block,
        }]
    );
    assert!(filter.matches("nothing here").is_empty());
}
