//! Blocking users (FR-02.6, FR-02.7, UC-02.3). The rules that hide blocked users live in
//! [`crate::AccessPolicy`]; this file only stores and lists blocks.

use kernel::{Actor, AppError, DomainEvent, UserId};
use serde::Serialize;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::IdentityService;
use crate::{rate_limit::Rule, store::blocks};

/// Users per page of the blocked-users list.
pub const BLOCKED_PAGE_SIZE: usize = 50;
/// The last page the list serves; beyond it the request is invalid (bounded work per request).
const LAST_PAGE: u32 = 1000;

/// A user the caller blocked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct BlockedUser {
    #[schema(value_type = Uuid)]
    pub id: UserId,
    pub username: String,
    #[serde(with = "time::serde::rfc3339")]
    pub blocked_at: OffsetDateTime,
}

/// One page of the caller's blocked users, newest block first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct BlockedPage {
    pub items: Vec<BlockedUser>,
    pub page: u32,
    pub has_more: bool,
}

impl IdentityService {
    /// Blocks `target` for the actor and stores the actor's own direction; a block the target
    /// made stays independent. The target is not told. Blocking twice keeps the block (UC-02.3
    /// A2). Any verified account can be blocked, whatever it is to the actor (it blocked them,
    /// is private or suspended), so the answer never reveals a block (FR-02.5, FR-02.6).
    /// `Validation` for oneself; `NotFound` only for an unknown or unverified account.
    pub async fn block(&self, actor: &Actor, target: UserId) -> Result<(), AppError> {
        self.inner
            .limits
            .check(Rule::BlockPerUser, &actor.id.to_string())?;
        if target == actor.id {
            return Err(AppError::Validation("you cannot block yourself".to_owned()));
        }
        let mut tx = self.inner.db.begin().await?;
        // The same two statements for every existing target, whatever it is to the actor, so
        // neither the answer nor its cost reveals a block (FR-02.5, FR-02.6).
        if !blocks::is_blockable(&mut tx, target.0).await? {
            return Err(AppError::NotFound);
        }
        let created = match blocks::insert(&mut tx, actor.id.0, target.0, self.now()).await {
            Ok(created) => created,
            // The target's account was deleted meanwhile.
            Err(error) if is_foreign_key_violation(&error) => return Err(AppError::NotFound),
            Err(error) => return Err(error.into()),
        };
        tx.commit().await?;
        if created {
            self.inner.events.publish(DomainEvent::UserBlocked {
                blocker: actor.id,
                blocked: target,
            });
        }
        Ok(())
    }

    /// Removes the actor's block of `target`, if any. A block in the other direction stays.
    pub async fn unblock(&self, actor: &Actor, target: UserId) -> Result<(), AppError> {
        let mut conn = self.inner.db.acquire().await?;
        blocks::delete(&mut conn, actor.id.0, target.0).await?;
        Ok(())
    }

    /// The users the actor blocked, newest first, [`BLOCKED_PAGE_SIZE`] a page (pages from 1 to
    /// 1000). Suspended users stay listed so they can be unblocked.
    pub async fn blocked_users(&self, actor: &Actor, page: u32) -> Result<BlockedPage, AppError> {
        if !(1..=LAST_PAGE).contains(&page) {
            return Err(AppError::Validation(format!(
                "page must be between 1 and {LAST_PAGE}"
            )));
        }
        let size = BLOCKED_PAGE_SIZE as i64;
        let offset = i64::from(page - 1) * size;
        let mut conn = self.inner.db.acquire().await?;
        let mut rows = blocks::page_of(&mut conn, actor.id.0, offset, size + 1).await?;
        let has_more = rows.len() > BLOCKED_PAGE_SIZE;
        rows.truncate(BLOCKED_PAGE_SIZE);
        Ok(BlockedPage {
            items: rows
                .into_iter()
                .map(
                    |(id, username, blocked_at): (Uuid, String, OffsetDateTime)| BlockedUser {
                        id: UserId(id),
                        username,
                        blocked_at,
                    },
                )
                .collect(),
            page,
            has_more,
        })
    }
}

fn is_foreign_key_violation(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .is_some_and(|db| db.code().as_deref() == Some("23503"))
}
