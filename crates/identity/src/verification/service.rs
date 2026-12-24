//! Use cases of verified accounts (T-03): applying, the admin's decision, revoking, and the
//! question other areas ask ("is this user verified?").

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use kernel::{Actor, AppError, DomainEvent, EventBus, Role, UserId, VerificationDecision};
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

use super::domain::{self, AccountType, ApplicationForm, VerificationStatus};
use super::store::{self, Row};
use crate::{
    ProfileCards,
    rate_limit::{KeyedLimit, Quota},
};

/// Pending applications per page of the admin list.
pub const PENDING_PAGE_SIZE: u32 = 50;

/// Applications one user may send per day, counting refused ones (`409`) but not invalid forms.
/// Provisional (SEC-VER-03, FR-02.9).
const APPLY_PER_DAY: u32 = 3;

/// Id of one verification application.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, ToSchema,
)]
#[serde(transparent)]
pub struct ApplicationId(pub Uuid);

/// A verification application with its current status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct Application {
    pub id: ApplicationId,
    #[schema(value_type = uuid::Uuid)]
    pub user: UserId,
    pub account_type: AccountType,
    pub description: String,
    pub link: String,
    pub status: VerificationStatus,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    /// When an admin approved or rejected it.
    #[serde(with = "time::serde::rfc3339::option")]
    pub decided_at: Option<OffsetDateTime>,
    /// The admin who approved or rejected it. Shown to admins only: `my_status` leaves it out,
    /// so an applicant does not learn which admin decided.
    #[schema(value_type = Option<uuid::Uuid>)]
    pub decided_by: Option<UserId>,
    /// The deciding admin's username at decision time. It stays when that admin's account is
    /// deleted (`decided_by` becomes `None`), so the screen can show "<name> (deleted)".
    /// Admins only, like `decided_by`.
    pub decided_by_name: Option<String>,
    /// The admin's optional note on a rejection, shown to the applicant (FR-03.2, V7).
    pub rejection_reason: Option<String>,
    /// The applicant's current username (W-ADMIN-08 lists applications by applicant).
    pub username: String,
    /// When the applicant's account was created ("Joined" on W-ADMIN-08).
    #[serde(with = "time::serde::rfc3339")]
    pub registered_at: OffsetDateTime,
    /// When an Admin removed the blue tick; `null` unless `status` is `revoked`.
    #[serde(with = "time::serde::rfc3339::option")]
    pub revoked_at: Option<OffsetDateTime>,
    /// The Admin's reason for removing the tick, shown to the applicant (W-ADMIN-07); `null`
    /// unless revoked, and for ticks revoked before reasons were kept.
    pub revocation_reason: Option<String>,
    /// The applicant's display name; `null` when they have none or their profile is hidden from
    /// this Admin (show `@username`). Admin answers only (BG-STAFF-02).
    pub display_name: Option<String>,
    /// The applicant's photo version (`GET /api/profiles/{username}/photo?v=…`); `null`: no
    /// photo, or hidden from this Admin.
    pub photo_version: Option<String>,
}

impl TryFrom<Row> for Application {
    type Error = AppError;

    fn try_from(row: Row) -> Result<Self, AppError> {
        let corrupt = || AppError::Internal("unknown value in verification_requests".into());
        Ok(Self {
            id: ApplicationId(row.id),
            user: row.user_id,
            account_type: AccountType::from_db(&row.account_type).ok_or_else(corrupt)?,
            description: row.description,
            link: row.link,
            status: VerificationStatus::from_db(&row.status, row.revoked).ok_or_else(corrupt)?,
            created_at: row.created_at,
            decided_at: row.decided_at,
            decided_by: row.decided_by,
            decided_by_name: row.decided_by_name,
            rejection_reason: row.rejection_reason,
            username: row.username,
            registered_at: row.registered_at,
            revoked_at: row.revoked_at,
            revocation_reason: row.revocation_reason,
            display_name: None,
            photo_version: None,
        })
    }
}

/// Checks the link of an application against rules identity does not own (SEC-VER-02): the
/// blocked domains of `moderation`, a layer above. `moderation` implements it and
/// `services/api` sets it with [`VerificationService::with_link_check`].
pub trait LinkCheck: Send + Sync {
    /// `Err(AppError::Validation(..))` refuses the link.
    fn check_link(&self, url: &str) -> Result<(), AppError>;
}

/// A refusal of the [`LinkCheck`] in this route's words, which start with the field (#458). The
/// form already requires https, so a blocked site is the only refusal left; other errors pass.
fn link_refusal(error: AppError) -> AppError {
    match error {
        AppError::Validation(_) => {
            AppError::Validation("Link goes to a site that is blocked on Solaris.".into())
        }
        other => other,
    }
}

/// Verified accounts. Other crates reach verification data only through this type.
#[derive(Clone)]
pub struct VerificationService {
    db: PgPool,
    apply_limit: KeyedLimit,
    /// `None` in tests that build the service alone: identity's own link rule still applies.
    link_check: Option<Arc<dyn LinkCheck>>,
    /// Where `VerificationDecided` goes; `services/api` passes the shared bus
    /// ([`Self::with_events`]). Alone, the service publishes to a bus nobody listens to.
    events: EventBus,
    /// Applicants' display names and photos for the Admin (BG-STAFF-02); `None` in tests that
    /// build the service alone: the fields stay `null`.
    profile_cards: Option<Arc<dyn ProfileCards>>,
}

impl VerificationService {
    pub fn new(db: PgPool) -> Self {
        Self {
            db,
            apply_limit: KeyedLimit::new(
                "verification_apply_per_user",
                Quota::per_day(APPLY_PER_DAY),
            ),
            link_check: None,
            events: EventBus::default(),
            profile_cards: None,
        }
    }

    /// Also refuses links that `check` refuses (moderation's blocked domains).
    pub fn with_link_check(mut self, check: Arc<dyn LinkCheck>) -> Self {
        self.link_check = Some(check);
        self
    }

    /// Fills the applicant's display name and photo in the Admin's answers with `cards`
    /// (profile's lookup, bound in `services/api/src/state.rs`; BG-STAFF-02).
    pub fn with_profile_cards(mut self, cards: Arc<dyn ProfileCards>) -> Self {
        self.profile_cards = Some(cards);
        self
    }

    /// Publishes every decision to `events` after it is stored (notification tells the
    /// applicant, FR-12.1).
    pub fn with_events(mut self, events: EventBus) -> Self {
        self.events = events;
        self
    }

    /// Forgets idle rate-limit keys; called by the hourly job.
    pub fn retain_recent(&self) {
        self.apply_limit.retain_recent();
    }

    /// Sends a verification application (FR-03.1, UC-03.1). `409` when the actor is already
    /// verified or has a pending application (V2); `422` for an invalid field (V8) or a link the
    /// [`LinkCheck`] refuses; `429` after
    /// three applications in a day.
    pub async fn apply(
        &self,
        actor: &Actor,
        form: ApplicationForm,
    ) -> Result<Application, AppError> {
        let form = domain::validate(&form)?;
        if let Some(check) = &self.link_check {
            check.check_link(&form.link).map_err(link_refusal)?;
        }
        // After validation, so a typo does not use up the day's applications.
        self.apply_limit.check(&actor.id.0.to_string())?;
        if self.is_verified(&[actor.id]).await?.contains(&actor.id) {
            return Err(AppError::Conflict("the account is already verified".into()));
        }
        match store::insert(&self.db, actor.id, &form).await {
            Ok(row) => row.try_into(),
            Err(e) if is_unique_violation(&e) => Err(AppError::Conflict(
                "an application is already pending".into(),
            )),
            Err(e) => Err(e.into()),
        }
    }

    /// The actor's latest application, `None` if they never applied (FR-03.2). Without
    /// `decided_by`: which admin decided is for admins only.
    pub async fn my_status(&self, actor: &Actor) -> Result<Option<Application>, AppError> {
        let Some(row) = store::latest_of(&self.db, actor.id).await? else {
            return Ok(None);
        };
        let mut app = Application::try_from(row)?;
        app.decided_by = None;
        app.decided_by_name = None;
        Ok(Some(app))
    }

    /// Page `page` (from 0) of the pending applications, oldest first (FR-04.6). Admins only.
    pub async fn pending(&self, actor: &Actor, page: u32) -> Result<Vec<Application>, AppError> {
        actor.require(Role::Admin)?;
        let limit = i64::from(PENDING_PAGE_SIZE);
        let apps = store::pending(&self.db, i64::from(page) * limit, limit)
            .await?
            .into_iter()
            .map(Application::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        self.with_cards(actor, apps).await
    }

    /// One application, whatever its status. Admins only; `404` for an unknown id.
    pub async fn application(
        &self,
        actor: &Actor,
        id: ApplicationId,
    ) -> Result<Application, AppError> {
        actor.require(Role::Admin)?;
        let app = store::get(&self.db, id.0)
            .await?
            .ok_or(AppError::NotFound)?
            .try_into()?;
        self.with_card(actor, app).await
    }

    /// Approves a pending application: the applicant becomes verified (FR-03.3).
    pub async fn approve(&self, actor: &Actor, id: ApplicationId) -> Result<Application, AppError> {
        let app = self.decide(actor, id, "approved", None).await?;
        self.announce(&app, VerificationDecision::Approved, None);
        Ok(self.decided_with_card(actor, app).await)
    }

    /// Rejects a pending application: the applicant stays unverified and may apply again
    /// (FR-03.3, V3). `reason` is an optional note the applicant sees (V7); `422` when it is
    /// longer than 500 characters.
    pub async fn reject(
        &self,
        actor: &Actor,
        id: ApplicationId,
        reason: Option<&str>,
    ) -> Result<Application, AppError> {
        let reason = domain::validate_reason(reason)?;
        let app = self
            .decide(actor, id, "rejected", reason.as_deref())
            .await?;
        self.announce(&app, VerificationDecision::Rejected, reason);
        Ok(self.decided_with_card(actor, app).await)
    }

    /// Removes `user`'s blue tick (FR-03.5, UC-03.2) with `reason`, which the user sees: trimmed,
    /// 1–500 characters, required (product owner, 2026-12-06). Admins only; `422` for a missing
    /// or invalid reason and `404` when `user` is not verified, both changing nothing. The user
    /// may apply again (V4).
    pub async fn revoke(&self, actor: &Actor, user: UserId, reason: &str) -> Result<(), AppError> {
        actor.require(Role::Admin)?;
        let Some(reason) = domain::validate_reason(Some(reason))? else {
            return Err(AppError::Validation("reason is required".into()));
        };
        let application = store::revoke(&self.db, user, actor.id, &reason)
            .await?
            .ok_or(AppError::NotFound)?;
        self.events.publish(DomainEvent::VerificationDecided {
            user,
            application,
            decision: VerificationDecision::Revoked,
            reason: Some(reason),
        });
        Ok(())
    }

    /// The account type of `user`'s blue tick and when it was approved; `None` when they are
    /// not verified. For the admin's user page ("Film club · since …", W-ADMIN-03); callers
    /// check the role.
    pub async fn verified_as(
        &self,
        user: UserId,
    ) -> Result<Option<(AccountType, OffsetDateTime)>, AppError> {
        let Some((account_type, since)) = store::verified_as(&self.db, user).await? else {
            return Ok(None);
        };
        let corrupt = || AppError::Internal("unknown value in verification_requests".into());
        Ok(Some((
            AccountType::from_db(&account_type).ok_or_else(corrupt)?,
            since,
        )))
    }

    /// Pending applications in all, all pages together (BG-STAFF-01). Admins only.
    pub async fn pending_count(&self, actor: &Actor) -> Result<u64, AppError> {
        actor.require(Role::Admin)?;
        let count = store::pending_count(&self.db).await?;
        u64::try_from(count).map_err(AppError::internal)
    }

    /// The account type of each verified user among `users` (approved, not revoked); others are
    /// absent (BG-SOC-01). The same rule as [`Self::is_verified`]. Public like the tick.
    /// Unbounded here: callers pass the users of one page at most (twin list, a notification page
    /// of 20), so the `ANY($1)` query stays small (review of #361).
    pub async fn account_types(
        &self,
        users: &[UserId],
    ) -> Result<HashMap<UserId, AccountType>, AppError> {
        if users.is_empty() {
            return Ok(HashMap::new());
        }
        let corrupt = || AppError::Internal("unknown value in verification_requests".into());
        store::verified_types(&self.db, users)
            .await?
            .into_iter()
            .map(|(user, account_type)| {
                Ok((
                    user,
                    AccountType::from_db(&account_type).ok_or_else(corrupt)?,
                ))
            })
            .collect()
    }

    /// Those of `users` who are verified: the blue tick (FR-03.4) and public rooms (FR-03.6).
    /// The tick is public, so no actor is needed. Like [`Self::account_types`], callers pass the
    /// users of one page at most.
    pub async fn is_verified(&self, users: &[UserId]) -> Result<HashSet<UserId>, AppError> {
        if users.is_empty() {
            return Ok(HashSet::new());
        }
        Ok(store::verified_among(&self.db, users)
            .await?
            .into_iter()
            .collect())
    }

    /// [`Self::is_verified`] on the caller's connection, for an area that holds a transaction or
    /// a row lock: asking through the pool there takes a second connection, and on a busy pool
    /// every holder waits for one (`docs/dev-log/2026-11-28-sqlx-test-pool-starvation.md`). Chat
    /// reads the heir of a public room this way (SR-42).
    pub async fn is_verified_on(
        conn: &mut PgConnection,
        users: &[UserId],
    ) -> Result<HashSet<UserId>, AppError> {
        if users.is_empty() {
            return Ok(HashSet::new());
        }
        Ok(store::verified_among(conn, users)
            .await?
            .into_iter()
            .collect())
    }

    /// Fills each application's `display_name` and `photo_version` with one `cards` call as
    /// `actor` (an Admin; BG-STAFF-02). The lookup applies the profile's privacy for that Admin
    /// (no staff bypass): a hidden or empty profile leaves both `None`, as does an unbound lookup.
    async fn with_cards(
        &self,
        actor: &Actor,
        mut apps: Vec<Application>,
    ) -> Result<Vec<Application>, AppError> {
        let Some(lookup) = &self.profile_cards else {
            return Ok(apps);
        };
        if apps.is_empty() {
            return Ok(apps);
        }
        let mut users: Vec<UserId> = apps.iter().map(|app| app.user).collect();
        users.sort_unstable_by_key(|user| user.0);
        users.dedup();
        let cards = lookup.cards(actor, &users).await?;
        for app in &mut apps {
            if let Some(card) = cards.get(&app.user) {
                app.display_name = card.display_name.clone();
                app.photo_version = card.photo_version.clone();
            }
        }
        Ok(apps)
    }

    /// [`Self::with_cards`] for one application.
    async fn with_card(&self, actor: &Actor, app: Application) -> Result<Application, AppError> {
        let mut apps = self.with_cards(actor, vec![app]).await?;
        apps.pop()
            .ok_or_else(|| AppError::Internal("an application went missing".into()))
    }

    /// [`Self::with_card`] for a decision that is already stored and announced: a failed lookup
    /// is logged and the decision answered without the card, since an error would tell the Admin
    /// the decision failed and a retry would get a conflict (review of #361).
    async fn decided_with_card(&self, actor: &Actor, app: Application) -> Application {
        match self.with_card(actor, app.clone()).await {
            Ok(app) => app,
            Err(error) => {
                tracing::warn!(
                    application = %app.id.0,
                    ?error,
                    "applicant card lookup failed; answering the decision without it"
                );
                app
            }
        }
    }

    /// Tells the other areas about a stored approval or rejection.
    fn announce(&self, app: &Application, decision: VerificationDecision, reason: Option<String>) {
        self.events.publish(DomainEvent::VerificationDecided {
            user: app.user,
            application: app.id.0,
            decision,
            reason,
        });
    }

    /// Approve or reject (V5, V9).
    async fn decide(
        &self,
        actor: &Actor,
        id: ApplicationId,
        status: &'static str,
        reason: Option<&str>,
    ) -> Result<Application, AppError> {
        actor.require(Role::Admin)?;
        let current = store::get(&self.db, id.0)
            .await?
            .ok_or(AppError::NotFound)?;
        if current.user_id == actor.id {
            // Nobody gives themselves the blue tick (V5).
            return Err(AppError::Forbidden);
        }
        match store::decide(&self.db, id.0, status, reason, actor.id).await {
            Ok(Some(row)) => row.try_into(),
            // Not pending any more: another admin decided first (UC-04.3 E1). The message names
            // the deciding admin and the time, as the admin screen shows them (W-ADMIN-08).
            Ok(None) => {
                let now = store::get(&self.db, id.0)
                    .await?
                    .ok_or(AppError::NotFound)?;
                let now = Application::try_from(now)?;
                Err(AppError::Conflict(already_decided(&now)))
            }
            // The applicant is verified through another application already.
            Err(e) if is_unique_violation(&e) => Err(AppError::Conflict(
                "the applicant is already verified".into(),
            )),
            Err(e) => Err(e.into()),
        }
    }
}

/// "the application is already approved (decided by <admin username> at <RFC 3339 time>)".
fn already_decided(app: &Application) -> String {
    let status = app.status.as_str();
    match (&app.decided_by_name, app.decided_at) {
        (Some(name), Some(at)) => {
            let at = at
                .format(&time::format_description::well_known::Rfc3339)
                .unwrap_or_default();
            format!("the application is already {status} (decided by {name} at {at})")
        }
        _ => format!("the application is already {status}"),
    }
}

fn is_unique_violation(error: &sqlx::Error) -> bool {
    matches!(error, sqlx::Error::Database(e) if e.is_unique_violation())
}
