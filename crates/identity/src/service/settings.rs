//! The logged-in user's own account: me, password change, username change, country (spec §6,
//! §9.2).

use kernel::{Actor, AppError};
use serde::Serialize;
use utoipa::ToSchema;

use super::{IdentityService, resolver::session_access, sessions::Me};
use crate::{
    domain::{Email, check_password, parse_country, parse_email, parse_username},
    mail::password_changed_mail,
    password::{hash_password, verify_password},
    rate_limit::Rule,
    store::{sessions, unique_violation, users},
};

/// A country of "Where to watch" a user can choose (BG-ID-07, W-SETTINGS-01, M-SETTINGS-01).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct Country {
    /// ISO 3166-1 alpha-2.
    #[schema(example = "TR")]
    pub code: String,
    /// The English name.
    #[schema(example = "Turkey")]
    pub name: String,
}

impl IdentityService {
    /// Every country a user can choose for "Where to watch", sorted by name (BG-ID-07).
    pub fn countries(&self) -> Vec<Country> {
        // Contract placeholder (BG-ID-07): the eight countries of today; the logic brings every
        // country TMDB has watch-provider data for.
        let mut countries: Vec<Country> = [
            ("DE", "Germany"),
            ("ES", "Spain"),
            ("FR", "France"),
            ("GB", "United Kingdom"),
            ("IT", "Italy"),
            ("NL", "Netherlands"),
            ("TR", "Turkey"),
            ("US", "United States of America"),
        ]
        .into_iter()
        .map(|(code, name)| Country {
            code: code.to_owned(),
            name: name.to_owned(),
        })
        .collect();
        countries.sort_by(|a, b| a.name.cmp(&b.name));
        countries
    }

    pub(crate) async fn current_user(&self, actor: &Actor) -> Result<users::UserRow, AppError> {
        let mut conn = self.inner.db.acquire().await?;
        users::find_by_id(&mut conn, actor.id.0)
            .await?
            .ok_or(AppError::Unauthorized)
    }

    pub async fn me(&self, actor: &Actor) -> Result<Me, AppError> {
        Ok(Me::from(&self.current_user(actor).await?))
    }

    /// Needs the current password (`Unauthorized` when wrong, or when the account has none:
    /// Google-only accounts set one through the reset flow). Wrong ones count per session with a
    /// ceiling per user (`count_confirmation`, SR-01, ADR 0038); changes with the right one count
    /// per user (`PasswordChangePerUser`), so only who knows the password can use that up. Ends
    /// every other session and sends the "password changed" mail (E-04). `Unauthorized`, nothing
    /// changed, when a reset or another change committed while the password was checked.
    pub async fn change_password(
        &self,
        actor: &Actor,
        current: String,
        new: String,
    ) -> Result<(), AppError> {
        let user = self.current_user(actor).await?;
        let attempt = self.count_confirmation(actor)?;
        if !verify_password(current, user.password_hash.clone()).await? {
            return Err(AppError::Unauthorized);
        }
        attempt.succeeded();
        self.inner
            .limits
            .check(Rule::PasswordChangePerUser, &actor.id.to_string())?;
        let email = stored_email(&user)?;
        check_password(&new, &email, &parse_username(&user.username)?)?;
        let hash = hash_password(new).await?;
        let now = self.now();
        // One transaction: the new password and the end of every other session go together.
        let mut tx = self.inner.db.begin().await?;
        // User first, as reset and account deletion do. A reset or another change that committed
        // since the check above has ended this session or replaced the verified hash: the change
        // then fails instead of undoing it (SR-31, #284).
        if !users::lock(&mut tx, user.id).await? {
            return Err(AppError::Unauthorized);
        }
        session_access(&mut tx, actor.id, actor.session, now).await?;
        let verified = user
            .password_hash
            .as_deref()
            .ok_or(AppError::Unauthorized)?;
        if !users::change_password_hash(&mut tx, user.id, verified, &hash, now).await? {
            return Err(AppError::Unauthorized);
        }
        let revoked = sessions::revoke_all(
            &mut tx,
            user.id,
            "password_change",
            now,
            Some(actor.session.0),
        )
        .await?;
        // The caller proved the password: a browser session a hand-off code made no longer ends
        // with the app session just revoked (ADR 0036).
        sessions::detach(&mut tx, actor.session.0).await?;
        tx.commit().await?;
        if !revoked.is_empty() {
            self.publish_revoked(actor.id, revoked);
        }

        let reset_url = self.inner.config.public_base_url.link("/forgot-password");
        self.send_mail(password_changed_mail(
            &user.email,
            &user.username,
            now,
            &reset_url,
        ))
        .await;
        Ok(())
    }

    /// The old name is free at once and not redirected (spec §6). A verified account keeps its
    /// name: the blue tick was approved for the account under it, so a rename could carry the
    /// tick to someone else's name (`Forbidden`, nothing changes; SR-34, #287). `403 forbidden`
    /// is its own code, apart from a taken name's `409 conflict`, so clients never read the
    /// message to tell them apart (#407). An Admin revokes the tick first if the name must change.
    pub async fn change_username(&self, actor: &Actor, username: &str) -> Result<Me, AppError> {
        self.inner
            .limits
            .check(Rule::UsernameChangePerUser, &actor.id.to_string())?;
        if crate::verification::is_verified(&self.inner.db, actor.id).await? {
            return Err(AppError::Forbidden);
        }
        let username = parse_username(username)?;
        let taken = || AppError::Conflict("that username is taken".to_owned());
        let mut tx = self.inner.db.begin().await?;
        // Another account's, or a deleted account's in the last 30 days (SR-29, ADR 0036).
        if users::username_taken(&mut tx, username.as_str(), Some(actor.id.0)).await?
            || self.username_held(&mut tx, username.as_str()).await?
        {
            return Err(taken());
        }
        if let Err(error) =
            users::set_username(&mut tx, actor.id.0, username.as_str(), self.now()).await
        {
            return Err(match unique_violation(&error) {
                Some(_) => taken(),
                None => error.into(),
            });
        }
        let user = users::find_by_id(&mut tx, actor.id.0)
            .await?
            .ok_or(AppError::Unauthorized)?;
        tx.commit().await?;
        Ok(Me::from(&user))
    }

    /// The country of "Where to watch" (FR-05.10, #75). Only one of the supported countries is
    /// accepted (`Validation` otherwise, nothing changes). Set only here: register and Google
    /// sign-up take no country, so every account starts with `TR`.
    pub async fn change_country(&self, actor: &Actor, country: &str) -> Result<Me, AppError> {
        let country = parse_country(country)?;
        let mut tx = self.inner.db.begin().await?;
        users::set_country(&mut tx, actor.id.0, country.as_str(), self.now()).await?;
        let user = users::find_by_id(&mut tx, actor.id.0)
            .await?
            .ok_or(AppError::Unauthorized)?;
        tx.commit().await?;
        Ok(Me::from(&user))
    }
}

/// The stored e-mail as a domain value (it was validated at registration).
fn stored_email(user: &users::UserRow) -> Result<Email, AppError> {
    parse_email(&user.email)
}
