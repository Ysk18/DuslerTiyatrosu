//! Pure business rules of the identity area: plain Rust, no database, HTTP or async.

use kernel::AppError;
use zxcvbn::Score;

use crate::{
    PasswordStrength, PreviewViewer, PrivacyPreview, PrivacySettings, Scope, UsernameProblem,
};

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

/// Characters of mailbox syntax (display names, angle brackets, comments, quoting, address
/// literals, lists): none of them is part of an address the app accepts.
const MAILBOX_SYNTAX: &[char] = &['<', '>', '(', ')', '[', ']', ',', ';', ':', '\\', '"'];

/// Trimmed, at most 254 characters, exactly one `@`, a non-empty local part, a domain with a dot
/// (not at either end), no whitespace or control characters, and only a bare address
/// (addr-spec) as the mailer reads it: mailbox syntax such as `Name <a@b.c>` is rejected, so the
/// stored string is the address mail is delivered to (SR-32, #285).
pub fn parse_email(raw: &str) -> Result<Email, AppError> {
    let email = raw.trim();
    let error = || invalid("enter an e-mail like name@example.com");
    let bad_char = |c: char| c.is_whitespace() || c.is_control() || MAILBOX_SYNTAX.contains(&c);
    if email.is_empty() || email.chars().count() > 254 || email.chars().any(bad_char) {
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
    email.parse::<lettre::Address>().map_err(|_| error())?;
    Ok(Email(email.to_owned()))
}

/// Lowercases, then requires 3–30 characters of `[a-z0-9_]` and a name that is not reserved.
pub fn parse_username(raw: &str) -> Result<Username, AppError> {
    check_username(raw).map_err(|problem| match problem {
        UsernameProblem::Reserved => invalid("that username is not available"),
        UsernameProblem::InvalidFormat | UsernameProblem::Taken => {
            invalid("use 3–30 lowercase letters, numbers or _")
        }
    })
}

/// [`parse_username`] with the reason instead of a message (BG-ID-01): `InvalidFormat` or
/// `Reserved`; never `Taken` (that needs the database).
pub fn check_username(raw: &str) -> Result<Username, UsernameProblem> {
    let username = raw.to_ascii_lowercase();
    let valid = (3..=30).contains(&username.len())
        && username
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    if !valid {
        return Err(UsernameProblem::InvalidFormat);
    }
    if RESERVED_USERNAMES.contains(&username.as_str()) {
        return Err(UsernameProblem::Reserved);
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
/// username as user inputs. The message carries zxcvbn's warning and first suggestion. The same
/// judgement as [`password_strength`], so the preview and the submit never disagree.
pub fn check_password(password: &str, email: &Email, username: &Username) -> Result<(), AppError> {
    let strength = password_strength(password, &[email.as_str(), username.as_str()]);
    match strength.reason {
        None if strength.ok => Ok(()),
        reason => Err(AppError::Validation(
            reason.unwrap_or_else(|| "password is too weak".to_owned()),
        )),
    }
}

/// How register, reset and change judge `password` (BG-ID-02): zxcvbn's score with `hints` as
/// user inputs, and whether it passes (10–128 characters, score at least 3) with the message the
/// submit's `422` gives. Over 128 characters zxcvbn does not run (cost bound): score 0.
pub fn password_strength(password: &str, hints: &[&str]) -> PasswordStrength {
    let refused = |score: u8, reason: &str| PasswordStrength {
        score,
        ok: false,
        reason: Some(reason.to_owned()),
    };
    let chars = password.chars().count();
    if chars > PASSWORD_MAX_CHARS {
        return refused(0, "use at most 128 characters");
    }
    let estimate = zxcvbn::zxcvbn(password, hints);
    let score = u8::from(estimate.score());
    if chars < PASSWORD_MIN_CHARS {
        return refused(score, "use at least 10 characters");
    }
    if estimate.score() >= Score::Three {
        return PasswordStrength {
            score,
            ok: true,
            reason: None,
        };
    }
    let words: Vec<String> = estimate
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
    if words.is_empty() {
        refused(score, "password is too weak")
    } else {
        refused(score, &words.join(" "))
    }
}

/// A country of "Where to watch" (FR-05.10): one of [`SUPPORTED_COUNTRIES`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountryCode(String);

impl CountryCode {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The countries a user can choose (ISO 3166-1 alpha-2, sorted). A short list to start with
/// (decided on #86); add a code here to offer another country.
pub const SUPPORTED_COUNTRIES: [&str; 8] = ["DE", "ES", "FR", "GB", "IT", "NL", "TR", "US"];

/// Trims and upper-cases, then requires one of [`SUPPORTED_COUNTRIES`].
pub fn parse_country(raw: &str) -> Result<CountryCode, AppError> {
    let code = raw.trim().to_ascii_uppercase();
    if !SUPPORTED_COUNTRIES.contains(&code.as_str()) {
        return Err(invalid("choose one of the supported countries"));
    }
    Ok(CountryCode(code))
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

/// What a kind of viewer would see of an owner with `settings` (BG-ID-06): [`access`] for a
/// viewer who is not the owner, with no block and an owner who is not suspended. `IfMatched` is
/// shown only to `Match`; a visitor is a guest.
pub fn preview(settings: &PrivacySettings, viewer: PreviewViewer) -> PrivacyPreview {
    let shown = |scope: Scope| {
        let level = effective_level(settings.level(scope), settings.profile);
        match access(false, false, false, level, viewer == PreviewViewer::Visitor) {
            Access::Visible => true,
            Access::Hidden => false,
            Access::IfMatched => viewer == PreviewViewer::Match,
        }
    };
    PrivacyPreview {
        viewer,
        profile: shown(Scope::Profile),
        diary: shown(Scope::Diary),
        reviews: shown(Scope::Reviews),
        lists: shown(Scope::Lists),
        watchlist: shown(Scope::Watchlist),
        stats: shown(Scope::Stats),
    }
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

    // --- BG-ID-01: username availability ------------------------------------------------

    #[test]
    fn check_username_reports_invalid_format() {
        let long = "a".repeat(31);
        for bad in ["ab", "a-b", long.as_str()] {
            assert_eq!(
                check_username(bad),
                Err(crate::UsernameProblem::InvalidFormat),
                "{bad}"
            );
        }
        assert_eq!(check_username("Ada_1").unwrap().as_str(), "ada_1");
    }

    #[test]
    fn check_username_reports_reserved() {
        assert_eq!(
            check_username("Admin"),
            Err(crate::UsernameProblem::Reserved)
        );
    }

    #[test]
    fn parse_username_messages_unchanged() {
        let message = |raw: &str| match parse_username(raw) {
            Err(AppError::Validation(message)) => message,
            other => panic!("expected Validation, got {other:?}"),
        };
        assert_eq!(message("a-b"), "use 3–30 lowercase letters, numbers or _");
        assert_eq!(message("admin"), "that username is not available");
    }

    // --- BG-ID-02: password strength -----------------------------------------------------

    #[test]
    fn strength_matches_check_password_on_a_table() {
        let ada = email("ada.lovelace@solaris.test");
        let name = username("ada");
        let long = "x".repeat(129);
        for password in [
            "short",
            "123456789",
            "password1234",
            "qwertyuiopasdf",
            "ada.lovelace@solaris.test",
            "correct horse battery staple",
            "purple elephant dances quietly",
            "Tr0ub4dor&3xyz",
            long.as_str(),
            "aaaaaaaaaaaaaaaa",
        ] {
            let strength = password_strength(password, &[ada.as_str(), name.as_str()]);
            let checked = check_password(password, &ada, &name);
            assert_eq!(strength.ok, checked.is_ok(), "{password}");
            match checked {
                Ok(()) => assert_eq!(strength.reason, None, "{password}"),
                Err(AppError::Validation(message)) => {
                    assert_eq!(
                        strength.reason.as_deref(),
                        Some(message.as_str()),
                        "{password}"
                    )
                }
                Err(other) => panic!("unexpected {other:?}"),
            }
            assert!(strength.score <= 4);
        }
    }

    #[test]
    fn over_128_chars_skips_scoring() {
        let strength = password_strength(&"correct horse ".repeat(10), &[]);
        assert_eq!(strength.score, 0);
        assert!(!strength.ok);
        assert_eq!(
            strength.reason.as_deref(),
            Some("use at most 128 characters")
        );
    }

    #[test]
    fn hints_lower_the_score() {
        let password = "ada.lovelace@x.io";
        let without = password_strength(password, &[]);
        let with = password_strength(password, &["ada.lovelace@x.io"]);
        assert!(with.score < without.score, "{without:?} {with:?}");
        assert!(!with.ok);
    }

    // --- BG-ID-06: privacy preview --------------------------------------------------------

    #[test]
    fn preview_table() {
        use crate::{PreviewViewer, PrivacyLevel, PrivacySettings};
        let levels = [
            PrivacyLevel::Public,
            PrivacyLevel::MatchesOnly,
            PrivacyLevel::Private,
        ];
        let viewers = [
            PreviewViewer::Visitor,
            PreviewViewer::LoggedIn,
            PreviewViewer::Match,
        ];
        // The oracle: who may see a level, written out by hand.
        let sees = |level: PrivacyLevel, viewer: PreviewViewer| match level {
            PrivacyLevel::Public => true,
            PrivacyLevel::MatchesOnly => viewer == PreviewViewer::Match,
            PrivacyLevel::Private => false,
        };
        for profile in levels {
            for section in levels {
                for viewer in viewers {
                    let settings = PrivacySettings {
                        profile,
                        diary: section,
                        reviews: section,
                        lists: section,
                        watchlist: section,
                        stats: section,
                        use_ratings_for_twins: true,
                    };
                    let shown = preview(&settings, viewer);
                    let row = format!("{profile:?} {section:?} {viewer:?}");
                    assert_eq!(shown.viewer, viewer, "{row}");
                    assert_eq!(shown.profile, sees(profile, viewer), "{row}");
                    let section_shown = sees(profile, viewer) && sees(section, viewer);
                    for (name, value) in [
                        ("diary", shown.diary),
                        ("reviews", shown.reviews),
                        ("lists", shown.lists),
                        ("watchlist", shown.watchlist),
                        ("stats", shown.stats),
                    ] {
                        assert_eq!(value, section_shown, "{row} {name}");
                    }
                }
            }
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
    fn email_must_be_a_bare_address_not_a_mailbox() {
        // SR-32 (#285): the mailer read these as mailboxes and delivered them to
        // victim@example.com, while uniqueness and the limits saw another string.
        for bad in [
            "<victim@example.com>",
            "a<victim@example.com>",
            "Victim <victim@example.com>",
            "\"victim\"@example.com",
            "\"a<b\"@example.com",
            "victim@example.com>",
            "a(comment)@example.com",
            "a,b@example.com",
            "a;b@example.com",
            "a:b@example.com",
            "a\\b@example.com",
            "a@[192.0.2.1]",
            "a@example.com]",
            "a\0b@example.com",
            "a\u{7f}@example.com",
            "a@exam\u{1}ple.com",
        ] {
            assert!(parse_email(bad).is_err(), "{bad:?}");
        }
        for good in [
            "ada@solaris.test",
            "a.b+c@sub.example.com",
            "o'brien_1-x@mail.example.org",
        ] {
            assert_eq!(email(good).as_str(), good);
        }
    }

    #[test]
    fn email_longer_than_254_is_rejected() {
        // The local part stops at 64 characters (RFC 5321), so the length comes from the domain.
        let address = |last_label: usize| {
            format!(
                "{}@{}.{}.{}.com",
                "a".repeat(64),
                "b".repeat(63),
                "c".repeat(63),
                "d".repeat(last_label)
            )
        };
        assert_eq!(address(58).len(), 255);
        assert!(parse_email(&address(58)).is_err());
        assert!(parse_email(&address(57)).is_ok());
        assert!(parse_email(&format!("{}@example.com", "a".repeat(65))).is_err());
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

    fn country(raw: &str) -> CountryCode {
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
}
