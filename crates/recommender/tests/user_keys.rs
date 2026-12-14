//! Deleting an account removes the user's recommender rows (ADR 0020, FR-01.19): match requests
//! sent and received, matches, the taste vector and the dirty mark. Other users' rows stay.
//! Promised on #81.

use sqlx::PgPool;
use uuid::Uuid;

fn user(n: u128) -> Uuid {
    Uuid::from_u128(n)
}

async fn count(db: &PgPool, sql: &'static str, user: Uuid) -> i64 {
    sqlx::query_scalar(sql)
        .bind(user)
        .fetch_one(db)
        .await
        .unwrap()
}

#[sqlx::test(
    migrations = "../../db/migrations",
    fixtures(path = "fixtures", scripts("users"))
)]
async fn deleting_an_account_removes_its_recommender_rows(db: PgPool) {
    let (ada, deniz, cem) = (user(1), user(2), user(3));
    for (requester, target) in [(ada, deniz), (cem, ada), (deniz, cem)] {
        sqlx::query(
            "INSERT INTO recommender.match_requests (requester_id, target_id) VALUES ($1, $2)",
        )
        .bind(requester)
        .bind(target)
        .execute(&db)
        .await
        .unwrap();
    }
    for (a, b) in [(ada, cem), (deniz, cem)] {
        sqlx::query("INSERT INTO recommender.matches (user_a, user_b) VALUES ($1, $2)")
            .bind(a)
            .bind(b)
            .execute(&db)
            .await
            .unwrap();
    }
    let version: i64 = sqlx::query_scalar(
        "INSERT INTO recommender.models (mean, user_bias_shrink, singular_values, ratings_at_fit)
         VALUES (3.5, 10.0, '{1.0}', 2) RETURNING version",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    for someone in [ada, deniz] {
        sqlx::query("INSERT INTO recommender.dirty_users (user_id) VALUES ($1)")
            .bind(someone)
            .execute(&db)
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO recommender.user_vectors (user_id, model_version, rating_count, vector)
             VALUES ($1, $2, 1, '{0.5}')",
        )
        .bind(someone)
        .bind(version)
        .execute(&db)
        .await
        .unwrap();
    }

    // The account is deleted the way identity deletes it: the users row goes (ADR 0020).
    sqlx::query("DELETE FROM identity.users WHERE id = $1")
        .bind(ada)
        .execute(&db)
        .await
        .unwrap();

    let requests =
        "SELECT count(*) FROM recommender.match_requests WHERE requester_id = $1 OR target_id = $1";
    let matches = "SELECT count(*) FROM recommender.matches WHERE user_a = $1 OR user_b = $1";
    let dirty = "SELECT count(*) FROM recommender.dirty_users WHERE user_id = $1";
    let vectors = "SELECT count(*) FROM recommender.user_vectors WHERE user_id = $1";
    for (what, sql) in [
        ("requests", requests),
        ("matches", matches),
        ("dirty", dirty),
        ("vectors", vectors),
    ] {
        assert_eq!(count(&db, sql, ada).await, 0, "{what} of the deleted user");
        assert_eq!(count(&db, sql, deniz).await, 1, "{what} of another user");
    }
}
