use std::sync::{Arc, PoisonError, RwLock};

use kernel::EventBus;
use sqlx::PgPool;
use time::OffsetDateTime;

use crate::{
    AccountDeletionStep,
    config::{Clock, IdentityConfig, SystemClock},
    mail::{Mail, Mailer, recipient_domain},
    rate_limit::RateLimiter,
};

pub(crate) mod accounts;
mod blocks;
mod codes;
mod delete;
mod lookup;
mod privacy;
mod recovery;
pub(crate) mod resolver;
pub(crate) mod sessions;
mod settings;
mod ws;

pub use accounts::RegisterInput;
pub use blocks::{BLOCKED_PAGE_SIZE, BlockedPage, BlockedUser};
pub use delete::DeleteAccountInput;
pub use privacy::{PrivacyChange, PrivacySettings};
pub use sessions::{IssuedTokens, LoginInput, Me, UserRole};
pub use ws::{WebHandoff, WsTicket};

/// Use cases of the identity area. Other crates reach identity data only through this type.
#[derive(Clone)]
pub struct IdentityService {
    pub(crate) inner: Arc<Inner>,
}

pub(crate) struct Inner {
    pub(crate) db: PgPool,
    pub(crate) config: IdentityConfig,
    pub(crate) mailer: Arc<dyn Mailer>,
    pub(crate) events: EventBus,
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) limits: RateLimiter,
    pub(crate) ws_tickets: codes::SingleUseCodes,
    pub(crate) handoff_codes: codes::SingleUseCodes,
    /// Other areas' parts of account deletion, in registration order (ADR 0023). Shared by
    /// every clone of the service, so a step registered later reaches them all.
    pub(crate) deletion_steps: Arc<RwLock<Vec<Arc<dyn AccountDeletionStep>>>>,
}

impl IdentityService {
    pub fn new(
        db: PgPool,
        config: IdentityConfig,
        mailer: Arc<dyn Mailer>,
        events: EventBus,
    ) -> Self {
        crate::password::prepare_dummy_hash();
        Self {
            inner: Arc::new(Inner {
                db,
                config,
                mailer,
                events,
                clock: Arc::new(SystemClock),
                limits: RateLimiter::new(),
                ws_tickets: codes::SingleUseCodes::default(),
                handoff_codes: codes::SingleUseCodes::default(),
                deletion_steps: Arc::default(),
            }),
        }
    }

    /// Replaces the clock (tests: `testing::FixedClock`).
    pub fn with_clock(self, clock: Arc<dyn Clock>) -> Self {
        self.map_inner(|inner| inner.clock = clock)
    }

    /// Registers another area's part of account deletion (ADR 0023). Steps run in the order
    /// they are registered, inside the deletion's transaction. Called once at startup in
    /// `services/api/src/state.rs`; every clone of the service, also one made earlier, runs
    /// the step. A step must not hold this service (or a service holding it): the reference
    /// cycle would keep the state alive (`services/api/tests/state_drop.rs`).
    pub fn with_deletion_step(self, step: Arc<dyn AccountDeletionStep>) -> Self {
        self.inner
            .deletion_steps
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .push(step);
        self
    }

    /// The registered deletion steps, copied so no lock is held across an `await`.
    pub(crate) fn deletion_steps(&self) -> Vec<Arc<dyn AccountDeletionStep>> {
        self.inner
            .deletion_steps
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Changes the configuration of a service under construction. A service already cloned
    /// gets a new `Inner` that shares the limiter, codes and deletion steps.
    fn map_inner(self, change: impl FnOnce(&mut Inner)) -> Self {
        let mut inner = Arc::try_unwrap(self.inner).unwrap_or_else(|shared| Inner {
            db: shared.db.clone(),
            config: shared.config.clone(),
            mailer: shared.mailer.clone(),
            events: shared.events.clone(),
            clock: shared.clock.clone(),
            limits: shared.limits.clone(),
            ws_tickets: shared.ws_tickets.clone(),
            handoff_codes: shared.handoff_codes.clone(),
            deletion_steps: shared.deletion_steps.clone(),
        });
        change(&mut inner);
        Self {
            inner: Arc::new(inner),
        }
    }

    /// Identity's rate limits; the hourly job calls `retain_recent` on them.
    pub fn limits(&self) -> &RateLimiter {
        &self.inner.limits
    }

    pub(crate) fn now(&self) -> OffsetDateTime {
        self.inner.clock.now()
    }

    /// Sends after the transaction committed. A failure never changes the answer (NFR-37): it
    /// is logged with the template and the recipient's domain only, and the user can ask again.
    pub(crate) async fn send_mail(&self, mail: Mail) {
        let template = mail.template;
        let domain = recipient_domain(&mail.to).to_owned();
        if self.inner.mailer.send(mail).await.is_err() {
            tracing::warn!(template, %domain, "mail not sent");
        }
    }

    /// Block, privacy and suspension rules for other areas (spec §11.2).
    pub fn policy(&self) -> crate::AccessPolicy {
        crate::AccessPolicy::new(self.inner.db.clone(), self.inner.clock.clone())
    }

    /// The configuration the service was built with.
    pub fn config(&self) -> &IdentityConfig {
        &self.inner.config
    }
}
