//! Shapes the admin use cases share (the user list, the user page and the history).

use kernel::Role;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::UserRole;

/// Where a suspension was given (W-ADMIN-03: "from the moderation queue").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SuspensionOrigin {
    ModerationQueue,
    AdminPanel,
}

impl SuspensionOrigin {
    /// `None` for an unknown value or a row written before origins were stored.
    pub(crate) fn from_db(value: Option<&str>) -> Option<Self> {
        match value? {
            "moderation_queue" => Some(Self::ModerationQueue),
            "admin_panel" => Some(Self::AdminPanel),
            _ => None,
        }
    }
}

/// The Admin or Moderator who made a decision, as the admin panel shows them (FR-04.5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct Decider {
    /// `null` once their account is deleted.
    pub id: Option<Uuid>,
    /// The username they had at that moment, ready to show: "<name> (deleted)" once their
    /// account is gone (ADR 0020).
    pub name: String,
    /// Their role at that moment; `null` when it was not recorded (before admin-api).
    pub role: Option<UserRole>,
    /// Their account is deleted.
    pub deleted: bool,
}

impl Decider {
    /// From a `*_by` key, its `*_by_name` snapshot and the role; `None` without a name (the
    /// operator, or a row written without a decider).
    pub(crate) fn from_parts(
        id: Option<Uuid>,
        name: Option<String>,
        role: Option<&str>,
    ) -> Option<Self> {
        let name = name?;
        let deleted = id.is_none();
        Some(Self {
            id,
            name: if deleted {
                format!("{name} (deleted)")
            } else {
                name
            },
            role: role.map(|role| UserRole::from(crate::store::users::role_from_db(role))),
            deleted,
        })
    }
}

/// A role as the admin panel shows it.
pub(crate) fn user_role(role: &str) -> UserRole {
    UserRole::from(crate::store::users::role_from_db(role))
}

/// The kernel role of a client role.
pub(crate) fn kernel_role(role: UserRole) -> Role {
    Role::from(role)
}
