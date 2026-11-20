//! Access-token resolution for the kernel `Actor` extractors (identity auth spec §7.1, §10.2).

use async_trait::async_trait;
use kernel::{Actor, ActorResolver, AppError, Role, SessionId, UserId};

use super::IdentityService;
use crate::{
    store::{sessions, users::role_from_db},
    tokens::verify_access_token,
};

impl IdentityService {
    /// `Ok(current role)` while `session` of `user` is alive and the user is not suspended;
    /// `Unauthorized` for a missing, revoked or expired session (or a deleted user),
    /// `AccountSuspended` for a suspended user.
    pub(crate) async fn check_session(
        &self,
        user: UserId,
        session: SessionId,
    ) -> Result<Role, AppError> {
        let mut conn = self.inner.db.acquire().await?;
        let state = sessions::session_state(&mut conn, session.0, user.0, self.now())
            .await?
            .filter(|state| state.alive)
            .ok_or(AppError::Unauthorized)?;
        if state.suspended {
            return Err(AppError::AccountSuspended);
        }
        Ok(role_from_db(&state.role))
    }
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
