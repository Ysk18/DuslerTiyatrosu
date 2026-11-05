use serde::{Deserialize, Serialize};

use crate::{AppError, UserId};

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

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    fn actor(role: Role) -> Actor {
        Actor {
            id: UserId(Uuid::nil()),
            role,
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
}
