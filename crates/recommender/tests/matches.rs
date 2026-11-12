//! Match use cases (FR-09.4, FR-09.5) through the public service.

use std::collections::HashMap;
use std::sync::Arc;

use identity::RelationshipLookup;
use kernel::{Actor, AppError, DomainEvent, EventBus, Role, UserId};
use recommender::{MatchRequestOutcome, Ratings, RecommenderService};
use sqlx::PgPool;
use tokio::sync::broadcast::Receiver;
use uuid::Uuid;

fn user(n: u128) -> UserId {
    UserId(Uuid::from_u128(n))
}

fn actor(id: UserId) -> Actor {
    Actor {
        id,
        role: Role::User,
    }
}

fn service(db: PgPool) -> (RecommenderService, Receiver<DomainEvent>) {
    let events = EventBus::default();
    let received = events.subscribe();
    let ratings = Arc::new(HashMap::<UserId, Ratings>::new());
    (RecommenderService::new(db, events, ratings), received)
}

const ADA: u128 = 1;
const DENIZ: u128 = 2;

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_match_exists_only_after_the_other_user_approves(db: PgPool) {
    let (service, mut events) = service(db);
    let (ada, deniz) = (user(ADA), user(DENIZ));

    let sent = service.request_match(&actor(ada), deniz).await.unwrap();
    assert_eq!(sent, MatchRequestOutcome::Requested);
    assert!(!service.are_matched(ada, deniz).await.unwrap(), "pending");
    assert_eq!(
        service.incoming_requests(&actor(deniz)).await.unwrap(),
        [ada]
    );
    assert!(events.try_recv().is_err(), "no event while pending");

    service.approve(&actor(deniz), ada).await.unwrap();

    assert!(service.are_matched(ada, deniz).await.unwrap());
    assert!(service.are_matched(deniz, ada).await.unwrap());
    assert_eq!(service.matches(&actor(ada)).await.unwrap(), [deniz]);
    assert_eq!(service.matches(&actor(deniz)).await.unwrap(), [ada]);
    assert!(
        service
            .incoming_requests(&actor(deniz))
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        events.try_recv().unwrap(),
        DomainEvent::MatchApproved { a: ada, b: deniz }
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn a_declined_request_gives_no_match_and_cannot_be_sent_again(db: PgPool) {
    let (service, mut events) = service(db);
    let (ada, deniz) = (user(ADA), user(DENIZ));
    service.request_match(&actor(ada), deniz).await.unwrap();

    service.decline(&actor(deniz), ada).await.unwrap();

    assert!(!service.are_matched(ada, deniz).await.unwrap());
    let again = service.request_match(&actor(ada), deniz).await;
    assert!(matches!(again, Err(AppError::Conflict(_))), "{again:?}");
    assert!(events.try_recv().is_err());
}

/// Design decision: the user who declined can still ask themself.
#[sqlx::test(migrations = "../../db/migrations")]
async fn the_user_who_declined_can_ask_later(db: PgPool) {
    let (service, _events) = service(db);
    let (ada, deniz) = (user(ADA), user(DENIZ));
    service.request_match(&actor(ada), deniz).await.unwrap();
    service.decline(&actor(deniz), ada).await.unwrap();

    let sent = service.request_match(&actor(deniz), ada).await.unwrap();
    assert_eq!(sent, MatchRequestOutcome::Requested);
    service.approve(&actor(ada), deniz).await.unwrap();
    assert!(service.are_matched(ada, deniz).await.unwrap());
}

/// Design decision: if both ask, both want it, so the match is created at once.
#[sqlx::test(migrations = "../../db/migrations")]
async fn asking_someone_who_already_asked_you_matches_at_once(db: PgPool) {
    let (service, mut events) = service(db);
    let (ada, deniz) = (user(ADA), user(DENIZ));
    service.request_match(&actor(ada), deniz).await.unwrap();

    let sent = service.request_match(&actor(deniz), ada).await.unwrap();

    assert_eq!(sent, MatchRequestOutcome::Matched);
    assert!(service.are_matched(ada, deniz).await.unwrap());
    assert!(
        service
            .incoming_requests(&actor(ada))
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        events.try_recv().unwrap(),
        DomainEvent::MatchApproved { a: ada, b: deniz }
    );
}

#[sqlx::test(migrations = "../../db/migrations")]
async fn requests_that_make_no_sense_are_refused(db: PgPool) {
    let (service, _events) = service(db);
    let (ada, deniz) = (user(ADA), user(DENIZ));

    let to_self = service.request_match(&actor(ada), ada).await;
    assert!(
        matches!(to_self, Err(AppError::Validation(_))),
        "{to_self:?}"
    );

    service.request_match(&actor(ada), deniz).await.unwrap();
    let twice = service.request_match(&actor(ada), deniz).await;
    assert!(matches!(twice, Err(AppError::Conflict(_))), "{twice:?}");

    service.approve(&actor(deniz), ada).await.unwrap();
    let matched = service.request_match(&actor(deniz), ada).await;
    assert!(matches!(matched, Err(AppError::Conflict(_))), "{matched:?}");
}

/// Only the target can answer, and only a request that exists.
#[sqlx::test(migrations = "../../db/migrations")]
async fn answering_a_request_that_does_not_exist_is_not_found(db: PgPool) {
    let (service, _events) = service(db);
    let (ada, deniz) = (user(ADA), user(DENIZ));

    let approve = service.approve(&actor(deniz), ada).await;
    assert!(matches!(approve, Err(AppError::NotFound)), "{approve:?}");
    let decline = service.decline(&actor(deniz), ada).await;
    assert!(matches!(decline, Err(AppError::NotFound)), "{decline:?}");

    // ada cannot approve her own request to deniz.
    service.request_match(&actor(ada), deniz).await.unwrap();
    let own = service.approve(&actor(ada), deniz).await;
    assert!(matches!(own, Err(AppError::NotFound)), "{own:?}");
    assert!(!service.are_matched(ada, deniz).await.unwrap());
}

/// identity asks through its trait for the *matches only* privacy level.
#[sqlx::test(migrations = "../../db/migrations")]
async fn identity_sees_matches_through_relationship_lookup(db: PgPool) {
    let (service, _events) = service(db);
    let (ada, deniz) = (user(ADA), user(DENIZ));
    let lookup: &dyn RelationshipLookup = &service;
    assert!(!lookup.are_matched(ada, deniz).await.unwrap());

    service.request_match(&actor(ada), deniz).await.unwrap();
    service.approve(&actor(deniz), ada).await.unwrap();

    assert!(lookup.are_matched(deniz, ada).await.unwrap());
}

/// Deadlock regression test. Two users asking each other at the same moment end up matched: no
/// error, no request left behind, and at least one of them is told about the match.
///
/// How the deadlock was found: the first version of `request_match` stored the request and then
/// approved the reverse one in separate statements. Two simultaneous requests locked the two
/// request rows in opposite order, and this test failed in 2 of 5 runs with Postgres error
/// `40P01 deadlock detected` (the user would have seen a 500). Fix: every change to a pair runs
/// in one transaction under a per-pair advisory lock (`store::lock_pair`); after the fix the
/// test passed 20 of 20 runs. Keep the 30 pairs: one pair alone rarely hits the race.
///
/// Protects: FR-09.4 (match after mutual consent), NFR-09 (no internal error reaches the user),
/// R-12 (a race found late would only show up in the final regression).
#[sqlx::test(migrations = "../../db/migrations")]
async fn deadlock_regression_simultaneous_requests_match_the_pair(db: PgPool) {
    let (service, _events) = service(db);
    for pair in 0..30 {
        let (a, b) = (user(100 + 2 * pair), user(101 + 2 * pair));
        let (actor_a, actor_b) = (actor(a), actor(b));
        let (from_a, from_b) = tokio::join!(
            service.request_match(&actor_a, b),
            service.request_match(&actor_b, a)
        );
        let (from_a, from_b) = (from_a.unwrap(), from_b.unwrap());

        assert!(service.are_matched(a, b).await.unwrap(), "pair {pair}");
        assert!(
            [from_a, from_b].contains(&MatchRequestOutcome::Matched),
            "pair {pair}: {from_a:?} {from_b:?}"
        );
        assert!(
            service
                .incoming_requests(&actor(a))
                .await
                .unwrap()
                .is_empty()
        );
        assert!(
            service
                .incoming_requests(&actor(b))
                .await
                .unwrap()
                .is_empty()
        );
    }
}

/// A double click on "approve": one approval wins, the other finds no request, and the match is
/// announced once.
///
/// Protects: FR-09.4 (one match per pair), NFR-30 (one `MatchApproved`, so one notification).
#[sqlx::test(migrations = "../../db/migrations")]
async fn approving_twice_at_once_matches_and_announces_once(db: PgPool) {
    let (service, mut events) = service(db);
    let (ada, deniz) = (user(ADA), user(DENIZ));
    service.request_match(&actor(ada), deniz).await.unwrap();

    let deniz_actor = actor(deniz);
    let (first, second) = tokio::join!(
        service.approve(&deniz_actor, ada),
        service.approve(&deniz_actor, ada)
    );

    let results = [first, second];
    assert_eq!(
        results.iter().filter(|r| r.is_ok()).count(),
        1,
        "{results:?}"
    );
    assert!(
        results.iter().any(|r| matches!(r, Err(AppError::NotFound))),
        "{results:?}"
    );
    assert!(service.are_matched(ada, deniz).await.unwrap());
    assert!(events.try_recv().is_ok());
    assert!(events.try_recv().is_err(), "announced twice");
}

/// Risk 3: a double click on "send request". One click stores the request, the other is told
/// it was already sent; one request exists.
///
/// Protects: FR-09.4 (one request per direction), NFR-09 (a 409, not a 500).
#[sqlx::test(migrations = "../../db/migrations")]
async fn sending_a_request_twice_at_once_stores_one_request(db: PgPool) {
    let (service, _events) = service(db);
    for pair in 0..30 {
        let (ada, deniz) = (user(200 + 2 * pair), user(201 + 2 * pair));
        let ada_actor = actor(ada);
        let (first, second) = tokio::join!(
            service.request_match(&ada_actor, deniz),
            service.request_match(&ada_actor, deniz)
        );

        let results = [first, second];
        let sent = results
            .iter()
            .filter(|r| matches!(r, Ok(MatchRequestOutcome::Requested)))
            .count();
        let refused = results
            .iter()
            .filter(|r| matches!(r, Err(AppError::Conflict(_))))
            .count();
        assert_eq!((sent, refused), (1, 1), "pair {pair}: {results:?}");
        assert_eq!(
            service.incoming_requests(&actor(deniz)).await.unwrap(),
            [ada]
        );
    }
}

/// Risk 4: approve and decline of the same request at the same moment. Exactly one wins: either
/// the pair is matched, or the request is declined and there is no match. Never both.
///
/// Protects: FR-09.4 ("no match exists ... after it is declined").
#[sqlx::test(migrations = "../../db/migrations")]
async fn approve_and_decline_at_once_have_one_winner(db: PgPool) {
    let (service, mut events) = service(db);
    for pair in 0..30 {
        let (ada, deniz) = (user(300 + 2 * pair), user(301 + 2 * pair));
        service.request_match(&actor(ada), deniz).await.unwrap();

        let deniz_actor = actor(deniz);
        let (approved, declined) = tokio::join!(
            service.approve(&deniz_actor, ada),
            service.decline(&deniz_actor, ada)
        );

        assert!(
            approved.is_ok() != declined.is_ok(),
            "pair {pair}: {approved:?} {declined:?}"
        );
        let loser = if approved.is_ok() {
            &declined
        } else {
            &approved
        };
        assert!(matches!(loser, Err(AppError::NotFound)), "pair {pair}");
        assert_eq!(
            service.are_matched(ada, deniz).await.unwrap(),
            approved.is_ok(),
            "pair {pair}"
        );
        assert_eq!(events.try_recv().is_ok(), approved.is_ok(), "pair {pair}");
        assert!(
            service
                .incoming_requests(&actor(deniz))
                .await
                .unwrap()
                .is_empty()
        );
    }
}

/// Risk 5: deniz approves ada's request while also sending her own request to ada. The pair is
/// matched once, with one `MatchApproved` and no request left behind.
///
/// Protects: FR-09.4 (one match per pair), NFR-30 (one notification).
#[sqlx::test(migrations = "../../db/migrations")]
async fn approving_while_asking_back_matches_once(db: PgPool) {
    let (service, mut events) = service(db);
    for pair in 0..30 {
        let (ada, deniz) = (user(400 + 2 * pair), user(401 + 2 * pair));
        service.request_match(&actor(ada), deniz).await.unwrap();

        let deniz_actor = actor(deniz);
        let (approved, asked) = tokio::join!(
            service.approve(&deniz_actor, ada),
            service.request_match(&deniz_actor, ada)
        );

        // One of the two calls makes the match; the other finds it already made.
        let made_by_approve = approved.is_ok();
        let made_by_request = matches!(asked, Ok(MatchRequestOutcome::Matched));
        assert!(
            made_by_approve != made_by_request,
            "pair {pair}: {approved:?} {asked:?}"
        );
        assert!(
            service.are_matched(ada, deniz).await.unwrap(),
            "pair {pair}"
        );
        assert!(events.try_recv().is_ok(), "pair {pair}: no event");
        assert!(events.try_recv().is_err(), "pair {pair}: announced twice");
        for side in [ada, deniz] {
            assert!(
                service
                    .incoming_requests(&actor(side))
                    .await
                    .unwrap()
                    .is_empty()
            );
        }
    }
}
