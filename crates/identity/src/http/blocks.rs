//! `/api/users/me/blocks`: the caller's blocked users (FR-02.6, FR-02.7, UC-02.3).

use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::StatusCode,
    routing::{get, put},
};
use kernel::{Actor, AppError, UserId};
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::{BlockedPage, IdentityService};

pub(crate) fn router() -> Router<IdentityService> {
    Router::new()
        .route("/users/me/blocks", get(blocked_users))
        .route("/users/me/blocks/{user_id}", put(block).delete(unblock))
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub(crate) struct PageQuery {
    /// 1 to 1000; 1 when left out.
    page: Option<u32>,
}

/// The users the caller blocked, newest first, 50 a page.
#[utoipa::path(
    get,
    path = "/api/users/me/blocks",
    tag = "users",
    security(("bearer" = [])),
    params(PageQuery),
    responses(
        (status = 200, description = "One page of blocked users", body = BlockedPage),
        (status = 401, description = "`unauthorized`"),
        (status = 422, description = "`validation`: page out of range"),
    )
)]
pub(crate) async fn blocked_users(
    State(service): State<IdentityService>,
    actor: Actor,
    query: Result<Query<PageQuery>, QueryRejection>,
) -> Result<Json<BlockedPage>, AppError> {
    let Query(query) =
        query.map_err(|_| AppError::Validation("page must be a whole number".to_owned()))?;
    Ok(Json(
        service
            .blocked_users(&actor, query.page.unwrap_or(1))
            .await?,
    ))
}

/// Blocks a user: from now on neither of the two sees the other anywhere, and they cannot send
/// each other messages or match requests. The blocked user is not told. Blocking twice is fine.
/// Any existing account can be blocked, also one that blocked the caller, so the answer never
/// reveals a block; the two directions are independent.
#[utoipa::path(
    put,
    path = "/api/users/me/blocks/{user_id}",
    tag = "users",
    security(("bearer" = [])),
    params(("user_id" = Uuid, Path, description = "The user to block")),
    responses(
        (status = 204, description = "Blocked"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: no such (verified) account"),
        (status = 422, description = "`validation`: the caller's own id"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn block(
    State(service): State<IdentityService>,
    actor: Actor,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<StatusCode, AppError> {
    service.block(&actor, user_in(path)?).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Removes the caller's block of a user; the normal privacy rules apply again. Unblocking a user
/// who is not blocked is fine.
#[utoipa::path(
    delete,
    path = "/api/users/me/blocks/{user_id}",
    tag = "users",
    security(("bearer" = [])),
    params(("user_id" = Uuid, Path, description = "The user to unblock")),
    responses(
        (status = 204, description = "Not blocked by the caller any more"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: the id is not a UUID"),
    )
)]
pub(crate) async fn unblock(
    State(service): State<IdentityService>,
    actor: Actor,
    path: Result<Path<Uuid>, PathRejection>,
) -> Result<StatusCode, AppError> {
    service.unblock(&actor, user_in(path)?).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// A user id that is not a UUID names no user: `404`, like an unknown one.
fn user_in(path: Result<Path<Uuid>, PathRejection>) -> Result<UserId, AppError> {
    path.map(|Path(id)| UserId(id))
        .map_err(|_| AppError::NotFound)
}
