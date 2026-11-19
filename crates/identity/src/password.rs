//! Password hashing with argon2id (identity auth spec §6, D3). Always off the async runtime.

use std::sync::OnceLock;

use argon2::{
    Algorithm, Argon2, Params, Version,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use kernel::AppError;

/// A real argon2id hash of a random secret, verified against when the account is unknown or has
/// no password, so the response time does not reveal whether an e-mail has an account.
static DUMMY_HASH: OnceLock<String> = OnceLock::new();

fn dummy_hash() -> &'static str {
    DUMMY_HASH.get_or_init(|| {
        let secret = crate::tokens::new_opaque_token().plain;
        Argon2::default()
            .hash_password(secret.as_bytes())
            .expect("hashing a random secret")
            .to_string()
    })
}

/// Computes [`DUMMY_HASH`] now (blocking, one argon2 hash per process), so the first login for an
/// unknown e-mail costs the same as later ones. `IdentityService::new` calls it at startup.
pub(crate) fn prepare_dummy_hash() {
    dummy_hash();
}

/// Whether [`DUMMY_HASH`] has been computed (test helper).
#[cfg(feature = "test-util")]
pub(crate) fn dummy_hash_ready() -> bool {
    DUMMY_HASH.get().is_some()
}

/// argon2id with the crate defaults (OWASP: m = 19 MiB, t = 2, p = 1), as a PHC string.
pub(crate) async fn hash_password(password: String) -> Result<String, AppError> {
    tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(password.as_bytes())
            .map(|hash| hash.to_string())
            .map_err(|_| AppError::internal("password hashing failed"))
    })
    .await
    .map_err(AppError::internal)?
}

/// `false` for a wrong password, a missing hash (still spends one hash, see [`DUMMY_HASH`]) or a
/// malformed one.
pub(crate) async fn verify_password(
    password: String,
    phc: Option<String>,
) -> Result<bool, AppError> {
    tokio::task::spawn_blocking(move || {
        let (phc, real) = match phc {
            Some(phc) => (phc, true),
            None => (dummy_hash().to_owned(), false),
        };
        let Ok(hash) = PasswordHash::new(&phc) else {
            return false;
        };
        let ok = Argon2::default()
            .verify_password(password.as_bytes(), &hash)
            .is_ok();
        ok && real
    })
    .await
    .map_err(AppError::internal)
}

/// The stored hash uses other parameters than today's defaults: re-hash after a good login.
pub(crate) fn needs_rehash(phc: &str) -> bool {
    let Ok(hash) = PasswordHash::new(phc) else {
        return true;
    };
    let Ok(params) = Params::try_from(&hash) else {
        return true;
    };
    let defaults = Params::default();
    hash.algorithm.as_str() != Algorithm::Argon2id.as_str()
        || hash.version != Some(Version::V0x13.into())
        || params.m_cost() != defaults.m_cost()
        || params.t_cost() != defaults.t_cost()
        || params.p_cost() != defaults.p_cost()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn password_hash_verifies() {
        let phc = hash_password("correct horse battery staple".into())
            .await
            .unwrap();
        assert!(
            verify_password("correct horse battery staple".into(), Some(phc))
                .await
                .unwrap()
        );
    }

    #[tokio::test]
    async fn wrong_password_does_not_verify() {
        let phc = hash_password("correct horse battery staple".into())
            .await
            .unwrap();
        assert!(
            !verify_password("wrong horse battery staple".into(), Some(phc))
                .await
                .unwrap()
        );
    }

    #[tokio::test]
    async fn missing_hash_verifies_false() {
        assert!(
            !verify_password("anything at all".into(), None)
                .await
                .unwrap()
        );
    }

    #[tokio::test]
    async fn malformed_hash_verifies_false() {
        assert!(
            !verify_password("anything at all".into(), Some("not a phc".into()))
                .await
                .unwrap()
        );
    }

    #[tokio::test]
    async fn hash_uses_argon2id_defaults() {
        let phc = hash_password("correct horse battery staple".into())
            .await
            .unwrap();
        assert!(phc.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"), "{phc}");
        assert!(!needs_rehash(&phc));
    }

    /// Prints the hash for `db/seed/010_identity_users.sql` (spec §15):
    /// `cargo test -p identity print_demo_password_hash -- --ignored --nocapture`.
    #[tokio::test]
    #[ignore = "prints the demo password hash for the seed"]
    async fn print_demo_password_hash() {
        let phc = hash_password("solaris-demo-2026".into()).await.unwrap();
        println!("DEMO_HASH={phc}");
    }

    #[test]
    fn weaker_parameters_need_a_rehash() {
        // m=4096: an older, weaker setting.
        let old = "$argon2id$v=19$m=4096,t=3,p=1$c29tZXNhbHRzb21lc2FsdA$Y2FmZWJhYmVjYWZlYmFiZWNhZmViYWJlY2FmZWJhYmU";
        assert!(needs_rehash(old));
        assert!(needs_rehash(
            "$argon2i$v=19$m=19456,t=2,p=1$c29tZXNhbHQ$aGFzaA"
        ));
    }
}
