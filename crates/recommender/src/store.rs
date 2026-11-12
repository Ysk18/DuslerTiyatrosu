//! SQL of the recommender area. Every query targets the `recommender` schema only
//! (`scripts/check-schema-boundaries.sh` enforces this in CI).
//!
//! Plain storage: who may see or request whom (blocks, suspension) is decided by the service.

use kernel::UserId;
use sqlx::PgPool;

use crate::taste::Twin;

/// Replaces the stored twin list of `user` with `twins`, in one transaction.
pub(crate) async fn replace_twins(db: &PgPool, user: UserId, twins: &[Twin]) -> sqlx::Result<()> {
    let mut tx = db.begin().await?;
    sqlx::query("DELETE FROM recommender.similarities WHERE user_id = $1")
        .bind(user)
        .execute(&mut *tx)
        .await?;
    for twin in twins {
        sqlx::query(
            "INSERT INTO recommender.similarities (user_id, twin_id, score) VALUES ($1, $2, $3)",
        )
        .bind(user)
        .bind(twin.user)
        .bind(twin.score)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await
}

/// Stored twin list of `user`, best match first (ties by id, as the engine orders them).
pub(crate) async fn twins(db: &PgPool, user: UserId) -> sqlx::Result<Vec<Twin>> {
    let rows: Vec<(UserId, f32)> = sqlx::query_as(
        "SELECT twin_id, score FROM recommender.similarities
         WHERE user_id = $1 ORDER BY score DESC, twin_id",
    )
    .bind(user)
    .fetch_all(db)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(user, score)| Twin { user, score })
        .collect())
}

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

/// Stores a match request. `false` when one from `requester` to `target` already exists
/// (pending or declined).
pub(crate) async fn insert_request(
    db: &PgPool,
    requester: UserId,
    target: UserId,
) -> sqlx::Result<bool> {
    let result = sqlx::query(
        "INSERT INTO recommender.match_requests (requester_id, target_id) VALUES ($1, $2)
         ON CONFLICT DO NOTHING",
    )
    .bind(requester)
    .bind(target)
    .execute(db)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Users whose request to `target` is waiting for an answer, newest first.
pub(crate) async fn pending_requests_to(db: &PgPool, target: UserId) -> sqlx::Result<Vec<UserId>> {
    sqlx::query_scalar(
        "SELECT requester_id FROM recommender.match_requests
         WHERE target_id = $1 AND declined_at IS NULL
         ORDER BY created_at DESC, requester_id",
    )
    .bind(target)
    .fetch_all(db)
    .await
}

/// Declines the pending request from `requester` to `target`. `false` when there is none.
pub(crate) async fn decline_request(
    db: &PgPool,
    requester: UserId,
    target: UserId,
) -> sqlx::Result<bool> {
    let result = sqlx::query(
        "UPDATE recommender.match_requests SET declined_at = now()
         WHERE requester_id = $1 AND target_id = $2 AND declined_at IS NULL",
    )
    .bind(requester)
    .bind(target)
    .execute(db)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Approves the pending request from `requester` to `target`: the request is deleted and the
/// match created in one transaction. `false` (and no change) when there is no pending request.
pub(crate) async fn approve_request(
    db: &PgPool,
    requester: UserId,
    target: UserId,
) -> sqlx::Result<bool> {
    let mut tx = db.begin().await?;
    let deleted = sqlx::query(
        "DELETE FROM recommender.match_requests
         WHERE requester_id = $1 AND target_id = $2 AND declined_at IS NULL",
    )
    .bind(requester)
    .bind(target)
    .execute(&mut *tx)
    .await?;
    if deleted.rows_affected() == 0 {
        return Ok(false);
    }
    let (a, b) = ordered(requester, target);
    sqlx::query(
        "INSERT INTO recommender.matches (user_a, user_b) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(a)
    .bind(b)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(true)
}

pub(crate) async fn are_matched(db: &PgPool, x: UserId, y: UserId) -> sqlx::Result<bool> {
    let (a, b) = ordered(x, y);
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM recommender.matches WHERE user_a = $1 AND user_b = $2)",
    )
    .bind(a)
    .bind(b)
    .fetch_one(db)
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

    #[sqlx::test(migrations = "../../db/migrations")]
    async fn twin_lists_are_replaced_and_read_best_first(db: PgPool) {
        let me = user(1);
        let old = [Twin {
            user: user(9),
            score: 0.9,
        }];
        replace_twins(&db, me, &old).await.unwrap();

        let new = [
            Twin {
                user: user(3),
                score: -0.2,
            },
            Twin {
                user: user(2),
                score: 0.5,
            },
        ];
        replace_twins(&db, me, &new).await.unwrap();

        let stored = twins(&db, me).await.unwrap();
        let got: Vec<_> = stored.iter().map(|t| (t.user, t.score)).collect();
        assert_eq!(got, [(user(2), 0.5), (user(3), -0.2)]);
        assert!(twins(&db, user(2)).await.unwrap().is_empty());
    }

    #[sqlx::test(migrations = "../../db/migrations")]
    async fn dirty_users_are_taken_once(db: PgPool) {
        mark_dirty(&db, user(2)).await.unwrap();
        mark_dirty(&db, user(1)).await.unwrap();
        mark_dirty(&db, user(2)).await.unwrap();

        assert_eq!(take_dirty_users(&db).await.unwrap(), [user(1), user(2)]);
        assert!(take_dirty_users(&db).await.unwrap().is_empty());
    }

    /// FR-09.4: no match while the request is pending or after it is declined.
    #[sqlx::test(migrations = "../../db/migrations")]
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

    #[sqlx::test(migrations = "../../db/migrations")]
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

    /// Design decision: a declined request can never be resent (no harassment), but the user who
    /// declined can still send a request themself if they change their mind.
    #[sqlx::test(migrations = "../../db/migrations")]
    async fn the_user_who_declined_can_still_send_a_request(db: PgPool) {
        let (baran, cem) = (user(4), user(5));
        insert_request(&db, baran, cem).await.unwrap();
        decline_request(&db, baran, cem).await.unwrap();

        assert!(insert_request(&db, cem, baran).await.unwrap());
        assert!(approve_request(&db, cem, baran).await.unwrap());
        assert!(are_matched(&db, baran, cem).await.unwrap());
    }

    #[sqlx::test(migrations = "../../db/migrations")]
    async fn approving_without_a_request_does_nothing(db: PgPool) {
        assert!(!approve_request(&db, user(1), user(2)).await.unwrap());
        assert!(!are_matched(&db, user(1), user(2)).await.unwrap());
    }

    #[sqlx::test(migrations = "../../db/migrations")]
    async fn a_user_cannot_request_or_be_twin_of_themself(db: PgPool) {
        assert!(insert_request(&db, user(1), user(1)).await.is_err());
        let me = [Twin {
            user: user(1),
            score: 1.0,
        }];
        assert!(replace_twins(&db, user(1), &me).await.is_err());
    }
}
