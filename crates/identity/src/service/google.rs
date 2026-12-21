//! Google sign-in, link and unlink (identity auth spec D8, §8.3, §27; auth-google). Every new
//! link, by hand or by an auto-link, sends the notice mail E-05 after commit (ADR 0027).

use std::{collections::HashSet, net::IpAddr};

use kernel::{Actor, AppError};
use sqlx::PgConnection;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use super::{
    IdentityService, IssuedTokens,
    sessions::{SessionClient, SessionProof},
};
use crate::{
    GoogleIdentity,
    domain::{google_username_base, parse_email, parse_username, username_candidate},
    mail::google_linked_mail,
    rate_limit::{Rule, ip_limit_key},
    store::{oauth, suspensions, tombstones, unique_violation, users},
    tombstone::{TombstoneHasher, held_since},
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

/// How a Google sign-in found its account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Found {
    /// Already linked to this Google account.
    Linked,
    /// Linked now, at this time: the verified account with the Google e-mail (auto-link, D8).
    AutoLinked(OffsetDateTime),
    /// A new account made with Google: not a link to an existing account.
    Created,
}

const LINKED_TO_ANOTHER: &str = "this account is linked to another Google account";
const LINKED_ELSEWHERE: &str = "this Google account is linked to another Solaris account";
const ALREADY_LINKED: &str = "disconnect the linked Google account first";
const NO_PASSWORD: &str = "set a password first, so you can still log in";
const NOT_CONFIRMED: &str = "couldn't confirm with Google";
const NOT_VOUCHED: &str =
    "an account with this e-mail exists; log in with your e-mail and connect Google in Account";

/// A Google confirmation of a deletion must be this recent (spec §6.1, "a fresh ID token").
pub(crate) const FRESH_CONFIRMATION: Duration = Duration::minutes(10);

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
    /// An auto-link sends the notice E-05 once it is committed (ADR 0027); a new account does not.
    pub async fn google_sign_in(&self, input: GoogleSignInInput) -> Result<GoogleSignIn, AppError> {
        self.google_sign_in_from(SessionClient::Web, input).await
    }

    /// [`Self::google_sign_in`], recording the session as made for `client`, as
    /// [`Self::login_from`] does: an app session may issue web hand-off codes (SEC-ID-05).
    pub async fn google_sign_in_from(
        &self,
        client: SessionClient,
        input: GoogleSignInInput,
    ) -> Result<GoogleSignIn, AppError> {
        self.inner
            .limits
            .check(Rule::GooglePerIp, &ip_limit_key(input.ip))?;
        let google = self.verify_google(&input.id_token).await?;
        // A concurrent first sign-in of the same Google account can win an insert; the second
        // try then finds its link.
        let (user, found) = match self.google_account(&google).await? {
            Some(found) => found,
            None => self
                .google_account(&google)
                .await?
                .ok_or_else(|| AppError::internal("Google sign-in lost a race twice"))?,
        };
        if let Found::AutoLinked(linked_at) = found {
            self.send_google_linked(&user.email, &user.username, &google.email, linked_at)
                .await;
        }
        let tokens = self
            .start_session(
                &user,
                input.user_agent.as_deref(),
                client,
                SessionProof::GoogleLink(google.subject),
            )
            .await?;
        Ok(GoogleSignIn {
            tokens,
            created: found == Found::Created,
        })
    }

    /// The account `google` signs in as, linking or creating it. `None`: a concurrent request
    /// won a unique constraint; try again.
    async fn google_account(
        &self,
        google: &GoogleIdentity,
    ) -> Result<Option<(users::UserRow, Found)>, AppError> {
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
            return Ok(Some((user, Found::Linked)));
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
            // Auto-link (D8): only a verified account, and only when Google vouches that this
            // Google account owns the address now (§27). Checked first: a refusal says nothing
            // about the account (not even a suspension).
            if !google.email_authoritative {
                return Err(AppError::Conflict(NOT_VOUCHED.to_owned()));
            }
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
            tracing::info!(user = %user.id, "Google account linked at sign-in");
            return Ok(Some((user, Found::AutoLinked(now))));
        }

        // An account with this address was deleted in the last 30 days (SR-29, ADR 0036):
        // refused as for an address that has an account Google cannot vouch for.
        let hasher = self.tombstone_hasher();
        let since = held_since(now);
        if tombstones::email_held(&mut tx, &hasher.email(&email.key()), since).await? {
            return Err(AppError::Conflict(NOT_VOUCHED.to_owned()));
        }
        // A new account. An unverified one with this e-mail holds no data: it is replaced, and
        // its username counts as free (as for a new registration, spec §6). A name an account
        // deleted in the last 30 days had is not free.
        let pending = existing.map(|user| user.id);
        let local_part = email.as_str().split('@').next().unwrap_or_default();
        let held = Held {
            hasher: &hasher,
            since,
        };
        let username =
            free_username(&mut tx, &google_username_base(local_part), pending, &held).await?;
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
        Ok(Some((user, Found::Created)))
    }
}

impl IdentityService {
    /// Links the Google account of `id_token` to the caller (`POST /api/auth/google/link`). No
    /// password: the session is enough, and a new link sends the notice E-05 to the account's
    /// address after commit, so an owner who did not do it can disconnect Google and change the
    /// password (ADR 0027, SEC-ID-21). The same Google account again is `Ok` and sends nothing;
    /// one linked to someone else, or a second Google account, is `Conflict` (an account
    /// without a password was made with Google and has its Google account). A bad token is
    /// `Validation`. `NotFound` when Google sign-in is not configured.
    pub async fn link_google(&self, actor: &Actor, id_token: &str) -> Result<(), AppError> {
        self.inner
            .limits
            .check(Rule::GoogleLinkPerUser, &actor.id.to_string())?;
        let google = self.google_confirmation(id_token).await?;
        let mut tx = self.inner.db.begin().await?;
        // User row first, the order of every writer.
        if !users::lock(&mut tx, actor.id.0).await? {
            return Err(AppError::Unauthorized);
        }
        let user = users::find_by_id(&mut tx, actor.id.0)
            .await?
            .ok_or(AppError::Unauthorized)?;
        match oauth::user_of(&mut tx, &google.subject).await? {
            Some(owner) if owner == actor.id.0 => {
                oauth::update_email(&mut tx, &google.subject, &google.email).await?;
                tx.commit().await?;
                return Ok(());
            }
            Some(_) => return Err(AppError::Conflict(LINKED_ELSEWHERE.to_owned())),
            None => {}
        }
        if oauth::subject_of(&mut tx, actor.id.0).await?.is_some() {
            return Err(AppError::Conflict(ALREADY_LINKED.to_owned()));
        }
        let now = self.now();
        if let Err(error) =
            oauth::insert(&mut tx, &google.subject, actor.id.0, &google.email, now).await
        {
            // A concurrent link or first sign-in of this Google account won.
            return Err(match unique_violation(&error) {
                Some(_) => AppError::Conflict(LINKED_ELSEWHERE.to_owned()),
                None => error.into(),
            });
        }
        tx.commit().await?;
        tracing::info!(user = %actor.id, "Google account linked");
        self.send_google_linked(&user.email, &user.username, &google.email, now)
            .await;
        Ok(())
    }

    /// E-05 after a committed link (ADR 0027). A failure is logged by `send_mail` with the
    /// template and the recipient's domain only, and never undoes the link.
    async fn send_google_linked(
        &self,
        to: &str,
        username: &str,
        google_email: &str,
        linked_at: OffsetDateTime,
    ) {
        let base = &self.inner.config.public_base_url;
        self.send_mail(google_linked_mail(
            to,
            username,
            google_email,
            linked_at,
            &base.link("/settings/account"),
            &base.link("/forgot-password"),
        ))
        .await;
    }

    /// Removes the caller's Google link (`DELETE /api/auth/google/link`); `Ok` when none is
    /// linked. An account without a password is `Conflict`: it could no longer log in.
    pub async fn unlink_google(&self, actor: &Actor) -> Result<(), AppError> {
        self.inner
            .limits
            .check(Rule::GoogleLinkPerUser, &actor.id.to_string())?;
        let mut tx = self.inner.db.begin().await?;
        // The row lock serialises this with a sign-in's new session (`SessionProof::GoogleLink`)
        // and with a password reset or change.
        if !users::lock(&mut tx, actor.id.0).await? {
            return Err(AppError::Unauthorized);
        }
        let user = users::find_by_id(&mut tx, actor.id.0)
            .await?
            .ok_or(AppError::Unauthorized)?;
        if user.password_hash.is_none() {
            return Err(AppError::Conflict(NO_PASSWORD.to_owned()));
        }
        if oauth::delete_for_user(&mut tx, actor.id.0).await? {
            tx.commit().await?;
            tracing::info!(user = %actor.id, "Google account unlinked");
        }
        Ok(())
    }

    /// A Google ID token given as a confirmation by a logged-in user (link, deletion): an
    /// invalid one is `Validation`, Google not configured `NotFound`, keys unavailable `Internal`.
    pub(crate) async fn google_confirmation(
        &self,
        id_token: &str,
    ) -> Result<GoogleIdentity, AppError> {
        match self.verify_google(id_token).await {
            Err(AppError::Unauthorized) => Err(AppError::Validation(NOT_CONFIRMED.to_owned())),
            other => other,
        }
    }

    /// Confirms deleting `user`, an account without a password, with a Google ID token of its
    /// own linked Google account issued at most [`FRESH_CONFIRMATION`] ago (spec §6.1).
    pub(crate) async fn confirm_with_google(
        &self,
        user: Uuid,
        id_token: Option<&str>,
    ) -> Result<(), AppError> {
        let refused = || AppError::Validation(NOT_CONFIRMED.to_owned());
        let id_token = id_token.ok_or_else(refused)?;
        let google = match self.google_confirmation(id_token).await {
            Err(AppError::NotFound) => {
                return Err(AppError::Validation(
                    "Google is not available; set a password first".to_owned(),
                ));
            }
            other => other?,
        };
        let linked = {
            let mut conn = self.inner.db.acquire().await?;
            oauth::subject_of(&mut conn, user).await?
        };
        if linked.as_deref() != Some(google.subject.as_str())
            || self.now() - google.issued_at > FRESH_CONFIRMATION
        {
            return Err(refused());
        }
        Ok(())
    }
}

/// The deletion cooling-off's names (SR-29): a name of an account deleted after `since` is not
/// free.
struct Held<'a> {
    hasher: &'a TombstoneHasher,
    since: OffsetDateTime,
}

/// The first free, allowed name: `base`, `base2`, `base3`, … ([`NUMBERED_NAMES`] tries), then
/// `base` with a random number (10 tries). `except`'s own name counts as free; a `held` one does
/// not. Each group is looked up in two queries (accounts, tombstones), so at most four run inside
/// the sign-up's transaction (review of #151).
async fn free_username(
    conn: &mut PgConnection,
    base: &str,
    except: Option<Uuid>,
    held: &Held<'_>,
) -> Result<String, AppError> {
    let random = || {
        // The random part of a UUIDv7.
        let bytes = Uuid::now_v7().into_bytes();
        1000 + u32::from_be_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) % 9_000_000
    };
    let numbered: Vec<u32> = (1..=NUMBERED_NAMES).collect();
    if let Some(name) = first_free(conn, base, &numbered, except, held).await? {
        return Ok(name);
    }
    let random: Vec<u32> = std::iter::repeat_with(random).take(10).collect();
    first_free(conn, base, &random, except, held)
        .await?
        .ok_or_else(|| AppError::internal("no free username for a Google sign-up"))
}

/// The first of `base`'s candidates `numbers` (in order) that is an allowed name and free, in
/// one query.
async fn first_free(
    conn: &mut PgConnection,
    base: &str,
    numbers: &[u32],
    except: Option<Uuid>,
    held: &Held<'_>,
) -> Result<Option<String>, AppError> {
    let candidates: Vec<String> = numbers
        .iter()
        .map(|&n| username_candidate(base, n))
        .filter(|candidate| parse_username(candidate).is_ok())
        .collect();
    if candidates.is_empty() {
        return Ok(None);
    }
    let taken: HashSet<String> = users::usernames_taken(conn, &candidates, except)
        .await?
        .into_iter()
        .collect();
    let hashes: Vec<[u8; 32]> = candidates
        .iter()
        .map(|candidate| held.hasher.username(candidate))
        .collect();
    let deleted: HashSet<Vec<u8>> = tombstones::usernames_held(conn, &hashes, held.since)
        .await?
        .into_iter()
        .collect();
    Ok(candidates
        .into_iter()
        .zip(hashes)
        .find(|(candidate, hash)| !taken.contains(candidate) && !deleted.contains(hash.as_slice()))
        .map(|(candidate, _)| candidate))
}
