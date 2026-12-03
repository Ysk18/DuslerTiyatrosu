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
    routing::{post, put},
};
use kernel::{Actor, AppError, JsonBody, Role, UserId};
use serde::Deserialize;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{AdminService, UserRole};

/// Routes of the admin panel. `services/api` mounts them under `/api`.
pub fn admin_router(service: AdminService) -> Router {
    Router::new()
        .route("/admin/users/{id}/role", put(change_role))
        .route(
            "/admin/users/{id}/suspension",
            post(suspend).delete(lift_suspension),
        )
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

/// A suspension given from the admin panel.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct SuspendRequest {
    /// 1–1000 characters after surrounding spaces; the user sees it on the suspended screen.
    reason: String,
    /// When it ends by itself, in the future (RFC 3339). Required: `null` means until an Admin
    /// lifts it, so leaving the field out cannot suspend someone forever by mistake.
    #[serde(with = "time::serde::rfc3339::option")]
    #[schema(value_type = Option<String>, format = DateTime, required = true)]
    ends_at: Option<OffsetDateTime>,
}

/// Suspends another user directly (FR-04.4): from their next request they are refused with
/// `account_suspended`, their live connections close, and their profile and content are hidden
/// from everyone but staff (FR-02.10). Moderators suspend from the moderation queue instead.
#[utoipa::path(
    post,
    path = "/api/admin/users/{id}/suspension",
    tag = "admin",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "User id")),
    request_body = SuspendRequest,
    responses(
        (status = 204, description = "Suspended"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not an Admin, oneself, or a Moderator or Admin (demote them first)"),
        (status = 404, description = "`not_found`: no such (verified) account"),
        (status = 409, description = "`conflict`: already suspended"),
        (status = 422, description = "`validation`: empty or too long reason, an end in the past, or a malformed body"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn suspend(
    State(service): State<AdminService>,
    actor: Actor,
    id: Result<Path<Uuid>, PathRejection>,
    body: Result<JsonBody<SuspendRequest>, AppError>,
) -> Result<StatusCode, AppError> {
    actor.require(Role::Admin)?;
    let user = user_id(id)?;
    let JsonBody(body) = body?;
    service
        .suspend(&actor, user, &body.reason, body.ends_at)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Lifts the user's active suspension (UC-04.2 A1): they can use Solaris again from their next
/// request.
#[utoipa::path(
    delete,
    path = "/api/admin/users/{id}/suspension",
    tag = "admin",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "User id")),
    responses(
        (status = 204, description = "Lifted"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not an Admin"),
        (status = 404, description = "`not_found`: no such (verified) account"),
        (status = 409, description = "`conflict`: not suspended (never, lifted, or ended by itself)"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn lift_suspension(
    State(service): State<AdminService>,
    actor: Actor,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<StatusCode, AppError> {
    actor.require(Role::Admin)?;
    let user = user_id(id)?;
    service.lift_suspension(&actor, user).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// A user id that is not a UUID names no user: `404`, like an unknown one.
fn user_id(id: Result<Path<Uuid>, PathRejection>) -> Result<UserId, AppError> {
    let Path(id) = id.map_err(|_| AppError::NotFound)?;
    Ok(UserId(id))
}
