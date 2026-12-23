//! `/api/admin/*`: the admin panel's routes (T-04; identity auth spec §29). Verified accounts'
//! admin routes (`/api/admin/verification/*`, `/api/admin/users/{id}/revoke-verification`) are
//! `VerificationService`'s, in their own router.
//!
//! Every handler checks the Admin role on its first line, before it reads the path, the query
//! or the body (FR-04.1, SEC-04): those come in as `Result`s, so a guest gets `401` and any
//! other non-Admin `403`, whatever they send. A user id is the path parameter `{id}`, the name
//! the verification router uses at the same position.

use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::StatusCode,
    routing::{get, post, put},
};
use kernel::{Actor, AppError, JsonBody, Role, UserId};
use serde::Deserialize;
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::{
    AdminService, AdminUserDetail, Confirmation, HistoryPage, PlatformStatistics, RegisteredSort,
    USERS_PER_PAGE, UserPage, UserQuery, UserRole, UserStatus,
};

/// Routes of the admin panel. `services/api` mounts them under `/api`.
pub fn admin_router(service: AdminService) -> Router {
    Router::new()
        .route("/admin/statistics", get(statistics))
        .route("/admin/users", get(users))
        .route("/admin/users/{id}", get(user))
        .route("/admin/users/{id}/history", get(history))
        .route("/admin/users/{id}/role", put(change_role))
        .route(
            "/admin/users/{id}/suspension",
            post(suspend).delete(lift_suspension),
        )
        .with_state(service)
}

/// The platform's counts (FR-04.7, W-ADMIN-01): users, logged films, reviews, rooms, Movie
/// Nights, Film Events and reports, each from the area that owns the records.
#[utoipa::path(
    get,
    path = "/api/admin/statistics",
    tag = "admin",
    security(("bearer" = [])),
    responses(
        (status = 200, description = "The counts", body = PlatformStatistics),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not an Admin"),
        (status = 500, description = "`internal`: a count could not be read; no partial numbers"),
    )
)]
pub(crate) async fn statistics(
    State(service): State<AdminService>,
    actor: Actor,
) -> Result<Json<PlatformStatistics>, AppError> {
    actor.require(Role::Admin)?;
    Ok(Json(service.statistics(&actor).await?))
}

/// The user list's query (W-ADMIN-02).
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub(crate) struct UsersQuery {
    /// Part of a username or an e-mail address, any case; at most 254 characters.
    q: Option<String>,
    role: Option<UserRole>,
    /// The blue tick.
    verified: Option<bool>,
    status: Option<UserStatus>,
    /// By registration date; `newest` when left out.
    sort: Option<RegisteredSort>,
    /// 1 to 10 000; 1 when left out.
    page: Option<u32>,
    /// 1 to 100; 25 when left out.
    per_page: Option<u32>,
}

/// Verified accounts page by page, with role, blue tick, suspension and registration date
/// (FR-04.2). Search and filters combine.
#[utoipa::path(
    get,
    path = "/api/admin/users",
    tag = "admin",
    security(("bearer" = [])),
    params(UsersQuery),
    responses(
        (status = 200, description = "One page of users", body = UserPage),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not an Admin"),
        (status = 422, description = "`validation`: an unknown filter value, a page or page size out of range, or a search over 254 characters"),
    )
)]
pub(crate) async fn users(
    State(service): State<AdminService>,
    actor: Actor,
    query: Result<Query<UsersQuery>, QueryRejection>,
) -> Result<Json<UserPage>, AppError> {
    actor.require(Role::Admin)?;
    let Query(query) = query.map_err(|_| {
        AppError::Validation("the query has an unknown filter value or a malformed number".into())
    })?;
    let query = UserQuery {
        q: query.q,
        role: query.role,
        verified: query.verified,
        status: query.status,
        sort: query.sort.unwrap_or_default(),
        page: query.page.unwrap_or(1),
        per_page: query.per_page.unwrap_or(USERS_PER_PAGE),
    };
    Ok(Json(service.users(&actor, query).await?))
}

/// One user's page: the account and the active suspension with who gave it (W-ADMIN-03). The
/// history is `GET /api/admin/users/{id}/history`.
#[utoipa::path(
    get,
    path = "/api/admin/users/{id}",
    tag = "admin",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "User id")),
    responses(
        (status = 200, description = "The user", body = AdminUserDetail),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not an Admin"),
        (status = 404, description = "`not_found`: no such (verified) account"),
    )
)]
pub(crate) async fn user(
    State(service): State<AdminService>,
    actor: Actor,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<AdminUserDetail>, AppError> {
    actor.require(Role::Admin)?;
    let user = user_id(id)?;
    Ok(Json(service.user(&actor, user).await?))
}

/// A page of a user's history.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub(crate) struct HistoryQuery {
    /// 1 to 1000; 1 when left out.
    page: Option<u32>,
}

/// The user's role changes, suspensions and lifts with who decided and when, newest first, 50 a
/// page (FR-04.5).
#[utoipa::path(
    get,
    path = "/api/admin/users/{id}/history",
    tag = "admin",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "User id"), HistoryQuery),
    responses(
        (status = 200, description = "One page of the history", body = HistoryPage),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not an Admin"),
        (status = 404, description = "`not_found`: no such (verified) account"),
        (status = 422, description = "`validation`: page out of range"),
    )
)]
pub(crate) async fn history(
    State(service): State<AdminService>,
    actor: Actor,
    id: Result<Path<Uuid>, PathRejection>,
    query: Result<Query<HistoryQuery>, QueryRejection>,
) -> Result<Json<HistoryPage>, AppError> {
    actor.require(Role::Admin)?;
    let user = user_id(id)?;
    let Query(query) =
        query.map_err(|_| AppError::Validation("page must be a whole number".into()))?;
    Ok(Json(
        service
            .history(&actor, user, query.page.unwrap_or(1))
            .await?,
    ))
}

/// The role to give, confirmed like account deletion (ADR 0037).
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ChangeRoleRequest {
    role: UserRole,
    /// The acting Admin's current password (Admins with a password).
    password: Option<String>,
    /// A Google ID token of the acting Admin's own Google account, issued within the last 10
    /// minutes, for an Admin without a password: sign in with Google again to confirm.
    google_id_token: Option<String>,
}

/// Gives another user a role (FR-04.3). It applies from their next request. Every change is
/// confirmed in the same request with the acting Admin's password (or, without one, a fresh
/// Google ID token), and afterwards every Admin and the user get the e-mail "A staff role
/// changed on Solaris" (ADR 0037). Giving the role they already have changes nothing, sends
/// nothing and is also `204`.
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
        (status = 422, description = "`validation`: wrong password, or no valid and fresh Google confirmation (checked first); unknown role or malformed body"),
        (status = 429, description = "`rate_limited`, with `Retry-After`: 30 changes an hour, or 5 wrong confirmations in 15 minutes"),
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
        .change_role(
            &actor,
            user,
            Role::from(body.role),
            Confirmation {
                password: body.password,
                google_id_token: body.google_id_token,
            },
        )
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

/// Why an Admin lifts a suspension (W-ADMIN-06).
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct LiftSuspensionRequest {
    /// 1–1000 characters after surrounding spaces; shown in the user's history to staff only.
    reason: String,
}

/// Lifts the user's active suspension (UC-04.2 A1): they can use Solaris again from their next
/// request. The body carries the reason, which the user's history shows.
#[utoipa::path(
    delete,
    path = "/api/admin/users/{id}/suspension",
    tag = "admin",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "User id")),
    request_body = LiftSuspensionRequest,
    responses(
        (status = 204, description = "Lifted"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not an Admin"),
        (status = 404, description = "`not_found`: no such (verified) account"),
        (status = 409, description = "`conflict`: not suspended (never, lifted, or ended by itself)"),
        (status = 422, description = "`validation`: no body, or an empty or too long reason"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn lift_suspension(
    State(service): State<AdminService>,
    actor: Actor,
    id: Result<Path<Uuid>, PathRejection>,
    body: Result<JsonBody<LiftSuspensionRequest>, AppError>,
) -> Result<StatusCode, AppError> {
    actor.require(Role::Admin)?;
    let user = user_id(id)?;
    let JsonBody(body) = body?;
    service.lift_suspension(&actor, user, &body.reason).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// A user id that is not a UUID names no user: `404`, like an unknown one.
fn user_id(id: Result<Path<Uuid>, PathRejection>) -> Result<UserId, AppError> {
    let Path(id) = id.map_err(|_| AppError::NotFound)?;
    Ok(UserId(id))
}
