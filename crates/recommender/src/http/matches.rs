//! Film twin and match routes (T-09, spec `2026-11-25-recommender-matching-routes-design.md`).
//! Every route needs a login; hidden users are `404` (the rules live in the service).

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use kernel::{Actor, AppError, JsonBody, UserId};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    MatchList, MatchRequestOutcome, MatchRequests, RecommenderService, Relation, TwinDetail,
    TwinList,
};

/// A user id from the path. A malformed one answers `404` with the usual error body, like an id
/// without an account.
fn user_id(raw: &str) -> Result<UserId, AppError> {
    raw.parse::<Uuid>()
        .map(UserId)
        .map_err(|_| AppError::NotFound)
}

/// Body of `POST /api/matches/requests`.
#[derive(Debug, Deserialize, ToSchema)]
pub struct NewMatchRequest {
    pub user_id: Uuid,
}

/// What sending a match request did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MatchRequestResult {
    /// The request waits for the other user's answer.
    Requested,
    /// The other user had already asked: the two are matched now.
    Matched,
}

/// Answer of `POST /api/matches/requests`.
#[derive(Debug, Serialize, ToSchema)]
pub struct MatchRequestSent {
    pub outcome: MatchRequestResult,
}

/// "Find your film twin" (FR-09.2, W-TWINS-02): the caller's closest matches by taste, best
/// first, at most 20. Blocked, opted-out and suspended users are never listed (FR-09.6,
/// FR-02.12).
#[utoipa::path(
    get,
    path = "/api/matches/twins",
    tag = "matches",
    security(("bearer" = [])),
    responses(
        (status = 200, description = "The list, or why it is empty (`status`)", body = TwinList),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`account_suspended`"),
    )
)]
pub(crate) async fn twin_list(
    State(service): State<RecommenderService>,
    actor: Actor,
) -> Result<Json<TwinList>, AppError> {
    Ok(Json(service.twin_list(&actor).await?))
}

/// A twin's detail (FR-09.3): shared favorites and the films they loved that the caller has not
/// watched, following the twin's privacy level. Only for users on the caller's twin list.
#[utoipa::path(
    get,
    path = "/api/matches/twins/{user_id}",
    tag = "matches",
    security(("bearer" = [])),
    params(("user_id" = Uuid, Path, description = "A user on the caller's twin list")),
    responses(
        (status = 200, description = "The detail", body = TwinDetail),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: not on the caller's twin list"),
    )
)]
pub(crate) async fn twin_detail(
    State(service): State<RecommenderService>,
    actor: Actor,
    Path(user): Path<String>,
) -> Result<Json<TwinDetail>, AppError> {
    Ok(Json(service.twin_detail(&actor, user_id(&user)?).await?))
}

/// Answer of `GET /api/matches/relation/{user_id}`.
#[derive(Debug, Serialize, ToSchema)]
pub struct RelationView {
    pub relation: Relation,
}

/// Where the caller stands with one user (FR-09.4): the relation button on a profile
/// (W-PROFILE-01, M-PROFILE-01). Exact for any visible user, also beyond the lengths of the
/// request and match lists.
#[utoipa::path(
    get,
    path = "/api/matches/relation/{user_id}",
    tag = "matches",
    security(("bearer" = [])),
    params(("user_id" = Uuid, Path, description = "Any other user")),
    responses(
        (status = 200, description = "The relation", body = RelationView),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: no such user, or hidden from the caller"),
        (status = 422, description = "`validation`: the caller's own id"),
    )
)]
pub(crate) async fn relation(
    State(service): State<RecommenderService>,
    actor: Actor,
    Path(user): Path<String>,
) -> Result<Json<RelationView>, AppError> {
    Ok(Json(RelationView {
        relation: service.relation(&actor, user_id(&user)?).await?,
    }))
}

/// The caller's received (pending) and sent match requests, newest first.
#[utoipa::path(
    get,
    path = "/api/matches/requests",
    tag = "matches",
    security(("bearer" = [])),
    responses(
        (status = 200, description = "Received and sent requests", body = MatchRequests),
        (status = 401, description = "`unauthorized`"),
    )
)]
pub(crate) async fn match_requests(
    State(service): State<RecommenderService>,
    actor: Actor,
) -> Result<Json<MatchRequests>, AppError> {
    Ok(Json(service.match_requests(&actor).await?))
}

/// Sends a match request (FR-09.4). If the other user already asked the caller, the two are
/// matched at once. At most 30 new requests per day.
#[utoipa::path(
    post,
    path = "/api/matches/requests",
    tag = "matches",
    security(("bearer" = [])),
    request_body = NewMatchRequest,
    responses(
        (status = 200, description = "Sent, or matched", body = MatchRequestSent),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: no such user, or hidden from the caller"),
        (status = 409, description = "`conflict`: already sent or already matched"),
        (status = 422, description = "`validation`: a request to yourself"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn send_request(
    State(service): State<RecommenderService>,
    actor: Actor,
    JsonBody(body): JsonBody<NewMatchRequest>,
) -> Result<Json<MatchRequestSent>, AppError> {
    let outcome = match service.request_match(&actor, UserId(body.user_id)).await? {
        MatchRequestOutcome::Requested => MatchRequestResult::Requested,
        MatchRequestOutcome::Matched => MatchRequestResult::Matched,
    };
    Ok(Json(MatchRequestSent { outcome }))
}

/// Withdraws the caller's request to `user_id`. The other user is not told.
#[utoipa::path(
    delete,
    path = "/api/matches/requests/{user_id}",
    tag = "matches",
    security(("bearer" = [])),
    params(("user_id" = Uuid, Path, description = "The user the caller asked")),
    responses(
        (status = 204, description = "Withdrawn"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: the caller never asked this user"),
    )
)]
pub(crate) async fn withdraw_request(
    State(service): State<RecommenderService>,
    actor: Actor,
    Path(user): Path<String>,
) -> Result<StatusCode, AppError> {
    service.withdraw_request(&actor, user_id(&user)?).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Approves the pending request from `user_id`: the two users are matched (FR-09.4).
#[utoipa::path(
    post,
    path = "/api/matches/requests/{user_id}/approve",
    tag = "matches",
    security(("bearer" = [])),
    params(("user_id" = Uuid, Path, description = "The user who sent the request")),
    responses(
        (status = 204, description = "Matched"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: no pending request from this user"),
    )
)]
pub(crate) async fn approve_request(
    State(service): State<RecommenderService>,
    actor: Actor,
    Path(user): Path<String>,
) -> Result<StatusCode, AppError> {
    service.approve(&actor, user_id(&user)?).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Declines the pending request from `user_id`. The sender is not told: they keep seeing
/// "request sent" for 30 days.
#[utoipa::path(
    post,
    path = "/api/matches/requests/{user_id}/decline",
    tag = "matches",
    security(("bearer" = [])),
    params(("user_id" = Uuid, Path, description = "The user who sent the request")),
    responses(
        (status = 204, description = "Declined"),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`: no pending request from this user"),
    )
)]
pub(crate) async fn decline_request(
    State(service): State<RecommenderService>,
    actor: Actor,
    Path(user): Path<String>,
) -> Result<StatusCode, AppError> {
    service.decline(&actor, user_id(&user)?).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Everyone the caller is matched with, newest first.
#[utoipa::path(
    get,
    path = "/api/matches",
    tag = "matches",
    security(("bearer" = [])),
    responses(
        (status = 200, description = "The caller's matches", body = MatchList),
        (status = 401, description = "`unauthorized`"),
    )
)]
pub(crate) async fn match_list(
    State(service): State<RecommenderService>,
    actor: Actor,
) -> Result<Json<MatchList>, AppError> {
    Ok(Json(service.match_list(&actor).await?))
}
