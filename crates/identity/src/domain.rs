//! Pure business rules of the identity area: plain Rust, no database, HTTP or async.

use kernel::AppError;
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

/// A country of "Where to watch" (FR-05.10): an assigned ISO 3166-1 alpha-2 code, upper case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Country(String);

impl Country {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The 249 officially assigned ISO 3166-1 alpha-2 codes, sorted. User-assigned codes (`AA`,
/// `QM`–`QZ`, `XA`–`XZ`, `ZZ`, so also `XK`) and reserved ones (`UK`, `EU`) are not countries
/// that providers report, so catalog would show nothing for them (#75).
pub const ISO_3166_ALPHA2: [&str; 249] = [
    "AD", "AE", "AF", "AG", "AI", "AL", "AM", "AO", "AQ", "AR", "AS", "AT", "AU", "AW", "AX", "AZ",
    "BA", "BB", "BD", "BE", "BF", "BG", "BH", "BI", "BJ", "BL", "BM", "BN", "BO", "BQ", "BR", "BS",
    "BT", "BV", "BW", "BY", "BZ", "CA", "CC", "CD", "CF", "CG", "CH", "CI", "CK", "CL", "CM", "CN",
    "CO", "CR", "CU", "CV", "CW", "CX", "CY", "CZ", "DE", "DJ", "DK", "DM", "DO", "DZ", "EC", "EE",
    "EG", "EH", "ER", "ES", "ET", "FI", "FJ", "FK", "FM", "FO", "FR", "GA", "GB", "GD", "GE", "GF",
    "GG", "GH", "GI", "GL", "GM", "GN", "GP", "GQ", "GR", "GS", "GT", "GU", "GW", "GY", "HK", "HM",
    "HN", "HR", "HT", "HU", "ID", "IE", "IL", "IM", "IN", "IO", "IQ", "IR", "IS", "IT", "JE", "JM",
    "JO", "JP", "KE", "KG", "KH", "KI", "KM", "KN", "KP", "KR", "KW", "KY", "KZ", "LA", "LB", "LC",
    "LI", "LK", "LR", "LS", "LT", "LU", "LV", "LY", "MA", "MC", "MD", "ME", "MF", "MG", "MH", "MK",
    "ML", "MM", "MN", "MO", "MP", "MQ", "MR", "MS", "MT", "MU", "MV", "MW", "MX", "MY", "MZ", "NA",
    "NC", "NE", "NF", "NG", "NI", "NL", "NO", "NP", "NR", "NU", "NZ", "OM", "PA", "PE", "PF", "PG",
    "PH", "PK", "PL", "PM", "PN", "PR", "PS", "PT", "PW", "PY", "QA", "RE", "RO", "RS", "RU", "RW",
    "SA", "SB", "SC", "SD", "SE", "SG", "SH", "SI", "SJ", "SK", "SL", "SM", "SN", "SO", "SR", "SS",
    "ST", "SV", "SX", "SY", "SZ", "TC", "TD", "TF", "TG", "TH", "TJ", "TK", "TL", "TM", "TN", "TO",
    "TR", "TT", "TV", "TW", "TZ", "UA", "UG", "UM", "US", "UY", "UZ", "VA", "VC", "VE", "VG", "VI",
    "VN", "VU", "WF", "WS", "YE", "YT", "ZA", "ZM", "ZW",
];

/// Trims and upper-cases, then requires two ASCII letters that form an assigned code. A
/// well-formed but unassigned code (`XX`) is refused too: catalog would silently show nothing.
pub fn parse_country(raw: &str) -> Result<Country, AppError> {
    let code = raw.trim().to_ascii_uppercase();
    if code.len() != 2 || !code.bytes().all(|b| b.is_ascii_uppercase()) {
        return Err(invalid("use a two-letter ISO 3166-1 country code"));
    }
    if ISO_3166_ALPHA2.binary_search(&code.as_str()).is_err() {
        return Err(invalid("unknown country code"));
    }
    Ok(Country(code))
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
    fn unassigned_country_codes_are_rejected() {
        // Well-formed but not assigned: user-assigned (XX, XK, AA), reserved (UK, EU), withdrawn (YU).
        for code in ["XX", "XK", "AA", "UK", "EU", "YU", "ZZ"] {
            assert_eq!(
                message(parse_country(code).map(drop)),
                "unknown country code",
                "{code}"
            );
        }
    }

    #[test]
    fn malformed_country_codes_are_rejected() {
        for raw in ["", " ", "T", "TUR", "T1", "12", "ÇA", "D E", "tr-TR"] {
            assert_eq!(
                message(parse_country(raw).map(drop)),
                "use a two-letter ISO 3166-1 country code",
                "{raw:?}"
            );
        }
    }

    #[test]
    fn the_country_list_is_the_249_assigned_codes() {
        assert_eq!(ISO_3166_ALPHA2.len(), 249);
        assert!(
            ISO_3166_ALPHA2.windows(2).all(|pair| pair[0] < pair[1]),
            "sorted and unique"
        );
        assert!(
            ISO_3166_ALPHA2
                .iter()
                .all(|code| code.len() == 2 && code.bytes().all(|b| b.is_ascii_uppercase()))
        );
        for code in ["TR", "DE", "US", "GB", "SS", "BQ", "CW", "SX", "AX"] {
            assert_eq!(country(code).as_str(), code);
        }
    }
}
