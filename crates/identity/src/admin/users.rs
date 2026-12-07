//! The user list and search (FR-04.2, W-ADMIN-02) and one user's page (W-ADMIN-03).

use kernel::{Actor, AppError, UserId};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    AdminService, require_admin,
    views::{Decider, SuspensionOrigin, kernel_role, user_role},
};
use crate::{
    AccountType, UserRole,
    store::{
        admin_users::{self, AdminUserRow, Filter},
        role_changes::role_to_db,
    },
};

/// Users per page unless the query says otherwise (W-ADMIN-02: 25, 50 or 100).
pub const USERS_PER_PAGE: u32 = 25;
const MAX_PER_PAGE: u32 = 100;
/// Bounds `OFFSET`: 10 000 pages of 100 users.
const MAX_PAGE: u32 = 10_000;
/// The longest search: an e-mail address (254 characters).
const MAX_SEARCH_CHARS: usize = 254;

/// Account status filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum UserStatus {
    /// Not suspended now.
    Active,
    /// Under an active suspension.
    Suspended,
}

/// Order by registration date.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum RegisteredSort {
    #[default]
    Newest,
    Oldest,
}

/// What to list. `Default`: everyone, newest first, page 1 of 25.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserQuery {
    /// Part of a username or an e-mail address, any case; blank means no search.
    pub q: Option<String>,
    pub role: Option<UserRole>,
    pub verified: Option<bool>,
    pub status: Option<UserStatus>,
    pub sort: RegisteredSort,
    /// From 1.
    pub page: u32,
    pub per_page: u32,
}

impl Default for UserQuery {
    fn default() -> Self {
        Self {
            q: None,
            role: None,
            verified: None,
            status: None,
            sort: RegisteredSort::Newest,
            page: 1,
            per_page: USERS_PER_PAGE,
        }
    }
}

/// A suspension as the list shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct SuspensionSummary {
    /// When it ends by itself; `null`: until an Admin lifts it.
    #[serde(with = "time::serde::rfc3339::option")]
    pub ends_at: Option<OffsetDateTime>,
}

/// One user in the admin panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct AdminUser {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    pub role: UserRole,
    /// The blue tick (T-03).
    pub verified: bool,
    /// The active suspension; `null` when the user is active.
    pub suspension: Option<SuspensionSummary>,
    #[serde(with = "time::serde::rfc3339")]
    pub registered_at: OffsetDateTime,
}

/// One page of users.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct UserPage {
    pub users: Vec<AdminUser>,
    /// Users matching the query on every page.
    pub total: u64,
    pub page: u32,
    pub per_page: u32,
}

/// The active suspension on the user page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ActiveSuspension {
    pub reason: String,
    #[serde(with = "time::serde::rfc3339")]
    pub starts_at: OffsetDateTime,
    /// `null`: until an Admin lifts it.
    #[serde(with = "time::serde::rfc3339::option")]
    pub ends_at: Option<OffsetDateTime>,
    /// `null` for suspensions given before origins were recorded.
    pub origin: Option<SuspensionOrigin>,
    /// `null` when no decider was recorded.
    pub by: Option<Decider>,
}

/// The user page's header (W-ADMIN-03); the history is a separate route.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct AdminUserDetail {
    pub user: AdminUser,
    pub suspension: Option<ActiveSuspension>,
    /// The blue tick's account type and approval time ("Film club · since …"); `null` when
    /// the user is not verified.
    pub verification: Option<UserVerification>,
}

/// A verified user's blue tick on their admin page (W-ADMIN-03, T-03).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct UserVerification {
    pub account_type: AccountType,
    /// When an Admin approved the application.
    #[serde(with = "time::serde::rfc3339")]
    pub since: OffsetDateTime,
}

impl AdminService {
    /// Lists verified accounts page by page, newest first unless asked otherwise (FR-04.2).
    /// `Validation` for a page outside 1–10 000, a page size outside 1–100 or a search over
    /// 254 characters. The search matches part of a username or an e-mail address in any
    /// case; `%`, `_` and `\` match themselves.
    pub async fn users(&self, actor: &Actor, query: UserQuery) -> Result<UserPage, AppError> {
        require_admin(actor)?;
        if !(1..=MAX_PAGE).contains(&query.page) {
            return Err(AppError::Validation(format!(
                "page must be 1 to {MAX_PAGE}"
            )));
        }
        if !(1..=MAX_PER_PAGE).contains(&query.per_page) {
            return Err(AppError::Validation(format!(
                "per_page must be 1 to {MAX_PER_PAGE}"
            )));
        }
        let search = query.q.as_deref().map(str::trim).filter(|q| !q.is_empty());
        if search.is_some_and(|q| q.chars().count() > MAX_SEARCH_CHARS) {
            return Err(AppError::Validation(format!(
                "the search must be at most {MAX_SEARCH_CHARS} characters"
            )));
        }
        let pattern = search.map(|q| format!("%{}%", escape_like(q)));
        let filter = Filter {
            pattern: pattern.as_deref(),
            role: query.role.map(|role| role_to_db(kernel_role(role))),
            verified: query.verified,
            suspended: query.status.map(|status| status == UserStatus::Suspended),
            now: self.now(),
        };
        let limit = i64::from(query.per_page);
        let offset = i64::from(query.page - 1) * limit;
        let mut conn = self.db().acquire().await?;
        let total = admin_users::count(&mut conn, &filter).await?;
        let rows = admin_users::list(
            &mut conn,
            &filter,
            query.sort == RegisteredSort::Oldest,
            offset,
            limit,
        )
        .await?;
        drop(conn);
        Ok(UserPage {
            users: self.with_ticks(rows).await?,
            total: u64::try_from(total).unwrap_or_default(),
            page: query.page,
            per_page: query.per_page,
        })
    }

    /// One verified account with its active suspension and who gave it (W-ADMIN-03).
    /// Unknown or unverified: `NotFound`.
    pub async fn user(&self, actor: &Actor, user: UserId) -> Result<AdminUserDetail, AppError> {
        require_admin(actor)?;
        let now = self.now();
        let mut conn = self.db().acquire().await?;
        let row = admin_users::get(&mut conn, user.0, now)
            .await?
            .ok_or(AppError::NotFound)?;
        let suspension = admin_users::active_suspension(&mut conn, user.0, now)
            .await?
            .map(|row| ActiveSuspension {
                by: Decider::from_parts(
                    row.suspended_by,
                    row.suspended_by_name,
                    row.suspended_by_role.as_deref(),
                ),
                origin: SuspensionOrigin::from_db(row.origin.as_deref()),
                reason: row.reason,
                starts_at: row.starts_at,
                ends_at: row.ends_at,
            });
        drop(conn);
        let user = self
            .with_ticks(vec![row])
            .await?
            .pop()
            .ok_or(AppError::NotFound)?;
        let verification =
            self.verification
                .verified_as(UserId(user.id))
                .await?
                .map(|(account_type, since)| UserVerification {
                    account_type,
                    since,
                });
        Ok(AdminUserDetail {
            user,
            suspension,
            verification,
        })
    }

    /// The rows with their blue tick, asked from `VerificationService` once for the page.
    async fn with_ticks(&self, rows: Vec<AdminUserRow>) -> Result<Vec<AdminUser>, AppError> {
        let ids: Vec<UserId> = rows.iter().map(|row| UserId(row.id)).collect();
        let verified = self.verification.is_verified(&ids).await?;
        Ok(rows
            .into_iter()
            .map(|row| AdminUser {
                verified: verified.contains(&UserId(row.id)),
                role: user_role(&row.role),
                suspension: row.suspended.then_some(SuspensionSummary {
                    ends_at: row.suspended_until,
                }),
                id: row.id,
                username: row.username,
                email: row.email,
                registered_at: row.created_at,
            })
            .collect())
    }
}

/// `text` with `\`, `%` and `_` escaped for `LIKE … ESCAPE '\'`.
fn escape_like(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '\\' | '%' | '_') {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::escape_like;

    #[test]
    fn like_patterns_are_escaped() {
        assert_eq!(escape_like("a_b%c\\d"), "a\\_b\\%c\\\\d");
        assert_eq!(escape_like("ada"), "ada");
    }
}
