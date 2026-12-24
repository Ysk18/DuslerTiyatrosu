//! `/api/verification/*` and `/api/admin/verification/*`, `/api/admin/users/{id}/revoke-verification`:
//! verified accounts (T-03, design `docs/superpowers/specs/2026-11-16-identity-verified-accounts-design.md` §5).
//! Handlers only translate HTTP to `VerificationService` calls; every rule lives there.

use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::StatusCode,
    routing::{get, post},
};
use kernel::{Actor, AppError, JsonBody, Role, UserId};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::{
    AccountType, Application, ApplicationForm, ApplicationId, PENDING_PAGE_SIZE,
    VerificationService, VerificationStatus,
};

/// Routes of verified accounts. Admin routes are in their own router; each handler checks the
/// role before it reads the path or the query, so a non-admin gets `403` and nothing else.
pub fn router(service: VerificationService) -> Router {
    let users = Router::new()
        .route("/verification/applications", post(apply))
        .route("/verification/me", get(my_status));
    let admins = Router::new()
        .route("/admin/verification/applications", get(pending))
        .route("/admin/verification/applications/{id}", get(application))
        .route(
            "/admin/verification/applications/{id}/approve",
            post(approve),
        )
        .route("/admin/verification/applications/{id}/reject", post(reject))
        .route("/admin/users/{id}/revoke-verification", post(revoke));
    users.merge(admins).with_state(service)
}

/// The applicant's own application. Without the applicant's id and the deciding admin: which
/// admin decided is for admins only.
#[derive(Serialize, ToSchema)]
pub(crate) struct MyApplication {
    id: ApplicationId,
    account_type: AccountType,
    description: String,
    link: String,
    status: VerificationStatus,
    #[serde(with = "time::serde::rfc3339")]
    created_at: OffsetDateTime,
    /// When an admin approved or rejected it.
    #[serde(with = "time::serde::rfc3339::option")]
    decided_at: Option<OffsetDateTime>,
    /// The admin's optional note on a rejection (FR-03.2).
    rejection_reason: Option<String>,
    /// When the blue tick was removed (`revoked` only).
    #[serde(with = "time::serde::rfc3339::option")]
    revoked_at: Option<OffsetDateTime>,
    /// The admin's reason for removing the blue tick (`revoked` only; `null` for ticks revoked
    /// before reasons were kept).
    revocation_reason: Option<String>,
}

impl From<Application> for MyApplication {
    fn from(app: Application) -> Self {
        Self {
            id: app.id,
            account_type: app.account_type,
            description: app.description,
            link: app.link,
            status: app.status,
            created_at: app.created_at,
            decided_at: app.decided_at,
            rejection_reason: app.rejection_reason,
            revoked_at: app.revoked_at,
            revocation_reason: app.revocation_reason,
        }
    }
}

/// The caller's latest application, `null` if they never applied.
#[derive(Serialize, ToSchema)]
pub(crate) struct MyVerification {
    application: Option<MyApplication>,
}

/// One page of pending applications, oldest first.
#[derive(Serialize, ToSchema)]
pub(crate) struct PendingApplications {
    applications: Vec<Application>,
    /// Applications per page; a shorter page is the last one.
    page_size: u32,
    /// Pending applications in all, all pages together.
    total: u64,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub(crate) struct PageQuery {
    /// Page number, from 0.
    #[serde(default)]
    page: u32,
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct RevokeRequest {
    /// Why the blue tick is removed; the user sees it. Required, 1–500 characters.
    reason: String,
}

#[derive(Deserialize, ToSchema)]
pub(crate) struct RejectRequest {
    /// Optional note the applicant sees; at most 500 characters.
    #[serde(default)]
    reason: Option<String>,
}

/// Sends a verification application (FR-03.1, UC-03.1).
#[utoipa::path(
    post,
    path = "/api/verification/applications",
    tag = "verification",
    security(("bearer" = [])),
    request_body = ApplicationForm,
    responses(
        (status = 201, description = "Stored as pending", body = MyApplication),
        (status = 401, description = "`unauthorized`"),
        (status = 409, description = "`conflict`: already verified, or an application is pending"),
        (status = 422, description = "`validation`: a field is invalid or the link's site is blocked; the message is a sentence for the user that starts with the field it refuses, `Description` or `Link` (#458)"),
        (status = 429, description = "`rate_limited`: more than 3 applications in a day, with `Retry-After`"),
    )
)]
pub(crate) async fn apply(
    State(service): State<VerificationService>,
    actor: Actor,
    JsonBody(form): JsonBody<ApplicationForm>,
) -> Result<(StatusCode, Json<MyApplication>), AppError> {
    let app = service.apply(&actor, form).await?;
    Ok((StatusCode::CREATED, Json(app.into())))
}

/// The caller's latest application and its status (FR-03.2).
#[utoipa::path(
    get,
    path = "/api/verification/me",
    tag = "verification",
    security(("bearer" = [])),
    responses(
        (status = 200, description = "The latest application, or `null`", body = MyVerification),
        (status = 401, description = "`unauthorized`"),
    )
)]
pub(crate) async fn my_status(
    State(service): State<VerificationService>,
    actor: Actor,
) -> Result<Json<MyVerification>, AppError> {
    let application = service.my_status(&actor).await?.map(MyApplication::from);
    Ok(Json(MyVerification { application }))
}

/// Pending applications, oldest first, 50 per page (FR-04.6). Admins only.
#[utoipa::path(
    get,
    path = "/api/admin/verification/applications",
    tag = "verification",
    security(("bearer" = [])),
    params(PageQuery),
    responses(
        (status = 200, description = "One page", body = PendingApplications),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not an Admin"),
        (status = 422, description = "`validation`: `page` is not a number"),
    )
)]
pub(crate) async fn pending(
    State(service): State<VerificationService>,
    actor: Actor,
    query: Result<Query<PageQuery>, QueryRejection>,
) -> Result<Json<PendingApplications>, AppError> {
    actor.require(Role::Admin)?;
    let Query(query) =
        query.map_err(|_| AppError::Validation("`page` must be a whole number from 0.".into()))?;
    let (applications, total) = tokio::try_join!(
        service.pending(&actor, query.page),
        service.pending_count(&actor)
    )?;
    Ok(Json(PendingApplications {
        applications,
        page_size: PENDING_PAGE_SIZE,
        total,
    }))
}

/// One application, whatever its status. Admins only.
#[utoipa::path(
    get,
    path = "/api/admin/verification/applications/{id}",
    tag = "verification",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Application id")),
    responses(
        (status = 200, description = "The application", body = Application),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not an Admin"),
        (status = 404, description = "`not_found`"),
    )
)]
pub(crate) async fn application(
    State(service): State<VerificationService>,
    actor: Actor,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<Application>, AppError> {
    actor.require(Role::Admin)?;
    let id = application_id(id)?;
    Ok(Json(service.application(&actor, id).await?))
}

/// Approves a pending application: the applicant gets the blue tick (FR-03.3). Admins only.
#[utoipa::path(
    post,
    path = "/api/admin/verification/applications/{id}/approve",
    tag = "verification",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Application id")),
    responses(
        (status = 200, description = "Approved", body = Application),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not an Admin, or the admin's own application"),
        (status = 404, description = "`not_found`"),
        (status = 409, description = "`conflict`: already decided (names the admin and the time), or the applicant is already verified"),
    )
)]
pub(crate) async fn approve(
    State(service): State<VerificationService>,
    actor: Actor,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<Application>, AppError> {
    actor.require(Role::Admin)?;
    let id = application_id(id)?;
    Ok(Json(service.approve(&actor, id).await?))
}

/// Rejects a pending application; the applicant may apply again (FR-03.3). Admins only.
#[utoipa::path(
    post,
    path = "/api/admin/verification/applications/{id}/reject",
    tag = "verification",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "Application id")),
    request_body = RejectRequest,
    responses(
        (status = 200, description = "Rejected", body = Application),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not an Admin, or the admin's own application"),
        (status = 404, description = "`not_found`"),
        (status = 409, description = "`conflict`: already decided"),
        (status = 422, description = "`validation`: reason over 500 characters"),
    )
)]
pub(crate) async fn reject(
    State(service): State<VerificationService>,
    actor: Actor,
    id: Result<Path<Uuid>, PathRejection>,
    // Read after the role check, so a non-admin gets 403 whatever the body holds.
    body: Result<JsonBody<RejectRequest>, AppError>,
) -> Result<Json<Application>, AppError> {
    actor.require(Role::Admin)?;
    let id = application_id(id)?;
    let JsonBody(body) = body?;
    Ok(Json(
        service.reject(&actor, id, body.reason.as_deref()).await?,
    ))
}

/// Removes a user's blue tick; they may apply again (FR-03.5, UC-03.2). Admins only.
#[utoipa::path(
    post,
    path = "/api/admin/users/{id}/revoke-verification",
    tag = "verification",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "User id")),
    request_body = RevokeRequest,
    responses(
        (status = 204, description = "Revoked"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not an Admin"),
        (status = 404, description = "`not_found`: no such user, or not verified"),
        (status = 422, description = "`validation`: the reason is missing, blank or over 500 characters"),
    )
)]
pub(crate) async fn revoke(
    State(service): State<VerificationService>,
    actor: Actor,
    id: Result<Path<Uuid>, PathRejection>,
    // Read after the role check, so a non-admin gets 403 whatever the body holds.
    body: Result<JsonBody<RevokeRequest>, AppError>,
) -> Result<StatusCode, AppError> {
    actor.require(Role::Admin)?;
    let Path(user) = id.map_err(|_| AppError::NotFound)?;
    let JsonBody(body) = body?;
    service.revoke(&actor, UserId(user), &body.reason).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// A malformed id names no application: `404`, like an unknown one.
fn application_id(id: Result<Path<Uuid>, PathRejection>) -> Result<ApplicationId, AppError> {
    let Path(id) = id.map_err(|_| AppError::NotFound)?;
    Ok(ApplicationId(id))
}
