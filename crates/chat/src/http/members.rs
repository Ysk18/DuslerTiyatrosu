//! Members, room roles, removals and invite codes (FR-11.3–FR-11.6, FR-11.16).

use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        rejection::{PathRejection, QueryRejection},
    },
    http::StatusCode,
    routing::{delete, get, post, put},
};
use identity::ClientIp;
use kernel::{Actor, AppError, JsonBody, RoomId, UserId};

use super::params::{path, query};
use super::views::{JoinWithCodeRequest, MemberView, PageQuery, RemovalView, SetRoleRequest};
use crate::ChatService;
use crate::domain::{EarlierInvite, Invite, Membership};

pub(super) fn router() -> Router<ChatService> {
    Router::new()
        .route("/rooms/{room}/members", get(members))
        .route("/rooms/{room}/members/{user}", delete(remove_member))
        .route("/rooms/{room}/members/{user}/role", put(set_room_role))
        .route("/rooms/{room}/removals", get(removals))
        .route("/rooms/{room}/removals/{user}", delete(lift_removal))
        .route("/rooms/{room}/invites", post(create_invite).get(invites))
        .route("/rooms/{room}/invites/{code}", delete(revoke_invite))
        .route("/rooms/{room}/earlier-invites", get(earlier_invites))
        .route("/invites/join", post(join_with_code))
}

/// The members and their roles, longest-standing first (`joined_at`, then user id: the same order
/// the ownership hand-over uses; FR-11.16). At most 100.
#[utoipa::path(
    get,
    path = "/api/rooms/{room}/members",
    tag = "chat",
    security(("bearer" = [])),
    params(("room" = Uuid, Path, description = "Room id")),
    responses(
        (status = 200, description = "The members", body = [MemberView]),
        (status = 401, description = "`unauthorized`"),
        (status = 404, description = "`not_found`"),
    )
)]
pub(crate) async fn members(
    State(service): State<ChatService>,
    actor: Actor,
    room: Result<Path<RoomId>, PathRejection>,
) -> Result<Json<Vec<MemberView>>, AppError> {
    let members = service.member_list(&actor, path(room)?).await?;
    let people = service
        .people(Some(&actor), members.iter().map(|member| member.user))
        .await?;
    Ok(Json(
        members
            .into_iter()
            .filter_map(|member| {
                Some(MemberView {
                    user: people.get(member.user)?,
                    role: member.role,
                    joined_at: member.joined_at,
                })
            })
            .collect(),
    ))
}

/// The owner or a room moderator removes a member, who cannot join again until the removal is
/// lifted (FR-11.5). A room moderator cannot remove the owner or another room moderator.
#[utoipa::path(
    delete,
    path = "/api/rooms/{room}/members/{user}",
    tag = "chat",
    security(("bearer" = [])),
    params(
        ("room" = Uuid, Path, description = "Room id"),
        ("user" = Uuid, Path, description = "The member to remove"),
    ),
    responses(
        (status = 204, description = "Removed"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`"),
        (status = 404, description = "`not_found`: no such room or member"),
        (status = 422, description = "`validation`: the caller themselves (leave instead)"),
    )
)]
pub(crate) async fn remove_member(
    State(service): State<ChatService>,
    actor: Actor,
    ids: Result<Path<(RoomId, UserId)>, PathRejection>,
) -> Result<StatusCode, AppError> {
    let (room, user) = path(ids)?;
    service.remove_member(&actor, room, user).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The owner appoints a room moderator or makes one a member again (FR-11.6).
#[utoipa::path(
    put,
    path = "/api/rooms/{room}/members/{user}/role",
    tag = "chat",
    security(("bearer" = [])),
    params(
        ("room" = Uuid, Path, description = "Room id"),
        ("user" = Uuid, Path, description = "The member"),
    ),
    request_body = SetRoleRequest,
    responses(
        (status = 204, description = "Set"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not the owner"),
        (status = 404, description = "`not_found`: no such room or member"),
        (status = 422, description = "`validation`: the owner role, or the owner themselves"),
    )
)]
pub(crate) async fn set_room_role(
    State(service): State<ChatService>,
    actor: Actor,
    ids: Result<Path<(RoomId, UserId)>, PathRejection>,
    JsonBody(body): JsonBody<SetRoleRequest>,
) -> Result<StatusCode, AppError> {
    let (room, user) = path(ids)?;
    service.set_room_role(&actor, room, user, body.role).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The users removed from the room, newest first, 50 per page. Owner and room moderators.
#[utoipa::path(
    get,
    path = "/api/rooms/{room}/removals",
    tag = "chat",
    security(("bearer" = [])),
    params(("room" = Uuid, Path, description = "Room id"), PageQuery),
    responses(
        (status = 200, description = "One page", body = [RemovalView]),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not the owner or a room moderator"),
        (status = 404, description = "`not_found`"),
        (status = 422, description = "`validation`: `page` is not a number from 0"),
    )
)]
pub(crate) async fn removals(
    State(service): State<ChatService>,
    actor: Actor,
    room: Result<Path<RoomId>, PathRejection>,
    page: Result<Query<PageQuery>, QueryRejection>,
) -> Result<Json<Vec<RemovalView>>, AppError> {
    let (room, page) = (path(room)?, query(page)?);
    let removals = service
        .removed_users(&actor, room, page.page.unwrap_or(0))
        .await?;
    let people = service
        .people(
            Some(&actor),
            removals
                .iter()
                .flat_map(|removal| std::iter::once(removal.user).chain(removal.removed_by)),
        )
        .await?;
    Ok(Json(
        removals
            .into_iter()
            .filter_map(|removal| {
                Some(RemovalView {
                    user: people.get(removal.user)?,
                    removed_at: removal.removed_at,
                    removed_by: removal.removed_by.and_then(|by| people.get(by)),
                    removed_by_name: removal.removed_by_name,
                })
            })
            .collect(),
    ))
}

/// The room's invite codes that no longer work, revoked or expired within the last 30 days,
/// newest first, at most 20 (BG-CHAT-08). Owner and room moderators. A public room has none.
#[utoipa::path(
    get,
    path = "/api/rooms/{room}/earlier-invites",
    tag = "chat",
    security(("bearer" = [])),
    params(("room" = Uuid, Path, description = "Room id")),
    responses(
        (status = 200, description = "The earlier codes", body = [EarlierInvite]),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not the owner or a room moderator"),
        (status = 404, description = "`not_found`"),
    )
)]
pub(crate) async fn earlier_invites(
    State(service): State<ChatService>,
    actor: Actor,
    room: Result<Path<RoomId>, PathRejection>,
) -> Result<Json<Vec<EarlierInvite>>, AppError> {
    Ok(Json(service.earlier_invites(&actor, path(room)?).await?))
}

/// Lifts a removal: the user may join again (FR-11.5). Owner and room moderators.
#[utoipa::path(
    delete,
    path = "/api/rooms/{room}/removals/{user}",
    tag = "chat",
    security(("bearer" = [])),
    params(
        ("room" = Uuid, Path, description = "Room id"),
        ("user" = Uuid, Path, description = "The removed user"),
    ),
    responses(
        (status = 204, description = "Lifted, or there was none"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not the owner or a room moderator"),
        (status = 404, description = "`not_found`"),
    )
)]
pub(crate) async fn lift_removal(
    State(service): State<ChatService>,
    actor: Actor,
    ids: Result<Path<(RoomId, UserId)>, PathRejection>,
) -> Result<StatusCode, AppError> {
    let (room, user) = path(ids)?;
    service.lift_removal(&actor, room, user).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// A new invite code for a private room, valid for 7 days (FR-11.3). Owner and room moderators;
/// at most 10 active codes per room and 20 new codes a day per user.
#[utoipa::path(
    post,
    path = "/api/rooms/{room}/invites",
    tag = "chat",
    security(("bearer" = [])),
    params(("room" = Uuid, Path, description = "Room id")),
    responses(
        (status = 201, description = "Created", body = Invite),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not the owner or a room moderator"),
        (status = 404, description = "`not_found`"),
        (status = 409, description = "`conflict`: 10 active codes"),
        (status = 422, description = "`validation`: not a private room"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn create_invite(
    State(service): State<ChatService>,
    actor: Actor,
    room: Result<Path<RoomId>, PathRejection>,
) -> Result<(StatusCode, Json<Invite>), AppError> {
    let invite = service.create_invite(&actor, path(room)?).await?;
    Ok((StatusCode::CREATED, Json(invite)))
}

/// The room's active codes, newest first. Owner and room moderators.
#[utoipa::path(
    get,
    path = "/api/rooms/{room}/invites",
    tag = "chat",
    security(("bearer" = [])),
    params(("room" = Uuid, Path, description = "Room id")),
    responses(
        (status = 200, description = "At most 10 codes", body = [Invite]),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not the owner or a room moderator"),
        (status = 404, description = "`not_found`"),
    )
)]
pub(crate) async fn invites(
    State(service): State<ChatService>,
    actor: Actor,
    room: Result<Path<RoomId>, PathRejection>,
) -> Result<Json<Vec<Invite>>, AppError> {
    Ok(Json(service.invites(&actor, path(room)?).await?))
}

/// Revokes a code: it stops working at once (FR-11.3). Owner and room moderators.
#[utoipa::path(
    delete,
    path = "/api/rooms/{room}/invites/{code}",
    tag = "chat",
    security(("bearer" = [])),
    params(
        ("room" = Uuid, Path, description = "Room id"),
        ("code" = String, Path, description = "The invite code"),
    ),
    responses(
        (status = 204, description = "Revoked, or there was no such code"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`forbidden`: not the owner or a room moderator"),
        (status = 404, description = "`not_found`"),
    )
)]
pub(crate) async fn revoke_invite(
    State(service): State<ChatService>,
    actor: Actor,
    ids: Result<Path<(RoomId, String)>, PathRejection>,
) -> Result<StatusCode, AppError> {
    let (room, code) = path(ids)?;
    service.revoke_invite(&actor, room, &code).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Joins a private room with an invite code (FR-11.3). A wrong, expired or revoked code, and a
/// code used by someone removed from the room, all answer "Invalid invite code." After 10 wrong
/// codes in an hour, or 30 attempts from one address, `429`.
#[utoipa::path(
    post,
    path = "/api/invites/join",
    tag = "chat",
    security(("bearer" = [])),
    request_body = JoinWithCodeRequest,
    responses(
        (status = 200, description = "The caller's membership", body = Membership),
        (status = 401, description = "`unauthorized`"),
        (status = 409, description = "`conflict`: the room is full, or the caller is in 100 rooms"),
        (status = 422, description = "`validation`: Invalid invite code."),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn join_with_code(
    State(service): State<ChatService>,
    actor: Actor,
    ClientIp(ip): ClientIp,
    JsonBody(body): JsonBody<JoinWithCodeRequest>,
) -> Result<Json<Membership>, AppError> {
    Ok(Json(service.join_with_code(&actor, ip, &body.code).await?))
}
