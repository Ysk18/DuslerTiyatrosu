//! The admin panel's use cases (T-04, WBS-4.1; identity auth spec §29): role changes, direct
//! suspensions, the user list, a user's history and the platform statistics. Every use case
//! requires the Admin role first (FR-04.1). Verified accounts' own admin routes (FR-04.6) are
//! `VerificationService`'s.

mod history;
mod roles;
mod stats;
mod suspensions;
mod users;
mod views;

use std::sync::Arc;

use kernel::{Actor, AppError, Role};
use sqlx::PgPool;
use time::OffsetDateTime;

use crate::{
    IdentityService, StatsSource, VerificationService,
    rate_limit::{KeyedLimit, Quota},
};

pub use history::{HISTORY_PAGE_SIZE, HistoryEntry, HistoryKind, HistoryPage};
pub use roles::RoleChange;
pub use stats::PlatformStatistics;
pub use users::{
    ActiveSuspension, AdminUser, AdminUserDetail, RegisteredSort, SuspensionSummary,
    USERS_PER_PAGE, UserPage, UserQuery, UserStatus, UserVerification,
};
pub use views::{Decider, SuspensionOrigin};

/// Role changes per hour per Admin (SEC-ID-18), unchanged ones included.
const ROLE_CHANGES_PER_HOUR: u32 = 30;
/// Suspensions and lifts together per hour per Admin (SEC-ID-18), refused ones included.
const SUSPENSIONS_PER_HOUR: u32 = 60;
/// Wrong confirmations of a role change per Admin in [`CONFIRMATION_WINDOW`]: account
/// deletion's attempts (ADR 0037). Only failures count.
const CONFIRMATION_FAILURES: u32 = 5;
const CONFIRMATION_WINDOW: std::time::Duration = std::time::Duration::from_secs(15 * 60);

/// Use cases of the admin panel. `services/api` builds it once (`AppState::admin`) from the
/// identity and verification services; `admin_router` serves it.
#[derive(Clone)]
pub struct AdminService {
    identity: IdentityService,
    verification: VerificationService,
    role_limit: KeyedLimit,
    /// Wrong confirmations of a role change (ADR 0037).
    role_confirmation_limit: KeyedLimit,
    suspension_limit: KeyedLimit,
    /// The other areas' counts (ADR 0026), registered at startup.
    stats_sources: Vec<Arc<dyn StatsSource>>,
}

impl AdminService {
    pub fn new(identity: IdentityService, verification: VerificationService) -> Self {
        Self {
            identity,
            verification,
            role_limit: KeyedLimit::new(
                "admin_role_changes_per_admin",
                Quota::per_hour(ROLE_CHANGES_PER_HOUR),
            ),
            role_confirmation_limit: KeyedLimit::new(
                "admin_role_confirmation_failures_per_admin",
                Quota::new(CONFIRMATION_FAILURES, CONFIRMATION_WINDOW),
            ),
            suspension_limit: KeyedLimit::new(
                "admin_suspensions_per_admin",
                Quota::per_hour(SUSPENSIONS_PER_HOUR),
            ),
            stats_sources: Vec::new(),
        }
    }

    /// Adds an area's counts to the statistics (ADR 0026). `services/api/src/state.rs` adds
    /// profile, chat, screenings and moderation; every count must come from exactly one source.
    pub fn with_stats_source(mut self, source: Arc<dyn StatsSource>) -> Self {
        self.stats_sources.push(source);
        self
    }

    /// Forgets idle rate-limit keys; called by the hourly job.
    pub fn retain_recent(&self) {
        self.role_limit.retain_recent();
        self.role_confirmation_limit.retain_recent();
        self.suspension_limit.retain_recent();
    }

    fn db(&self) -> &PgPool {
        &self.identity.inner.db
    }

    fn now(&self) -> OffsetDateTime {
        self.identity.now()
    }
}

/// The first line of every admin use case (FR-04.1, SEC-04).
fn require_admin(actor: &Actor) -> Result<(), AppError> {
    actor.require(Role::Admin)
}
