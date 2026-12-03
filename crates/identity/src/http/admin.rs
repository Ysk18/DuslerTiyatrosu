//! `/api/admin/*`: the admin panel's routes (T-04; identity auth spec §25). Verified accounts'
//! admin routes (`/api/admin/verification/*`, `/api/admin/users/{id}/revoke-verification`) are
//! `VerificationService`'s, in their own router.
//!
//! Every handler checks the Admin role on its first line, before it reads the path, the query
//! or the body (FR-04.1, SEC-04): those come in as `Result`s, so a guest gets `401` and any
//! other non-Admin `403`, whatever they send. A user id is the path parameter `{id}`, the name
//! the verification router uses at the same position.

use axum::{
    Router,
    extract::{Path, State, rejection::PathRejection},
    http::StatusCode,
    routing::put,
};
use kernel::{Actor, AppError, JsonBody, Role, UserId};
use serde::Deserialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{AdminService, UserRole};

/// Routes of the admin panel. `services/api` mounts them under `/api`.
pub fn admin_router(service: AdminService) -> Router {
    Router::new()
        .route("/admin/users/{id}/role", put(change_role))
        .with_state(service)
}

/// The role to give.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ChangeRoleRequest {
    role: UserRole,
}

/// Gives another user a role (FR-04.3). It applies from their next request. Giving the role they
/// already have changes nothing and is also `204`.
#[utoipa::path(
    put,
    path = "/api/admin/users/{id}/role",
    tag = "admin",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "User id")),
    request_body = ChangeRoleRequest,
    responses(
        (status = 204, description = "The user has the role"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not an Admin, or the Admin's own role"),
        (status = 404, description = "`not_found`: no such (verified) account"),
        (status = 409, description = "`conflict`: a staff role for a suspended user"),
        (status = 422, description = "`validation`: unknown role or malformed body"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn change_role(
    State(service): State<AdminService>,
    actor: Actor,
    id: Result<Path<Uuid>, PathRejection>,
    body: Result<JsonBody<ChangeRoleRequest>, AppError>,
) -> Result<StatusCode, AppError> {
    actor.require(Role::Admin)?;
    let user = user_id(id)?;
    let JsonBody(body) = body?;
    service
        .change_role(&actor, user, Role::from(body.role))
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// A user id that is not a UUID names no user: `404`, like an unknown one.
fn user_id(id: Result<Path<Uuid>, PathRejection>) -> Result<UserId, AppError> {
    let Path(id) = id.map_err(|_| AppError::NotFound)?;
    Ok(UserId(id))
}
