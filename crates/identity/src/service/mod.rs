use std::sync::Arc;

use kernel::EventBus;
use sqlx::PgPool;
use time::OffsetDateTime;

use crate::{
    config::{Clock, IdentityConfig, SystemClock},
    mail::{Mail, Mailer, recipient_domain},
    rate_limit::RateLimiter,
};

pub(crate) mod accounts;
mod codes;
mod delete;
mod lookup;
mod recovery;
pub(crate) mod resolver;
pub(crate) mod sessions;
mod settings;
mod ws;

pub use accounts::RegisterInput;
pub use delete::DeleteAccountInput;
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
            ws_tickets: shared.ws_tickets.clone(),
            handoff_codes: shared.handoff_codes.clone(),
        });
        Self {
            inner: Arc::new(Inner { clock, ..inner }),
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
