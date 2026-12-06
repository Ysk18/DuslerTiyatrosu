//! `/api/auth/passkeys*`: adding, listing, renaming and removing passkeys, and logging in with
//! one (identity auth spec §9.2, §31). Every route answers `404` when passkeys are off.

use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode, header},
    response::Response,
    routing::{get, patch, post},
};
use kernel::{Actor, AppError, JsonBody};
use serde::Deserialize;
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;

use super::transport::{TokenResponse, Transport, token_response};
use crate::{
    ClientIp, IdentityService, PasskeyChallenge, PasskeyInfo, PasskeyLoginInput,
    PasskeyRegistrationInput,
};

pub(crate) fn router() -> Router<IdentityService> {
    Router::new()
        .route("/auth/passkeys", get(list_passkeys))
        .route(
            "/auth/passkeys/{id}",
            patch(rename_passkey).delete(remove_passkey),
        )
        .route("/auth/passkeys/register/start", post(start_registration))
        .route("/auth/passkeys/register/finish", post(finish_registration))
        .route("/auth/passkeys/login/start", post(start_login))
        .route("/auth/passkeys/login/finish", post(finish_login))
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct PasskeyRegisterFinishRequest {
    /// `challenge_id` of the start's answer.
    challenge_id: Uuid,
    /// What `navigator.credentials.create()` returned, as JSON (binary values in base64url).
    #[schema(value_type = std::collections::HashMap<String, serde_json::Value>)]
    credential: Value,
    /// A name to recognise it by (1–64 characters); the provider's name or "Passkey" if left out.
    name: Option<String>,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct PasskeyLoginFinishRequest {
    challenge_id: Uuid,
    /// What `navigator.credentials.get()` returned, as JSON (binary values in base64url).
    #[schema(value_type = std::collections::HashMap<String, serde_json::Value>)]
    credential: Value,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct RenamePasskeyRequest {
    /// 1–64 characters after trimming.
    name: String,
}

/// Starts adding a passkey: options for `navigator.credentials.create()` (a discoverable
/// credential, user verification required) and the challenge id for the finish (5 minutes).
#[utoipa::path(
    post,
    path = "/api/auth/passkeys/register/start",
    tag = "auth",
    security(("bearer" = [])),
    responses(
        (status = 200, description = "Options for the browser", body = PasskeyChallenge),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`account_suspended`"),
        (status = 404, description = "`not_found`: passkeys are off on this server"),
        (status = 409, description = "`conflict`: the account has 10 passkeys"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn start_registration(
    State(service): State<IdentityService>,
    actor: Actor,
) -> Result<Json<PasskeyChallenge>, AppError> {
    Ok(Json(service.start_passkey_registration(&actor).await?))
}

/// Finishes adding a passkey with the browser's answer.
#[utoipa::path(
    post,
    path = "/api/auth/passkeys/register/finish",
    tag = "auth",
    security(("bearer" = [])),
    request_body = PasskeyRegisterFinishRequest,
    responses(
        (status = 201, description = "Added", body = PasskeyInfo),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`account_suspended`"),
        (status = 404, description = "`not_found`: passkeys are off on this server"),
        (status = 409, description = "`conflict`: 10 passkeys already, or this passkey is already added"),
        (status = 422, description = "`validation`: the ceremony failed (expired, used or someone else's challenge, wrong site, no user verification) or a bad name"),
    )
)]
pub(crate) async fn finish_registration(
    State(service): State<IdentityService>,
    actor: Actor,
    JsonBody(body): JsonBody<PasskeyRegisterFinishRequest>,
) -> Result<(StatusCode, Json<PasskeyInfo>), AppError> {
    let added = service
        .finish_passkey_registration(
            &actor,
            PasskeyRegistrationInput {
                challenge_id: body.challenge_id,
                credential: body.credential,
                name: body.name,
            },
        )
        .await?;
    Ok((StatusCode::CREATED, Json(added)))
}

/// Starts a passkey login: options for `navigator.credentials.get()` without an account (the
/// browser offers the passkeys it has for this site) and the challenge id (5 minutes).
#[utoipa::path(
    post,
    path = "/api/auth/passkeys/login/start",
    tag = "auth",
    responses(
        (status = 200, description = "Options for the browser", body = PasskeyChallenge),
        (status = 404, description = "`not_found`: passkeys are off on this server"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn start_login(
    State(service): State<IdentityService>,
    ClientIp(ip): ClientIp,
) -> Result<Json<PasskeyChallenge>, AppError> {
    Ok(Json(service.start_passkey_login(ip).await?))
}

/// Logs in with a passkey. Like `POST /api/auth/login`, the web gets the refresh token as an
/// `HttpOnly` cookie and `X-Client: mobile` gets it in the body.
#[utoipa::path(
    post,
    path = "/api/auth/passkeys/login/finish",
    tag = "auth",
    request_body = PasskeyLoginFinishRequest,
    params(("x-client" = Option<String>, Header, description = "`mobile` for the app")),
    responses(
        (status = 200, description = "Logged in", body = TokenResponse),
        (status = 401, description = "`unauthorized`: that passkey didn't work (unknown, removed, wrong site, expired or used challenge)"),
        (status = 403, description = "`account_suspended`"),
        (status = 404, description = "`not_found`: passkeys are off on this server"),
        (status = 422, description = "`validation`: the body is not a WebAuthn answer"),
    )
)]
pub(crate) async fn finish_login(
    State(service): State<IdentityService>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    JsonBody(body): JsonBody<PasskeyLoginFinishRequest>,
) -> Result<Response, AppError> {
    let transport = Transport::of(&headers);
    let tokens = service
        .finish_passkey_login_from(
            transport.into(),
            PasskeyLoginInput {
                challenge_id: body.challenge_id,
                credential: body.credential,
                user_agent: headers
                    .get(header::USER_AGENT)
                    .and_then(|value| value.to_str().ok())
                    .map(str::to_owned),
                ip,
            },
        )
        .await?;
    Ok(token_response(tokens, transport))
}

/// The caller's passkeys, newest first.
#[utoipa::path(
    get,
    path = "/api/auth/passkeys",
    tag = "auth",
    security(("bearer" = [])),
    responses(
        (status = 200, description = "The caller's passkeys", body = [PasskeyInfo]),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`account_suspended`"),
        (status = 404, description = "`not_found`: passkeys are off on this server"),
    )
)]
pub(crate) async fn list_passkeys(
    State(service): State<IdentityService>,
    actor: Actor,
) -> Result<Json<Vec<PasskeyInfo>>, AppError> {
    Ok(Json(service.passkeys(&actor).await?))
}

/// Renames one of the caller's passkeys.
#[utoipa::path(
    patch,
    path = "/api/auth/passkeys/{id}",
    tag = "auth",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "The passkey")),
    request_body = RenamePasskeyRequest,
    responses(
        (status = 200, description = "Renamed", body = PasskeyInfo),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`account_suspended`"),
        (status = 404, description = "`not_found`: no such passkey of the caller"),
        (status = 422, description = "`validation`: the name"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn rename_passkey(
    State(service): State<IdentityService>,
    actor: Actor,
    Path(id): Path<Uuid>,
    JsonBody(body): JsonBody<RenamePasskeyRequest>,
) -> Result<Json<PasskeyInfo>, AppError> {
    Ok(Json(service.rename_passkey(&actor, id, &body.name).await?))
}

/// Removes one of the caller's passkeys. Sessions stay; "log out of all devices" ends them.
#[utoipa::path(
    delete,
    path = "/api/auth/passkeys/{id}",
    tag = "auth",
    security(("bearer" = [])),
    params(("id" = Uuid, Path, description = "The passkey")),
    responses(
        (status = 204, description = "Removed"),
        (status = 401, description = "`unauthorized`"),
        (status = 403, description = "`account_suspended`"),
        (status = 404, description = "`not_found`: no such passkey of the caller"),
        (status = 429, description = "`rate_limited`, with `Retry-After`"),
    )
)]
pub(crate) async fn remove_passkey(
    State(service): State<IdentityService>,
    actor: Actor,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    service.remove_passkey(&actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}
