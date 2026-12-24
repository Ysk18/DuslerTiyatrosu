//! Rules of verified accounts (T-03): the application form and the status an applicant sees.
//! Pure, no IO.

use kernel::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Shortest and longest description, in characters after trimming (V8). Provisional.
pub(crate) const DESCRIPTION_CHARS: std::ops::RangeInclusive<usize> = 20..=500;

/// Longest supporting link, in characters (V8). Provisional.
pub(crate) const LINK_MAX_CHARS: usize = 500;

/// Longest rejection reason, in characters after trimming. Provisional.
pub(crate) const REASON_MAX_CHARS: usize = 500;

/// What kind of account applies for the blue tick (FR-03.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AccountType {
    FilmClub,
    IndependentCinema,
    Festival,
    Critic,
}

impl AccountType {
    /// The value stored in `identity.verification_requests.account_type`.
    pub(crate) fn as_db(self) -> &'static str {
        match self {
            Self::FilmClub => "film_club",
            Self::IndependentCinema => "independent_cinema",
            Self::Festival => "festival",
            Self::Critic => "critic",
        }
    }

    pub(crate) fn from_db(value: &str) -> Option<Self> {
        Some(match value {
            "film_club" => Self::FilmClub,
            "independent_cinema" => Self::IndependentCinema,
            "festival" => Self::Festival,
            "critic" => Self::Critic,
            _ => return None,
        })
    }
}

/// The status of an application as the applicant and the admin see it (FR-03.2, V6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum VerificationStatus {
    Pending,
    Approved,
    Rejected,
    /// Approved, then the blue tick was revoked by an admin (FR-03.5).
    Revoked,
}

impl VerificationStatus {
    /// The status of a stored row: `status` column and whether it was revoked.
    pub(crate) fn from_db(status: &str, revoked: bool) -> Option<Self> {
        Some(match (status, revoked) {
            ("pending", false) => Self::Pending,
            ("approved", false) => Self::Approved,
            ("approved", true) => Self::Revoked,
            ("rejected", false) => Self::Rejected,
            _ => return None,
        })
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
            Self::Revoked => "revoked",
        }
    }
}

/// A verification application as the user sends it (FR-03.1).
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct ApplicationForm {
    pub account_type: AccountType,
    /// Who the account is and why it should be verified; 20–500 characters after trimming.
    pub description: String,
    /// A page that supports the application (website, festival page, published reviews).
    pub link: String,
}

/// An [`ApplicationForm`] that passed [`validate`]: fields trimmed and checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ValidForm {
    pub(crate) account_type: AccountType,
    pub(crate) description: String,
    pub(crate) link: String,
}

/// Checks the form (V8, UC-03.1 E1). Every refusal is a sentence that starts with the field it
/// refuses, `Description` or `Link`: the clients mark that field by the first word and show the
/// sentence under it (#458). Keep that first word when changing a text.
pub(crate) fn validate(form: &ApplicationForm) -> Result<ValidForm, AppError> {
    let description = form.description.trim();
    let chars = description.chars().count();
    if !DESCRIPTION_CHARS.contains(&chars) {
        return Err(AppError::Validation(format!(
            "Description must be {}–{} characters.",
            DESCRIPTION_CHARS.start(),
            DESCRIPTION_CHARS.end()
        )));
    }
    if description
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        return Err(AppError::Validation(
            "Description can't contain special characters. Line breaks are fine.".into(),
        ));
    }

    let link = form.link.trim();
    if !is_web_link(link) {
        return Err(AppError::Validation(format!(
            "Link must be a full https:// address of at most {LINK_MAX_CHARS} characters."
        )));
    }

    Ok(ValidForm {
        account_type: form.account_type,
        description: description.to_owned(),
        link: link.to_owned(),
    })
}

/// Checks the admin's optional rejection reason: trimmed, empty means none, at most
/// [`REASON_MAX_CHARS`] characters, line breaks allowed but no other control characters.
pub(crate) fn validate_reason(reason: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(reason) = reason.map(str::trim).filter(|r| !r.is_empty()) else {
        return Ok(None);
    };
    if reason.chars().count() > REASON_MAX_CHARS {
        return Err(AppError::Validation(format!(
            "reason must be at most {REASON_MAX_CHARS} characters"
        )));
    }
    if reason.chars().any(|c| c.is_control() && c != '\n') {
        return Err(AppError::Validation(
            "reason must not contain control characters".into(),
        ));
    }
    Ok(Some(reason.to_owned()))
}

/// An absolute `http`/`https` link with a host name and nothing a browser could misread: no
/// spaces or control characters, and no user part (`https://real.org@evil.example` shows one
/// site and opens another). The server never fetches it; it is shown to admins only as a link.
fn is_web_link(link: &str) -> bool {
    if link.chars().count() > LINK_MAX_CHARS
        || link.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return false;
    }
    let lower = link.to_ascii_lowercase();
    // HTTPS only, like the other user links (FR-14.1): an admin opens it (review of #66).
    let Some(rest) = lower.strip_prefix("https://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.contains('@') {
        return false;
    }
    let host = match authority.rsplit_once(':') {
        Some((host, port)) if !port.is_empty() && port.chars().all(|c| c.is_ascii_digit()) => host,
        Some(_) => return false,
        None => authority,
    };
    host.contains('.')
        && host.split('.').all(|label| {
            !label.is_empty() && label.chars().all(|c| c.is_alphanumeric() || c == '-')
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form(description: &str, link: &str) -> ApplicationForm {
        ApplicationForm {
            account_type: AccountType::FilmClub,
            description: description.into(),
            link: link.into(),
        }
    }

    const ENOUGH: &str = "Kadraj Film Club, weekly screenings since 2019.";

    #[test]
    fn a_rejection_reason_is_optional_trimmed_and_limited() {
        assert_eq!(validate_reason(None).unwrap(), None);
        assert_eq!(validate_reason(Some("   ")).unwrap(), None);
        assert_eq!(
            validate_reason(Some(" The link does not mention the club.\n")).unwrap(),
            Some("The link does not mention the club.".into())
        );
        assert!(validate_reason(Some(&"ç".repeat(REASON_MAX_CHARS))).is_ok());
        assert!(validate_reason(Some(&"ç".repeat(REASON_MAX_CHARS + 1))).is_err());
        assert!(validate_reason(Some("Line one.\nLine two.")).is_ok());
        assert!(validate_reason(Some("Bell\u{7}")).is_err());
    }

    #[test]
    fn a_valid_form_is_trimmed() {
        let valid = validate(&form(
            &format!("  {ENOUGH}\n"),
            " https://kadraj.org/about ",
        ))
        .unwrap();
        assert_eq!(valid.description, ENOUGH);
        assert_eq!(valid.link, "https://kadraj.org/about");
        assert_eq!(valid.account_type, AccountType::FilmClub);
    }

    #[test]
    fn the_description_length_is_counted_in_characters_after_trimming() {
        assert!(validate(&form(&"ç".repeat(20), "https://a.org")).is_ok());
        // 20–500 on every platform (BG-SOC-06, UI-151).
        assert!(validate(&form(&"ç".repeat(500), "https://a.org")).is_ok());
        assert!(validate(&form(&"ç".repeat(501), "https://a.org")).is_err());
        assert!(validate(&form(&format!("   {}   ", "a".repeat(19)), "https://a.org")).is_err());
        assert!(validate(&form(&format!("  {}  ", "a".repeat(500)), "https://a.org")).is_ok());
        assert!(validate(&form("", "https://a.org")).is_err());
    }

    #[test]
    fn line_breaks_are_allowed_but_other_control_characters_are_not() {
        assert!(validate(&form(&format!("{ENOUGH}\n\tSecond line."), "https://a.org")).is_ok());
        assert!(validate(&form(&format!("{ENOUGH}\u{7}"), "https://a.org")).is_err());
    }

    #[test]
    fn only_plain_https_links_are_accepted() {
        for good in [
            "https://kadraj.org",
            "https://kadraj.org/club?id=3#top",
            "HTTPS://Festival.Example.com:8443/2026",
            "https://sinema.com.tr/kadıköy",
        ] {
            assert!(validate(&form(ENOUGH, good)).is_ok(), "{good}");
        }
        for bad in [
            "",
            "kadraj.org",
            "ftp://kadraj.org",
            "http://kadraj.org",
            "javascript:alert(1)",
            "https://",
            "https://localhost",
            "https://kadraj.org@evil.example",
            "https://user:pass@kadraj.org",
            "https://kadraj..org",
            "https://kadraj.org:port",
            "https://kad raj.org",
            "https://kadraj.org/\u{0}",
        ] {
            assert!(validate(&form(ENOUGH, bad)).is_err(), "{bad:?}");
        }
        let long = format!("https://a.org/{}", "x".repeat(LINK_MAX_CHARS));
        assert!(validate(&form(ENOUGH, &long)).is_err());
    }

    /// #458: the clients mark the field a refusal names first, and show the sentence under it.
    #[test]
    fn every_refusal_starts_with_the_field_it_refuses() {
        let message = |description: &str, link: &str| match validate(&form(description, link)) {
            Err(AppError::Validation(message)) => message,
            other => panic!("{other:?}"),
        };
        for (description, link) in [
            ("too short", "https://a.org"),
            (&*"a".repeat(501), "https://a.org"),
            (&*format!("{ENOUGH}\u{7}"), "https://a.org"),
        ] {
            let refused = message(description, link);
            assert!(refused.starts_with("Description "), "{refused}");
            assert!(refused.ends_with('.'), "{refused}");
        }
        for link in [
            "http://kadraj.org",
            "kadraj.org",
            "https://kadraj.org@evil.example",
        ] {
            let refused = message(ENOUGH, link);
            assert!(refused.starts_with("Link "), "{refused}");
            assert!(refused.ends_with('.'), "{refused}");
        }
    }

    #[test]
    fn stored_values_map_back() {
        for t in [
            AccountType::FilmClub,
            AccountType::IndependentCinema,
            AccountType::Festival,
            AccountType::Critic,
        ] {
            assert_eq!(AccountType::from_db(t.as_db()), Some(t));
        }
        assert_eq!(AccountType::from_db("studio"), None);
        assert_eq!(
            VerificationStatus::from_db("approved", true),
            Some(VerificationStatus::Revoked)
        );
        assert_eq!(VerificationStatus::from_db("rejected", true), None);
    }
}
