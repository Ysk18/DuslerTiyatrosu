use std::sync::Arc;

use kernel::EventBus;
use sqlx::PgPool;

use crate::{
    config::{Clock, IdentityConfig, SystemClock},
    mail::Mailer,
    rate_limit::RateLimiter,
};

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
}

impl IdentityService {
    pub fn new(
        db: PgPool,
        config: IdentityConfig,
        mailer: Arc<dyn Mailer>,
        events: EventBus,
    ) -> Self {
        Self {
            inner: Arc::new(Inner {
                db,
                config,
                mailer,
                events,
                clock: Arc::new(SystemClock),
                limits: RateLimiter::new(),
            }),
        }
    }

    /// Replaces the clock (tests: `testing::FixedClock`).
    pub fn with_clock(self, clock: Arc<dyn Clock>) -> Self {
        let inner = Arc::try_unwrap(self.inner).unwrap_or_else(|shared| Inner {
            db: shared.db.clone(),
            config: shared.config.clone(),
            mailer: shared.mailer.clone(),
            events: shared.events.clone(),
            clock: shared.clock.clone(),
            limits: shared.limits.clone(),
        });
        Self {
            inner: Arc::new(Inner { clock, ..inner }),
        }
    }

    /// Identity's rate limits; the hourly job calls `retain_recent` on them.
    pub fn limits(&self) -> &RateLimiter {
        &self.inner.limits
    }

    /// The configuration the service was built with.
    pub fn config(&self) -> &IdentityConfig {
        &self.inner.config
    }
}
