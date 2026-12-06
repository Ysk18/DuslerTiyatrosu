//! Pure business rules of the identity area: plain Rust, no database, HTTP or async.

use kernel::AppError;
use uuid::Uuid;
use zxcvbn::Score;

/// A syntactically valid e-mail address, trimmed and stored as entered (identity auth spec §6).
/// The database compares it case-insensitively (citext); [`Email::key`] is the lowercase form
/// for rate-limit keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email(String);

impl Email {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Lowercase form: one rate-limit key per address, whatever the case.
    pub fn key(&self) -> String {
        self.0.to_lowercase()
    }
}

/// A username: 3–30 characters of `[a-z0-9_]`, lowercase, not reserved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Username(String);

impl Username {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Names that would look official or collide with routes.
pub const RESERVED_USERNAMES: &[&str] = &[
    "admin",
    "administrator",
    "api",
    "auth",
    "me",
    "mod",
    "moderator",
    "root",
    "settings",
    "solaris",
    "support",
    "system",
    "www",
];

pub const PASSWORD_MIN_CHARS: usize = 10;
pub const PASSWORD_MAX_CHARS: usize = 128;

fn invalid(message: &str) -> AppError {
    AppError::Validation(message.to_owned())
}

/// Trimmed, at most 254 characters, exactly one `@`, a non-empty local part, a domain with a dot
/// (not at either end), no whitespace.
pub fn parse_email(raw: &str) -> Result<Email, AppError> {
    let email = raw.trim();
    let error = || invalid("enter an e-mail like name@example.com");
    if email.is_empty() || email.chars().count() > 254 || email.chars().any(char::is_whitespace) {
        return Err(error());
    }
    let (local, domain) = email.split_once('@').ok_or_else(error)?;
    let domain_ok = domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains('@');
    if local.is_empty() || !domain_ok {
        return Err(error());
    }
    Ok(Email(email.to_owned()))
}

/// Lowercases, then requires 3–30 characters of `[a-z0-9_]` and a name that is not reserved.
pub fn parse_username(raw: &str) -> Result<Username, AppError> {
    let username = raw.to_ascii_lowercase();
    let valid = (3..=30).contains(&username.len())
        && username
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    if !valid {
        return Err(invalid("use 3–30 lowercase letters, numbers or _"));
    }
    if RESERVED_USERNAMES.contains(&username.as_str()) {
        return Err(invalid("that username is not available"));
    }
    Ok(Username(username))
}

/// The username a first Google sign-in proposes (spec §8.3): the e-mail's local part,
/// lowercased; anything but `[a-z0-9_]` becomes `_`, runs of `_` collapse and `_` is trimmed at
/// both ends; at most 30 characters, padded with `_` to 3; `user` when nothing is left. The
/// user can change it at once (W-AUTH-06, M-AUTH-06).
pub fn google_username_base(local_part: &str) -> String {
    let mut name = String::with_capacity(local_part.len());
    for c in local_part.chars().map(|c| c.to_ascii_lowercase()) {
        let c = if c.is_ascii_lowercase() || c.is_ascii_digit() {
            c
        } else {
            '_'
        };
        if !(c == '_' && name.ends_with('_')) {
            name.push(c);
        }
    }
    let name = name.trim_matches('_');
    if name.is_empty() {
        return "user".to_owned();
    }
    let mut name: String = name.chars().take(30).collect();
    while name.len() < 3 {
        name.push('_');
    }
    name
}

/// The `n`th try for `base` (`n` from 1): `base` itself, then `base2`, `base3`, …, cutting
/// `base` so the whole stays within 30 characters.
pub fn username_candidate(base: &str, n: u32) -> String {
    if n <= 1 {
        return base.to_owned();
    }
    let suffix = n.to_string();
    let keep = 30usize.saturating_sub(suffix.len()).min(base.len());
    format!("{}{suffix}", &base[..keep])
}

/// 10–128 characters (not bytes), then a `zxcvbn` score of at least 3 with the e-mail and
/// username as user inputs. The message carries zxcvbn's warning and first suggestion.
pub fn check_password(password: &str, email: &Email, username: &Username) -> Result<(), AppError> {
    let chars = password.chars().count();
    if chars < PASSWORD_MIN_CHARS {
        return Err(invalid("use at least 10 characters"));
    }
    if chars > PASSWORD_MAX_CHARS {
        return Err(invalid("use at most 128 characters"));
    }
    let estimate = zxcvbn::zxcvbn(password, &[email.as_str(), username.as_str()]);
    if estimate.score() >= Score::Three {
        return Ok(());
    }
    let hints: Vec<String> = estimate
        .feedback()
        .map(|feedback| {
            feedback
                .warning()
                .map(|warning| warning.to_string())
                .into_iter()
                .chain(feedback.suggestions().first().map(ToString::to_string))
                .collect()
        })
        .unwrap_or_default();
    if hints.is_empty() {
        Err(invalid("password is too weak"))
    } else {
        Err(AppError::Validation(hints.join(" ")))
    }
}

/// A country of "Where to watch" (FR-05.10): one of [`SUPPORTED_COUNTRIES`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Country(String);

impl Country {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The countries a user can choose (ISO 3166-1 alpha-2, sorted). A short list to start with
/// (decided on #86); add a code here to offer another country.
pub const SUPPORTED_COUNTRIES: [&str; 8] = ["DE", "ES", "FR", "GB", "IT", "NL", "TR", "US"];

/// Trims and upper-cases, then requires one of [`SUPPORTED_COUNTRIES`].
pub fn parse_country(raw: &str) -> Result<Country, AppError> {
    let code = raw.trim().to_ascii_uppercase();
    if !SUPPORTED_COUNTRIES.contains(&code.as_str()) {
        return Err(invalid("choose one of the supported countries"));
    }
    Ok(Country(code))
}

/// The level that applies to a section: the stricter of its own and the profile's (FR-02.4).
pub fn effective_level(
    section: crate::PrivacyLevel,
    profile: crate::PrivacyLevel,
) -> crate::PrivacyLevel {
    section.max(profile)
}

/// The longest suspension a Moderator may give (FR-15.7); only an Admin goes further or leaves
/// the end open (FR-04.4).
pub const MODERATOR_MAX_SUSPENSION: time::Duration = time::Duration::days(30);
/// A suspension reason: 1–1000 characters after surrounding spaces (the table's check).
pub const SUSPENSION_REASON_MAX_CHARS: usize = 1000;

/// The trimmed reason, or `Validation`.
pub fn parse_suspension_reason(raw: &str) -> Result<&str, AppError> {
    let reason = raw.trim();
    let chars = reason.chars().count();
    if chars == 0 || chars > SUSPENSION_REASON_MAX_CHARS {
        return Err(invalid("the reason must be 1 to 1000 characters"));
    }
    Ok(reason)
}

/// Whether `by` may give a suspension ending at `ends_at` (`None`: indefinite) at `now`: the end
/// must lie ahead (`Validation`); a Moderator must give one at most 30 days ahead, only an Admin
/// may go further or leave it open (`Forbidden`); users never suspend (`Forbidden`).
pub fn check_suspension_end(
    by: kernel::Role,
    now: time::OffsetDateTime,
    ends_at: Option<time::OffsetDateTime>,
) -> Result<(), AppError> {
    use kernel::Role;
    if by < Role::Moderator {
        return Err(AppError::Forbidden);
    }
    if let Some(end) = ends_at
        && end <= now
    {
        return Err(invalid("the suspension must end in the future"));
    }
    if by == Role::Admin {
        return Ok(());
    }
    match ends_at {
        Some(end) if end <= now + MODERATOR_MAX_SUSPENSION => Ok(()),
        _ => Err(AppError::Forbidden),
    }
}

/// What a viewer browsing the site may see of an owner's section (spec §11.2, rules 1 and 3–5;
/// staff in the tools are handled before this).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Visible,
    Hidden,
    /// Visible only if the viewer and the owner are mutually matched (`matches_only`).
    IfMatched,
}

/// The owner always sees their own; a suspended owner and a block in either direction hide;
/// otherwise the effective level decides. A guest is never matched.
pub fn access(
    is_owner: bool,
    owner_suspended: bool,
    blocked: bool,
    level: crate::PrivacyLevel,
    is_guest: bool,
) -> Access {
    use crate::PrivacyLevel::{MatchesOnly, Private, Public};
    if is_owner {
        return Access::Visible;
    }
    if owner_suspended || blocked {
        return Access::Hidden;
    }
    match level {
        Public => Access::Visible,
        MatchesOnly if !is_guest => Access::IfMatched,
        MatchesOnly | Private => Access::Hidden,
    }
}

/// A passkey's name (spec §31): trimmed, 1–64 characters, no control characters.
pub fn parse_passkey_name(raw: &str) -> Result<String, AppError> {
    let name = raw.trim();
    let length = name.chars().count();
    if !(1..=64).contains(&length) || name.chars().any(char::is_control) {
        return Err(invalid("give the passkey a name of 1–64 characters"));
    }
    Ok(name.to_owned())
}

/// Passkey providers by AAGUID (the kind of authenticator), as listed by the community list
/// `passkeydeveloper/passkey-authenticator-aaguids`. With `none` attestation the AAGUID is not
/// checked by anyone: a name for the list, never a security decision (spec §31).
const PASSKEY_PROVIDERS: &[(&str, &str)] = &[
    (
        "ea9b8d66-4d01-1d21-3ce4-b6b48cb575d4",
        "Google Password Manager",
    ),
    ("adce0002-35bc-c60a-648b-0b25f1f05503", "Chrome on Mac"),
    ("fbfc3007-154e-4ecc-8c0b-6e020557d7bd", "iCloud Keychain"),
    ("dd4ec289-e01d-41c9-bb89-70fa845d4bf2", "iCloud Keychain"),
    ("08987058-cadc-4b81-b6e1-30de50dcbe96", "Windows Hello"),
    ("9ddd1817-af5a-4672-a2b9-3e3dd95000a9", "Windows Hello"),
    ("6028b017-b1d4-4c02-b4b3-afcdafc96bb2", "Windows Hello"),
    ("bada5566-a7aa-401f-bd96-45619a55120d", "1Password"),
    ("d548826e-79b4-db40-a3d8-11116f7e8349", "Bitwarden"),
    ("531126d6-e717-415c-9320-3d9aa6981239", "Dashlane"),
    ("53414d53-554e-4700-0000-000000000000", "Samsung Pass"),
    ("50726f74-6f6e-5061-7373-50726f746f6e", "Proton Pass"),
];

/// The provider of an authenticator kind, if it is a known one.
pub fn passkey_provider(aaguid: Uuid) -> Option<&'static str> {
    PASSKEY_PROVIDERS
        .iter()
        .find(|(id, _)| Uuid::parse_str(id).is_ok_and(|id| id == aaguid))
        .map(|(_, name)| *name)
}

/// The AAGUID in a registration's attestation object (CBOR `{fmt, attStmt, authData}`): bytes
/// 37–52 of the authenticator data when it carries attested credential data (flag `AT`).
/// `None` when there is none, when it is all zeros (it says nothing) or the input is not one.
pub fn aaguid_of(attestation_object: &[u8]) -> Option<Uuid> {
    const ATTESTED_CREDENTIAL: u8 = 0x40;
    let serde_cbor_2::Value::Map(map) = serde_cbor_2::from_slice(attestation_object).ok()? else {
        return None;
    };
    let serde_cbor_2::Value::Bytes(auth_data) =
        map.get(&serde_cbor_2::Value::Text("authData".to_owned()))?
    else {
        return None;
    };
    if auth_data.get(32)? & ATTESTED_CREDENTIAL == 0 {
        return None;
    }
    let aaguid = Uuid::from_slice(auth_data.get(37..53)?).ok()?;
    (!aaguid.is_nil()).then_some(aaguid)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn email(raw: &str) -> Email {
        parse_email(raw).unwrap()
    }

    fn username(raw: &str) -> Username {
        parse_username(raw).unwrap()
    }

    fn message(result: Result<(), AppError>) -> String {
        match result {
            Err(AppError::Validation(message)) => message,
            other => panic!("expected Validation, got {other:?}"),
        }
    }

    #[test]
    fn email_is_trimmed() {
        assert_eq!(email(" Ada@Solaris.TEST ").as_str(), "Ada@Solaris.TEST");
    }

    #[test]
    fn email_key_is_lowercase() {
        assert_eq!(email(" Ada@Solaris.TEST ").key(), "ada@solaris.test");
    }

    #[test]
    fn email_needs_one_at_and_a_dotted_domain() {
        for bad in [
            "a@b", "a@@b.c", "a b@c.d", "@b.c", "a@.c", "a@b.", "", "ab.c", "a@b c.d",
        ] {
            assert!(parse_email(bad).is_err(), "{bad:?}");
        }
        assert!(parse_email("a.b+c@sub.example.com").is_ok());
    }

    #[test]
    fn email_longer_than_254_is_rejected() {
        let long = format!("{}@example.com", "a".repeat(243));
        assert_eq!(long.len(), 255);
        assert!(parse_email(&long).is_err());
        assert!(parse_email(&long[1..]).is_ok());
    }

    #[test]
    fn username_is_lowercased() {
        assert_eq!(username("Ada_1").as_str(), "ada_1");
    }

    #[test]
    fn username_length_3_to_30() {
        assert!(parse_username("ab").is_err());
        assert!(parse_username("abc").is_ok());
        assert!(parse_username(&"a".repeat(30)).is_ok());
        assert!(parse_username(&"a".repeat(31)).is_err());
    }

    #[test]
    fn username_rejects_other_characters() {
        for bad in ["ada-1", "ada.1", "ğğğ", "ada 1", " ada"] {
            assert!(parse_username(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn a_google_username_comes_from_the_e_mail_local_part() {
        // Spec §8.3, plan "Session auth-google": [a-z0-9_] only, 3–30 characters.
        for (local, expected) in [
            ("ece", "ece"),
            ("Ece.Yilmaz", "ece_yilmaz"),
            ("Ece.Yılmaz+films", "ece_y_lmaz_films"),
            ("a..b--c", "a_b_c"),
            ("_x_", "x__"),
            ("a", "a__"),
            ("...", "user"),
            ("ğüş", "user"),
            (
                "0123456789012345678901234567890123456789",
                "012345678901234567890123456789",
            ),
        ] {
            let base = google_username_base(local);
            assert_eq!(base, expected, "{local:?}");
            assert!(parse_username(&base).is_ok(), "{base}");
        }
    }

    #[test]
    fn a_taken_google_username_gets_a_number() {
        assert_eq!(username_candidate("ece", 1), "ece");
        assert_eq!(username_candidate("ece", 2), "ece2");
        assert_eq!(username_candidate("ece", 13), "ece13");
        // The number replaces the end of a long name, so the total stays at 30.
        let long = "a".repeat(30);
        assert_eq!(username_candidate(&long, 1), long);
        assert_eq!(username_candidate(&long, 2), format!("{}2", "a".repeat(29)));
        assert_eq!(
            username_candidate(&long, 100),
            format!("{}100", "a".repeat(27))
        );
        for n in 1..200 {
            assert!(parse_username(&username_candidate("ab_", n)).is_ok());
        }
    }

    #[test]
    fn reserved_usernames_are_rejected() {
        assert!(parse_username("Admin").is_err());
        assert!(parse_username("solaris").is_err());
        assert!(RESERVED_USERNAMES.contains(&"support"));
    }

    #[test]
    fn password_shorter_than_10_is_rejected() {
        let msg = message(check_password(
            "Xq7!pL2#z",
            &email("a@b.test"),
            &username("ada"),
        ));
        assert!(msg.contains("10"), "{msg}");
    }

    #[test]
    fn password_longer_than_128_is_rejected() {
        let long = "correct horse battery staple ".repeat(5);
        assert!(long.chars().count() > 128);
        assert!(check_password(&long, &email("a@b.test"), &username("ada")).is_err());
    }

    #[test]
    fn password_length_counts_characters() {
        // 10 characters but 20 bytes: passes the length rule (zxcvbn may still refuse it).
        let msg = check_password(&"ğ".repeat(10), &email("a@b.test"), &username("ada"))
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
        assert!(!msg.contains("at least 10"), "{msg}");
        let nine = "ğ".repeat(9);
        assert!(
            message(check_password(&nine, &email("a@b.test"), &username("ada"))).contains("10")
        );
    }

    #[test]
    fn common_password_is_rejected_with_a_hint() {
        let msg = message(check_password(
            "password123",
            &email("a@b.test"),
            &username("ada"),
        ));
        assert!(!msg.is_empty());
    }

    #[test]
    fn password_containing_the_username_scores_low() {
        let result = check_password(
            "ada_lovelace1990",
            &email("ada@solaris.test"),
            &username("ada_lovelace"),
        );
        assert!(result.is_err());
    }

    #[test]
    fn strong_passphrase_is_accepted() {
        check_password(
            "correct horse battery staple",
            &email("a@b.test"),
            &username("ada"),
        )
        .unwrap();
    }

    fn country(raw: &str) -> Country {
        parse_country(raw).unwrap()
    }

    #[test]
    fn country_is_trimmed_and_upper_cased() {
        assert_eq!(country("DE").as_str(), "DE");
        assert_eq!(country(" de ").as_str(), "DE");
        assert_eq!(country("\tTr\n").as_str(), "TR");
    }

    #[test]
    fn only_the_supported_countries_are_accepted() {
        assert_eq!(
            SUPPORTED_COUNTRIES,
            ["DE", "ES", "FR", "GB", "IT", "NL", "TR", "US"]
        );
        for code in SUPPORTED_COUNTRIES {
            assert_eq!(country(code).as_str(), code);
        }
        for raw in ["BR", "XX", "UK", "", "T", "TUR", "1A"] {
            assert_eq!(
                message(parse_country(raw).map(drop)),
                "choose one of the supported countries",
                "{raw:?}"
            );
        }
    }

    /// FR-02.4: the stricter of the section's level and the profile's level applies.
    #[test]
    fn effective_level_is_the_stricter() {
        use crate::PrivacyLevel::{MatchesOnly, Private, Public};
        let cases = [
            (Public, Public, Public),
            (Public, MatchesOnly, MatchesOnly),
            (Public, Private, Private),
            (MatchesOnly, Public, MatchesOnly),
            (MatchesOnly, MatchesOnly, MatchesOnly),
            (MatchesOnly, Private, Private),
            (Private, Public, Private),
            (Private, MatchesOnly, Private),
            (Private, Private, Private),
        ];
        for (section, profile, expected) in cases {
            assert_eq!(
                effective_level(section, profile),
                expected,
                "{section:?} under {profile:?}"
            );
        }
    }

    #[test]
    fn access_follows_the_rules_in_order() {
        use crate::PrivacyLevel::{MatchesOnly, Private, Public};
        // The owner sees everything, also suspended, blocked (impossible) or private.
        assert_eq!(access(true, true, true, Private, false), Access::Visible);
        // A suspension or a block hides whatever the level.
        assert_eq!(access(false, true, false, Public, false), Access::Hidden);
        assert_eq!(access(false, false, true, Public, false), Access::Hidden);
        assert_eq!(
            access(false, false, true, MatchesOnly, false),
            Access::Hidden
        );
        // Levels.
        assert_eq!(access(false, false, false, Public, true), Access::Visible);
        assert_eq!(
            access(false, false, false, MatchesOnly, false),
            Access::IfMatched
        );
        assert_eq!(
            access(false, false, false, MatchesOnly, true),
            Access::Hidden
        );
        assert_eq!(access(false, false, false, Private, false), Access::Hidden);
    }

    #[test]
    fn suspension_ends_by_role() {
        use kernel::Role::{Admin, Moderator, User};
        use time::{Duration, OffsetDateTime};
        let now = OffsetDateTime::UNIX_EPOCH + Duration::days(20_000);
        let cap = now + MODERATOR_MAX_SUSPENSION;
        assert!(matches!(
            check_suspension_end(User, now, Some(now + Duration::days(1))),
            Err(AppError::Forbidden)
        ));
        assert!(matches!(
            check_suspension_end(Moderator, now, Some(now)),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            check_suspension_end(Admin, now, Some(now - Duration::seconds(1))),
            Err(AppError::Validation(_))
        ));
        assert!(check_suspension_end(Moderator, now, Some(cap)).is_ok());
        assert!(matches!(
            check_suspension_end(Moderator, now, Some(cap + Duration::nanoseconds(1))),
            Err(AppError::Forbidden)
        ));
        assert!(matches!(
            check_suspension_end(Moderator, now, None),
            Err(AppError::Forbidden)
        ));
        assert!(check_suspension_end(Admin, now, None).is_ok());
        assert!(check_suspension_end(Admin, now, Some(cap + Duration::days(365))).is_ok());
    }

    #[test]
    fn a_suspension_reason_is_one_to_a_thousand_characters() {
        assert_eq!(parse_suspension_reason("  spam  ").unwrap(), "spam");
        assert_eq!(
            parse_suspension_reason(&"ş".repeat(1000))
                .unwrap()
                .chars()
                .count(),
            1000
        );
        for bad in [String::new(), " \n\t ".to_owned(), "ş".repeat(1001)] {
            assert!(matches!(
                parse_suspension_reason(&bad),
                Err(AppError::Validation(_))
            ));
        }
    }

    // Passkeys (spec §31).

    #[test]
    fn passkey_names_are_trimmed_and_one_to_sixty_four_characters() {
        assert_eq!(parse_passkey_name("  MacBook Pro ").unwrap(), "MacBook Pro");
        let long = "ç".repeat(64);
        assert_eq!(parse_passkey_name(&long).unwrap(), long);
        for bad in [
            "",
            "  ",
            "Pixel\u{0}8",
            "a\tb",
            "line\nbreak",
            &"x".repeat(65),
        ] {
            assert!(
                matches!(parse_passkey_name(bad), Err(AppError::Validation(_))),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn known_aaguids_name_their_provider() {
        let gpm = Uuid::parse_str("ea9b8d66-4d01-1d21-3ce4-b6b48cb575d4").unwrap();
        assert_eq!(passkey_provider(gpm), Some("Google Password Manager"));
        let icloud = Uuid::parse_str("fbfc3007-154e-4ecc-8c0b-6e020557d7bd").unwrap();
        assert_eq!(passkey_provider(icloud), Some("iCloud Keychain"));
        let hello = Uuid::parse_str("08987058-cadc-4b81-b6e1-30de50dcbe96").unwrap();
        assert_eq!(passkey_provider(hello), Some("Windows Hello"));
        assert_eq!(passkey_provider(Uuid::nil()), None);
        assert_eq!(passkey_provider(Uuid::now_v7()), None);
    }

    /// An attestation object (`fmt: none`) whose authenticator data carries `aaguid`.
    fn attestation_object(flags: u8, aaguid: [u8; 16]) -> Vec<u8> {
        let mut auth_data = vec![0u8; 32];
        auth_data.push(flags);
        auth_data.extend_from_slice(&0u32.to_be_bytes());
        if flags & 0x40 != 0 {
            auth_data.extend_from_slice(&aaguid);
            auth_data.extend_from_slice(&[0, 1, 7]);
        }
        let value = serde_cbor_2::Value::Map(std::collections::BTreeMap::from([
            (
                serde_cbor_2::Value::Text("fmt".into()),
                serde_cbor_2::Value::Text("none".into()),
            ),
            (
                serde_cbor_2::Value::Text("authData".into()),
                serde_cbor_2::Value::Bytes(auth_data),
            ),
        ]));
        serde_cbor_2::to_vec(&value).unwrap()
    }

    #[test]
    fn the_aaguid_comes_from_the_attested_credential_data() {
        let gpm = Uuid::parse_str("ea9b8d66-4d01-1d21-3ce4-b6b48cb575d4").unwrap();
        assert_eq!(
            aaguid_of(&attestation_object(0x45, *gpm.as_bytes())),
            Some(gpm)
        );
        // All zeros (iCloud Keychain, most `none` attestations) says nothing.
        assert_eq!(aaguid_of(&attestation_object(0x45, [0; 16])), None);
        // No attested credential data, or no CBOR at all.
        assert_eq!(aaguid_of(&attestation_object(0x05, *gpm.as_bytes())), None);
        assert_eq!(aaguid_of(b"not cbor"), None);
        assert_eq!(aaguid_of(&[]), None);
    }
}
