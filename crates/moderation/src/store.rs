//! SQL of the moderation area. Every query targets the `moderation` schema only
//! (`scripts/check-schema-boundaries.sh` enforces this in CI).

use sqlx::PgConnection;

use crate::domain::{FlagMatch, WordList};
use time::OffsetDateTime;
use uuid::Uuid;

/// The target of a report or flag, with the copy and names taken now.
pub(crate) struct Signal<'a> {
    pub(crate) kind: &'a str,
    pub(crate) target_id: Uuid,
    /// `None`: the author deleted their account (SR-22).
    pub(crate) author_id: Option<Uuid>,
    pub(crate) author_name: &'a str,
    pub(crate) text: &'a str,
}

/// Joins the target's open item or opens one, and refreshes its copy and its author together, so
/// the text shown is always under the name of who wrote it (a room's new owner, #423 review).
/// Returns the item id.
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
    matches: &[FlagMatch],
) -> Result<(), sqlx::Error> {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO moderation.flags (id, item_id, reasons, text) VALUES ($1, $2, $3, $4)",
    )
    .bind(id)
    .bind(item_id)
    .bind(reasons)
    .bind(text)
    .execute(&mut *conn)
    .await?;
    if matches.is_empty() {
        return Ok(());
    }
    // #467: the entries as they are now, so a later change of the list does not rewrite them.
    let lists: Vec<Option<&str>> = matches
        .iter()
        .map(|m| m.list.map(WordList::as_str))
        .collect();
    let entries: Vec<&str> = matches.iter().map(|m| m.entry.as_str()).collect();
    let hows: Vec<&str> = matches.iter().map(|m| m.how.as_str()).collect();
    let actions: Vec<&str> = matches.iter().map(|m| m.action.as_str()).collect();
    sqlx::query(
        "INSERT INTO moderation.flag_matches (flag_id, position, list, entry, how, action)
         SELECT $1, (m.n - 1)::smallint, m.list, m.entry, m.how, m.action
           FROM unnest($2::text[], $3::text[], $4::text[], $5::text[])
                WITH ORDINALITY AS m(list, entry, how, action, n)",
    )
    .bind(id)
    .bind(&lists)
    .bind(&entries)
    .bind(&hows)
    .bind(&actions)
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
    pub(crate) spoiler_mark_count: i64,
    /// `None` while the item is open.
    pub(crate) closed_at: Option<OffsetDateTime>,
}

const ITEM_COLUMNS: &str = "
    i.id, i.kind, i.target_id, i.author_id, i.author_name, i.text, i.opened_at, i.updated_at,
    i.closed_at,
    COALESCE((SELECT array_agg(r.reason ORDER BY r.created_at, r.id)
                FROM moderation.reports r WHERE r.item_id = i.id), '{}') AS report_reasons,
    (SELECT count(*) FROM moderation.reports r WHERE r.item_id = i.id) AS report_count,
    COALESCE((SELECT array_agg(u.reason ORDER BY f.created_at, f.id, u.n)
                FROM moderation.flags f, unnest(f.reasons) WITH ORDINALITY AS u(reason, n)
               WHERE f.item_id = i.id), '{}') AS filter_reasons,
    (SELECT count(*) FROM moderation.flags f WHERE f.item_id = i.id) AS flag_count,
    (SELECT count(*) FROM moderation.spoiler_marks s WHERE s.item_id = i.id)
        AS spoiler_mark_count";

/// Which open items to list or count (BG-STAFF-03). Every filter is optional; they combine
/// with AND. `source` is `reports`, `filter` or `spoiler_marks`.
#[derive(Clone, Copy)]
pub(crate) struct QueueFilter<'a> {
    /// The staff member reading: items about their own content are left out (SR-18).
    pub(crate) viewer: Uuid,
    pub(crate) kind: Option<&'a str>,
    pub(crate) source: Option<&'a str>,
    pub(crate) report_reason: Option<&'a str>,
    pub(crate) filter_reason: Option<&'a str>,
}

/// The `WHERE` shared by [`open_items`] and [`count_open_items`]: open items matching the
/// filter bound as `$1` to `$4`, not about the viewer's own content (`$5`, SR-18). The `EXISTS` use `reports`' `(item_id, reporter_id)` key,
/// `flags_item` and the spoiler marks' key.
const OPEN_ITEMS_WHERE: &str = "
    i.closed_at IS NULL
    AND i.author_id IS DISTINCT FROM $5
    AND ($1::text IS NULL OR i.kind = $1)
    AND ($2::text IS NULL
         OR ($2 = 'reports'
             AND EXISTS (SELECT 1 FROM moderation.reports r WHERE r.item_id = i.id))
         OR ($2 = 'filter'
             AND EXISTS (SELECT 1 FROM moderation.flags f WHERE f.item_id = i.id))
         OR ($2 = 'spoiler_marks'
             AND EXISTS (SELECT 1 FROM moderation.spoiler_marks s WHERE s.item_id = i.id)))
    AND ($3::text IS NULL
         OR EXISTS (SELECT 1 FROM moderation.reports r
                     WHERE r.item_id = i.id AND r.reason = $3))
    AND ($4::text IS NULL
         OR EXISTS (SELECT 1 FROM moderation.flags f
                     WHERE f.item_id = i.id AND $4 = ANY (f.reasons)))";

/// Open items matching `filter`, oldest first, after the item `after` (exclusive). An unknown
/// `after` gives no rows.
pub(crate) async fn open_items(
    conn: &mut PgConnection,
    filter: QueueFilter<'_>,
    after: Option<Uuid>,
    limit: i64,
) -> Result<Vec<ItemRow>, sqlx::Error> {
    let sql = format!(
        "SELECT {ITEM_COLUMNS}
           FROM moderation.queue_items i
          WHERE {OPEN_ITEMS_WHERE}
            AND ($6::uuid IS NULL OR (i.opened_at, i.id) >
                 (SELECT a.opened_at, a.id FROM moderation.queue_items a WHERE a.id = $6))
          ORDER BY i.opened_at, i.id
          LIMIT $7"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(filter.kind)
        .bind(filter.source)
        .bind(filter.report_reason)
        .bind(filter.filter_reason)
        .bind(filter.viewer)
        .bind(after)
        .bind(limit)
        .fetch_all(conn)
        .await
}

/// How many open items match `filter`, all pages together (BG-STAFF-03).
pub(crate) async fn count_open_items(
    conn: &mut PgConnection,
    filter: QueueFilter<'_>,
) -> Result<i64, sqlx::Error> {
    let sql = format!("SELECT count(*) FROM moderation.queue_items i WHERE {OPEN_ITEMS_WHERE}");
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(filter.kind)
        .bind(filter.source)
        .bind(filter.report_reason)
        .bind(filter.filter_reason)
        .bind(filter.viewer)
        .fetch_one(conn)
        .await
}

/// Removal decisions about `user`'s content, leaving out `except_item` when given
/// (BG-STAFF-04, BG-STAFF-07). Uses `queue_items_author`.
pub(crate) async fn removals_about(
    conn: &mut PgConnection,
    user: Uuid,
    except_item: Option<Uuid>,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT count(*) FROM moderation.decisions d
           JOIN moderation.queue_items i ON i.id = d.item_id
          WHERE i.author_id = $1 AND d.action = 'remove'
            AND ($2::uuid IS NULL OR i.id <> $2)",
    )
    .bind(user)
    .bind(except_item)
    .fetch_one(conn)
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
    /// The matched entries (#467), one per position; empty for older flags.
    pub(crate) match_lists: Vec<Option<String>>,
    pub(crate) match_entries: Vec<String>,
    pub(crate) match_hows: Vec<String>,
    pub(crate) match_actions: Vec<String>,
}

pub(crate) async fn flags_of(
    conn: &mut PgConnection,
    item_id: Uuid,
) -> Result<Vec<FlagRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT f.reasons, f.text, f.created_at,
                coalesce(array_agg(m.list ORDER BY m.position)
                         FILTER (WHERE m.flag_id IS NOT NULL), '{}') AS match_lists,
                coalesce(array_agg(m.entry ORDER BY m.position)
                         FILTER (WHERE m.flag_id IS NOT NULL), '{}') AS match_entries,
                coalesce(array_agg(m.how ORDER BY m.position)
                         FILTER (WHERE m.flag_id IS NOT NULL), '{}') AS match_hows,
                coalesce(array_agg(m.action ORDER BY m.position)
                         FILTER (WHERE m.flag_id IS NOT NULL), '{}') AS match_actions
           FROM moderation.flags f
           LEFT JOIN moderation.flag_matches m ON m.flag_id = f.id
          WHERE f.item_id = $1
          GROUP BY f.id
          ORDER BY f.created_at, f.id",
    )
    .bind(item_id)
    .fetch_all(conn)
    .await
}

#[derive(sqlx::FromRow)]
pub(crate) struct SpoilerMarkRow {
    pub(crate) message_id: Uuid,
    pub(crate) room_id: Uuid,
    pub(crate) room_name: String,
    pub(crate) text: String,
    pub(crate) marked_by: Option<Uuid>,
    pub(crate) marked_by_name: String,
    pub(crate) marked_at: OffsetDateTime,
}

pub(crate) async fn spoiler_marks_of(
    conn: &mut PgConnection,
    item_id: Uuid,
) -> Result<Vec<SpoilerMarkRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT message_id, room_id, room_name, text, marked_by, marked_by_name, marked_at
           FROM moderation.spoiler_marks WHERE item_id = $1 ORDER BY marked_at, message_id",
    )
    .bind(item_id)
    .fetch_all(conn)
    .await
}

/// The open `user` item of `author`, locked; `None` when there is none.
pub(crate) async fn lock_open_user_item(
    conn: &mut PgConnection,
    author: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT id FROM moderation.queue_items
          WHERE kind = 'user' AND target_id = $1 AND closed_at IS NULL
          FOR UPDATE",
    )
    .bind(author)
    .fetch_optional(conn)
    .await
}

/// Opens the `user` item of `author` with `text`, or returns the open one unchanged: unlike
/// [`join_item`], spoiler marks do not replace the copy of a profile that was reported.
pub(crate) async fn open_user_item(
    conn: &mut PgConnection,
    author: Uuid,
    author_name: &str,
    text: &str,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO moderation.queue_items AS i
                (id, kind, target_id, author_id, author_name, text)
         VALUES ($1, 'user', $2, $2, $3, $4)
         ON CONFLICT (kind, target_id) WHERE closed_at IS NULL
         DO UPDATE SET updated_at = i.updated_at
         RETURNING id",
    )
    .bind(Uuid::now_v7())
    .bind(author)
    .bind(author_name)
    .bind(text)
    .fetch_one(conn)
    .await
}

pub(crate) struct NewSpoilerMark<'a> {
    pub(crate) message_id: Uuid,
    pub(crate) room_id: Uuid,
    pub(crate) room_name: &'a str,
    pub(crate) text: &'a str,
    pub(crate) marked_by: Option<Uuid>,
    /// `None` for a room moderator who deleted their account: an existing row keeps its name.
    pub(crate) marked_by_name: Option<&'a str>,
    pub(crate) marked_at: OffsetDateTime,
}

/// Adds the mark to `item`, or refreshes it. Returns whether the mark is new to the item.
pub(crate) async fn put_spoiler_mark(
    conn: &mut PgConnection,
    item_id: Uuid,
    mark: &NewSpoilerMark<'_>,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO moderation.spoiler_marks AS s
                (item_id, message_id, room_id, room_name, text, marked_by, marked_by_name,
                 marked_at)
         VALUES ($1, $2, $3, $4, $5, $6, COALESCE($7, 'a deleted account'), $8)
         ON CONFLICT (item_id, message_id) DO UPDATE
            SET marked_by = EXCLUDED.marked_by,
                marked_by_name = COALESCE($7, s.marked_by_name),
                marked_at = EXCLUDED.marked_at
         RETURNING xmax = 0",
    )
    .bind(item_id)
    .bind(mark.message_id)
    .bind(mark.room_id)
    .bind(mark.room_name)
    .bind(mark.text)
    .bind(mark.marked_by)
    .bind(mark.marked_by_name)
    .bind(mark.marked_at)
    .fetch_one(conn)
    .await
}

/// Drops the marks of `item` whose message is not in `keep` (a mark removed in chat).
pub(crate) async fn drop_spoiler_marks_except(
    conn: &mut PgConnection,
    item_id: Uuid,
    keep: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "DELETE FROM moderation.spoiler_marks
          WHERE item_id = $1 AND message_id <> ALL($2)",
    )
    .bind(item_id)
    .bind(keep)
    .execute(conn)
    .await?;
    Ok(())
}

/// The item had a new signal: it moves to the newest in "updated".
pub(crate) async fn touch_item(conn: &mut PgConnection, item_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("UPDATE moderation.queue_items SET updated_at = clock_timestamp() WHERE id = $1")
        .bind(item_id)
        .execute(conn)
        .await?;
    Ok(())
}

/// When the last closed `user` item of `author` that held spoiler marks was closed.
pub(crate) async fn spoiler_marks_closed_at(
    conn: &mut PgConnection,
    author: Uuid,
) -> Result<Option<OffsetDateTime>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT max(i.closed_at) FROM moderation.queue_items i
          WHERE i.kind = 'user' AND i.target_id = $1 AND i.closed_at IS NOT NULL
            AND EXISTS (SELECT 1 FROM moderation.spoiler_marks s WHERE s.item_id = i.id)",
    )
    .bind(author)
    .fetch_one(conn)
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
    pub(crate) suspended_until: Option<OffsetDateTime>,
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
    pub(crate) restored_at: Option<OffsetDateTime>,
    pub(crate) restored_by_name: Option<String>,
}

const DECISION_COLUMNS: &str = "id, item_id, action, reason, details, suspended_until, \
                                decided_by, decided_by_name, decided_at, restored_at, \
                                restored_by_name";

/// A decision and its item's target, locked for a restore (SR-19).
#[derive(sqlx::FromRow)]
pub(crate) struct RestoreRow {
    pub(crate) action: String,
    pub(crate) restored_at: Option<OffsetDateTime>,
    /// A later removal of the same target is still in place (#425 review).
    pub(crate) newer_removal: bool,
    pub(crate) kind: String,
    pub(crate) target_id: Uuid,
}

pub(crate) async fn lock_decision(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<RestoreRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT d.action, d.restored_at, i.kind, i.target_id,
                EXISTS (SELECT 1 FROM moderation.decisions n
                          JOIN moderation.queue_items ni ON ni.id = n.item_id
                         WHERE ni.kind = i.kind AND ni.target_id = i.target_id
                           AND n.action = 'remove' AND n.restored_at IS NULL
                           AND (n.decided_at, n.id) > (d.decided_at, d.id)) AS newer_removal
           FROM moderation.decisions d
           JOIN moderation.queue_items i ON i.id = d.item_id
          WHERE d.id = $1
            FOR UPDATE OF d",
    )
    .bind(id)
    .fetch_optional(conn)
    .await
}

/// Marks a removal as restored by `by` (SR-19).
pub(crate) async fn mark_restored(
    conn: &mut PgConnection,
    id: Uuid,
    by: Uuid,
    by_name: &str,
) -> Result<DecisionRow, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "UPDATE moderation.decisions
            SET restored_at = clock_timestamp(), restored_by = $2, restored_by_name = $3
          WHERE id = $1
          RETURNING {DECISION_COLUMNS}"
    )))
    .bind(id)
    .bind(by)
    .bind(by_name)
    .fetch_one(conn)
    .await
}

/// Takes back [`mark_restored`] when the owner area could not restore the content (#444).
pub(crate) async fn unmark_restored(conn: &mut PgConnection, id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE moderation.decisions
            SET restored_at = NULL, restored_by = NULL, restored_by_name = NULL
          WHERE id = $1",
    )
    .bind(id)
    .execute(conn)
    .await?;
    Ok(())
}

/// Whether `user` filed a report on `item` (SR-19: a reporter does not decide).
pub(crate) async fn reported_by(
    conn: &mut PgConnection,
    item: Uuid,
    user: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM moderation.reports WHERE item_id = $1 AND reporter_id = $2)",
    )
    .bind(item)
    .bind(user)
    .fetch_one(conn)
    .await
}

pub(crate) async fn insert_decision(
    conn: &mut PgConnection,
    new: NewDecision<'_>,
) -> Result<DecisionRow, sqlx::Error> {
    let sql = format!(
        "INSERT INTO moderation.decisions
                (id, item_id, action, reason, details, suspended_until, decided_by,
                 decided_by_name)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING {DECISION_COLUMNS}"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(new.id)
        .bind(new.item_id)
        .bind(new.action)
        .bind(new.reason)
        .bind(new.details)
        .bind(new.suspended_until)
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

/// A decision with its item's target and copy (a user's history).
#[derive(sqlx::FromRow)]
pub(crate) struct UserDecisionRow {
    #[sqlx(flatten)]
    pub(crate) decision: DecisionRow,
    pub(crate) kind: String,
    pub(crate) target_id: Uuid,
    pub(crate) author_name: String,
    pub(crate) text: String,
}

/// Decisions on items by `author`, newest first, older than the decision `before` (exclusive).
/// An unknown `before` gives no rows.
pub(crate) async fn decisions_about(
    conn: &mut PgConnection,
    author: Uuid,
    before: Option<Uuid>,
    limit: i64,
) -> Result<Vec<UserDecisionRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT d.id, d.item_id, d.action, d.reason, d.details, d.suspended_until,
                d.decided_by, d.decided_by_name, d.decided_at, d.restored_at,
                d.restored_by_name, i.kind, i.target_id, i.author_name, i.text
           FROM moderation.decisions d
           JOIN moderation.queue_items i ON i.id = d.item_id
          WHERE i.author_id = $1
            AND ($2::uuid IS NULL OR (d.decided_at, d.id) <
                 (SELECT b.decided_at, b.id FROM moderation.decisions b WHERE b.id = $2))
          ORDER BY d.decided_at DESC, d.id DESC
          LIMIT $3",
    )
    .bind(author)
    .bind(before)
    .bind(limit)
    .fetch_all(conn)
    .await
}

#[derive(sqlx::FromRow)]
pub(crate) struct HistoryItemRow {
    #[sqlx(flatten)]
    pub(crate) item: ItemRow,
    pub(crate) closed_at: Option<OffsetDateTime>,
}

/// Every item of one target, newest first, at most `limit`.
pub(crate) async fn items_of_target(
    conn: &mut PgConnection,
    kind: &str,
    target_id: Uuid,
    limit: i64,
) -> Result<Vec<HistoryItemRow>, sqlx::Error> {
    let sql = format!(
        "SELECT {ITEM_COLUMNS}, i.closed_at
           FROM moderation.queue_items i
          WHERE i.kind = $1 AND i.target_id = $2
          ORDER BY i.opened_at DESC, i.id DESC
          LIMIT $3"
    );
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(kind)
        .bind(target_id)
        .bind(limit)
        .fetch_all(conn)
        .await
}

/// The decisions of `items`, in no particular order.
pub(crate) async fn decisions_of(
    conn: &mut PgConnection,
    items: &[Uuid],
) -> Result<Vec<DecisionRow>, sqlx::Error> {
    let sql =
        format!("SELECT {DECISION_COLUMNS} FROM moderation.decisions WHERE item_id = ANY($1)");
    sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(items)
        .fetch_all(conn)
        .await
}

#[derive(sqlx::FromRow)]
pub(crate) struct OwnReportRow {
    pub(crate) id: Uuid,
    pub(crate) kind: String,
    pub(crate) target_id: Uuid,
    pub(crate) reason: String,
    pub(crate) text: String,
    pub(crate) created_at: OffsetDateTime,
    pub(crate) reviewed: bool,
}

/// `reporter`'s reports, newest first, older than their report `before` (exclusive). A
/// `before` that is not theirs gives no rows.
pub(crate) async fn reports_by(
    conn: &mut PgConnection,
    reporter: Uuid,
    before: Option<Uuid>,
    limit: i64,
) -> Result<Vec<OwnReportRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT r.id, i.kind, i.target_id, r.reason, r.text, r.created_at,
                i.closed_at IS NOT NULL AS reviewed
           FROM moderation.reports r
           JOIN moderation.queue_items i ON i.id = r.item_id
          WHERE r.reporter_id = $1
            AND ($2::uuid IS NULL OR (r.created_at, r.id) <
                 (SELECT b.created_at, b.id FROM moderation.reports b
                   WHERE b.id = $2 AND b.reporter_id = $1))
          ORDER BY r.created_at DESC, r.id DESC
          LIMIT $3",
    )
    .bind(reporter)
    .bind(before)
    .bind(limit)
    .fetch_all(conn)
    .await
}

/// The reporters of an item who still have an account, in the order they reported.
pub(crate) async fn live_reporters(
    conn: &mut PgConnection,
    item_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT reporter_id FROM moderation.reports
          WHERE item_id = $1 AND reporter_id IS NOT NULL
          ORDER BY created_at, id",
    )
    .bind(item_id)
    .fetch_all(conn)
    .await
}

/// The admin statistics' reports (FR-04.7, ADR 0026): users' reports, open and reviewed.
pub(crate) async fn count_reports(conn: &mut PgConnection) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT count(*) FROM moderation.reports")
        .fetch_one(conn)
        .await
}

// Word lists, blocked domains and the mode (word lists design).

#[derive(sqlx::FromRow)]
pub(crate) struct WordRow {
    pub(crate) id: Uuid,
    pub(crate) list: String,
    pub(crate) word: String,
    pub(crate) action: String,
    pub(crate) added_by: Option<Uuid>,
    pub(crate) added_by_name: String,
    pub(crate) created_at: OffsetDateTime,
}

const WORD_COLUMNS: &str = "id, list, word, action, added_by, added_by_name, created_at";

/// Every entry of every list, for the filter.
pub(crate) async fn all_words(
    conn: &mut PgConnection,
) -> Result<Vec<(String, String, String)>, sqlx::Error> {
    sqlx::query_as("SELECT list, word, action FROM moderation.word_entries")
        .fetch_all(conn)
        .await
}

/// One list, newest first.
pub(crate) async fn word_list(
    conn: &mut PgConnection,
    list: &str,
) -> Result<Vec<WordRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {WORD_COLUMNS} FROM moderation.word_entries
          WHERE list = $1 ORDER BY created_at DESC, id DESC"
    )))
    .bind(list)
    .fetch_all(conn)
    .await
}

pub(crate) async fn count_words(conn: &mut PgConnection, list: &str) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT count(*) FROM moderation.word_entries WHERE list = $1")
        .bind(list)
        .fetch_one(conn)
        .await
}

pub(crate) struct NewWordRow<'a> {
    pub(crate) list: &'a str,
    pub(crate) word: &'a str,
    pub(crate) key: &'a str,
    pub(crate) action: &'a str,
    pub(crate) added_by: Uuid,
    pub(crate) added_by_name: &'a str,
}

/// The new entry, or `None` when the list already has one with the same key.
pub(crate) async fn insert_word(
    conn: &mut PgConnection,
    row: &NewWordRow<'_>,
) -> Result<Option<WordRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "INSERT INTO moderation.word_entries
                (id, list, word, word_key, action, added_by, added_by_name)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         ON CONFLICT (list, word_key) DO NOTHING
         RETURNING {WORD_COLUMNS}"
    )))
    .bind(Uuid::now_v7())
    .bind(row.list)
    .bind(row.word)
    .bind(row.key)
    .bind(row.action)
    .bind(row.added_by)
    .bind(row.added_by_name)
    .fetch_optional(conn)
    .await
}

pub(crate) async fn word_by_id(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<WordRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {WORD_COLUMNS} FROM moderation.word_entries WHERE id = $1"
    )))
    .bind(id)
    .fetch_optional(conn)
    .await
}

pub(crate) async fn word_by_key(
    conn: &mut PgConnection,
    list: &str,
    key: &str,
) -> Result<Option<WordRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {WORD_COLUMNS} FROM moderation.word_entries WHERE list = $1 AND word_key = $2"
    )))
    .bind(list)
    .bind(key)
    .fetch_optional(conn)
    .await
}

/// Sets an entry's action; `(before, after)`, or `None` when it is gone. Locks the row, so the
/// recorded "before" is the action this change replaced.
pub(crate) async fn set_word_action(
    conn: &mut PgConnection,
    id: Uuid,
    action: &str,
) -> Result<Option<(String, WordRow)>, sqlx::Error> {
    let before: Option<(String,)> =
        sqlx::query_as("SELECT action FROM moderation.word_entries WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut *conn)
            .await?;
    let Some((before,)) = before else {
        return Ok(None);
    };
    let after: Option<WordRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "UPDATE moderation.word_entries SET action = $2 WHERE id = $1 RETURNING {WORD_COLUMNS}"
    )))
    .bind(id)
    .bind(action)
    .fetch_optional(conn)
    .await?;
    Ok(after.map(|row| (before, row)))
}

/// Deletes an entry; the deleted row, or `None` when there was none.
pub(crate) async fn delete_word(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<WordRow>, sqlx::Error> {
    sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "DELETE FROM moderation.word_entries WHERE id = $1 RETURNING {WORD_COLUMNS}"
    )))
    .bind(id)
    .fetch_optional(conn)
    .await
}

#[derive(sqlx::FromRow)]
pub(crate) struct DomainRow {
    pub(crate) domain: String,
    pub(crate) added_by: Option<Uuid>,
    pub(crate) added_by_name: String,
    pub(crate) created_at: OffsetDateTime,
    /// `None` while the scan of stored links has not finished (FR-15.4).
    pub(crate) scanned_at: Option<OffsetDateTime>,
    pub(crate) scan_queued: i32,
}

/// Every blocked domain, newest first.
pub(crate) async fn blocked_domains(
    conn: &mut PgConnection,
) -> Result<Vec<DomainRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT domain, added_by, added_by_name, created_at, scanned_at, scan_queued
           FROM moderation.blocked_domains ORDER BY created_at DESC, domain",
    )
    .fetch_all(conn)
    .await
}

pub(crate) async fn count_domains(conn: &mut PgConnection) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT count(*) FROM moderation.blocked_domains")
        .fetch_one(conn)
        .await
}

/// The new row, or `None` when the domain is already blocked.
pub(crate) async fn insert_domain(
    conn: &mut PgConnection,
    domain: &str,
    added_by: Uuid,
    added_by_name: &str,
) -> Result<Option<DomainRow>, sqlx::Error> {
    sqlx::query_as(
        "INSERT INTO moderation.blocked_domains (domain, added_by, added_by_name)
         VALUES ($1, $2, $3)
         ON CONFLICT (domain) DO NOTHING
         RETURNING domain, added_by, added_by_name, created_at, scanned_at, scan_queued",
    )
    .bind(domain)
    .bind(added_by)
    .bind(added_by_name)
    .fetch_optional(conn)
    .await
}

/// Whether the domain was blocked and is not any more.
pub(crate) async fn delete_domain(
    conn: &mut PgConnection,
    domain: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query("DELETE FROM moderation.blocked_domains WHERE domain = $1")
        .bind(domain)
        .execute(conn)
        .await
        .map(|done| done.rows_affected() > 0)
}

/// One change to the lists or the mode, for `moderation.list_changes` (SR-50).
pub(crate) struct ListChange<'a> {
    pub(crate) actor_id: Uuid,
    pub(crate) actor_name: &'a str,
    /// `word_added`, `word_changed`, `word_removed`, `domain_blocked`, `domain_unblocked` or
    /// `flag_only_changed`.
    pub(crate) change: &'static str,
    pub(crate) list: Option<&'a str>,
    pub(crate) word: Option<&'a str>,
    pub(crate) from_action: Option<&'a str>,
    pub(crate) action: Option<&'a str>,
    pub(crate) domain: Option<&'a str>,
    pub(crate) flag_only: Option<bool>,
}

impl<'a> ListChange<'a> {
    pub(crate) fn new(actor_id: Uuid, actor_name: &'a str, change: &'static str) -> Self {
        Self {
            actor_id,
            actor_name,
            change,
            list: None,
            word: None,
            from_action: None,
            action: None,
            domain: None,
            flag_only: None,
        }
    }
}

/// Appends a change; the table is never updated or deleted from.
pub(crate) async fn record_list_change(
    conn: &mut PgConnection,
    change: &ListChange<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO moderation.list_changes
                (id, actor_id, actor_name, change, list, word, from_action, action, domain,
                 flag_only)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    )
    .bind(Uuid::now_v7())
    .bind(change.actor_id)
    .bind(change.actor_name)
    .bind(change.change)
    .bind(change.list)
    .bind(change.word)
    .bind(change.from_action)
    .bind(change.action)
    .bind(change.domain)
    .bind(change.flag_only)
    .execute(conn)
    .await
    .map(|_| ())
}

#[derive(sqlx::FromRow)]
pub(crate) struct SettingsRow {
    pub(crate) flag_only: bool,
    pub(crate) changed_by_name: Option<String>,
    pub(crate) changed_at: Option<OffsetDateTime>,
}

pub(crate) async fn settings(conn: &mut PgConnection) -> Result<SettingsRow, sqlx::Error> {
    sqlx::query_as("SELECT flag_only, changed_by_name, changed_at FROM moderation.settings")
        .fetch_one(conn)
        .await
}

pub(crate) async fn set_flag_only(
    conn: &mut PgConnection,
    on: bool,
    by: Uuid,
    by_name: &str,
) -> Result<SettingsRow, sqlx::Error> {
    sqlx::query_as(
        "UPDATE moderation.settings
            SET flag_only = $1, changed_by = $2, changed_by_name = $3,
                changed_at = clock_timestamp()
          RETURNING flag_only, changed_by_name, changed_at",
    )
    .bind(on)
    .bind(by)
    .bind(by_name)
    .fetch_one(conn)
    .await
}

// ---------------------------------------------------------------------------------------------
// Linked content (FR-15.4, linked content design L1–L3)
// ---------------------------------------------------------------------------------------------

/// The link hosts of a stored text; an edit replaces them.
pub(crate) async fn record_links(
    conn: &mut PgConnection,
    kind: &str,
    id: Uuid,
    author: Option<Uuid>,
    hosts: &[String],
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO moderation.linked_content (target_kind, target_id, author_id, hosts)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (target_kind, target_id)
         DO UPDATE SET author_id = EXCLUDED.author_id, hosts = EXCLUDED.hosts,
                       recorded_at = clock_timestamp()",
    )
    .bind(kind)
    .bind(id)
    .bind(author)
    .bind(hosts)
    .execute(conn)
    .await
    .map(|_| ())
}

/// A deleting account's index rows, except those of nights and events, which outlive the
/// account (#424 review): run inside the deletion's transaction.
pub(crate) async fn forget_links_of(
    conn: &mut PgConnection,
    user: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "DELETE FROM moderation.linked_content
          WHERE author_id = $1 AND target_kind NOT IN ('movie_night', 'film_event')",
    )
    .bind(user)
    .execute(conn)
    .await
    .map(|_| ())
}

/// Content that is gone or removed leaves the index.
pub(crate) async fn forget_links(
    conn: &mut PgConnection,
    kind: &str,
    id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM moderation.linked_content WHERE target_kind = $1 AND target_id = $2")
        .bind(kind)
        .bind(id)
        .execute(conn)
        .await
        .map(|_| ())
}

/// Blocked domains whose scan has not finished, oldest first.
pub(crate) async fn domains_to_scan(
    conn: &mut PgConnection,
    limit: i64,
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT domain FROM moderation.blocked_domains
          WHERE scanned_at IS NULL ORDER BY created_at, domain LIMIT $1",
    )
    .bind(limit)
    .fetch_all(conn)
    .await
}

/// Indexed content with a host that is `domain` or one of its subdomains, not yet handled by
/// this domain's scan, oldest first.
pub(crate) async fn linked_matches(
    conn: &mut PgConnection,
    domain: &str,
    limit: i64,
) -> Result<Vec<(String, Uuid)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT lc.target_kind, lc.target_id FROM moderation.linked_content lc
          WHERE EXISTS (SELECT 1 FROM unnest(lc.hosts) AS h(host)
                         WHERE h.host = $1 OR right(h.host, length($1) + 1) = '.' || $1)
            AND NOT EXISTS (SELECT 1 FROM moderation.linked_scans s
                             WHERE s.domain = $1 AND s.target_kind = lc.target_kind
                               AND s.target_id = lc.target_id)
          ORDER BY lc.recorded_at, lc.target_id
          LIMIT $2",
    )
    .bind(domain)
    .bind(limit)
    .fetch_all(conn)
    .await
}

/// Marks content as handled by `domain`'s scan; false when it already was.
pub(crate) async fn claim_scan(
    conn: &mut PgConnection,
    domain: &str,
    kind: &str,
    id: Uuid,
) -> Result<bool, sqlx::Error> {
    let done = sqlx::query(
        "INSERT INTO moderation.linked_scans (domain, target_kind, target_id)
         SELECT $1, $2, $3 WHERE EXISTS
             (SELECT 1 FROM moderation.blocked_domains WHERE domain = $1)
         ON CONFLICT DO NOTHING",
    )
    .bind(domain)
    .bind(kind)
    .bind(id)
    .execute(conn)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// Gives content back to `domain`'s scan after a failure, so the next run tries it again.
pub(crate) async fn release_scan(
    conn: &mut PgConnection,
    domain: &str,
    kind: &str,
    id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "DELETE FROM moderation.linked_scans
          WHERE domain = $1 AND target_kind = $2 AND target_id = $3",
    )
    .bind(domain)
    .bind(kind)
    .bind(id)
    .execute(conn)
    .await
    .map(|_| ())
}

/// One more item queued by `domain`'s scan.
pub(crate) async fn count_scan_queued(
    conn: &mut PgConnection,
    domain: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE moderation.blocked_domains SET scan_queued = scan_queued + 1 WHERE domain = $1",
    )
    .bind(domain)
    .execute(conn)
    .await
    .map(|_| ())
}

/// `domain`'s scan has handled every match.
pub(crate) async fn finish_scan(conn: &mut PgConnection, domain: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE moderation.blocked_domains SET scanned_at = clock_timestamp()
          WHERE domain = $1 AND scanned_at IS NULL",
    )
    .bind(domain)
    .execute(conn)
    .await
    .map(|_| ())
}
