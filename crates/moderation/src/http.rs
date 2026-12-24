//! HTTP routes of the moderation area. `services/api` mounts them under `/api`. Handlers only
//! translate HTTP to use cases; every rule lives in the service.

use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::StatusCode,
    routing::{get, patch, post},
};
use kernel::{Actor, AppError, JsonBody, Role};
use uuid::Uuid;

use crate::{
    BlockedDomain, BlockedDomainList, ContentKind, ContentRef, ContextMessage, ContextRoomKind,
    ContextRoomView, Decision, DecisionAction, DecisionEntry, DecisionInput, DecisionPage,
    FlagMatch, HistoryQuery, ItemContext, ItemHistory, MatchHow, ModeratedUser, ModerationService,
    ModerationSettings, MyReport, MyReportPage, NewBlockedDomain, NewReport, NewWord, QueueFlag,
    QueueItem, QueueItemDetail, QueuePage, QueueQuery, QueueReport, QueueSource, QueueSpoilerMark,
    Reason, ReportReason, ReportStatus, ReviewContext, ScreeningContext, SettingsChange,
    WordAction, WordChange, WordEntry, WordList, WordListPage, WordListQuery,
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
        restore,
        user_history,
        content_history,
        word_list,
        add_word,
        change_word,
        remove_word,
        blocked_domains,
        block_domain,
        unblock_domain,
        settings,
        set_settings,
    ),
    components(schemas(
        NewReport,
        ContentRef,
        ContentKind,
        ReportReason,
        Reason,
        QueuePage,
        QueueSource,
        QueueItem,
        QueueItemDetail,
        ModeratedUser,
        ItemContext,
        ContextRoomView,
        ContextRoomKind,
        ContextMessage,
        ReviewContext,
        ScreeningContext,
        QueueReport,
        QueueFlag,
        FlagMatch,
        MatchHow,
        QueueSpoilerMark,
        DecisionInput,
        DecisionAction,
        Decision,
        DecisionPage,
        DecisionEntry,
        ItemHistory,
        MyReportPage,
        MyReport,
        ReportStatus,
        NewWord,
        WordChange,
        WordEntry,
        WordListPage,
        WordList,
        WordAction,
        NewBlockedDomain,
        BlockedDomain,
        BlockedDomainList,
        ModerationSettings,
        SettingsChange,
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
        .route("/moderation/decisions/{id}/restore", post(restore))
        .route("/moderation/users/{id}/decisions", get(user_history))
        .route(
            "/moderation/content/{kind}/{id}/history",
            get(content_history),
        );
    let lists = Router::new()
        .route("/moderation/words", get(word_list).post(add_word))
        .route(
            "/moderation/words/{id}",
            patch(change_word).delete(remove_word),
        )
        .route(
            "/moderation/domains",
            get(blocked_domains).post(block_domain),
        )
        .route(
            "/moderation/domains/{domain}",
            axum::routing::delete(unblock_domain),
        )
        .route("/moderation/settings", get(settings).put(set_settings));
    users.merge(staff).merge(lists).with_state(service)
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
        (status = 422, description = "`validation`: unknown `kind`, `source`, `report_reason` or `filter_reason`, or an `after` that is not an id"),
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
            "Use a content kind for `kind`, `reports`, `filter` or `spoiler_marks` for `source`, a report reason for `report_reason`, a filter reason for `filter_reason`, and an item id for `after`.".into(),
        )
    })?;
    Ok(Json(service.queue(&actor, query).await?))
}

/// One queue item with its reports, reporters, flags and spoiler marks (FR-15.12). Moderators
/// and Admins only.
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

/// Undoes a removal: the content is shown again and the decision records who restored it
/// (SR-19). Admins only.
#[utoipa::path(
    post,
    path = "/api/moderation/decisions/{id}/restore",
    tag = "moderation",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Decision id")),
    responses(
        (status = 200, description = "The decision, now with `restored_at`", body = Decision),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not an Admin"),
        (status = 404, description = "`not_found`"),
        (status = 409, description = "`conflict`: a dismissal, or restored already"),
    )
)]
pub(crate) async fn restore(
    State(service): State<ModerationService>,
    actor: Actor,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<Decision>, AppError> {
    actor.require(kernel::Role::Admin)?;
    let Path(id) = id.map_err(|_| AppError::NotFound)?;
    Ok(Json(service.restore(&actor, id).await?))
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

// Word lists, blocked domains and the mode (W-MOD-06 to W-MOD-08). Staff only; the role is
// checked before the query or body is read (SEC-MOD-05).

/// One word list, newest first (W-MOD-06). Moderators and Admins only.
#[utoipa::path(
    get,
    path = "/api/moderation/words",
    tag = "moderation",
    security(("bearer" = [])),
    params(WordListQuery),
    responses(
        (status = 200, description = "The whole list (at most 2,000 entries)", body = WordListPage),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not a Moderator or Admin"),
        (status = 422, description = "`validation`: `list` is not `en` or `tr`"),
    )
)]
pub(crate) async fn word_list(
    State(service): State<ModerationService>,
    actor: Actor,
    query: Result<Query<WordListQuery>, QueryRejection>,
) -> Result<Json<WordListPage>, AppError> {
    actor.require(Role::Moderator)?;
    let Query(query) =
        query.map_err(|_| AppError::Validation("Use `en` or `tr` for `list`.".into()))?;
    Ok(Json(service.word_list(&actor, query.list).await?))
}

/// Adds a word or phrase to a list; new content meets it at once (FR-15.9).
#[utoipa::path(
    post,
    path = "/api/moderation/words",
    tag = "moderation",
    security(("bearer" = [])),
    request_body = NewWord,
    responses(
        (status = 201, description = "Added", body = WordEntry),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not a Moderator or Admin"),
        (status = 409, description = "`conflict`: already on the list (the message names the entry), or the list is full"),
        (status = 422, description = "`validation`: not one to four words of at most 60 characters"),
    )
)]
pub(crate) async fn add_word(
    State(service): State<ModerationService>,
    actor: Actor,
    body: Result<JsonBody<NewWord>, AppError>,
) -> Result<(StatusCode, Json<WordEntry>), AppError> {
    actor.require(Role::Moderator)?;
    let JsonBody(input) = body?;
    Ok((
        StatusCode::CREATED,
        Json(service.add_word(&actor, input).await?),
    ))
}

/// Changes what an entry does (block or flag).
#[utoipa::path(
    patch,
    path = "/api/moderation/words/{id}",
    tag = "moderation",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Entry id")),
    request_body = WordChange,
    responses(
        (status = 200, description = "Changed", body = WordEntry),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not a Moderator or Admin"),
        (status = 404, description = "`not_found`"),
        (status = 422, description = "`validation`: `action` is not `block` or `flag`"),
    )
)]
pub(crate) async fn change_word(
    State(service): State<ModerationService>,
    actor: Actor,
    id: Result<Path<Uuid>, PathRejection>,
    body: Result<JsonBody<WordChange>, AppError>,
) -> Result<Json<WordEntry>, AppError> {
    actor.require(Role::Moderator)?;
    let Path(id) = id.map_err(|_| AppError::NotFound)?;
    let JsonBody(change) = body?;
    Ok(Json(service.change_word(&actor, id, change.action).await?))
}

/// Removes an entry; items already in the queue stay. Removing twice is `204`.
#[utoipa::path(
    delete,
    path = "/api/moderation/words/{id}",
    tag = "moderation",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Entry id")),
    responses(
        (status = 204, description = "Removed"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not a Moderator or Admin"),
    )
)]
pub(crate) async fn remove_word(
    State(service): State<ModerationService>,
    actor: Actor,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<StatusCode, AppError> {
    actor.require(Role::Moderator)?;
    if let Ok(Path(id)) = id {
        service.remove_word(&actor, id).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Every blocked domain, newest first (W-MOD-07). Moderators and Admins only.
#[utoipa::path(
    get,
    path = "/api/moderation/domains",
    tag = "moderation",
    security(("bearer" = [])),
    responses(
        (status = 200, description = "The list (at most 2,000 domains)", body = BlockedDomainList),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not a Moderator or Admin"),
    )
)]
pub(crate) async fn blocked_domains(
    State(service): State<ModerationService>,
    actor: Actor,
) -> Result<Json<BlockedDomainList>, AppError> {
    actor.require(Role::Moderator)?;
    Ok(Json(service.blocked_domains(&actor).await?))
}

/// Blocks a domain and its subdomains in new content (FR-15.3).
#[utoipa::path(
    post,
    path = "/api/moderation/domains",
    tag = "moderation",
    security(("bearer" = [])),
    request_body = NewBlockedDomain,
    responses(
        (status = 201, description = "Blocked", body = BlockedDomain),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not a Moderator or Admin"),
        (status = 409, description = "`conflict`: already blocked, or the list is full"),
        (status = 422, description = "`validation`: not a domain like example.com"),
    )
)]
pub(crate) async fn block_domain(
    State(service): State<ModerationService>,
    actor: Actor,
    body: Result<JsonBody<NewBlockedDomain>, AppError>,
) -> Result<(StatusCode, Json<BlockedDomain>), AppError> {
    actor.require(Role::Moderator)?;
    let JsonBody(input) = body?;
    Ok((
        StatusCode::CREATED,
        Json(service.block_domain(&actor, input).await?),
    ))
}

/// Allows a domain again in new content; removed content stays removed.
#[utoipa::path(
    delete,
    path = "/api/moderation/domains/{domain}",
    tag = "moderation",
    security(("bearer" = [])),
    params(("domain" = String, Path, description = "The blocked domain, e.g. example.com")),
    responses(
        (status = 204, description = "Allowed again (also when it was not blocked)"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not a Moderator or Admin"),
    )
)]
pub(crate) async fn unblock_domain(
    State(service): State<ModerationService>,
    actor: Actor,
    domain: Result<Path<String>, PathRejection>,
) -> Result<StatusCode, AppError> {
    actor.require(Role::Moderator)?;
    if let Ok(Path(domain)) = domain {
        service.unblock_domain(&actor, &domain).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Flag-only mode and who changed it last (W-MOD-08). Moderators and Admins read it.
#[utoipa::path(
    get,
    path = "/api/moderation/settings",
    tag = "moderation",
    security(("bearer" = [])),
    responses(
        (status = 200, description = "The mode", body = ModerationSettings),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not a Moderator or Admin"),
    )
)]
pub(crate) async fn settings(
    State(service): State<ModerationService>,
    actor: Actor,
) -> Result<Json<ModerationSettings>, AppError> {
    actor.require(Role::Moderator)?;
    Ok(Json(service.settings(&actor).await?))
}

/// Turns flag-only mode on or off (FR-15.2). Admins only.
#[utoipa::path(
    put,
    path = "/api/moderation/settings",
    tag = "moderation",
    security(("bearer" = [])),
    request_body = SettingsChange,
    responses(
        (status = 200, description = "The new mode", body = ModerationSettings),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not an Admin"),
        (status = 422, description = "`validation`: `flag_only` is missing"),
    )
)]
pub(crate) async fn set_settings(
    State(service): State<ModerationService>,
    actor: Actor,
    body: Result<JsonBody<SettingsChange>, AppError>,
) -> Result<Json<ModerationSettings>, AppError> {
    actor.require(Role::Admin)?;
    let JsonBody(change) = body?;
    Ok(Json(service.set_flag_only(&actor, change.flag_only).await?))
}
