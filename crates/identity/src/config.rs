//! What identity needs from the environment (identity auth spec §14). `services/api` reads the
//! variables; the rules for valid values live here.

use std::{fmt, sync::Arc};

use ipnet::IpNet;
use time::OffsetDateTime;

/// A configuration value that is missing or invalid; the API refuses to start with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError(pub String);

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ConfigError {}

/// The JWT signing key (`JWT_SECRET`): at least 32 bytes, never printed.
#[derive(Clone)]
pub struct SecretBytes(Arc<[u8]>);

impl SecretBytes {
    pub const MIN_LEN: usize = 32;

    pub fn new(bytes: Vec<u8>) -> Result<Self, ConfigError> {
        if bytes.len() < Self::MIN_LEN {
            return Err(ConfigError(format!(
                "must be at least {} bytes long",
                Self::MIN_LEN
            )));
        }
        Ok(Self(bytes.into()))
    }

    pub fn expose(&self) -> &[u8] {
        &self.0
    }
}

impl fmt::Debug for SecretBytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

/// `PUBLIC_BASE_URL`: the origin of the web app (`http://localhost:8080`). Mail links, the
/// `Origin` check and later the WebAuthn relying party come from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicBaseUrl(String);

impl PublicBaseUrl {
    /// Accepts `http(s)://host[:port]` with an optional trailing `/`, nothing else, and stores it
    /// the way browsers send `Origin`: scheme and host lowercased, the default port (80 / 443)
    /// dropped, no trailing slash. So the `Origin` check and the mail links agree.
    pub fn parse(raw: &str) -> Result<Self, ConfigError> {
        let invalid = || ConfigError("must look like https://host[:port]".to_owned());
        let lowered = raw.trim().trim_end_matches('/').to_ascii_lowercase();
        let (scheme, default_port, rest) = if let Some(rest) = lowered.strip_prefix("https://") {
            ("https", "443", rest)
        } else if let Some(rest) = lowered.strip_prefix("http://") {
            ("http", "80", rest)
        } else {
            return Err(invalid());
        };
        // The port follows the last `:` outside an IPv6 literal (`[::1]:8080`).
        let host_end = rest.rfind(']').map_or(0, |end| end + 1);
        let (host, port) = match rest[host_end..].rfind(':') {
            Some(colon) => {
                let colon = host_end + colon;
                (&rest[..colon], Some(&rest[colon + 1..]))
            }
            None => (rest, None),
        };
        let host_ok = !host.is_empty()
            && host
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '[' | ']'));
        let port_ok = port.is_none_or(|port| {
            port.parse::<u16>().is_ok_and(|port| port > 0) && !port.starts_with('+')
        });
        if !host_ok || !port_ok {
            return Err(invalid());
        }
        Ok(Self(match port {
            Some(port) if port != default_port => format!("{scheme}://{host}:{port}"),
            _ => format!("{scheme}://{host}"),
        }))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The value browsers send in the `Origin` header for this site.
    pub fn origin(&self) -> &str {
        &self.0
    }

    /// `path` (starting with `/`) on this site.
    pub fn link(&self, path: &str) -> String {
        format!("{}{path}", self.0)
    }
}

/// `TRUSTED_PROXIES`: comma-separated CIDRs whose `X-Real-IP` is believed. Unset or empty → trust
/// nobody (ADR 0015).
pub fn parse_trusted_proxies(raw: Option<&str>) -> Result<Vec<IpNet>, ConfigError> {
    raw.unwrap_or("")
        .split(',')
        .map(str::trim)
        .filter(|cidr| !cidr.is_empty())
        .map(|cidr| {
            cidr.parse()
                .map_err(|_| ConfigError(format!("`{cidr}` is not a CIDR")))
        })
        .collect()
}

/// Everything identity reads from the environment.
#[derive(Debug, Clone)]
pub struct IdentityConfig {
    pub jwt_secret: SecretBytes,
    pub public_base_url: PublicBaseUrl,
    pub trusted_proxies: Vec<IpNet>,
    /// `GOOGLE_CLIENT_IDS`: the OAuth client ids whose Google ID tokens are accepted (`aud`). Not
    /// secret. Empty: Google sign-in is disabled.
    pub google_client_ids: Vec<String>,
}

/// The warning the API logs at startup when Google sign-in is disabled (spec §14).
pub fn google_sign_in_warning(config: &IdentityConfig) -> Option<&'static str> {
    config
        .google_client_ids
        .is_empty()
        .then_some("GOOGLE_CLIENT_IDS is not set: Google sign-in is disabled (404)")
}

/// The time source of every expiry. Tests use `testing::FixedClock`.
pub trait Clock: Send + Sync {
    fn now(&self) -> OffsetDateTime;
}

/// The real clock.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> OffsetDateTime {
        OffsetDateTime::now_utc()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "0123456789abcdef0123456789abcdef"; // 32 bytes

    #[test]
    fn short_jwt_secret_is_an_error() {
        assert!(SecretBytes::new(SECRET.as_bytes()[..31].to_vec()).is_err());
        assert!(SecretBytes::new(SECRET.as_bytes().to_vec()).is_ok());
    }

    #[test]
    fn debug_output_hides_the_secret() {
        let secret = SecretBytes::new(SECRET.as_bytes().to_vec()).unwrap();
        assert_eq!(format!("{secret:?}"), "[redacted]");
    }

    #[test]
    fn public_base_url_gives_the_origin() {
        let url = PublicBaseUrl::parse("http://localhost:8080/").unwrap();
        assert_eq!(url.as_str(), "http://localhost:8080");
        assert_eq!(url.origin(), "http://localhost:8080");
        assert_eq!(
            url.link("/verify-email"),
            "http://localhost:8080/verify-email"
        );
        let url = PublicBaseUrl::parse("https://solaris.example").unwrap();
        assert_eq!(url.origin(), "https://solaris.example");
    }

    #[test]
    fn public_base_url_is_normalised() {
        // Browsers send the Origin in this form, so the check and the mail links agree (#69).
        for (raw, expected) in [
            ("HTTP://LocalHost:8080/", "http://localhost:8080"),
            ("http://localhost:80", "http://localhost"),
            ("https://Solaris.Example:443/", "https://solaris.example"),
            (
                "https://solaris.example:8443",
                "https://solaris.example:8443",
            ),
            ("http://[::1]:80", "http://[::1]"),
            ("http://[::1]:3000", "http://[::1]:3000"),
        ] {
            assert_eq!(
                PublicBaseUrl::parse(raw).unwrap().origin(),
                expected,
                "{raw}"
            );
        }
    }

    #[test]
    fn public_base_url_must_be_an_http_origin() {
        for bad in [
            "",
            "localhost:8080",
            "ftp://x.test",
            "http://",
            "http://x.test/app",
            "http://x .test",
            "http://x.test:",
            "http://x.test:port",
            "http://:8080",
            "http://x.test:0",
            "http://x.test:65536",
        ] {
            assert!(PublicBaseUrl::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn trusted_proxies_parse_cidrs() {
        let proxies =
            parse_trusted_proxies(Some("10.0.0.0/8, 172.16.0.0/12,127.0.0.1/32")).unwrap();
        assert_eq!(proxies.len(), 3);
        assert!(parse_trusted_proxies(Some("10.0.0.0/33")).is_err());
        assert!(parse_trusted_proxies(Some("not a cidr")).is_err());
    }

    #[test]
    fn without_google_client_ids_startup_warns_that_google_is_disabled() {
        let mut config = IdentityConfig {
            jwt_secret: SecretBytes::new(SECRET.as_bytes().to_vec()).unwrap(),
            public_base_url: PublicBaseUrl::parse("http://localhost:8080").unwrap(),
            trusted_proxies: Vec::new(),
            google_client_ids: Vec::new(),
        };
        assert_eq!(
            google_sign_in_warning(&config),
            Some("GOOGLE_CLIENT_IDS is not set: Google sign-in is disabled (404)")
        );
        config.google_client_ids = vec!["web.apps.googleusercontent.com".to_owned()];
        assert_eq!(google_sign_in_warning(&config), None);
    }

    #[test]
    fn unset_trusted_proxies_trust_nobody() {
        assert!(parse_trusted_proxies(None).unwrap().is_empty());
        assert!(parse_trusted_proxies(Some("  ")).unwrap().is_empty());
    }
}
