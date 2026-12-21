//! Match use cases (FR-09.4, FR-09.5) through the public service.

use std::collections::HashMap;
use std::sync::Arc;

use identity::RelationshipLookup;
use kernel::{Actor, AppError, DomainEvent, EventBus, Role, SessionId, UserId};
use recommender::{MatchRequestOutcome, Ratings, RecommenderService, Relation};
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
        session: SessionId(Uuid::now_v7()),
    }
}

fn service(db: PgPool) -> (RecommenderService, Receiver<DomainEvent>) {
    let events = EventBus::default();
    let received = events.subscribe();
    let ratings = Arc::new(HashMap::<UserId, Ratings>::new());
    (RecommenderService::new(db, events, ratings), received)
}

/// The `MatchApproved` events published so far (`MatchRequested` ones are skipped).
fn approvals(events: &mut Receiver<DomainEvent>) -> Vec<DomainEvent> {
    std::iter::from_fn(|| events.try_recv().ok())
        .filter(|e| matches!(e, DomainEvent::MatchApproved { .. }))
        .collect()
}

/// The `MatchRequested` events published so far (`MatchApproved` ones are skipped).
fn requests(events: &mut Receiver<DomainEvent>) -> Vec<DomainEvent> {
    std::iter::from_fn(|| events.try_recv().ok())
        .filter(|e| matches!(e, DomainEvent::MatchRequested { .. }))
        .collect()
}

/// Moves the decline of `requester`'s request to `target` `days` into the past.
async fn decline_days_ago(db: &PgPool, requester: UserId, target: UserId, days: i32) {
    sqlx::query(
        "UPDATE recommender.match_requests
         SET declined_at = now() - make_interval(days => $3)
         WHERE requester_id = $1 AND target_id = $2",
    )
    .bind(requester)
    .bind(target)
    .bind(days)
    .execute(db)
    .await
    .unwrap();
}

const ADA: u128 = 1;
const DENIZ: u128 = 2;

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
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
    assert_eq!(
        events.try_recv().unwrap(),
        DomainEvent::MatchRequested {
            requester: ada,
            target: deniz
        },
        "the notification event"
    );
    assert!(events.try_recv().is_err(), "no match event while pending");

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
        approvals(&mut events)[0],
        DomainEvent::MatchApproved { a: ada, b: deniz }
    );
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn a_declined_request_gives_no_match_and_cannot_be_sent_again(db: PgPool) {
    let (service, mut events) = service(db);
    let (ada, deniz) = (user(ADA), user(DENIZ));
    service.request_match(&actor(ada), deniz).await.unwrap();

    service.decline(&actor(deniz), ada).await.unwrap();

    assert!(!service.are_matched(ada, deniz).await.unwrap());
    let again = service.request_match(&actor(ada), deniz).await;
    assert!(matches!(again, Err(AppError::Conflict(_))), "{again:?}");
    assert!(approvals(&mut events).is_empty());
}

/// Design decision (product owner, 2026-12-16, UI-156): the user who declined can change their
/// mind. ada still sees her request as sent (SEC-REC-03), so deniz asking her accepts it: they
/// are matched at once, announced once, and neither has a request left to answer or withdraw.
#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn the_user_who_declined_matches_by_asking_back(db: PgPool) {
    let (service, mut events) = service(db);
    let (ada, deniz) = (user(ADA), user(DENIZ));
    service.request_match(&actor(ada), deniz).await.unwrap();
    service.decline(&actor(deniz), ada).await.unwrap();
    std::iter::from_fn(|| events.try_recv().ok()).count();

    let sent = service.request_match(&actor(deniz), ada).await.unwrap();
    assert_eq!(sent, MatchRequestOutcome::Matched);
    assert!(service.are_matched(ada, deniz).await.unwrap());
    assert_eq!(approvals(&mut events).len(), 1, "announced once");
    for (viewer, other) in [(ada, deniz), (deniz, ada)] {
        let seen = service.relations(&actor(viewer), &[other]).await.unwrap();
        assert_eq!(seen[&other], Relation::Matched);
        assert!(
            service
                .incoming_requests(&actor(viewer))
                .await
                .unwrap()
                .is_empty()
        );
        assert!(matches!(
            service.withdraw_request(&actor(viewer), other).await,
            Err(AppError::NotFound)
        ));
    }
}

/// UI-156: once ada withdrew her declined request she no longer sees it, so deniz asking her is
/// a new request she answers, as usual.
#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn asking_back_after_a_withdrawn_decline_is_a_new_request(db: PgPool) {
    let (service, mut events) = service(db);
    let (ada, deniz) = (user(ADA), user(DENIZ));
    service.request_match(&actor(ada), deniz).await.unwrap();
    service.decline(&actor(deniz), ada).await.unwrap();
    service.withdraw_request(&actor(ada), deniz).await.unwrap();
    requests(&mut events);

    let sent = service.request_match(&actor(deniz), ada).await.unwrap();
    assert_eq!(sent, MatchRequestOutcome::Requested);
    assert!(!service.are_matched(ada, deniz).await.unwrap());
    assert_eq!(
        service.incoming_requests(&actor(ada)).await.unwrap(),
        [deniz]
    );
    assert_eq!(requests(&mut events).len(), 1, "ada is told");
}

/// UI-156: after the waiting time ada no longer sees her declined request either, so deniz
/// asking her is a new request.
#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn asking_back_after_the_decline_expired_is_a_new_request(db: PgPool) {
    let (service, _events) = service(db.clone());
    let (ada, deniz) = (user(ADA), user(DENIZ));
    service.request_match(&actor(ada), deniz).await.unwrap();
    service.decline(&actor(deniz), ada).await.unwrap();
    decline_days_ago(&db, ada, deniz, 31).await;

    let sent = service.request_match(&actor(deniz), ada).await.unwrap();
    assert_eq!(sent, MatchRequestOutcome::Requested);
    assert!(!service.are_matched(ada, deniz).await.unwrap());
    assert_eq!(
        service.incoming_requests(&actor(ada)).await.unwrap(),
        [deniz]
    );
}

/// Design decision: if both ask, both want it, so the match is created at once.
#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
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
        approvals(&mut events),
        [DomainEvent::MatchApproved { a: ada, b: deniz }]
    );
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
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
#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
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
#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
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
#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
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
#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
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
    assert_eq!(approvals(&mut events).len(), 1, "announced once");
}

/// Risk 3: a double click on "send request". One click stores the request, the other is told
/// it was already sent; one request exists.
///
/// Protects: FR-09.4 (one request per direction), NFR-09 (a 409, not a 500).
#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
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
#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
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
        assert_eq!(
            approvals(&mut events).len(),
            usize::from(approved.is_ok()),
            "pair {pair}"
        );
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
#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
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
        assert_eq!(
            approvals(&mut events).len(),
            1,
            "pair {pair}: announced once"
        );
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

/// Design decision (2026-11-14, replaces "never again"): a declined request can be sent again
/// after `DECLINED_REQUEST_RETRY_DAYS` (30), not before; the sender never learns it was declined.
/// Protects: FR-09.4.
#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn a_declined_request_can_be_sent_again_after_thirty_days(db: PgPool) {
    let (service, mut events) = service(db.clone());
    let (ada, deniz) = (user(ADA), user(DENIZ));
    service.request_match(&actor(ada), deniz).await.unwrap();
    service.decline(&actor(deniz), ada).await.unwrap();
    requests(&mut events);

    decline_days_ago(&db, ada, deniz, 29).await;
    let early = service.request_match(&actor(ada), deniz).await;
    assert!(matches!(early, Err(AppError::Conflict(_))), "{early:?}");
    assert!(requests(&mut events).is_empty(), "no notification");

    decline_days_ago(&db, ada, deniz, 31).await;
    let again = service.request_match(&actor(ada), deniz).await.unwrap();
    assert_eq!(again, MatchRequestOutcome::Requested);
    assert_eq!(
        service.incoming_requests(&actor(deniz)).await.unwrap(),
        [ada]
    );
    assert_eq!(requests(&mut events).len(), 1, "deniz is told again");

    service.approve(&actor(deniz), ada).await.unwrap();
    assert!(service.are_matched(ada, deniz).await.unwrap());
}

/// Withdrawing a pending request deletes it, so it can be sent again at once; it never counted
/// as declined. Protects: FR-09.4.
#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn a_withdrawn_request_disappears_and_can_be_sent_again(db: PgPool) {
    let (service, _events) = service(db);
    let (ada, deniz) = (user(ADA), user(DENIZ));
    service.request_match(&actor(ada), deniz).await.unwrap();

    service.withdraw_request(&actor(ada), deniz).await.unwrap();
    assert!(
        service
            .incoming_requests(&actor(deniz))
            .await
            .unwrap()
            .is_empty()
    );
    assert!(matches!(
        service.approve(&actor(deniz), ada).await,
        Err(AppError::NotFound)
    ));

    let again = service.request_match(&actor(ada), deniz).await.unwrap();
    assert_eq!(again, MatchRequestOutcome::Requested);
    assert!(matches!(
        service.withdraw_request(&actor(deniz), ada).await,
        Err(AppError::NotFound)
    ));
}

/// SEC-REC-03 (product owner, 2026-12-07): withdrawing a declined request looks exactly like
/// withdrawing a pending one. The request leaves "Sent", the button offers a new request, a second
/// withdrawal is `NotFound`, and sending it again is "requested" again. The decline still holds in
/// secret: the target is not asked again before the 30 days are over. Protects: FR-09.4.
#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn withdrawing_a_declined_request_looks_like_withdrawing_a_pending_one(db: PgPool) {
    let (service, mut events) = service(db.clone());
    let (ada, deniz) = (user(ADA), user(DENIZ));
    service.request_match(&actor(ada), deniz).await.unwrap();
    service.decline(&actor(deniz), ada).await.unwrap();
    requests(&mut events);

    service.withdraw_request(&actor(ada), deniz).await.unwrap();
    let seen = service.relations(&actor(ada), &[deniz]).await.unwrap();
    assert_eq!(
        seen[&deniz],
        Relation::None,
        "gone, like a withdrawn pending request"
    );
    assert!(matches!(
        service.withdraw_request(&actor(ada), deniz).await,
        Err(AppError::NotFound)
    ));

    let again = service.request_match(&actor(ada), deniz).await.unwrap();
    assert_eq!(again, MatchRequestOutcome::Requested);
    let seen = service.relations(&actor(ada), &[deniz]).await.unwrap();
    assert_eq!(seen[&deniz], Relation::RequestSent);
    let twice = service.request_match(&actor(ada), deniz).await;
    assert!(matches!(twice, Err(AppError::Conflict(_))), "{twice:?}");

    // deniz is not asked again: no request to answer, no event for a notification.
    assert!(requests(&mut events).is_empty());
    assert!(
        service
            .incoming_requests(&actor(deniz))
            .await
            .unwrap()
            .is_empty()
    );
    let deniz_sees = service.relations(&actor(deniz), &[ada]).await.unwrap();
    assert_eq!(deniz_sees[&ada], Relation::None);

    // After the 30 days a new request reaches deniz as usual.
    service.withdraw_request(&actor(ada), deniz).await.unwrap();
    decline_days_ago(&db, ada, deniz, 31).await;
    let later = service.request_match(&actor(ada), deniz).await.unwrap();
    assert_eq!(later, MatchRequestOutcome::Requested);
    assert_eq!(requests(&mut events).len(), 1);
    assert_eq!(
        service
            .incoming_requests(&actor(deniz))
            .await
            .unwrap()
            .len(),
        1
    );
}

/// Every listed user shows where the viewer stands, like follow requests on Instagram: the one
/// who was asked sees "Accept" right on the list, and a decline is never shown to the sender.
/// Protects: FR-09.2, FR-09.4.
#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn each_user_on_a_list_shows_where_the_viewer_stands(db: PgPool) {
    let (service, _events) = service(db.clone());
    let (ada, deniz, baran, cem, ece) = (user(1), user(2), user(3), user(4), user(5));
    // ada asked deniz; baran asked ada; ada and cem are matched; ece has nothing with ada.
    service.request_match(&actor(ada), deniz).await.unwrap();
    service.request_match(&actor(baran), ada).await.unwrap();
    service.request_match(&actor(ada), cem).await.unwrap();
    service.approve(&actor(cem), ada).await.unwrap();

    let all = [deniz, baran, cem, ece];
    let seen = service.relations(&actor(ada), &all).await.unwrap();
    assert_eq!(seen[&deniz], Relation::RequestSent);
    assert_eq!(seen[&baran], Relation::RequestReceived);
    assert_eq!(seen[&cem], Relation::Matched);
    assert_eq!(seen[&ece], Relation::None);

    // The other side of the same pairs.
    let deniz_sees = service.relations(&actor(deniz), &[ada]).await.unwrap();
    assert_eq!(deniz_sees[&ada], Relation::RequestReceived);
    let baran_sees = service.relations(&actor(baran), &[ada]).await.unwrap();
    assert_eq!(baran_sees[&ada], Relation::RequestSent);

    // deniz declines: ada still sees "request sent" for 30 days, deniz sees nothing.
    service.decline(&actor(deniz), ada).await.unwrap();
    let seen = service.relations(&actor(ada), &[deniz]).await.unwrap();
    assert_eq!(
        seen[&deniz],
        Relation::RequestSent,
        "the decline stays hidden"
    );
    let deniz_sees = service.relations(&actor(deniz), &[ada]).await.unwrap();
    assert_eq!(deniz_sees[&ada], Relation::None);

    decline_days_ago(&db, ada, deniz, 31).await;
    let seen = service.relations(&actor(ada), &[deniz]).await.unwrap();
    assert_eq!(seen[&deniz], Relation::None, "may ask again");
}

/// The lookup identity's `matches_only` level uses (bound in `services/api/src/state.rs`): it
/// answers from the matches table, in either order, and for many users in one call; a pending
/// request is no match. It holds only the pool, so binding it into identity makes no reference
/// cycle once recommender holds identity (#94).
#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn the_match_lookup_answers_for_identity(db: PgPool) {
    let (service, _) = service(db);
    let (ada, deniz, cem, emre) = (user(ADA), user(DENIZ), user(3), user(4));
    service.request_match(&actor(ada), deniz).await.unwrap();
    service.approve(&actor(deniz), ada).await.unwrap();
    service.request_match(&actor(ada), cem).await.unwrap();

    let lookup: Arc<dyn RelationshipLookup> = Arc::new(service.match_lookup());

    assert!(lookup.are_matched(ada, deniz).await.unwrap());
    assert!(lookup.are_matched(deniz, ada).await.unwrap());
    assert!(!lookup.are_matched(ada, cem).await.unwrap(), "pending");
    assert_eq!(
        lookup
            .matched_among(ada, &[deniz, cem, emre])
            .await
            .unwrap(),
        [deniz].into()
    );
    assert_eq!(
        lookup.matched_among(deniz, &[ada, cem]).await.unwrap(),
        [ada].into()
    );
    assert!(lookup.matched_among(ada, &[]).await.unwrap().is_empty());
}

/// The `MatchRequestWithdrawn` events published so far (the others are skipped).
fn withdrawals(events: &mut Receiver<DomainEvent>) -> Vec<DomainEvent> {
    std::iter::from_fn(|| events.try_recv().ok())
        .filter(|e| matches!(e, DomainEvent::MatchRequestWithdrawn { .. }))
        .collect()
}

/// Withdrawing a pending request tells the other areas once, so notification can take back the
/// target's "Match request from …" notice (#136). Nothing else does: no request, a second
/// withdrawal, a decline, or withdrawing a declined request (the decline stays hidden).
/// Protects: FR-09.4, FR-12.5.
#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn only_withdrawing_a_pending_request_publishes_match_request_withdrawn(db: PgPool) {
    let (service, mut events) = service(db);
    let (ada, deniz, baran) = (user(ADA), user(DENIZ), user(3));

    // No request yet.
    assert!(service.withdraw_request(&actor(ada), deniz).await.is_err());
    assert_eq!(withdrawals(&mut events), vec![]);

    service.request_match(&actor(ada), deniz).await.unwrap();
    service.withdraw_request(&actor(ada), deniz).await.unwrap();
    assert_eq!(
        withdrawals(&mut events),
        vec![DomainEvent::MatchRequestWithdrawn {
            requester: ada,
            target: deniz
        }]
    );

    // A second withdrawal finds nothing.
    assert!(service.withdraw_request(&actor(ada), deniz).await.is_err());
    assert_eq!(withdrawals(&mut events), vec![]);

    // A decline publishes no withdrawal (it has its own event, BG-SOC-05), and neither does
    // withdrawing the declined request.
    service.request_match(&actor(baran), deniz).await.unwrap();
    service.decline(&actor(deniz), baran).await.unwrap();
    service
        .withdraw_request(&actor(baran), deniz)
        .await
        .unwrap();
    assert_eq!(withdrawals(&mut events), vec![]);
}

/// The `MatchRequestDeclined` events published so far (the others are skipped).
fn declines(events: &mut Receiver<DomainEvent>) -> Vec<DomainEvent> {
    std::iter::from_fn(|| events.try_recv().ok())
        .filter(|e| matches!(e, DomainEvent::MatchRequestDeclined { .. }))
        .collect()
}

/// BG-SOC-05 (UI-157): declining a pending request tells notification once, so the target's own
/// "Match request" notice is marked read. The event stays in the process: the requester is
/// never told (SEC-REC-03).
#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn declining_publishes_match_request_declined(db: PgPool) {
    let (service, mut events) = service(db);
    let (ada, deniz) = (user(ADA), user(DENIZ));
    service.request_match(&actor(ada), deniz).await.unwrap();

    service.decline(&actor(deniz), ada).await.unwrap();

    assert_eq!(
        declines(&mut events),
        vec![DomainEvent::MatchRequestDeclined {
            requester: ada,
            target: deniz
        }]
    );
}

/// BG-SOC-05: no pending request, no event: nothing to decline, or declined already.
#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn declining_nothing_publishes_nothing(db: PgPool) {
    let (service, mut events) = service(db);
    let (ada, deniz) = (user(ADA), user(DENIZ));

    assert!(matches!(
        service.decline(&actor(deniz), ada).await,
        Err(AppError::NotFound)
    ));
    service.request_match(&actor(ada), deniz).await.unwrap();
    service.decline(&actor(deniz), ada).await.unwrap();
    declines(&mut events);
    assert!(service.decline(&actor(deniz), ada).await.is_err());

    assert_eq!(declines(&mut events), vec![]);
}
