//! SQL of the recommender area. Every query targets the `recommender` schema only
//! (`scripts/check-schema-boundaries.sh` enforces this in CI).
//!
//! Plain storage: who may see or request whom (blocks, suspension) is decided by the service.

use kernel::UserId;
use sqlx::{PgConnection, PgPool};
use time::OffsetDateTime;

use crate::domain::relation::RequestState;
use crate::thresholds::DECLINED_REQUEST_RETRY_DAYS;

pub(crate) mod model;

/// Marks `user` for the next recompute. Marking twice keeps one row.
pub(crate) async fn mark_dirty(db: &PgPool, user: UserId) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO recommender.dirty_users (user_id) VALUES ($1)
         ON CONFLICT (user_id) DO UPDATE SET marked_at = now()",
    )
    .bind(user)
    .execute(db)
    .await?;
    Ok(())
}

/// Takes every marked user and removes the marks in the same statement. A user marked after
/// this call is left for the next run.
pub(crate) async fn take_dirty_users(db: &PgPool) -> sqlx::Result<Vec<UserId>> {
    let mut users: Vec<UserId> =
        sqlx::query_scalar("DELETE FROM recommender.dirty_users RETURNING user_id")
            .fetch_all(db)
            .await?;
    users.sort_unstable();
    Ok(users)
}

/// What [`request_or_match`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Requested {
    /// A new pending request from `requester` to `target`, or one declined at least
    /// `DECLINED_REQUEST_RETRY_DAYS` ago that is pending again.
    Pending,
    /// `target` had already asked `requester`, and that request is pending or still shows to
    /// `target` as sent (declined, SEC-REC-03): the pair is matched now (UI-156, choice 77).
    Matched,
    /// The pair was already matched; nothing changed.
    AlreadyMatched,
    /// A request from `requester` to `target` is pending, or was declined less than
    /// `DECLINED_REQUEST_RETRY_DAYS` ago.
    AlreadySent,
    /// A declined request `requester` had withdrawn, sent again before
    /// `DECLINED_REQUEST_RETRY_DAYS` were over: it shows as sent again, but `target` is not
    /// asked (SEC-REC-03). To `requester` it looks like [`Requested::Pending`].
    Resent,
}

/// Stores a match request, or matches the pair at once if `target` had already asked
/// `requester`. One transaction under the pair's lock, so two users asking each other at the
/// same moment are matched without a deadlock and without a request left behind.
pub(crate) async fn request_or_match(
    db: &PgPool,
    requester: UserId,
    target: UserId,
) -> sqlx::Result<Requested> {
    let mut tx = db.begin().await?;
    lock_pair(&mut tx, requester, target).await?;

    if matched(&mut tx, requester, target).await? {
        return Ok(Requested::AlreadyMatched);
    }
    if delete_pending(&mut tx, target, requester).await?
        || still_sent(&mut tx, target, requester).await?
    {
        insert_match(&mut tx, requester, target).await?;
        tx.commit().await?;
        return Ok(Requested::Matched);
    }
    // A declined request the requester withdrew while the decline still holds: it shows as
    // sent again (with a new time, like a new request), and it stays declined.
    let resent = sqlx::query(
        "UPDATE recommender.match_requests SET withdrawn_at = NULL, created_at = now()
         WHERE requester_id = $1 AND target_id = $2 AND withdrawn_at IS NOT NULL
           AND declined_at >= now() - make_interval(days => $3)",
    )
    .bind(requester)
    .bind(target)
    .bind(DECLINED_REQUEST_RETRY_DAYS)
    .execute(&mut *tx)
    .await?;
    if resent.rows_affected() == 1 {
        tx.commit().await?;
        return Ok(Requested::Resent);
    }
    // A new request, or a declined one old enough to be sent again (it starts over as new).
    let written = sqlx::query(
        "INSERT INTO recommender.match_requests (requester_id, target_id) VALUES ($1, $2)
         ON CONFLICT (requester_id, target_id) DO UPDATE
             SET created_at = now(), declined_at = NULL, withdrawn_at = NULL
             WHERE recommender.match_requests.declined_at
                   < now() - make_interval(days => $3)",
    )
    .bind(requester)
    .bind(target)
    .bind(DECLINED_REQUEST_RETRY_DAYS)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(if written.rows_affected() == 1 {
        Requested::Pending
    } else {
        Requested::AlreadySent
    })
}

/// What withdrawing a request did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Withdrawn {
    /// The pending request was deleted.
    Deleted,
    /// The request had been declined; it is kept and marked withdrawn, so the waiting time
    /// still applies while the requester no longer sees it.
    WasDeclined,
    /// No request from `requester` to `target` shows as sent: none, one already withdrawn, or
    /// one declined so long ago that it no longer shows.
    NoRequest,
}

/// Withdraws `requester`'s request to `target`. A pending request is deleted (it never counted
/// as declined); a declined one is kept with `withdrawn_at`, so withdrawing cannot shorten the
/// waiting time, and from then on looks to the requester like a deleted one (SEC-REC-03).
pub(crate) async fn withdraw_request(
    db: &PgPool,
    requester: UserId,
    target: UserId,
) -> sqlx::Result<Withdrawn> {
    let mut tx = db.begin().await?;
    lock_pair(&mut tx, requester, target).await?;
    let outcome = if delete_pending(&mut tx, requester, target).await? {
        Withdrawn::Deleted
    } else {
        let marked = sqlx::query(
            "UPDATE recommender.match_requests SET withdrawn_at = now()
             WHERE requester_id = $1 AND target_id = $2 AND withdrawn_at IS NULL
               AND declined_at >= now() - make_interval(days => $3)",
        )
        .bind(requester)
        .bind(target)
        .bind(DECLINED_REQUEST_RETRY_DAYS)
        .execute(&mut *tx)
        .await?;
        if marked.rows_affected() == 1 {
            Withdrawn::WasDeclined
        } else {
            Withdrawn::NoRequest
        }
    };
    tx.commit().await?;
    Ok(outcome)
}

/// What is stored between `viewer` and each of `others`: whether they are matched, the viewer's
/// request to them and their request to the viewer. Users with nothing stored are left out. A
/// declined request the viewer withdrew counts as none (SEC-REC-03).
pub(crate) async fn pair_states(
    db: &PgPool,
    viewer: UserId,
    others: &[UserId],
) -> sqlx::Result<Vec<PairState>> {
    let rows: Vec<(UserId, bool, Option<bool>, Option<bool>)> = sqlx::query_as(
        "WITH others AS (SELECT unnest($2::uuid[]) AS id),
              state AS (
                  SELECT declined_at IS NULL AS pending,
                         declined_at < now() - make_interval(days => $3) AS long_ago,
                         requester_id, target_id
                  FROM recommender.match_requests
                  WHERE ((requester_id = $1 AND target_id = ANY($2) AND withdrawn_at IS NULL)
                     OR (target_id = $1 AND requester_id = ANY($2))))
         SELECT o.id,
                EXISTS (SELECT 1 FROM recommender.matches m
                        WHERE (m.user_a = $1 AND m.user_b = o.id)
                           OR (m.user_b = $1 AND m.user_a = o.id)),
                (SELECT CASE WHEN s.pending THEN NULL ELSE s.long_ago END FROM state s
                 WHERE s.requester_id = $1 AND s.target_id = o.id),
                (SELECT CASE WHEN s.pending THEN NULL ELSE s.long_ago END FROM state s
                 WHERE s.requester_id = o.id AND s.target_id = $1)
         FROM others o",
    )
    .bind(viewer)
    .bind(others)
    .bind(DECLINED_REQUEST_RETRY_DAYS)
    .fetch_all(db)
    .await?;

    // The two request columns are NULL when the request is pending *or* missing, so ask once
    // more which requests exist; both queries are small (one row per listed user).
    let existing: Vec<(UserId, UserId)> = sqlx::query_as(
        "SELECT requester_id, target_id FROM recommender.match_requests
         WHERE (requester_id = $1 AND target_id = ANY($2) AND withdrawn_at IS NULL)
            OR (target_id = $1 AND requester_id = ANY($2))",
    )
    .bind(viewer)
    .bind(others)
    .fetch_all(db)
    .await?;
    let exists = |from: UserId, to: UserId| existing.contains(&(from, to));
    let state = |exists: bool, declined_long_ago: Option<bool>| {
        exists.then_some(match declined_long_ago {
            None => RequestState::Pending,
            Some(false) => RequestState::DeclinedRecently,
            Some(true) => RequestState::DeclinedLongAgo,
        })
    };

    Ok(rows
        .into_iter()
        .map(|(other, matched, sent, received)| PairState {
            other,
            matched,
            sent: state(exists(viewer, other), sent),
            received: state(exists(other, viewer), received),
        })
        .collect())
}

/// What is stored between a viewer and one other user (see [`pair_states`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PairState {
    pub other: UserId,
    pub matched: bool,
    pub sent: Option<RequestState>,
    pub received: Option<RequestState>,
}

/// Users whose request to `target` is waiting for an answer, newest first.
pub(crate) async fn pending_requests_to(db: &PgPool, target: UserId) -> sqlx::Result<Vec<UserId>> {
    sqlx::query_scalar(
        "SELECT requester_id FROM recommender.match_requests
         WHERE target_id = $1 AND declined_at IS NULL
           AND NOT EXISTS (SELECT 1 FROM recommender.matches m
                           WHERE (m.user_a, m.user_b) IN ((requester_id, target_id), (target_id, requester_id)))
         ORDER BY created_at DESC, requester_id",
    )
    .bind(target)
    .fetch_all(db)
    .await
}

/// Pending requests to `target` with the time each was sent, newest first, at most `limit`
/// (the Requests tab, "Received").
pub(crate) async fn received_requests(
    db: &PgPool,
    target: UserId,
    limit: i64,
) -> sqlx::Result<Vec<(UserId, OffsetDateTime)>> {
    sqlx::query_as(
        "SELECT requester_id, created_at FROM recommender.match_requests
         WHERE target_id = $1 AND declined_at IS NULL
           AND NOT EXISTS (SELECT 1 FROM recommender.matches m
                           WHERE (m.user_a, m.user_b) IN ((requester_id, target_id), (target_id, requester_id)))
         ORDER BY created_at DESC, requester_id
         LIMIT $2",
    )
    .bind(target)
    .bind(limit)
    .fetch_all(db)
    .await
}

/// Requests `requester` sent that still show as "request sent", newest first, at most `limit`
/// (the Requests tab, "Sent"). A declined request stays here until
/// `DECLINED_REQUEST_RETRY_DAYS` have passed, so the sender never learns it was declined, unless
/// the sender withdrew it (SEC-REC-03). A request also leaves once the pair is matched or the
/// target has a pending request back (BG-SOC-10): the sender then sees the match or that request,
/// and neither tells whether their own was declined. Since #341 a request back always matches the
/// pair (after a decline, and while the request is pending), so the request-back clause is only a
/// guard (choice 82).
pub(crate) async fn sent_requests(
    db: &PgPool,
    requester: UserId,
    limit: i64,
) -> sqlx::Result<Vec<(UserId, OffsetDateTime)>> {
    sqlx::query_as(
        "SELECT target_id, created_at FROM recommender.match_requests
         WHERE requester_id = $1 AND withdrawn_at IS NULL
           AND (declined_at IS NULL OR declined_at >= now() - make_interval(days => $2))
           AND NOT EXISTS (
               SELECT 1 FROM recommender.matches m
               WHERE m.user_a = LEAST(requester_id, target_id)
                 AND m.user_b = GREATEST(requester_id, target_id))
           AND NOT EXISTS (
               SELECT 1 FROM recommender.match_requests back
               WHERE back.requester_id = match_requests.target_id
                 AND back.target_id = match_requests.requester_id
                 AND back.declined_at IS NULL AND back.withdrawn_at IS NULL)
         ORDER BY created_at DESC, target_id
         LIMIT $3",
    )
    .bind(requester)
    .bind(DECLINED_REQUEST_RETRY_DAYS)
    .bind(limit)
    .fetch_all(db)
    .await
}

/// Declines the pending request from `requester` to `target`. `false` when there is none.
pub(crate) async fn decline_request(
    db: &PgPool,
    requester: UserId,
    target: UserId,
) -> sqlx::Result<bool> {
    let mut tx = db.begin().await?;
    lock_pair(&mut tx, requester, target).await?;
    let result = sqlx::query(
        "UPDATE recommender.match_requests SET declined_at = now()
         WHERE requester_id = $1 AND target_id = $2 AND declined_at IS NULL",
    )
    .bind(requester)
    .bind(target)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(result.rows_affected() == 1)
}

/// Approves the pending request from `requester` to `target`: the request is deleted and the
/// match created in one transaction, under the pair's lock. `false` (and no change) when there
/// is no pending request.
pub(crate) async fn approve_request(
    db: &PgPool,
    requester: UserId,
    target: UserId,
) -> sqlx::Result<bool> {
    let mut tx = db.begin().await?;
    lock_pair(&mut tx, requester, target).await?;
    if !delete_pending(&mut tx, requester, target).await? {
        return Ok(false);
    }
    insert_match(&mut tx, requester, target).await?;
    tx.commit().await?;
    Ok(true)
}

/// Serializes every change to the pair (x, y), in either order, until the transaction ends.
/// Without it, two users asking each other at once lock the two request rows in opposite order
/// and deadlock.
async fn lock_pair(conn: &mut PgConnection, x: UserId, y: UserId) -> sqlx::Result<()> {
    let (a, b) = ordered(x, y);
    sqlx::query(
        "SELECT pg_advisory_xact_lock(hashtextextended(($1::uuid)::text || ($2::uuid)::text, 0))",
    )
    .bind(a)
    .bind(b)
    .execute(conn)
    .await?;
    Ok(())
}

async fn matched(conn: &mut PgConnection, x: UserId, y: UserId) -> sqlx::Result<bool> {
    let (a, b) = ordered(x, y);
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM recommender.matches WHERE user_a = $1 AND user_b = $2)",
    )
    .bind(a)
    .bind(b)
    .fetch_one(conn)
    .await
}

/// Deletes the pending request from `requester` to `target`; `false` when there is none.
async fn delete_pending(
    conn: &mut PgConnection,
    requester: UserId,
    target: UserId,
) -> sqlx::Result<bool> {
    let deleted = sqlx::query(
        "DELETE FROM recommender.match_requests
         WHERE requester_id = $1 AND target_id = $2 AND declined_at IS NULL",
    )
    .bind(requester)
    .bind(target)
    .execute(conn)
    .await?;
    Ok(deleted.rows_affected() == 1)
}

/// Whether `requester`'s declined request to `target` still shows to `requester` as sent: not
/// withdrawn and declined less than `DECLINED_REQUEST_RETRY_DAYS` ago (SEC-REC-03). If
/// `target` asks back while it does, `target` accepts it (UI-156, choice 77).
async fn still_sent(
    conn: &mut PgConnection,
    requester: UserId,
    target: UserId,
) -> sqlx::Result<bool> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM recommender.match_requests
                        WHERE requester_id = $1 AND target_id = $2 AND withdrawn_at IS NULL
                          AND declined_at >= now() - make_interval(days => $3))",
    )
    .bind(requester)
    .bind(target)
    .bind(DECLINED_REQUEST_RETRY_DAYS)
    .fetch_one(conn)
    .await
}

/// Matches the pair and deletes every request between them, in both directions: a matched pair
/// has nothing left to answer or withdraw (UI-156).
async fn insert_match(conn: &mut PgConnection, x: UserId, y: UserId) -> sqlx::Result<()> {
    let (a, b) = ordered(x, y);
    sqlx::query(
        "INSERT INTO recommender.matches (user_a, user_b) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(a)
    .bind(b)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "DELETE FROM recommender.match_requests
         WHERE (requester_id = $1 AND target_id = $2) OR (requester_id = $2 AND target_id = $1)",
    )
    .bind(a)
    .bind(b)
    .execute(conn)
    .await?;
    Ok(())
}

/// Matched, or a match request either way, declined ones too (SR-20).
pub(crate) async fn have_met(db: &PgPool, x: UserId, y: UserId) -> sqlx::Result<bool> {
    let (low, high) = if x.0 < y.0 { (x.0, y.0) } else { (y.0, x.0) };
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM recommender.matches WHERE user_a = $1 AND user_b = $2)
             OR EXISTS (SELECT 1 FROM recommender.match_requests
                         WHERE (requester_id = $3 AND target_id = $4)
                            OR (requester_id = $4 AND target_id = $3))",
    )
    .bind(low)
    .bind(high)
    .bind(x.0)
    .bind(y.0)
    .fetch_one(db)
    .await
}

pub(crate) async fn are_matched(db: &PgPool, x: UserId, y: UserId) -> sqlx::Result<bool> {
    matched(&mut *db.acquire().await?, x, y).await
}

/// Which of `others` are matched with `user`, in one query.
pub(crate) async fn matched_among(
    db: &PgPool,
    user: UserId,
    others: &[UserId],
) -> sqlx::Result<Vec<UserId>> {
    let others: Vec<_> = others.iter().map(|other| other.0).collect();
    sqlx::query_scalar(
        "SELECT CASE WHEN user_a = $1 THEN user_b ELSE user_a END
           FROM recommender.matches
          WHERE (user_a = $1 AND user_b = ANY($2)) OR (user_b = $1 AND user_a = ANY($2))",
    )
    .bind(user)
    .bind(others)
    .fetch_all(db)
    .await
}

/// Everyone `user` is matched with, newest match first.
pub(crate) async fn matches_of(db: &PgPool, user: UserId) -> sqlx::Result<Vec<UserId>> {
    sqlx::query_scalar(
        "SELECT CASE WHEN user_a = $1 THEN user_b ELSE user_a END
         FROM recommender.matches WHERE user_a = $1 OR user_b = $1
         ORDER BY matched_at DESC, 1",
    )
    .bind(user)
    .fetch_all(db)
    .await
}

/// [`matches_of`] with the time of each match, at most `limit` (the Matches tab).
pub(crate) async fn recent_matches(
    db: &PgPool,
    user: UserId,
    limit: i64,
) -> sqlx::Result<Vec<(UserId, OffsetDateTime)>> {
    sqlx::query_as(
        "SELECT CASE WHEN user_a = $1 THEN user_b ELSE user_a END, matched_at
         FROM recommender.matches WHERE user_a = $1 OR user_b = $1
         ORDER BY matched_at DESC, 1
         LIMIT $2",
    )
    .bind(user)
    .bind(limit)
    .fetch_all(db)
    .await
}

/// A pair is stored with the smaller id first, so (x, y) and (y, x) are the same row.
fn ordered(x: UserId, y: UserId) -> (UserId, UserId) {
    if x < y { (x, y) } else { (y, x) }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    fn user(n: u128) -> UserId {
        UserId(Uuid::from_u128(n))
    }

    /// `true` when a new pending request was stored.
    async fn insert_request(db: &PgPool, requester: UserId, target: UserId) -> sqlx::Result<bool> {
        Ok(request_or_match(db, requester, target).await? == Requested::Pending)
    }

    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../tests/fixtures", scripts("users"))
    )]
    async fn dirty_users_are_taken_once(db: PgPool) {
        mark_dirty(&db, user(2)).await.unwrap();
        mark_dirty(&db, user(1)).await.unwrap();
        mark_dirty(&db, user(2)).await.unwrap();

        assert_eq!(take_dirty_users(&db).await.unwrap(), [user(1), user(2)]);
        assert!(take_dirty_users(&db).await.unwrap().is_empty());
    }

    /// FR-09.4: no match while the request is pending or after it is declined.
    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../tests/fixtures", scripts("users"))
    )]
    async fn a_match_exists_only_after_approval(db: PgPool) {
        let (ada, deniz) = (user(1), user(2));
        assert!(insert_request(&db, ada, deniz).await.unwrap());
        assert!(!insert_request(&db, ada, deniz).await.unwrap(), "duplicate");
        assert_eq!(pending_requests_to(&db, deniz).await.unwrap(), [ada]);
        assert!(!are_matched(&db, ada, deniz).await.unwrap(), "pending");

        assert!(approve_request(&db, ada, deniz).await.unwrap());
        assert!(are_matched(&db, ada, deniz).await.unwrap());
        assert!(are_matched(&db, deniz, ada).await.unwrap(), "either order");
        assert!(pending_requests_to(&db, deniz).await.unwrap().is_empty());
        assert_eq!(matches_of(&db, ada).await.unwrap(), [deniz]);
        assert_eq!(matches_of(&db, deniz).await.unwrap(), [ada]);
    }

    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../tests/fixtures", scripts("users"))
    )]
    async fn a_declined_request_creates_no_match_and_cannot_be_approved(db: PgPool) {
        let (baran, cem) = (user(4), user(5));
        insert_request(&db, baran, cem).await.unwrap();

        assert!(decline_request(&db, baran, cem).await.unwrap());
        assert!(!decline_request(&db, baran, cem).await.unwrap(), "already");
        assert!(pending_requests_to(&db, cem).await.unwrap().is_empty());
        assert!(!approve_request(&db, baran, cem).await.unwrap());
        assert!(!are_matched(&db, baran, cem).await.unwrap());
        assert!(
            !insert_request(&db, baran, cem).await.unwrap(),
            "not resent"
        );
    }

    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../tests/fixtures", scripts("users"))
    )]
    async fn asking_someone_who_asked_you_matches_the_pair(db: PgPool) {
        let (ada, deniz) = (user(1), user(2));
        let first = request_or_match(&db, ada, deniz).await.unwrap();
        assert_eq!(first, Requested::Pending);

        let second = request_or_match(&db, deniz, ada).await.unwrap();
        assert_eq!(second, Requested::Matched);
        assert!(are_matched(&db, ada, deniz).await.unwrap());
        assert!(pending_requests_to(&db, ada).await.unwrap().is_empty());
        assert!(pending_requests_to(&db, deniz).await.unwrap().is_empty());

        let third = request_or_match(&db, ada, deniz).await.unwrap();
        assert_eq!(third, Requested::AlreadyMatched);
    }

    /// Design decision (product owner, 2026-12-16, UI-156): a declined request cannot be resent
    /// before the waiting time (no harassment), but the user who declined can change their mind.
    /// While baran's request still shows to baran as sent (SEC-REC-03), cem asking baran is cem
    /// accepting it: the pair is matched at once and no request is left on either side.
    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../tests/fixtures", scripts("users"))
    )]
    async fn the_user_who_declined_matches_by_asking_back(db: PgPool) {
        let (baran, cem) = (user(4), user(5));
        insert_request(&db, baran, cem).await.unwrap();
        decline_request(&db, baran, cem).await.unwrap();

        let asked = request_or_match(&db, cem, baran).await.unwrap();
        assert_eq!(asked, Requested::Matched);
        assert!(are_matched(&db, baran, cem).await.unwrap());
        assert!(sent_requests(&db, baran, 10).await.unwrap().is_empty());
        assert!(sent_requests(&db, cem, 10).await.unwrap().is_empty());
        assert!(received_requests(&db, baran, 10).await.unwrap().is_empty());
        assert!(received_requests(&db, cem, 10).await.unwrap().is_empty());
        assert_eq!(request_rows(&db).await, 0, "no request row left");
    }

    /// UI-156: rows left by the old rules (a declined request kept after the pair matched) never
    /// show a matched pair under "Sent" or "Received".
    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../tests/fixtures", scripts("users"))
    )]
    async fn a_matched_pair_never_shows_as_a_request(db: PgPool) {
        let (baran, cem, ece) = (user(4), user(5), user(6));
        for (from, to, declined) in [(baran, cem, true), (ece, baran, false)] {
            sqlx::query(
                "INSERT INTO recommender.match_requests (requester_id, target_id, declined_at)
                 VALUES ($1, $2, CASE WHEN $3 THEN now() END)",
            )
            .bind(from)
            .bind(to)
            .bind(declined)
            .execute(&db)
            .await
            .unwrap();
            let (a, b) = ordered(from, to);
            sqlx::query("INSERT INTO recommender.matches (user_a, user_b) VALUES ($1, $2)")
                .bind(a)
                .bind(b)
                .execute(&db)
                .await
                .unwrap();
        }

        assert!(sent_requests(&db, baran, 10).await.unwrap().is_empty());
        assert!(received_requests(&db, baran, 10).await.unwrap().is_empty());
        assert!(pending_requests_to(&db, baran).await.unwrap().is_empty());
    }

    /// Every request row, in either direction.
    async fn request_rows(db: &PgPool) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM recommender.match_requests")
            .fetch_one(db)
            .await
            .unwrap()
    }

    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../tests/fixtures", scripts("users"))
    )]
    async fn approving_without_a_request_does_nothing(db: PgPool) {
        assert!(!approve_request(&db, user(1), user(2)).await.unwrap());
        assert!(!are_matched(&db, user(1), user(2)).await.unwrap());
    }

    #[sqlx::test(
        migrations = "../../db/migrations",
        fixtures(path = "../tests/fixtures", scripts("users"))
    )]
    async fn a_user_cannot_request_themself(db: PgPool) {
        assert!(insert_request(&db, user(1), user(1)).await.is_err());
    }
}
