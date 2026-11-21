use std::sync::Arc;

use axum::{
    extract::{FromRequestParts, OptionalFromRequestParts},
    http::{header, request::Parts},
};
use serde::{Deserialize, Serialize};

use crate::{AppError, SessionId, UserId};

/// Platform roles, ordered by privilege: `Admin` can do everything a `Moderator` can.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    User,
    Moderator,
    Admin,
}

/// The authenticated user making a request. `identity` builds it from the access token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Actor {
    pub id: UserId,
    pub role: Role,
    /// The login session the token belongs to: password change keeps it, and the realtime hub
    /// closes sockets per session (identity auth spec, section 10.2).
    pub session: SessionId,
}

impl Actor {
    /// Fails with `Forbidden` unless the actor has at least `role`.
    pub fn require(&self, role: Role) -> Result<(), AppError> {
        if self.role >= role {
            Ok(())
        } else {
            Err(AppError::Forbidden)
        }
    }
}

/// Turns a bearer token into an [`Actor`]. Implemented by `identity`; `services/api` attaches it
/// to every `/api` request as an [`ActorResolverHandle`] extension (ADR 0013).
#[async_trait::async_trait]
pub trait ActorResolver: Send + Sync {
    /// Errors: `Unauthorized` (invalid, expired, revoked) or `AccountSuspended`.
    async fn resolve(&self, bearer_token: &str) -> Result<Actor, AppError>;
}

/// Request extension that carries the resolver.
#[derive(Clone)]
pub struct ActorResolverHandle(pub Arc<dyn ActorResolver>);

/// The token of an `Authorization: Bearer <token>` header. `Ok(None)` without the header; any
/// other scheme or an empty token is `Unauthorized`.
fn bearer_token(parts: &Parts) -> Result<Option<String>, AppError> {
    let Some(value) = parts.headers.get(header::AUTHORIZATION) else {
        return Ok(None);
    };
    let value = value.to_str().map_err(|_| AppError::Unauthorized)?;
    let (scheme, token) = value.split_once(' ').ok_or(AppError::Unauthorized)?;
    let token = token.trim();
    if !scheme.eq_ignore_ascii_case("bearer") || token.is_empty() {
        return Err(AppError::Unauthorized);
    }
    Ok(Some(token.to_owned()))
}

/// Resolves the token once per request; the result is cached in the request extensions.
async fn resolve(parts: &mut Parts, token: &str) -> Result<Actor, AppError> {
    if let Some(actor) = parts.extensions.get::<Actor>() {
        return Ok(*actor);
    }
    let handle = parts
        .extensions
        .get::<ActorResolverHandle>()
        .cloned()
        .ok_or_else(|| AppError::internal("ActorResolverHandle missing"))?;
    let actor = handle.0.resolve(token).await?;
    parts.extensions.insert(actor);
    Ok(actor)
}

/// A handler that takes `actor: Actor` requires a valid bearer token (`401` otherwise,
/// `403 account_suspended` for a suspended user). Behaviour table: identity auth spec §10.2.
impl<S: Send + Sync> FromRequestParts<S> for Actor {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let token = bearer_token(parts)?.ok_or(AppError::Unauthorized)?;
        resolve(parts, &token).await
    }
}

/// `actor: Option<Actor>` is `None` without an `Authorization` header; an invalid token is still
/// `401`, so a client refreshes instead of silently browsing anonymously.
impl<S: Send + Sync> OptionalFromRequestParts<S> for Actor {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> Result<Option<Self>, Self::Rejection> {
        match bearer_token(parts)? {
            None => Ok(None),
            Some(token) => resolve(parts, &token).await.map(Some),
        }
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use axum::http::StatusCode;

    use super::*;

    fn actor(role: Role) -> Actor {
        Actor {
            id: UserId(Uuid::nil()),
            role,
            session: SessionId(Uuid::nil()),
        }
    }

    #[test]
    fn higher_roles_include_lower_ones() {
        assert!(actor(Role::Admin).require(Role::Moderator).is_ok());
        assert!(actor(Role::Moderator).require(Role::Moderator).is_ok());
    }

    #[test]
    fn lower_roles_are_forbidden() {
        assert!(matches!(
            actor(Role::User).require(Role::Moderator),
            Err(AppError::Forbidden)
        ));
    }

    // --- extractors (ActorResolver) ---

    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    use axum::{Router, body::Body, http::Request, routing::get};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    const GOOD: Uuid = Uuid::from_u128(7);

    #[derive(Default)]
    struct FakeResolver {
        calls: AtomicUsize,
    }

    #[async_trait::async_trait]
    impl ActorResolver for FakeResolver {
        async fn resolve(&self, bearer_token: &str) -> Result<Actor, AppError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            match bearer_token {
                "good" => Ok(Actor {
                    id: UserId(GOOD),
                    role: Role::User,
                    session: SessionId(Uuid::nil()),
                }),
                "suspended" => Err(AppError::AccountSuspended),
                _ => Err(AppError::Unauthorized),
            }
        }
    }

    async fn required(actor: Actor) -> String {
        actor.id.to_string()
    }

    async fn optional(actor: Option<Actor>) -> String {
        actor.map_or_else(|| "none".to_owned(), |a| a.id.to_string())
    }

    async fn twice(first: Actor, second: Actor) -> String {
        assert_eq!(first, second);
        first.id.to_string()
    }

    fn app(resolver: Option<Arc<FakeResolver>>) -> Router {
        let router = Router::new()
            .route("/required", get(required))
            .route("/optional", get(optional))
            .route("/twice", get(twice));
        match resolver {
            Some(resolver) => router.layer(axum::Extension(ActorResolverHandle(resolver))),
            None => router,
        }
    }

    async fn call(app: Router, path: &str, auth: Option<&str>) -> (StatusCode, String) {
        let mut request = Request::get(path);
        if let Some(auth) = auth {
            request = request.header("authorization", auth);
        }
        let response = app
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8(bytes.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn actor_without_header_is_unauthorized() {
        let (status, body) = call(app(Some(Arc::default())), "/required", None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert!(body.contains("\"unauthorized\""));
    }

    #[tokio::test]
    async fn actor_with_valid_token_reaches_the_handler() {
        let (status, body) =
            call(app(Some(Arc::default())), "/required", Some("Bearer good")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, GOOD.to_string());
    }

    #[tokio::test]
    async fn bearer_scheme_is_case_insensitive() {
        let (status, _) = call(app(Some(Arc::default())), "/required", Some("bearer good")).await;
        assert_eq!(status, StatusCode::OK);
    }

    #[tokio::test]
    async fn suspended_actor_is_forbidden_with_code() {
        let (status, body) = call(
            app(Some(Arc::default())),
            "/required",
            Some("Bearer suspended"),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert!(body.contains("\"account_suspended\""));
    }

    #[tokio::test]
    async fn optional_actor_without_header_is_none() {
        let resolver = Arc::new(FakeResolver::default());
        let (status, body) = call(app(Some(resolver.clone())), "/optional", None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, "none");
        assert_eq!(resolver.calls.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn optional_actor_with_valid_token_is_some() {
        let (status, body) =
            call(app(Some(Arc::default())), "/optional", Some("Bearer good")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, GOOD.to_string());
    }

    #[tokio::test]
    async fn optional_actor_with_invalid_token_is_unauthorized() {
        let (status, _) = call(
            app(Some(Arc::default())),
            "/optional",
            Some("Bearer expired"),
        )
        .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn non_bearer_scheme_is_unauthorized() {
        let resolver = Arc::new(FakeResolver::default());
        for auth in ["Basic Zm9vOmJhcg==", "Bearer", "Bearer ", "good"] {
            let (status, _) = call(app(Some(resolver.clone())), "/required", Some(auth)).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{auth}");
            let (status, _) = call(app(Some(resolver.clone())), "/optional", Some(auth)).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED, "{auth}");
        }
        assert_eq!(resolver.calls.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn resolver_runs_once_per_request() {
        let resolver = Arc::new(FakeResolver::default());
        let (status, _) = call(app(Some(resolver.clone())), "/twice", Some("Bearer good")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(resolver.calls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn missing_resolver_extension_is_internal() {
        let (status, _) = call(app(None), "/required", Some("Bearer good")).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    }
}
