//! HTTP routes of the moderation area. `services/api` mounts them under `/api`. Handlers only
//! translate HTTP to use cases; every rule lives in the service.

use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::StatusCode,
    routing::{get, post},
};
use kernel::{Actor, AppError, JsonBody};
use uuid::Uuid;

use crate::{
    ContentKind, ContentRef, Decision, DecisionAction, DecisionEntry, DecisionInput, DecisionPage,
    HistoryQuery, ItemHistory, ModerationService, MyReport, MyReportPage, NewReport, QueueFlag,
    QueueItem, QueueItemDetail, QueuePage, QueueQuery, QueueReport, Reason, ReportReason,
    ReportStatus,
};

/// OpenAPI description of the moderation routes. List every handler under `paths(...)` and every
/// request/response type under `components(schemas(...))`; `services/api` merges it.
#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        report,
        my_reports,
        queue,
        queue_item,
        decide,
        user_history,
        content_history
    ),
    components(schemas(
        NewReport,
        ContentRef,
        ContentKind,
        ReportReason,
        Reason,
        QueuePage,
        QueueItem,
        QueueItemDetail,
        QueueReport,
        QueueFlag,
        DecisionInput,
        DecisionAction,
        Decision,
        DecisionPage,
        DecisionEntry,
        ItemHistory,
        MyReportPage,
        MyReport,
        ReportStatus,
    ))
)]
pub struct ApiDoc;

/// Routes of the moderation area. Staff routes are in their own router; the service checks the
/// role first (SEC-04).
pub fn router(service: ModerationService) -> Router {
    let users = Router::new()
        .route("/reports", post(report))
        .route("/reports/mine", get(my_reports));
    let staff = Router::new()
        .route("/moderation/queue", get(queue))
        .route("/moderation/queue/{id}", get(queue_item))
        .route("/moderation/queue/{id}/decision", post(decide))
        .route("/moderation/users/{id}/decisions", get(user_history))
        .route(
            "/moderation/content/{kind}/{id}/history",
            get(content_history),
        );
    users.merge(staff).with_state(service)
}

/// Reports a user or a content item (FR-02.8). Reporting the same target twice counts once.
#[utoipa::path(
    post,
    path = "/api/reports",
    tag = "moderation",
    security(("bearer" = [])),
    request_body = NewReport,
    responses(
        (status = 204, description = "Reported"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: the target does not exist or is hidden from the reporter"),
        (status = 422, description = "`validation`: own content, comment over 500 characters or with an unsafe link"),
        (status = 429, description = "`rate_limited`: more than 20 reports in an hour, with `Retry-After`"),
    )
)]
pub(crate) async fn report(
    State(service): State<ModerationService>,
    actor: Actor,
    JsonBody(body): JsonBody<NewReport>,
) -> Result<StatusCode, AppError> {
    service.report(&actor, body).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Open queue items, oldest first, 50 per page (FR-15.5). Moderators and Admins only; web only
/// (FR-15.10).
#[utoipa::path(
    get,
    path = "/api/moderation/queue",
    tag = "moderation",
    security(("bearer" = [])),
    params(QueueQuery),
    responses(
        (status = 200, description = "One page of open items", body = QueuePage),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not a Moderator or Admin"),
        (status = 422, description = "`validation`: unknown `kind` or an `after` that is not an id"),
    )
)]
pub(crate) async fn queue(
    State(service): State<ModerationService>,
    actor: Actor,
    query: Result<Query<QueueQuery>, QueryRejection>,
) -> Result<Json<QueuePage>, AppError> {
    // Checked before the query, so a non-staff caller learns nothing from a 422.
    actor.require(kernel::Role::Moderator)?;
    let Query(query) = query.map_err(|_| {
        AppError::Validation(
            "Use a content kind such as `message` for `kind`, and an item id for `after`.".into(),
        )
    })?;
    Ok(Json(service.queue(&actor, query).await?))
}

/// One queue item with its reports, reporters and flags. Moderators and Admins only.
#[utoipa::path(
    get,
    path = "/api/moderation/queue/{id}",
    tag = "moderation",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Queue item id")),
    responses(
        (status = 200, description = "The item", body = QueueItemDetail),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not a Moderator or Admin"),
        (status = 404, description = "`not_found`"),
    )
)]
pub(crate) async fn queue_item(
    State(service): State<ModerationService>,
    actor: Actor,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<QueueItemDetail>, AppError> {
    actor.require(kernel::Role::Moderator)?;
    let Path(id) = id.map_err(|_| AppError::NotFound)?;
    Ok(Json(service.queue_item(&actor, id).await?))
}

/// Closes a queue item: dismiss or remove, with a reason the author sees (FR-15.6, FR-15.8).
/// Moderators and Admins only; the role is checked before the body is read.
#[utoipa::path(
    post,
    path = "/api/moderation/queue/{id}/decision",
    tag = "moderation",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Queue item id")),
    request_body = DecisionInput,
    responses(
        (status = 200, description = "The recorded decision", body = Decision),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not a Moderator or Admin, or the item is about the caller's own content (D9)"),
        (status = 404, description = "`not_found`"),
        (status = 409, description = "`conflict`: already closed; the message names that decision"),
        (status = 422, description = "`validation`: a reason is missing, details are too long"),
    )
)]
pub(crate) async fn decide(
    State(service): State<ModerationService>,
    actor: Actor,
    id: Result<Path<Uuid>, PathRejection>,
    body: Result<JsonBody<DecisionInput>, AppError>,
) -> Result<Json<Decision>, AppError> {
    actor.require(kernel::Role::Moderator)?;
    let Path(id) = id.map_err(|_| AppError::NotFound)?;
    let JsonBody(input) = body?;
    Ok(Json(service.decide(&actor, id, input).await?))
}

const BEFORE_HINT: &str = "Use the `next` id of the previous page for `before`.";

/// The caller's own reports, newest first, 50 a page: each `open` or `reviewed`, never the
/// decision (FR-15.8).
#[utoipa::path(
    get,
    path = "/api/reports/mine",
    tag = "moderation",
    security(("bearer" = [])),
    params(HistoryQuery),
    responses(
        (status = 200, description = "One page of the caller's reports", body = MyReportPage),
        (status = 401, description = "`unauthorized`"),
        (status = 422, description = "`validation`: `before` is not an id"),
    )
)]
pub(crate) async fn my_reports(
    State(service): State<ModerationService>,
    actor: Actor,
    query: Result<Query<HistoryQuery>, QueryRejection>,
) -> Result<Json<MyReportPage>, AppError> {
    let Query(query) = query.map_err(|_| AppError::Validation(BEFORE_HINT.into()))?;
    Ok(Json(service.my_reports(&actor, query.before).await?))
}

/// The decisions about a user's content, newest first, 50 a page (FR-15.8, W-MOD-04).
/// Moderators and Admins only.
#[utoipa::path(
    get,
    path = "/api/moderation/users/{id}/decisions",
    tag = "moderation",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "User id"), HistoryQuery),
    responses(
        (status = 200, description = "One page of decisions", body = DecisionPage),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not a Moderator or Admin"),
        (status = 404, description = "`not_found`: no such account"),
        (status = 422, description = "`validation`: `before` is not an id"),
    )
)]
pub(crate) async fn user_history(
    State(service): State<ModerationService>,
    actor: Actor,
    id: Result<Path<Uuid>, PathRejection>,
    query: Result<Query<HistoryQuery>, QueryRejection>,
) -> Result<Json<DecisionPage>, AppError> {
    actor.require(kernel::Role::Moderator)?;
    let Path(id) = id.map_err(|_| AppError::NotFound)?;
    let Query(query) = query.map_err(|_| AppError::Validation(BEFORE_HINT.into()))?;
    Ok(Json(
        service
            .user_history(&actor, kernel::UserId(id), query.before)
            .await?,
    ))
}

/// Every queue item of one content item, newest first, with its decision (W-MOD-05). Moderators
/// and Admins only.
#[utoipa::path(
    get,
    path = "/api/moderation/content/{kind}/{id}/history",
    tag = "moderation",
    security(("bearer" = [])),
    params(
        ("kind" = ContentKind, Path, description = "Content kind"),
        ("id" = Uuid, Path, description = "The owner area's id of the content"),
    ),
    responses(
        (status = 200, description = "The items, newest first (at most 50)", body = [ItemHistory]),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not a Moderator or Admin"),
        (status = 422, description = "`validation`: unknown kind or an id that is not one"),
    )
)]
pub(crate) async fn content_history(
    State(service): State<ModerationService>,
    actor: Actor,
    path: Result<Path<(String, String)>, PathRejection>,
) -> Result<Json<Vec<ItemHistory>>, AppError> {
    actor.require(kernel::Role::Moderator)?;
    let invalid =
        || AppError::Validation("Use a content kind such as `message` and its id.".into());
    let Path((kind, id)) = path.map_err(|_| invalid())?;
    let kind = ContentKind::parse(&kind).ok_or_else(invalid)?;
    let id = id.parse::<Uuid>().map_err(|_| invalid())?;
    Ok(Json(
        service
            .content_history(&actor, ContentRef { kind, id })
            .await?,
    ))
}
