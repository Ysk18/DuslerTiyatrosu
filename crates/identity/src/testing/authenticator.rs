//! A software passkey authenticator for tests (identity auth spec §31). It answers the WebAuthn
//! options the API returns the way a browser and a platform authenticator would: a P-256 key
//! per credential, `none` attestation, a discoverable credential with the user handle, and a
//! signature counter. Knobs make it misbehave (another origin or RP id, no user verification, a
//! counter that goes back, another account's user handle).
//!
//! `webauthn-authenticator-rs`' `SoftPasskey` cannot do this: it makes no discoverable
//! credentials and always counts 0.

use std::collections::BTreeMap;

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use p256::ecdsa::{Signature, SigningKey, signature::Signer};
use serde_cbor_2::Value as Cbor;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::TEST_BASE_URL;

/// Flags of the authenticator data (WebAuthn §6.1).
const USER_PRESENT: u8 = 0x01;
const USER_VERIFIED: u8 = 0x04;
const ATTESTED_CREDENTIAL: u8 = 0x40;

struct Credential {
    id: Vec<u8>,
    key: SigningKey,
    user_handle: Vec<u8>,
    counter: u32,
}

/// See the module documentation. Logs in with the credential it registered last.
pub struct TestAuthenticator {
    origin: String,
    rp_id: String,
    user_verification: bool,
    aaguid: [u8; 16],
    counts: bool,
    user_handle: Option<Vec<u8>>,
    credentials: Vec<Credential>,
}

impl Default for TestAuthenticator {
    fn default() -> Self {
        Self::new()
    }
}

impl TestAuthenticator {
    /// An authenticator on the test site (`TEST_BASE_URL`, RP id `localhost`) that verifies
    /// the user, counts its signatures and has an all-zero AAGUID (as iCloud Keychain).
    pub fn new() -> Self {
        Self {
            origin: TEST_BASE_URL.to_owned(),
            rp_id: "localhost".to_owned(),
            user_verification: true,
            aaguid: [0; 16],
            counts: true,
            user_handle: None,
            credentials: Vec::new(),
        }
    }

    /// Signs as if the page were at `origin` (a phishing site, another port).
    pub fn with_origin(mut self, origin: &str) -> Self {
        self.origin = origin.to_owned();
        self
    }

    /// Hashes `rp_id` into the authenticator data instead of `localhost`.
    pub fn with_rp_id(mut self, rp_id: &str) -> Self {
        self.rp_id = rp_id.to_owned();
        self
    }

    /// From now on signs as if the page were at `origin`.
    pub fn set_origin(&mut self, origin: &str) {
        self.origin = origin.to_owned();
    }

    /// From now on hashes `rp_id` into the authenticator data.
    pub fn set_rp_id(&mut self, rp_id: &str) {
        self.rp_id = rp_id.to_owned();
    }

    /// The kind of authenticator (`aaguid` in the registration's authenticator data).
    pub fn with_aaguid(mut self, aaguid: [u8; 16]) -> Self {
        self.aaguid = aaguid;
        self
    }

    /// Like a synced passkey: the counter stays 0.
    pub fn without_counter(mut self) -> Self {
        self.counts = false;
        self
    }

    /// Whether the next ceremonies claim user verification (fingerprint, PIN …).
    pub fn set_user_verification(&mut self, verified: bool) {
        self.user_verification = verified;
    }

    /// Sets the counter of the last credential; the next login sends `counter + 1`.
    pub fn set_counter(&mut self, counter: u32) {
        self.last().counter = counter;
    }

    /// Sends `user` as the user handle at the next logins instead of the registered one.
    pub fn present_as(&mut self, user: Uuid) {
        self.user_handle = Some(user.as_bytes().to_vec());
    }

    /// The id of the last credential.
    pub fn credential_id(&self) -> Vec<u8> {
        self.credentials
            .last()
            .expect("no credential registered")
            .id
            .clone()
    }

    /// Answers `navigator.credentials.create(options)`: the `RegisterPublicKeyCredential` JSON
    /// the browser would send.
    pub fn register(&mut self, options: &Value) -> Value {
        let public_key = &options["publicKey"];
        let challenge = public_key["challenge"]
            .as_str()
            .expect("options carry a challenge");
        let user_handle = URL_SAFE_NO_PAD
            .decode(
                public_key["user"]["id"]
                    .as_str()
                    .expect("options carry a user"),
            )
            .expect("user id is base64url");
        let key = new_key();
        let id = [Uuid::new_v4().into_bytes(), Uuid::new_v4().into_bytes()].concat();

        let mut auth_data = self.auth_data_head(ATTESTED_CREDENTIAL, 0);
        auth_data.extend_from_slice(&self.aaguid);
        auth_data.extend_from_slice(&u16::try_from(id.len()).expect("short id").to_be_bytes());
        auth_data.extend_from_slice(&id);
        auth_data.extend_from_slice(&cose_key(&key));
        let attestation_object = cbor(Cbor::Map(BTreeMap::from([
            (Cbor::Text("fmt".into()), Cbor::Text("none".into())),
            (Cbor::Text("attStmt".into()), Cbor::Map(BTreeMap::new())),
            (Cbor::Text("authData".into()), Cbor::Bytes(auth_data)),
        ])));
        let client_data = self.client_data("webauthn.create", challenge);

        let answer = json!({
            "id": URL_SAFE_NO_PAD.encode(&id),
            "rawId": URL_SAFE_NO_PAD.encode(&id),
            "type": "public-key",
            "response": {
                "attestationObject": URL_SAFE_NO_PAD.encode(attestation_object),
                "clientDataJSON": URL_SAFE_NO_PAD.encode(client_data),
            },
            "extensions": {},
        });
        self.credentials.push(Credential {
            id,
            key,
            user_handle,
            counter: 0,
        });
        answer
    }

    /// Answers `navigator.credentials.get(options)` with the last credential: the
    /// `PublicKeyCredential` JSON the browser would send for a discoverable login.
    pub fn login(&mut self, options: &Value) -> Value {
        let challenge = options["publicKey"]["challenge"]
            .as_str()
            .expect("options carry a challenge")
            .to_owned();
        let counts = self.counts;
        let handle_override = self.user_handle.clone();
        let credential = self.last();
        if counts {
            credential.counter += 1;
        }
        let counter = credential.counter;
        let id = credential.id.clone();
        let user_handle = handle_override.unwrap_or_else(|| credential.user_handle.clone());

        let auth_data = self.auth_data_head(0, counter);
        let client_data = self.client_data("webauthn.get", &challenge);
        let signed = [auth_data.as_slice(), &Sha256::digest(&client_data)].concat();
        let signature: Signature = self.last().key.sign(&signed);

        json!({
            "id": URL_SAFE_NO_PAD.encode(&id),
            "rawId": URL_SAFE_NO_PAD.encode(&id),
            "type": "public-key",
            "response": {
                "authenticatorData": URL_SAFE_NO_PAD.encode(&auth_data),
                "clientDataJSON": URL_SAFE_NO_PAD.encode(&client_data),
                "signature": URL_SAFE_NO_PAD.encode(signature.to_der().as_bytes()),
                "userHandle": URL_SAFE_NO_PAD.encode(user_handle),
            },
            "extensions": {},
        })
    }

    fn last(&mut self) -> &mut Credential {
        self.credentials
            .last_mut()
            .expect("register a credential first")
    }

    /// RP id hash, flags and counter: the start of every authenticator data.
    fn auth_data_head(&self, extra_flags: u8, counter: u32) -> Vec<u8> {
        let uv = if self.user_verification {
            USER_VERIFIED
        } else {
            0
        };
        let mut data = Sha256::digest(self.rp_id.as_bytes()).to_vec();
        data.push(USER_PRESENT | uv | extra_flags);
        data.extend_from_slice(&counter.to_be_bytes());
        data
    }

    fn client_data(&self, kind: &str, challenge: &str) -> Vec<u8> {
        serde_json::to_vec(&json!({
            "type": kind,
            "challenge": challenge,
            "origin": self.origin,
            "crossOrigin": false,
        }))
        .expect("client data is JSON")
    }
}

fn new_key() -> SigningKey {
    loop {
        let bytes = [Uuid::new_v4().into_bytes(), Uuid::new_v4().into_bytes()].concat();
        if let Ok(key) = SigningKey::from_slice(&bytes) {
            return key;
        }
    }
}

/// The credential's public key as a COSE_Key (EC2, P-256, ES256).
fn cose_key(key: &SigningKey) -> Vec<u8> {
    let point = key.verifying_key().to_sec1_point(false);
    let x = point.x().expect("uncompressed point").to_vec();
    let y = point.y().expect("uncompressed point").to_vec();
    cbor(Cbor::Map(BTreeMap::from([
        (Cbor::Integer(1), Cbor::Integer(2)),
        (Cbor::Integer(3), Cbor::Integer(-7)),
        (Cbor::Integer(-1), Cbor::Integer(1)),
        (Cbor::Integer(-2), Cbor::Bytes(x)),
        (Cbor::Integer(-3), Cbor::Bytes(y)),
    ])))
}

fn cbor(value: Cbor) -> Vec<u8> {
    serde_cbor_2::to_vec(&value).expect("CBOR encodes")
}
