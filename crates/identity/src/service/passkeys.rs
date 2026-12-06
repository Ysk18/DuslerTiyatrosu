//! Passkeys (identity auth spec §31; FR-01.16): adding one from Account, discoverable login
//! without an e-mail, the list, renaming and removing. Ceremony state lives in
//! `identity.webauthn_challenges` for 5 minutes and is taken (deleted) by the finish, whatever
//! happens next. Credentials, challenges and state are never logged.

use std::net::IpAddr;

use kernel::{Actor, AppError};
use serde::Serialize;
use serde_json::Value;
use time::{Duration, OffsetDateTime};
use utoipa::ToSchema;
use uuid::Uuid;
use webauthn_rs::{
    Webauthn,
    prelude::{
        DiscoverableAuthentication, Passkey, PasskeyRegistration, PublicKeyCredential,
        RegisterPublicKeyCredential, WebauthnError,
    },
};

use super::{
    IdentityService, IssuedTokens,
    sessions::{SessionClient, SessionProof},
};
use crate::{
    domain::{aaguid_of, parse_passkey_name, passkey_provider},
    rate_limit::Rule,
    store::{
        passkeys::{self, Ceremony, NewPasskey, PasskeyRow},
        suspensions, unique_violation, users,
    },
    webauthn::CEREMONY_SECS,
};

/// At most this many passkeys per account (spec §31).
pub const MAX_PASSKEYS: i64 = 10;

const NOT_ADDED: &str = "couldn't add this passkey; try again";
const TOO_MANY: &str = "you have 10 passkeys; remove one to add another";
const ALREADY_ADDED: &str = "this passkey is already added";
const NOT_A_CREDENTIAL: &str = "the credential is not a WebAuthn response";

/// The options for `navigator.credentials.create()` / `.get()` and the id the finish sends back.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PasskeyChallenge {
    pub challenge_id: Uuid,
    /// WebAuthn options as JSON (`{ "publicKey": … }`, binary values in base64url). Pass
    /// `publicKey` to the browser after decoding them.
    #[schema(value_type = std::collections::HashMap<String, serde_json::Value>)]
    pub options: Value,
}

/// One of the user's passkeys, as Account lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct PasskeyInfo {
    pub id: Uuid,
    pub name: String,
    /// Where the passkey is kept ("iCloud Keychain", "Google Password Manager"), when the
    /// authenticator says; `null` otherwise.
    pub provider: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    /// The last login with it; `null` before the first.
    #[serde(with = "time::serde::rfc3339::option")]
    pub last_used_at: Option<OffsetDateTime>,
}

impl From<PasskeyRow> for PasskeyInfo {
    fn from(row: PasskeyRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            provider: row.aaguid.and_then(passkey_provider).map(str::to_owned),
            created_at: row.created_at,
            last_used_at: row.last_used_at,
        }
    }
}

pub struct PasskeyRegistrationInput {
    pub challenge_id: Uuid,
    /// The browser's `RegisterPublicKeyCredential` as JSON.
    pub credential: Value,
    /// The name to give it; the provider's name or "Passkey" when `None`.
    pub name: Option<String>,
}

pub struct PasskeyLoginInput {
    pub challenge_id: Uuid,
    /// The browser's `PublicKeyCredential` (an assertion) as JSON.
    pub credential: Value,
    pub user_agent: Option<String>,
    pub ip: IpAddr,
}

impl IdentityService {
    /// The relying party, or `NotFound` when passkeys are off (an IP host).
    fn relying_party(&self) -> Result<&Webauthn, AppError> {
        self.inner.webauthn.as_deref().ok_or(AppError::NotFound)
    }

    async fn store_challenge(
        &self,
        user: Option<Uuid>,
        ceremony: Ceremony,
        state: &impl Serialize,
        options: Value,
    ) -> Result<PasskeyChallenge, AppError> {
        let state = serde_json::to_string(state).map_err(AppError::internal)?;
        let id = Uuid::now_v7();
        let now = self.now();
        let mut conn = self.inner.db.acquire().await?;
        passkeys::insert_challenge(
            &mut conn,
            id,
            user,
            ceremony,
            &state,
            now,
            now + Duration::seconds(CEREMONY_SECS),
        )
        .await?;
        Ok(PasskeyChallenge {
            challenge_id: id,
            options,
        })
    }

    /// Takes (and so uses up) a live challenge; `None` when it is unknown, used, expired, of the
    /// other ceremony or of another user. Taken on its own, outside any transaction, so a
    /// failure later can never put it back.
    async fn take_challenge(
        &self,
        id: Uuid,
        ceremony: Ceremony,
        user: Option<Uuid>,
    ) -> Result<Option<String>, AppError> {
        let mut conn = self.inner.db.acquire().await?;
        let taken = passkeys::take_challenge(&mut conn, id, ceremony, user).await?;
        Ok(taken
            .filter(|(_, expires_at)| *expires_at > self.now())
            .map(|(state, _)| state))
    }

    /// Starts adding a passkey (UC-01.5 A3): options for a discoverable credential with user
    /// verification, excluding the passkeys the user has. `Conflict` at 10 passkeys.
    pub async fn start_passkey_registration(
        &self,
        actor: &Actor,
    ) -> Result<PasskeyChallenge, AppError> {
        let webauthn = self.relying_party()?;
        self.inner
            .limits
            .check(Rule::PasskeyRegisterPerUser, &actor.id.to_string())?;
        let mut conn = self.inner.db.acquire().await?;
        let user = users::find_by_id(&mut conn, actor.id.0)
            .await?
            .ok_or(AppError::Unauthorized)?;
        if user.passkey_count >= MAX_PASSKEYS {
            return Err(AppError::Conflict(TOO_MANY.to_owned()));
        }
        let exclude = passkeys::credential_ids(&mut conn, user.id).await?;
        drop(conn);
        let (options, state) = webauthn
            .start_passkey_registration(
                user.id,
                &user.email,
                &format!("@{}", user.username),
                Some(exclude),
            )
            .map_err(AppError::internal)?;
        let mut options = serde_json::to_value(options).map_err(AppError::internal)?;
        // A discoverable credential, so login needs no e-mail. The library asks for none by
        // default; the state does not depend on it.
        let selection = &mut options["publicKey"]["authenticatorSelection"];
        selection["residentKey"] = Value::from("required");
        selection["requireResidentKey"] = Value::from(true);
        self.store_challenge(Some(user.id), Ceremony::Register, &state, options)
            .await
    }

    /// Finishes adding a passkey: checks the browser's answer against the challenge (origin, RP
    /// id, user verification), then stores it under the user row lock. `Validation` for a
    /// failed ceremony or a bad name, `Conflict` at 10 passkeys or for a credential already
    /// stored.
    pub async fn finish_passkey_registration(
        &self,
        actor: &Actor,
        input: PasskeyRegistrationInput,
    ) -> Result<PasskeyInfo, AppError> {
        let webauthn = self.relying_party()?;
        let credential: RegisterPublicKeyCredential = serde_json::from_value(input.credential)
            .map_err(|_| AppError::Validation(NOT_A_CREDENTIAL.to_owned()))?;
        let chosen_name = input.name.as_deref().map(parse_passkey_name).transpose()?;
        let state = self
            .take_challenge(input.challenge_id, Ceremony::Register, Some(actor.id.0))
            .await?
            .ok_or_else(|| AppError::Validation(NOT_ADDED.to_owned()))?;
        let state: PasskeyRegistration =
            serde_json::from_str(&state).map_err(AppError::internal)?;
        let passkey = webauthn
            .finish_passkey_registration(&credential, &state)
            .map_err(|_| AppError::Validation(NOT_ADDED.to_owned()))?;

        let aaguid = aaguid_of(&credential.response.attestation_object);
        let name = chosen_name.unwrap_or_else(|| {
            aaguid
                .and_then(passkey_provider)
                .unwrap_or("Passkey")
                .to_owned()
        });
        let stored = serde_json::to_string(&passkey).map_err(AppError::internal)?;
        let mut tx = self.inner.db.begin().await?;
        // User row first (lock order); the count is read under it, so two finishes at nine
        // cannot both pass.
        if !users::lock(&mut tx, actor.id.0).await? {
            return Err(AppError::Unauthorized);
        }
        if passkeys::count(&mut tx, actor.id.0).await? >= MAX_PASSKEYS {
            return Err(AppError::Conflict(TOO_MANY.to_owned()));
        }
        let row = passkeys::insert(
            &mut tx,
            NewPasskey {
                id: Uuid::now_v7(),
                user: actor.id.0,
                credential_id: passkey.cred_id().as_ref(),
                passkey: &stored,
                name: &name,
                aaguid,
                now: self.now(),
            },
        )
        .await
        .map_err(|error| match unique_violation(&error).as_deref() {
            Some("passkeys_credential_id_key") => AppError::Conflict(ALREADY_ADDED.to_owned()),
            _ => error.into(),
        })?;
        tx.commit().await?;
        tracing::info!(user = %actor.id, passkey = %row.id, "passkey added");
        Ok(row.into())
    }

    /// Starts a passkey login (UC-01.2 A2): options without an account, for the browser's own
    /// passkey picker or its autofill.
    pub async fn start_passkey_login(&self, ip: IpAddr) -> Result<PasskeyChallenge, AppError> {
        let webauthn = self.relying_party()?;
        self.inner
            .limits
            .check(Rule::PasskeyLoginPerIp, &ip.to_string())?;
        let (options, state) = webauthn
            .start_discoverable_authentication()
            .map_err(AppError::internal)?;
        let options = serde_json::to_value(options).map_err(AppError::internal)?;
        self.store_challenge(None, Ceremony::Login, &state, options)
            .await
    }

    /// A passkey login for the web (see [`Self::finish_passkey_login_from`]).
    pub async fn finish_passkey_login(
        &self,
        input: PasskeyLoginInput,
    ) -> Result<IssuedTokens, AppError> {
        self.finish_passkey_login_from(SessionClient::Web, input)
            .await
    }

    /// Finishes a passkey login and starts a session for `client`. Every failure of the
    /// ceremony (challenge, unknown passkey, another account's user handle, signature, origin,
    /// RP id, user verification, a counter going back) is the same `Unauthorized`. Then, as for
    /// a password: e-mail verified, not suspended, a session re-checked under the user row lock.
    pub async fn finish_passkey_login_from(
        &self,
        client: SessionClient,
        input: PasskeyLoginInput,
    ) -> Result<IssuedTokens, AppError> {
        let webauthn = self.relying_party()?;
        let credential: PublicKeyCredential = serde_json::from_value(input.credential)
            .map_err(|_| AppError::Validation(NOT_A_CREDENTIAL.to_owned()))?;
        let state = self
            .take_challenge(input.challenge_id, Ceremony::Login, None)
            .await?
            .ok_or(AppError::Unauthorized)?;
        let state: DiscoverableAuthentication =
            serde_json::from_str(&state).map_err(AppError::internal)?;
        let (user_id, credential_id) = webauthn
            .identify_discoverable_authentication(&credential)
            .map_err(|_| AppError::Unauthorized)?;

        let mut conn = self.inner.db.acquire().await?;
        let row = passkeys::find_for_login(&mut conn, credential_id, user_id)
            .await?
            .ok_or(AppError::Unauthorized)?;
        let mut passkey: Passkey =
            serde_json::from_str(&row.passkey).map_err(AppError::internal)?;
        let result = webauthn
            .finish_discoverable_authentication_v2(&credential, state, &passkey)
            .map_err(|error| {
                if matches!(error, WebauthnError::CredentialPossibleCompromise) {
                    tracing::warn!(passkey = %row.id, "passkey counter went backwards; login refused");
                }
                AppError::Unauthorized
            })?;
        let updated = match passkey.update_credential(&result) {
            Some(true) => Some(serde_json::to_string(&passkey).map_err(AppError::internal)?),
            _ => None,
        };
        let now = self.now();
        if !passkeys::record_login(&mut conn, row.id, updated.as_deref(), now).await? {
            return Err(AppError::Unauthorized);
        }
        let user = users::find_by_id(&mut conn, row.user_id)
            .await?
            .ok_or(AppError::Unauthorized)?;
        if user.email_verified_at.is_none() {
            return Err(AppError::EmailNotVerified);
        }
        if suspensions::is_active(&mut conn, user.id, now).await? {
            return Err(AppError::AccountSuspended);
        }
        drop(conn);
        self.start_session(
            &user,
            input.user_agent.as_deref(),
            client,
            SessionProof::Passkey(row.id),
        )
        .await
    }

    /// The caller's passkeys, newest first.
    pub async fn passkeys(&self, actor: &Actor) -> Result<Vec<PasskeyInfo>, AppError> {
        self.relying_party()?;
        let mut conn = self.inner.db.acquire().await?;
        let rows = passkeys::list(&mut conn, actor.id.0).await?;
        Ok(rows.into_iter().map(PasskeyInfo::from).collect())
    }

    /// Renames one of the caller's passkeys; `NotFound` for anyone else's.
    pub async fn rename_passkey(
        &self,
        actor: &Actor,
        id: Uuid,
        name: &str,
    ) -> Result<PasskeyInfo, AppError> {
        self.relying_party()?;
        self.inner
            .limits
            .check(Rule::PasskeyChangePerUser, &actor.id.to_string())?;
        let name = parse_passkey_name(name)?;
        let mut conn = self.inner.db.acquire().await?;
        passkeys::rename(&mut conn, id, actor.id.0, &name)
            .await?
            .map(PasskeyInfo::from)
            .ok_or(AppError::NotFound)
    }

    /// Removes one of the caller's passkeys; `NotFound` for anyone else's. Ends no session.
    pub async fn remove_passkey(&self, actor: &Actor, id: Uuid) -> Result<(), AppError> {
        self.relying_party()?;
        self.inner
            .limits
            .check(Rule::PasskeyChangePerUser, &actor.id.to_string())?;
        let mut conn = self.inner.db.acquire().await?;
        if !passkeys::delete(&mut conn, id, actor.id.0).await? {
            return Err(AppError::NotFound);
        }
        tracing::info!(user = %actor.id, passkey = %id, "passkey removed");
        Ok(())
    }
}
