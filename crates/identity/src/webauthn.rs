//! The WebAuthn relying party (identity auth spec §31): built once from `PUBLIC_BASE_URL`.

use std::time::Duration;

use webauthn_rs::{Webauthn, WebauthnBuilder, prelude::Url};

use crate::config::{IdentityConfig, PublicBaseUrl};

/// How long a ceremony may take: the challenge's lifetime and the browser's timeout.
pub(crate) const CEREMONY_SECS: i64 = 5 * 60;

/// The relying party of `base`: RP id = its host, the only allowed origin = `base` itself
/// (scheme, host and port; no subdomains). `None` when the host is an IP address, which
/// WebAuthn refuses as an RP id: passkeys are then off.
pub(crate) fn relying_party(base: &PublicBaseUrl) -> Option<Webauthn> {
    let origin = Url::parse(base.origin()).ok()?;
    let host = origin.domain()?.to_owned();
    WebauthnBuilder::new(&host, &origin)
        .ok()?
        .rp_name("Solaris")
        .timeout(Duration::from_secs(CEREMONY_SECS.unsigned_abs()))
        .build()
        .ok()
}

/// The warning the API logs at startup when passkeys are off (spec §31).
pub fn passkey_warning(config: &IdentityConfig) -> Option<&'static str> {
    relying_party(&config.public_base_url).is_none().then_some(
        "PUBLIC_BASE_URL has no domain name: passkeys are disabled (404). WebAuthn needs a host name",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rp_id_is_the_host_and_the_origin_is_the_base_url() {
        let rp = relying_party(&PublicBaseUrl::parse("https://solaris.example").unwrap()).unwrap();
        assert_eq!(
            rp.get_allowed_origins(),
            [Url::parse("https://solaris.example").unwrap()]
        );
        assert!(relying_party(&PublicBaseUrl::parse("http://localhost:8080").unwrap()).is_some());
    }

    #[test]
    fn an_ip_address_turns_passkeys_off() {
        for base in [
            "http://127.0.0.1:8080",
            "http://[::1]:8080",
            "https://10.0.0.4",
        ] {
            assert!(
                relying_party(&PublicBaseUrl::parse(base).unwrap()).is_none(),
                "{base}"
            );
        }
    }
}
