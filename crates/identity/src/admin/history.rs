//! A user's history on their page in the admin panel (FR-04.5, W-ADMIN-03).

use kernel::{Actor, AppError, UserId};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;

use super::{
    AdminService, require_admin,
    views::{Decider, SuspensionOrigin, user_role},
};
use crate::{
    AccountType, UserRole,
    store::{admin_users, history},
};

/// History entries per page.
pub const HISTORY_PAGE_SIZE: u32 = 50;
/// Bounds `OFFSET`.
const MAX_HISTORY_PAGE: u32 = 1000;

/// What happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum HistoryKind {
    /// `old_role` → `new_role`.
    RoleChanged,
    /// `reason`, `ends_at` (`null`: until lifted) and `origin`.
    Suspended,
    /// An Admin lifted the suspension before its end, with a `reason`.
    SuspensionLifted,
    /// An Admin approved a verification application: the blue tick, as `account_type`.
    VerificationApproved,
    /// An Admin rejected a verification application, with their optional note as `reason`.
    VerificationRejected,
    /// An Admin removed the blue tick (`account_type` of the approved application), with their
    /// `reason` (`null` for ticks revoked before reasons were kept).
    VerificationRevoked,
}

/// One entry of a user's history. The fields a kind does not have are `null`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct HistoryEntry {
    pub kind: HistoryKind,
    #[serde(with = "time::serde::rfc3339")]
    pub at: OffsetDateTime,
    /// Who decided; `null` on a role change is the operator's `grant_admin` on the server
    /// (FR-04.9), and on a suspension one written without a decider.
    pub by: Option<Decider>,
    pub old_role: Option<UserRole>,
    pub new_role: Option<UserRole>,
    /// On a suspension, its reason as the user saw it; on a lift, the Admin's reason for
    /// lifting (`null` for lifts before the reason was asked).
    pub reason: Option<String>,
    /// When the suspension ends by itself; `null` on a suspension: until lifted.
    #[serde(with = "time::serde::rfc3339::option")]
    pub ends_at: Option<OffsetDateTime>,
    /// Where the suspension was given; `null` for suspensions before admin-api.
    pub origin: Option<SuspensionOrigin>,
    /// On a verification entry, the application's account type.
    pub account_type: Option<AccountType>,
}

/// One page of a user's history, newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct HistoryPage {
    pub entries: Vec<HistoryEntry>,
    pub page: u32,
    pub page_size: u32,
}

impl AdminService {
    /// `user`'s role changes, suspensions, lifts and verification decisions with who decided and
    /// when, newest first,
    /// 50 a page (FR-04.5). Unknown or unverified: `NotFound`; a page outside 1–1000:
    /// `Validation`. The account's creation is `AdminUser::registered_at`.
    pub async fn history(
        &self,
        actor: &Actor,
        user: UserId,
        page: u32,
    ) -> Result<HistoryPage, AppError> {
        require_admin(actor)?;
        if !(1..=MAX_HISTORY_PAGE).contains(&page) {
            return Err(AppError::Validation(format!(
                "page must be 1 to {MAX_HISTORY_PAGE}"
            )));
        }
        let mut conn = self.db().acquire().await?;
        admin_users::get(&mut conn, user.0, self.now())
            .await?
            .ok_or(AppError::NotFound)?;
        let limit = i64::from(HISTORY_PAGE_SIZE);
        let rows = history::of_user(&mut conn, user.0, i64::from(page - 1) * limit, limit).await?;
        let entries = rows
            .into_iter()
            .map(|row| {
                let kind = match row.kind.as_str() {
                    "role_changed" => HistoryKind::RoleChanged,
                    "suspended" => HistoryKind::Suspended,
                    "verification_approved" => HistoryKind::VerificationApproved,
                    "verification_rejected" => HistoryKind::VerificationRejected,
                    "verification_revoked" => HistoryKind::VerificationRevoked,
                    _ => HistoryKind::SuspensionLifted,
                };
                HistoryEntry {
                    kind,
                    at: row.at,
                    by: Decider::from_parts(row.by_id, row.by_name, row.by_role.as_deref()),
                    old_role: row.old_role.as_deref().map(user_role),
                    new_role: row.new_role.as_deref().map(user_role),
                    reason: row.reason,
                    ends_at: row.ends_at,
                    origin: SuspensionOrigin::from_db(row.origin.as_deref()),
                    account_type: row.account_type.as_deref().and_then(AccountType::from_db),
                }
            })
            .collect();
        Ok(HistoryPage {
            entries,
            page,
            page_size: HISTORY_PAGE_SIZE,
        })
    }
}
