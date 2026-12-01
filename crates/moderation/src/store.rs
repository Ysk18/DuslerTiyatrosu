//! SQL of the moderation area. Every query targets the `moderation` schema only
//! (`scripts/check-schema-boundaries.sh` enforces this in CI).

use sqlx::PgConnection;
use time::OffsetDateTime;
use uuid::Uuid;

/// The target of a report or flag, with the copy and names taken now.
pub(crate) struct Signal<'a> {
    pub(crate) kind: &'a str,
    pub(crate) target_id: Uuid,
    pub(crate) author_id: Uuid,
    pub(crate) author_name: &'a str,
    pub(crate) text: &'a str,
}

/// Joins the target's open item or opens one, and refreshes its copy. Returns the item id.
pub(crate) async fn join_item(
    conn: &mut PgConnection,
    signal: &Signal<'_>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO moderation.queue_items (id, kind, target_id, author_id, author_name, text)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (kind, target_id) WHERE closed_at IS NULL
         DO UPDATE SET author_id = EXCLUDED.author_id,
                       author_name = EXCLUDED.author_name,
                       text = EXCLUDED.text,
                       updated_at = clock_timestamp()
         RETURNING id",
    )
    .bind(Uuid::now_v7())
    .bind(signal.kind)
    .bind(signal.target_id)
    .bind(signal.author_id)
    .bind(signal.author_name)
    .bind(signal.text)
    .fetch_one(conn)
    .await
}

pub(crate) struct NewReportRow<'a> {
    pub(crate) item_id: Uuid,
    pub(crate) reporter_id: Uuid,
    pub(crate) reporter_name: &'a str,
    pub(crate) reason: &'a str,
    pub(crate) comment: Option<&'a str>,
    pub(crate) text: &'a str,
}

/// `false` when the reporter already reported this item.
pub(crate) async fn insert_report(
    conn: &mut PgConnection,
    report: &NewReportRow<'_>,
) -> Result<bool, sqlx::Error> {
    let inserted = sqlx::query(
        "INSERT INTO moderation.reports
                (id, item_id, reporter_id, reporter_name, reason, comment, text)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         ON CONFLICT (item_id, reporter_id) DO NOTHING",
    )
    .bind(Uuid::now_v7())
    .bind(report.item_id)
    .bind(report.reporter_id)
    .bind(report.reporter_name)
    .bind(report.reason)
    .bind(report.comment)
    .bind(report.text)
    .execute(conn)
    .await?
    .rows_affected();
    Ok(inserted == 1)
}

pub(crate) async fn insert_flag(
    conn: &mut PgConnection,
    item_id: Uuid,
    reasons: &[&str],
    text: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO moderation.flags (id, item_id, reasons, text) VALUES ($1, $2, $3, $4)",
    )
    .bind(Uuid::now_v7())
    .bind(item_id)
    .bind(reasons)
    .bind(text)
    .execute(conn)
    .await?;
    Ok(())
}

#[derive(sqlx::FromRow)]
pub(crate) struct ItemRow {
    pub(crate) id: Uuid,
    pub(crate) kind: String,
    pub(crate) target_id: Uuid,
    pub(crate) author_id: Option<Uuid>,
    pub(crate) author_name: String,
    pub(crate) text: String,
    pub(crate) opened_at: OffsetDateTime,
    pub(crate) updated_at: OffsetDateTime,
    /// In arrival order, with repeats.
    pub(crate) report_reasons: Vec<String>,
    pub(crate) report_count: i64,
    /// In arrival order, with repeats.
    pub(crate) filter_reasons: Vec<String>,
    pub(crate) flag_count: i64,
}

const ITEM_COLUMNS: &str = "
    i.id, i.kind, i.target_id, i.author_id, i.author_name, i.text, i.opened_at, i.updated_at,
    COALESCE((SELECT array_agg(r.reason ORDER BY r.created_at, r.id)
                FROM moderation.reports r WHERE r.item_id = i.id), '{}') AS report_reasons,
    (SELECT count(*) FROM moderation.reports r WHERE r.item_id = i.id) AS report_count,
    COALESCE((SELECT array_agg(u.reason ORDER BY f.created_at, f.id, u.n)
                FROM moderation.flags f, unnest(f.reasons) WITH ORDINALITY AS u(reason, n)
               WHERE f.item_id = i.id), '{}') AS filter_reasons,
    (SELECT count(*) FROM moderation.flags f WHERE f.item_id = i.id) AS flag_count";

/// Open items, oldest first, after the item `after` (exclusive). An unknown `after` gives no
/// rows.
pub(crate) async fn open_items(
    conn: &mut PgConnection,
    kind: Option<&str>,
    after: Option<Uuid>,
    limit: i64,
) -> Result<Vec<ItemRow>, sqlx::Error> {
    let sql = format!(
        "SELECT {ITEM_COLUMNS}
           FROM moderation.queue_items i
          WHERE i.closed_at IS NULL
            AND ($1::text IS NULL OR i.kind = $1)
            AND ($2::uuid IS NULL OR (i.opened_at, i.id) >
                 (SELECT a.opened_at, a.id FROM moderation.queue_items a WHERE a.id = $2))
          ORDER BY i.opened_at, i.id
          LIMIT $3"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(kind)
        .bind(after)
        .bind(limit)
        .fetch_all(conn)
        .await
}

pub(crate) async fn find_item(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<ItemRow>, sqlx::Error> {
    let sql = format!("SELECT {ITEM_COLUMNS} FROM moderation.queue_items i WHERE i.id = $1");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(conn)
        .await
}

#[derive(sqlx::FromRow)]
pub(crate) struct ReportRow {
    pub(crate) reporter_id: Option<Uuid>,
    pub(crate) reporter_name: String,
    pub(crate) reason: String,
    pub(crate) comment: Option<String>,
    pub(crate) text: String,
    pub(crate) created_at: OffsetDateTime,
}

pub(crate) async fn reports_of(
    conn: &mut PgConnection,
    item_id: Uuid,
) -> Result<Vec<ReportRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT reporter_id, reporter_name, reason, comment, text, created_at
           FROM moderation.reports WHERE item_id = $1 ORDER BY created_at, id",
    )
    .bind(item_id)
    .fetch_all(conn)
    .await
}

#[derive(sqlx::FromRow)]
pub(crate) struct FlagRow {
    pub(crate) reasons: Vec<String>,
    pub(crate) text: String,
    pub(crate) created_at: OffsetDateTime,
}

pub(crate) async fn flags_of(
    conn: &mut PgConnection,
    item_id: Uuid,
) -> Result<Vec<FlagRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT reasons, text, created_at
           FROM moderation.flags WHERE item_id = $1 ORDER BY created_at, id",
    )
    .bind(item_id)
    .fetch_all(conn)
    .await
}

/// Locks the item row for a decision; `None` for an unknown item.
pub(crate) async fn lock_item(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<(String, Uuid, Option<Uuid>, Option<OffsetDateTime>)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT kind, target_id, author_id, closed_at
           FROM moderation.queue_items WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// D1: closes an open item; `false` when it was already closed.
pub(crate) async fn close_item(conn: &mut PgConnection, id: Uuid) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(
        "UPDATE moderation.queue_items SET closed_at = clock_timestamp()
          WHERE id = $1 AND closed_at IS NULL",
    )
    .bind(id)
    .execute(conn)
    .await?;
    Ok(done.rows_affected() == 1)
}

pub(crate) struct NewDecision<'a> {
    pub(crate) id: Uuid,
    pub(crate) item_id: Uuid,
    pub(crate) action: &'a str,
    pub(crate) reason: Option<&'a str>,
    pub(crate) details: Option<&'a str>,
    pub(crate) decided_by: Uuid,
    pub(crate) decided_by_name: &'a str,
}

#[derive(sqlx::FromRow)]
pub(crate) struct DecisionRow {
    pub(crate) id: Uuid,
    pub(crate) item_id: Uuid,
    pub(crate) action: String,
    pub(crate) reason: Option<String>,
    pub(crate) details: Option<String>,
    pub(crate) suspended_until: Option<OffsetDateTime>,
    pub(crate) decided_by: Option<Uuid>,
    pub(crate) decided_by_name: String,
    pub(crate) decided_at: OffsetDateTime,
}

const DECISION_COLUMNS: &str = "id, item_id, action, reason, details, suspended_until, \
                                decided_by, decided_by_name, decided_at";

pub(crate) async fn insert_decision(
    conn: &mut PgConnection,
    new: NewDecision<'_>,
) -> Result<DecisionRow, sqlx::Error> {
    let sql = format!(
        "INSERT INTO moderation.decisions
                (id, item_id, action, reason, details, decided_by, decided_by_name)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING {DECISION_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(new.id)
        .bind(new.item_id)
        .bind(new.action)
        .bind(new.reason)
        .bind(new.details)
        .bind(new.decided_by)
        .bind(new.decided_by_name)
        .fetch_one(conn)
        .await
}

pub(crate) async fn decision_of(
    conn: &mut PgConnection,
    item_id: Uuid,
) -> Result<Option<DecisionRow>, sqlx::Error> {
    let sql = format!("SELECT {DECISION_COLUMNS} FROM moderation.decisions WHERE item_id = $1");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(item_id)
        .fetch_optional(conn)
        .await
}
