//! Google sign-in, link and unlink (identity auth spec D8, §8.3; auth-google).

use std::net::IpAddr;

use kernel::AppError;
use sqlx::PgConnection;
use uuid::Uuid;

use super::{IdentityService, IssuedTokens, sessions::SessionProof};
use crate::{
    GoogleIdentity,
    domain::{google_username_base, parse_email, parse_username, username_candidate},
    rate_limit::Rule,
    store::{oauth, suspensions, unique_violation, users},
};

/// How many numbered names (`ece2`, `ece3`, …) a first Google sign-in tries before a random one.
const NUMBERED_NAMES: u32 = 100;

pub struct GoogleSignInInput {
    /// The ID token the client got from Google.
    pub id_token: String,
    pub user_agent: Option<String>,
    pub ip: IpAddr,
}

/// A Google sign-in: the tokens, and whether it created the account (the client then offers to
/// change the generated username, W-AUTH-06 / M-AUTH-06).
#[derive(Debug, Clone)]
pub struct GoogleSignIn {
    pub tokens: IssuedTokens,
    pub created: bool,
}

const LINKED_TO_ANOTHER: &str = "this account is linked to another Google account";

impl IdentityService {
    /// Checks a Google ID token with the service's clock. `NotFound` when Google sign-in is not
    /// configured, `Unauthorized` for an invalid token.
    pub(crate) async fn verify_google(&self, id_token: &str) -> Result<GoogleIdentity, AppError> {
        let verifier = self.inner.google.as_ref().ok_or(AppError::NotFound)?;
        verifier.verify(id_token, self.now()).await
    }

    /// Signs in with a Google ID token (spec §8.3). Order: limit → configured (`NotFound`) →
    /// token (`Unauthorized`) → the account: the linked one; else the verified account with the
    /// Google e-mail, which gets linked; else a new verified account without a password (a
    /// pending account with that e-mail is deleted first) → suspended (`AccountSuspended`,
    /// nothing written) → a session. An account linked to another Google account is `Conflict`.
    pub async fn google_sign_in(&self, input: GoogleSignInInput) -> Result<GoogleSignIn, AppError> {
        self.inner
            .limits
            .check(Rule::GooglePerIp, &input.ip.to_string())?;
        let google = self.verify_google(&input.id_token).await?;
        // A concurrent first sign-in of the same Google account can win an insert; the second
        // try then finds its link.
        let (user, created) = match self.google_account(&google).await? {
            Some(found) => found,
            None => self
                .google_account(&google)
                .await?
                .ok_or_else(|| AppError::internal("Google sign-in lost a race twice"))?,
        };
        let tokens = self
            .start_session(
                &user,
                input.user_agent.as_deref(),
                SessionProof::GoogleLink(google.subject),
            )
            .await?;
        Ok(GoogleSignIn { tokens, created })
    }

    /// The account `google` signs in as, linking or creating it. `None`: a concurrent request
    /// won a unique constraint; try again.
    async fn google_account(
        &self,
        google: &GoogleIdentity,
    ) -> Result<Option<(users::UserRow, bool)>, AppError> {
        let now = self.now();
        let mut tx = self.inner.db.begin().await?;

        if let Some(user) = oauth::user_of(&mut tx, &google.subject).await? {
            if suspensions::is_active(&mut tx, user, now).await? {
                return Err(AppError::AccountSuspended);
            }
            oauth::update_email(&mut tx, &google.subject, &google.email).await?;
            let user = users::find_by_id(&mut tx, user)
                .await?
                .ok_or(AppError::Unauthorized)?;
            tx.commit().await?;
            return Ok(Some((user, false)));
        }

        let email = parse_email(&google.email).map_err(|_| {
            AppError::Validation("this Google account's e-mail cannot be used".to_owned())
        })?;
        // Locks the account with this e-mail, if any (user row first, as every writer).
        let existing = users::find_by_email(&mut tx, email.as_str(), true).await?;
        if let Some(user) = existing
            .as_ref()
            .filter(|user| user.email_verified_at.is_some())
        {
            // Auto-link (D8): only a verified account, whose e-mail Google also proves.
            if suspensions::is_active(&mut tx, user.id, now).await? {
                return Err(AppError::AccountSuspended);
            }
            if let Err(error) =
                oauth::insert(&mut tx, &google.subject, user.id, &google.email, now).await
            {
                return match unique_violation(&error).as_deref() {
                    Some("oauth_identities_pkey") => Ok(None),
                    Some("oauth_identities_user_id_provider_key") => {
                        Err(AppError::Conflict(LINKED_TO_ANOTHER.to_owned()))
                    }
                    _ => Err(error.into()),
                };
            }
            let user = users::find_by_id(&mut tx, user.id)
                .await?
                .ok_or(AppError::Unauthorized)?;
            tx.commit().await?;
            return Ok(Some((user, false)));
        }

        // A new account. An unverified one with this e-mail holds no data: it is replaced, and
        // its username counts as free (as for a new registration, spec §6).
        let pending = existing.map(|user| user.id);
        let local_part = email.as_str().split('@').next().unwrap_or_default();
        let username = free_username(&mut tx, &google_username_base(local_part), pending).await?;
        if let Some(pending) = pending {
            users::delete(&mut tx, pending).await?;
        }
        let id = Uuid::now_v7();
        let created = async {
            users::insert_verified_without_password(&mut tx, id, email.as_str(), &username, now)
                .await?;
            oauth::insert(&mut tx, &google.subject, id, &google.email, now).await
        }
        .await;
        if let Err(error) = created {
            return match unique_violation(&error) {
                // Another request took the e-mail, the name or the Google account meanwhile.
                Some(_) => Ok(None),
                None => Err(error.into()),
            };
        }
        let user = users::find_by_id(&mut tx, id)
            .await?
            .ok_or(AppError::Unauthorized)?;
        tx.commit().await?;
        tracing::info!(user = %id, "account created with Google");
        Ok(Some((user, true)))
    }
}

/// The first free, allowed name: `base`, `base2`, `base3`, … ([`NUMBERED_NAMES`] tries), then
/// `base` with a random number. `except`'s own name counts as free.
async fn free_username(
    conn: &mut PgConnection,
    base: &str,
    except: Option<Uuid>,
) -> Result<String, AppError> {
    let random = || {
        // The random part of a UUIDv7.
        let bytes = Uuid::now_v7().into_bytes();
        1000 + u32::from_be_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) % 9_000_000
    };
    let tries = (1..=NUMBERED_NAMES).chain(std::iter::repeat_with(random).take(10));
    for n in tries {
        let candidate = username_candidate(base, n);
        if parse_username(&candidate).is_ok()
            && !users::username_taken(conn, &candidate, except).await?
        {
            return Ok(candidate);
        }
    }
    Err(AppError::internal("no free username for a Google sign-up"))
}
