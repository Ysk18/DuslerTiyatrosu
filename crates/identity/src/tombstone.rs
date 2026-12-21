//! The 30-day cooling-off after an account deletion (SR-29, ADR 0036): which hashes a tombstone
//! keeps instead of the deleted account's e-mail address and username.

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use time::{Duration, OffsetDateTime};

use crate::config::SecretBytes;

/// How long a deleted account's e-mail address and username stay unavailable.
pub(crate) const COOLING_OFF: Duration = Duration::days(30);

/// Fixed label of the key derived from `JWT_SECRET`, so the tombstone hashes never share a key with
/// the access tokens' signatures.
const KEY_LABEL: &[u8] = b"solaris/identity/deletion-tombstone/v1";

/// Tombstones made after this time still hold their e-mail address and username.
pub(crate) fn held_since(now: OffsetDateTime) -> OffsetDateTime {
    now - COOLING_OFF
}

/// Hashes a normalised e-mail address or username for a tombstone: HMAC-SHA-256 under a key
/// derived from `JWT_SECRET`, so a copy of the table alone cannot be checked against a list of
/// addresses. Rotating `JWT_SECRET` forgets the tombstones (it also ends every session).
#[derive(Clone)]
pub(crate) struct TombstoneHasher {
    key: [u8; 32],
}

impl TombstoneHasher {
    pub(crate) fn new(secret: &SecretBytes) -> Self {
        Self {
            key: mac(secret.expose(), &[KEY_LABEL]),
        }
    }

    /// The hash of an e-mail address, in any case (`Email::key()` is its lowercase form).
    pub(crate) fn email(&self, email_key: &str) -> [u8; 32] {
        mac(
            &self.key,
            &[b"email\0", email_key.to_lowercase().as_bytes()],
        )
    }

    /// The hash of a username, in any case.
    pub(crate) fn username(&self, username: &str) -> [u8; 32] {
        mac(
            &self.key,
            &[b"username\0", username.to_lowercase().as_bytes()],
        )
    }
}

fn mac(key: &[u8], parts: &[&[u8]]) -> [u8; 32] {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key).expect("HMAC takes any key size");
    for part in parts {
        mac.update(part);
    }
    mac.finalize().into_bytes().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hasher(secret: &[u8; 32]) -> TombstoneHasher {
        TombstoneHasher::new(&SecretBytes::new(secret.to_vec()).unwrap())
    }

    #[test]
    fn case_does_not_matter() {
        let h = hasher(&[7; 32]);
        assert_eq!(h.email("Ada@Solaris.TEST"), h.email("ada@solaris.test"));
        assert_eq!(h.username("ADA"), h.username("ada"));
    }

    #[test]
    fn an_email_and_a_username_never_share_a_hash() {
        let h = hasher(&[7; 32]);
        assert_ne!(h.email("ada"), h.username("ada"));
    }

    #[test]
    fn the_hash_depends_on_the_secret() {
        assert_ne!(
            hasher(&[7; 32]).email("ada@solaris.test"),
            hasher(&[8; 32]).email("ada@solaris.test")
        );
    }

    #[test]
    fn a_tombstone_holds_for_30_days() {
        let now = OffsetDateTime::UNIX_EPOCH + Duration::days(100);
        assert_eq!(held_since(now), now - Duration::days(30));
    }
}
