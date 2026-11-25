//! Access-token resolution for the kernel `Actor` extractors (identity auth spec §7.1, §10.2).

use async_trait::async_trait;
use kernel::{Actor, ActorResolver, AppError, Role, SessionId, UserId};
use sqlx::PgConnection;
use time::OffsetDateTime;

use super::IdentityService;
use crate::{
    store::{sessions, users::role_from_db},
    tokens::verify_access_token,
};

impl IdentityService {
    /// `Ok(current role)` while `session` of `user` is alive, the e-mail verified and the user not
    /// suspended (see [`session_access`]).
    pub(crate) async fn check_session(
        &self,
        user: UserId,
        session: SessionId,
    ) -> Result<Role, AppError> {
        let mut conn = self.inner.db.acquire().await?;
        session_access(&mut conn, user, session, self.now()).await
    }
}

/// The one session check of every path that turns a credential into an `Actor` or new tokens
/// (resolver, refresh, WebSocket ticket, hand-off code), so they always agree: `Unauthorized` for
/// a missing, revoked or expired session, a deleted user or an e-mail that is no longer verified;
/// `AccountSuspended` for a suspended user; otherwise the current role.
pub(crate) async fn session_access(
    conn: &mut PgConnection,
    user: UserId,
    session: SessionId,
    now: OffsetDateTime,
) -> Result<Role, AppError> {
    let state = sessions::session_state(conn, session.0, user.0, now)
        .await?
        .filter(|state| state.alive && state.verified)
        .ok_or(AppError::Unauthorized)?;
    if state.suspended {
        return Err(AppError::AccountSuspended);
    }
    Ok(role_from_db(&state.role))
}

#[async_trait]
impl ActorResolver for IdentityService {
    async fn resolve(&self, bearer_token: &str) -> Result<Actor, AppError> {
        let (id, session) =
            verify_access_token(&self.inner.config.jwt_secret, bearer_token, self.now())?;
        let role = self.check_session(id, session).await?;
        Ok(Actor { id, role, session })
    }
}
