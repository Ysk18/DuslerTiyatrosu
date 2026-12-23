//! Google sign-in, link and unlink (identity auth spec D8, §8.3, §27; auth-google). Every new
//! link, by hand or by an auto-link, sends the notice mail E-05 after commit (ADR 0027).

use std::{collections::HashSet, net::IpAddr};

use kernel::{Actor, AppError};
use sqlx::PgConnection;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use super::{
    IdentityService, IssuedTokens,
    resolver::session_access,
    sessions::{SessionClient, SessionProof},
};
use crate::{
    GoogleIdentity,
    domain::{GOOGLE_USERNAME_NUMBERS, google_username, parse_email, parse_username},
    mail::google_linked_mail,
    rate_limit::{Rule, ip_limit_key},
    store::{oauth, sessions, suspensions, tombstones, unique_violation, users},
    tombstone::{TombstoneHasher, held_since},
};

/// How many random names (`cinema_` and eight digits) a first Google sign-in looks up at once.
const USERNAME_CANDIDATES: usize = 10;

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
/// One answer for every unvouched address, with or without an account (SEC-ID-23, SR-33).
const NOT_VOUCHED: &str = "Google can't confirm this e-mail; log in or sign up with your e-mail, \
     then connect Google in Account";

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
    /// token (`Unauthorized`) → the account: the linked one; else, only when Google vouches for
    /// the address (`Conflict` otherwise, SR-33), the verified account with the Google e-mail,
    /// which gets linked, or a new verified account without a password (a pending account with
    /// that e-mail is deleted first) → suspended (`AccountSuspended`, nothing written) → a
    /// session. An account linked to another Google account is `Conflict`.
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

        // Auto-link (D8) and a new account both rest on the address: only when Google vouches
        // that this Google account owns it now (§27). Otherwise a former holder of the address
        // could open the owner's account, or make one the owner would later reset and share
        // (SR-33). Checked first and the same for every address, so a refusal says nothing about
        // an account (not even a pending registration, which is kept).
        if !google.email_authoritative {
            return Err(AppError::Conflict(NOT_VOUCHED.to_owned()));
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
            // Auto-link (D8): only a verified account (Google vouched for the address above).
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
        // its username counts as free (as for a new registration, spec §6). The new name tells
        // nothing about the e-mail (SR-28), and a name an account deleted in the last 30 days had
        // is not free (SR-29).
        let pending = existing.map(|user| user.id);
        let held = Held {
            hasher: &hasher,
            since,
        };
        let username = free_username(&mut tx, pending, &held).await?;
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
    /// address after commit, so an owner who did not do it can disconnect Google, which ends
    /// every other session, or reset the password, which removes the link (ADR 0027, 0038,
    /// SEC-ID-21). The same Google account again is `Ok` and sends nothing; one linked to
    /// someone else, or a second Google account, is `Conflict` (an account without a password
    /// was made with Google and has its Google account). A bad token is `Validation`. `NotFound`
    /// when Google sign-in is not configured. Every attempt counts per session; only a new link
    /// counts per user (SR-01). A session that ended since the request was resolved is
    /// `Unauthorized`, checked under the user row lock, so a Disconnect cannot be outrun.
    pub async fn link_google(&self, actor: &Actor, id_token: &str) -> Result<(), AppError> {
        self.inner
            .limits
            .check(Rule::GoogleLinkPerSession, &actor.session.0.to_string())?;
        let google = self.google_confirmation(id_token).await?;
        let now = self.now();
        let mut tx = self.inner.db.begin().await?;
        // User row first, the order of every writer; then this session again: an unlink or a
        // reset that committed meanwhile has ended it.
        if !users::lock(&mut tx, actor.id.0).await? {
            return Err(AppError::Unauthorized);
        }
        session_access(&mut tx, actor.id, actor.session, now).await?;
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
        // Only a new link counts here (each sends E-05), so repeats and refusals never use up
        // the account's links.
        let user_key = actor.id.0.to_string();
        let limits = &self.inner.limits;
        limits.check(Rule::GoogleNewLinkPerUser, &user_key)?;
        if let Err(error) =
            oauth::insert(&mut tx, &google.subject, actor.id.0, &google.email, now).await
        {
            limits.refund(Rule::GoogleNewLinkPerUser, &user_key);
            // A concurrent link or first sign-in of this Google account won.
            return Err(match unique_violation(&error) {
                Some(_) => AppError::Conflict(LINKED_ELSEWHERE.to_owned()),
                None => error.into(),
            });
        }
        if let Err(error) = tx.commit().await {
            limits.refund(Rule::GoogleNewLinkPerUser, &user_key);
            return Err(error.into());
        }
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

    /// Removes the caller's Google link (`DELETE /api/auth/google/link`) and, in the same
    /// transaction, ends every other session of the user: a link the owner did not make came
    /// from a session that is not theirs (SR-01, ADR 0038). The caller's session stays, with the
    /// app session it came from if a hand-off code made it (ADR 0036). `SessionsRevoked` after
    /// commit. `Ok` when none is linked, and then nothing ends. An account without a password is
    /// `Conflict`: it could no longer log in. No rate limit of its own (it removes one row; the
    /// budget per address of ADR 0028 still applies), so nothing a link attempt counts can hold
    /// it at `429`. A session that ended since the request was resolved is `Unauthorized`.
    pub async fn unlink_google(&self, actor: &Actor) -> Result<(), AppError> {
        let now = self.now();
        let mut tx = self.inner.db.begin().await?;
        // The row lock serialises this with a sign-in's new session (`SessionProof::GoogleLink`),
        // a link, and a password reset or change. Then the caller's session again.
        if !users::lock(&mut tx, actor.id.0).await? {
            return Err(AppError::Unauthorized);
        }
        session_access(&mut tx, actor.id, actor.session, now).await?;
        let user = users::find_by_id(&mut tx, actor.id.0)
            .await?
            .ok_or(AppError::Unauthorized)?;
        if user.password_hash.is_none() {
            return Err(AppError::Conflict(NO_PASSWORD.to_owned()));
        }
        if !oauth::delete_for_user(&mut tx, actor.id.0).await? {
            return Ok(());
        }
        let revoked =
            sessions::revoke_others(&mut tx, actor.id.0, "google_unlink", now, actor.session.0)
                .await?;
        tx.commit().await?;
        tracing::info!(user = %actor.id, "Google account unlinked");
        if !revoked.is_empty() {
            self.publish_revoked(actor.id, revoked);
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

/// A free name of [`USERNAME_CANDIDATES`] random ones ([`google_username`]), looked up in two
/// queries (accounts, tombstones) inside the sign-up's transaction (review of #151). `except`'s
/// own name counts as free; a `held` one does not. All of them taken (about one in 10^7 even with
/// a million users) is `Internal`; the client can retry.
async fn free_username(
    conn: &mut PgConnection,
    except: Option<Uuid>,
    held: &Held<'_>,
) -> Result<String, AppError> {
    let numbers: Vec<u32> = std::iter::repeat_with(|| rand::random_range(GOOGLE_USERNAME_NUMBERS))
        .take(USERNAME_CANDIDATES)
        .collect();
    first_free(conn, &numbers, except, held)
        .await?
        .ok_or_else(|| AppError::internal("no free username for a Google sign-up"))
}

/// The first of the names for `numbers` (in order) that is an allowed name and free, in one
/// query.
async fn first_free(
    conn: &mut PgConnection,
    numbers: &[u32],
    except: Option<Uuid>,
    held: &Held<'_>,
) -> Result<Option<String>, AppError> {
    let candidates: Vec<String> = numbers
        .iter()
        .map(|&number| google_username(number))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::SecretBytes;

    fn hasher() -> TombstoneHasher {
        TombstoneHasher::new(&SecretBytes::new(vec![7; 32]).unwrap())
    }

    async fn take(db: &sqlx::PgPool, username: &str) -> Uuid {
        let id = Uuid::now_v7();
        let mut conn = db.acquire().await.unwrap();
        let email = format!("{username}@solaris.test");
        users::insert_verified_without_password(
            &mut conn,
            id,
            &email,
            username,
            OffsetDateTime::now_utc(),
        )
        .await
        .unwrap();
        id
    }

    #[sqlx::test(migrations = "../../db/migrations")]
    async fn a_taken_generated_name_is_skipped(db: sqlx::PgPool) {
        // SR-28: a collision takes the next candidate of the same lookup.
        let hasher = hasher();
        let held = Held {
            hasher: &hasher,
            since: held_since(OffsetDateTime::now_utc()),
        };
        let owner = take(&db, "cinema_10000000").await;
        take(&db, "cinema_10000001").await;
        let mut conn = db.acquire().await.unwrap();
        let free = first_free(
            &mut conn,
            &[10_000_000, 10_000_001, 10_000_002],
            None,
            &held,
        )
        .await
        .unwrap();
        assert_eq!(free.as_deref(), Some("cinema_10000002"));
        let none = first_free(&mut conn, &[10_000_000, 10_000_001], None, &held)
            .await
            .unwrap();
        assert_eq!(none, None);
        // A pending account's own name counts as free for the sign-up that replaces it.
        let own = first_free(&mut conn, &[10_000_000], Some(owner), &held)
            .await
            .unwrap();
        assert_eq!(own.as_deref(), Some("cinema_10000000"));
    }

    #[sqlx::test(migrations = "../../db/migrations")]
    async fn generated_names_are_neutral_and_vary(db: sqlx::PgPool) {
        let hasher = hasher();
        let held = Held {
            hasher: &hasher,
            since: held_since(OffsetDateTime::now_utc()),
        };
        let mut conn = db.acquire().await.unwrap();
        let a = free_username(&mut conn, None, &held).await.unwrap();
        let b = free_username(&mut conn, None, &held).await.unwrap();
        for name in [&a, &b] {
            let digits = name.strip_prefix("cinema_").unwrap_or_default();
            assert!(
                digits.len() == 8 && digits.bytes().all(|d| d.is_ascii_digit()),
                "{name}"
            );
        }
        assert_ne!(a, b);
    }

    #[sqlx::test(migrations = "../../db/migrations")]
    async fn a_generated_name_of_a_deleted_account_is_skipped(db: sqlx::PgPool) {
        // SR-29: a name an account deleted in the last 30 days had is not free, also for a
        // generated one.
        let hasher = hasher();
        let now = OffsetDateTime::now_utc();
        let held = Held {
            hasher: &hasher,
            since: held_since(now),
        };
        let mut conn = db.acquire().await.unwrap();
        tombstones::insert(
            &mut conn,
            &hasher.email("gone@solaris.test"),
            &hasher.username("cinema_10000000"),
            now,
        )
        .await
        .unwrap();
        let free = first_free(&mut conn, &[10_000_000, 10_000_001], None, &held)
            .await
            .unwrap();
        assert_eq!(free.as_deref(), Some("cinema_10000001"));
    }
}
