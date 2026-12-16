//! Notification routes (FR-12.4). Every route needs login. Design:
//! `docs/superpowers/specs/2026-11-28-notification-backend-design.md`, section 5.

use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::StatusCode,
    routing::{get, post},
};
use kernel::{Actor, AppError};
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::NotificationService;
use crate::domain::{
    NotificationDeletedFrame, NotificationFrame, NotificationKind, NotificationPage,
    NotificationReadFrame, NotificationTextPart, NotificationUser, NotificationView, UnreadCount,
};

/// OpenAPI description of the notification routes; `services/api` merges it.
#[derive(utoipa::OpenApi)]
#[openapi(
    paths(list_notifications, unread, mark_read, mark_all_read),
    components(schemas(
        NotificationKind,
        NotificationUser,
        NotificationTextPart,
        NotificationView,
        NotificationPage,
        UnreadCount,
        NotificationFrame,
        NotificationReadFrame,
        NotificationDeletedFrame
    ))
)]
pub struct ApiDoc;

/// Routes of the notification area. `services/api` mounts them under `/api`.
pub fn router(service: NotificationService) -> Router {
    Router::new()
        .route("/notifications", get(list_notifications))
        .route("/notifications/unread", get(unread))
        .route("/notifications/read-all", post(mark_all_read))
        .route("/notifications/{id}/read", post(mark_read))
        .with_state(service)
}

fn first_page() -> u32 {
    1
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub(crate) struct PageQuery {
    /// 1 to 1000, default 1; 20 notifications per page.
    #[serde(default = "first_page")]
    #[param(minimum = 1, maximum = 1000)]
    page: u32,
    /// `true`: only the unread notifications (the "Unread" tab).
    #[serde(default)]
    unread: bool,
}

/// The actor's notifications, newest first, 20 per page, with the unread counter (FR-12.4);
/// with `unread=true` only the unread ones.
#[utoipa::path(
    get,
    path = "/api/notifications",
    tag = "notification",
    security(("bearer" = [])),
    params(PageQuery),
    responses(
        (status = 200, description = "One page", body = NotificationPage),
        (status = 401, description = "`unauthorized`"),
        (status = 422, description = "`validation`: `page` is not a number from 1 to 1000, or `unread` not `true` or `false`"),
    )
)]
pub(crate) async fn list_notifications(
    State(service): State<NotificationService>,
    actor: Actor,
    query: Result<Query<PageQuery>, QueryRejection>,
) -> Result<Json<NotificationPage>, AppError> {
    let Query(query) = query.map_err(|_| {
        AppError::Validation(
            "`page` is a whole number from 1 to 1000 and `unread` is true or false.".into(),
        )
    })?;
    let page = if query.unread {
        service.list_unread(&actor, query.page).await?
    } else {
        service.list(&actor, query.page).await?
    };
    Ok(Json(page))
}

/// The unread counter for the bell (FR-12.9).
#[utoipa::path(
    get,
    path = "/api/notifications/unread",
    tag = "notification",
    security(("bearer" = [])),
    responses(
        (status = 200, description = "The counter", body = UnreadCount),
        (status = 401, description = "`unauthorized`"),
    )
)]
pub(crate) async fn unread(
    State(service): State<NotificationService>,
    actor: Actor,
) -> Result<Json<UnreadCount>, AppError> {
    Ok(Json(service.unread(&actor).await?))
}

/// Marks one notification read, when the user opens it (FR-12.4).
#[utoipa::path(
    post,
    path = "/api/notifications/{id}/read",
    tag = "notification",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Notification id")),
    responses(
        (status = 204, description = "Read"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: not the actor's, unknown or hidden"),
    )
)]
pub(crate) async fn mark_read(
    State(service): State<NotificationService>,
    actor: Actor,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<StatusCode, AppError> {
    let Path(id) = id.map_err(|_| AppError::NotFound)?;
    service.mark_read(&actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Marks every notification of the actor read (FR-12.4).
#[utoipa::path(
    post,
    path = "/api/notifications/read-all",
    tag = "notification",
    security(("bearer" = [])),
    responses(
        (status = 204, description = "All read"),
        (status = 401, description = "`unauthorized`"),
    )
)]
pub(crate) async fn mark_all_read(
    State(service): State<NotificationService>,
    actor: Actor,
) -> Result<StatusCode, AppError> {
    service.mark_all_read(&actor).await?;
    Ok(StatusCode::NO_CONTENT)
}
