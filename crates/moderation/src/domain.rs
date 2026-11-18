//! Pure moderation rules: plain Rust text processing, no database, HTTP or async.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

// Content (FR-02.8)

/// A kind of content that moderation can screen, queue and remove.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ContentKind {
    /// The account and its profile texts (display name, bio, photo). The id is the `UserId`.
    User,
    /// A diary review (`profile`).
    Review,
    /// A custom list's title and description (`profile`).
    List,
    /// A room or private message (`chat`).
    Message,
    /// A room's name and description (`chat`).
    Room,
    /// A Movie Night (`screenings`).
    MovieNight,
    /// A Film Event (`screenings`).
    FilmEvent,
}

impl ContentKind {
    pub const ALL: [ContentKind; 7] = [
        Self::User,
        Self::Review,
        Self::List,
        Self::Message,
        Self::Room,
        Self::MovieNight,
        Self::FilmEvent,
    ];

    /// The `snake_case` name, as in JSON and in `DomainEvent::ContentRemoved`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Review => "review",
            Self::List => "list",
            Self::Message => "message",
            Self::Room => "room",
            Self::MovieNight => "movie_night",
            Self::FilmEvent => "film_event",
        }
    }
}

/// One piece of content. `id` is the owning area's own id (a `UserId` for `User`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
pub struct ContentRef {
    pub kind: ContentKind,
    pub id: Uuid,
}

/// Why a user reports something.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReportReason {
    Spam,
    Harassment,
    HateSpeech,
    SexualContent,
    Spoiler,
    Other,
}

/// Longest report comment, in characters.
pub const REPORT_COMMENT_MAX: usize = 500;

/// A report of a user or a content item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct NewReport {
    pub target: ContentRef,
    pub reason: ReportReason,
    /// Optional, at most 500 characters.
    pub comment: Option<String>,
}

// Filter (FR-15.1–FR-15.3)

/// What a word list entry does when it matches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordAction {
    Block,
    Flag,
}

/// Why a text was flagged or blocked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    BlockedWord,
    FlaggedWord,
    /// A link that does not use `https://`.
    InsecureLink,
    /// A link to a blocked domain or one of its subdomains.
    BlockedDomain,
}

impl Reason {
    /// The message shown to the author. It never repeats the matched word.
    pub fn message(self) -> &'static str {
        match self {
            Self::BlockedWord => "This text contains a word that is not allowed.",
            Self::FlaggedWord => "This text was sent to the moderators for review.",
            Self::InsecureLink => "Links must use https.",
            Self::BlockedDomain => "This text links to a blocked site.",
        }
    }

    fn blocks(self) -> bool {
        self != Self::FlaggedWord
    }
}

/// Result of checking a piece of user content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Store it.
    Allow,
    /// Store it and add it to the moderator queue.
    Flag(Vec<Reason>),
    /// Refuse it; nothing is stored.
    Block(Reason),
}

/// Word, spam and link filter. Runs in memory on every text (NFR-31).
#[derive(Debug, Clone, Default)]
pub struct Filter {
    words: HashMap<String, WordAction>,
    blocked_domains: Vec<String>,
    flag_only: bool,
}

impl Filter {
    /// `words` are matched as whole words, ignoring case. An entry is lower-cased like the text,
    /// so `İstanbul` and `IŞIK` match `istanbul` and `ışık`. A blocked domain also blocks its
    /// subdomains.
    pub fn new<W, S, D, T>(words: W, blocked_domains: D) -> Self
    where
        W: IntoIterator<Item = (S, WordAction)>,
        S: AsRef<str>,
        D: IntoIterator<Item = T>,
        T: AsRef<str>,
    {
        let mut entries = HashMap::new();
        for (word, action) in words {
            for form in lower_case_forms(word.as_ref().trim()) {
                if form.is_empty() {
                    continue;
                }
                // Two entries with the same form: block wins over flag.
                let entry = entries.entry(form).or_insert(action);
                if action == WordAction::Block {
                    *entry = WordAction::Block;
                }
            }
        }
        Self {
            words: entries,
            blocked_domains: blocked_domains
                .into_iter()
                .map(|domain| {
                    domain
                        .as_ref()
                        .trim()
                        .trim_start_matches("*.")
                        .trim_matches('.')
                        .to_lowercase()
                })
                .filter(|domain| !domain.is_empty())
                .collect(),
            flag_only: false,
        }
    }

    /// In flag-only mode nothing is blocked; every match is flagged instead (FR-15.2).
    pub fn flag_only(mut self, on: bool) -> Self {
        self.flag_only = on;
        self
    }

    pub fn check(&self, text: &str) -> Verdict {
        let mut reasons = Vec::new();
        let mut add = |reason| {
            if !reasons.contains(&reason) {
                reasons.push(reason);
            }
        };

        let mut lookup = |form: &str| match self.words.get(form) {
            Some(WordAction::Block) => add(Reason::BlockedWord),
            Some(WordAction::Flag) => add(Reason::FlaggedWord),
            None => {}
        };
        for word in text.split(|c: char| !c.is_alphanumeric()) {
            if word.is_empty() {
                continue;
            }
            // Most words are already lower case: look them up without allocating (NFR-31).
            if !word.chars().any(char::is_uppercase) {
                lookup(word);
                continue;
            }
            for form in lower_case_forms(word) {
                lookup(&form);
            }
        }
        for token in text.split_whitespace() {
            if let Err(reason) = self.check_token(token) {
                add(reason);
            }
        }

        let first_block = reasons.iter().copied().find(|reason| reason.blocks());
        match first_block {
            _ if reasons.is_empty() => Verdict::Allow,
            Some(reason) if !self.flag_only => Verdict::Block(reason),
            _ => Verdict::Flag(reasons),
        }
    }

    /// The link rule for a field that must hold one URL, such as a ticket link.
    pub fn check_link(&self, url: &str) -> Result<(), Reason> {
        let url = url.trim().to_lowercase();
        if url.contains(char::is_whitespace) {
            return Err(Reason::InsecureLink);
        }
        let rest = url.strip_prefix("https://").ok_or(Reason::InsecureLink)?;
        self.check_host(&host(rest))
    }

    /// The link rule alone over a whole text, without the word lists. Used for report comments,
    /// which may have to quote the words they report.
    pub fn check_links(&self, text: &str) -> Result<(), Reason> {
        text.split_whitespace()
            .try_for_each(|token| self.check_token(token))
    }

    /// Checks every link in one whitespace-separated piece of text. A link may start anywhere in
    /// it, as in `Trailer:https://…` or `[x](https://…)`.
    fn check_token(&self, token: &str) -> Result<(), Reason> {
        let token = token.to_lowercase();
        for (at, _) in token.match_indices("://") {
            let before = &token[..at];
            let scheme_start = before
                .char_indices()
                .rfind(|&(_, c)| !(c.is_ascii_alphanumeric() || c == '+' || c == '-'))
                .map_or(0, |(i, c)| i + c.len_utf8());
            if &before[scheme_start..] != "https" {
                return Err(Reason::InsecureLink);
            }
            self.check_host(&host(&token[at + 3..]))?;
        }
        for scheme in UNSAFE_SCHEMES {
            if starts_at_word(&token, scheme).next().is_some() {
                return Err(Reason::InsecureLink);
            }
        }
        for at in starts_at_word(&token, "www.") {
            self.check_host(&host(&token[at..]))?;
        }
        Ok(())
    }

    fn check_host(&self, host: &str) -> Result<(), Reason> {
        let host = host.trim_end_matches('.');
        if host.is_empty() {
            return Err(Reason::InsecureLink);
        }
        let blocked = self.blocked_domains.iter().any(|domain| {
            host == domain
                || host
                    .strip_suffix(domain.as_str())
                    .is_some_and(|sub| sub.ends_with('.'))
        });
        if blocked {
            Err(Reason::BlockedDomain)
        } else {
            Ok(())
        }
    }
}

/// Schemes that run code or read local files. Refused wherever a word starts with them.
const UNSAFE_SCHEMES: [&str; 4] = ["javascript:", "data:", "vbscript:", "file:"];

/// Dots that browsers read as `.` in a host name (ideographic, fullwidth, halfwidth).
const OTHER_DOTS: [char; 3] = ['\u{3002}', '\u{FF0E}', '\u{FF61}'];

/// Byte offsets where `needle` starts a word in `token`: at the start, or after a character that
/// is not a letter or digit. `metadata:` is not `data:`.
fn starts_at_word<'a>(token: &'a str, needle: &'a str) -> impl Iterator<Item = usize> + 'a {
    token.match_indices(needle).map(|(at, _)| at).filter(|&at| {
        !token[..at]
            .chars()
            .next_back()
            .is_some_and(char::is_alphanumeric)
    })
}

/// The host of a URL without its scheme, as a browser opens it: no path, query, user info or
/// port. A backslash ends the host as `/` does, `%xx` is decoded, other dots become `.`, and
/// characters that cannot be in a host (`)`, `,`, `"`) end it.
fn host(rest: &str) -> String {
    let authority = rest.split(['/', '?', '#', '\\']).next().unwrap_or_default();
    let host_port = authority.rsplit('@').next().unwrap_or_default();
    let raw: &str = host_port
        .split(|c: char| {
            !(c.is_alphanumeric() || matches!(c, '.' | '-' | '_' | '%') || OTHER_DOTS.contains(&c))
        })
        .next()
        .unwrap_or_default();
    percent_decode(raw)
        .replace(OTHER_DOTS, ".")
        .to_lowercase()
        .trim_end_matches('.')
        .to_owned()
}

/// Decodes `%xx` escapes; an invalid escape is kept as it is.
fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes
            .get(i + 1..i + 3)
            .and_then(|pair| std::str::from_utf8(pair).ok())
            .and_then(|pair| u8::from_str_radix(pair, 16).ok());
        match (bytes[i], hex) {
            (b'%', Some(byte)) => {
                out.push(byte);
                i += 3;
            }
            (byte, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The lower-case forms of `word` that are compared with the lists: the Turkish one (`I` → `ı`,
/// `İ` → `i`) and the default one (`I` → `i`). An upper-case word can be either language, so
/// both are tried; a lower-case `ı` and `i` stay different.
fn lower_case_forms(word: &str) -> Vec<String> {
    if word.is_empty() {
        return Vec::new();
    }
    let mut default = word.to_lowercase();
    if default.contains('\u{307}') {
        default = default.replace('\u{307}', "");
    }
    if !word.contains(['I', 'İ']) {
        return vec![default];
    }
    let mut turkish = String::with_capacity(word.len());
    for c in word.chars() {
        match c {
            'I' => turkish.push('ı'),
            'İ' => turkish.push('i'),
            c => turkish.extend(c.to_lowercase()),
        }
    }
    if turkish == default {
        vec![default]
    } else {
        vec![default, turkish]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filter() -> Filter {
        Filter::new(
            [
                ("yasakli", WordAction::Block),
                ("supheli", WordAction::Flag),
            ],
            ["blocked.example"],
        )
    }

    // Words (FR-15.1)

    #[test]
    fn clean_text_is_allowed() {
        assert_eq!(filter().check("What a great film!"), Verdict::Allow);
    }

    #[test]
    fn a_block_word_blocks_in_any_case() {
        assert_eq!(
            filter().check("bu YASAKLI bir söz"),
            Verdict::Block(Reason::BlockedWord)
        );
    }

    #[test]
    fn a_flag_word_flags() {
        assert_eq!(
            filter().check("biraz supheli"),
            Verdict::Flag(vec![Reason::FlaggedWord])
        );
    }

    #[test]
    fn a_block_wins_over_a_flag() {
        assert_eq!(
            filter().check("supheli ve yasakli"),
            Verdict::Block(Reason::BlockedWord)
        );
    }

    #[test]
    fn only_whole_words_match() {
        assert_eq!(filter().check("yasaklilar listesi"), Verdict::Allow);
    }

    #[test]
    fn turkish_capitals_match_both_ways() {
        let filter = Filter::new(
            [("istanbul", WordAction::Block), ("ılık", WordAction::Block)],
            [""; 0],
        );
        assert_eq!(
            filter.check("İSTANBUL"),
            Verdict::Block(Reason::BlockedWord)
        );
        assert_eq!(filter.check("ILIK"), Verdict::Block(Reason::BlockedWord));
    }

    #[test]
    fn word_list_entries_are_lower_cased_like_the_text() {
        let filter = Filter::new(
            [("İstanbul", WordAction::Block), ("IŞIK", WordAction::Block)],
            [""; 0],
        );
        assert_eq!(
            filter.check("istanbul"),
            Verdict::Block(Reason::BlockedWord)
        );
        assert_eq!(filter.check("ışık"), Verdict::Block(Reason::BlockedWord));
    }

    #[test]
    fn dotless_and_dotted_i_stay_different_in_lower_case() {
        let filter = Filter::new([("kir", WordAction::Block)], [""; 0]);
        assert_eq!(filter.check("kır çiçekleri"), Verdict::Allow);
    }

    // Flag-only mode (FR-15.2)

    #[test]
    fn flag_only_mode_turns_every_block_into_a_flag() {
        let filter = filter().flag_only(true);
        assert_eq!(
            filter.check("yasakli http://x.example"),
            Verdict::Flag(vec![Reason::BlockedWord, Reason::InsecureLink])
        );
    }

    // Links in text (FR-15.3)

    #[test]
    fn an_https_link_to_another_domain_is_allowed() {
        assert_eq!(
            filter().check("trailer: https://youtube.com/watch?v=1"),
            Verdict::Allow
        );
    }

    #[test]
    fn links_without_https_are_blocked() {
        for text in [
            "see http://site.example",
            "ftp://files.example/x",
            "click javascript:alert(1)",
            "data:text/html,hi",
        ] {
            assert_eq!(
                filter().check(text),
                Verdict::Block(Reason::InsecureLink),
                "{text}"
            );
        }
    }

    #[test]
    fn a_link_to_a_blocked_domain_or_its_subdomain_is_blocked() {
        for text in [
            "https://blocked.example/win",
            "HTTPS://WWW.Blocked.Example.",
            "(https://a.blocked.example)",
        ] {
            assert_eq!(
                filter().check(text),
                Verdict::Block(Reason::BlockedDomain),
                "{text}"
            );
        }
    }

    #[test]
    fn a_domain_that_only_ends_with_the_same_letters_is_not_blocked() {
        assert_eq!(filter().check("https://notblocked.example"), Verdict::Allow);
    }

    #[test]
    fn a_time_or_a_label_with_a_colon_is_not_a_link() {
        assert_eq!(filter().check("Note: starts at 20:30"), Verdict::Allow);
    }

    #[test]
    fn an_https_link_glued_to_a_label_or_markdown_is_allowed() {
        for text in [
            "Trailer:https://youtube.com/watch?v=1",
            "[trailer](https://youtube.com/watch?v=1)",
        ] {
            assert_eq!(filter().check(text), Verdict::Allow, "{text}");
        }
    }

    #[test]
    fn a_link_inside_a_token_is_still_checked() {
        for (text, reason) in [
            ("see:http://site.example", Reason::InsecureLink),
            ("şu://site.example", Reason::InsecureLink),
            ("[click](javascript:alert(1))", Reason::InsecureLink),
            ("look,data:text/html,hi", Reason::InsecureLink),
            ("[x](https://blocked.example)", Reason::BlockedDomain),
            ("see,www.blocked.example", Reason::BlockedDomain),
            (
                "https://good.example,https://blocked.example",
                Reason::BlockedDomain,
            ),
        ] {
            assert_eq!(filter().check(text), Verdict::Block(reason), "{text}");
        }
    }

    #[test]
    fn a_scheme_word_inside_another_word_is_not_a_link() {
        for text in ["metadata:none", "awww.example is cute"] {
            assert_eq!(filter().check(text), Verdict::Allow, "{text}");
        }
    }

    #[test]
    fn a_backslash_cannot_hide_a_blocked_host() {
        let text = "https://blocked.example\\@good.example/";
        assert_eq!(filter().check(text), Verdict::Block(Reason::BlockedDomain));
        assert_eq!(filter().check_link(text), Err(Reason::BlockedDomain));
    }

    #[test]
    fn an_encoded_host_is_compared_as_the_browser_opens_it() {
        for url in [
            "https://blocked%2Eexample/",
            "https://blocked%2eexample/",
            "https://%62locked.example/",
            "https://blocked\u{3002}example/",
            "https://blocked\u{FF0E}example/",
            "https://blocked\u{FF61}example/",
        ] {
            assert_eq!(
                filter().check(url),
                Verdict::Block(Reason::BlockedDomain),
                "{url}"
            );
            assert_eq!(
                filter().check_link(url),
                Err(Reason::BlockedDomain),
                "{url}"
            );
        }
    }

    // Report comments (FR-02.8)

    #[test]
    fn the_links_only_check_ignores_words() {
        let filter = filter();
        assert_eq!(filter.check_links("he wrote yasakli to me"), Ok(()));
        assert_eq!(filter.check_links("see https://good.example"), Ok(()));
        assert_eq!(
            filter.check_links("go to http://site.example"),
            Err(Reason::InsecureLink)
        );
        assert_eq!(
            filter.check_links("go to https://blocked.example"),
            Err(Reason::BlockedDomain)
        );
    }

    // Link fields (FR-14.1, FR-15.3)

    #[test]
    fn a_link_field_must_be_https_with_a_host() {
        let filter = filter();
        assert_eq!(filter.check_link("https://tickets.example/e/1"), Ok(()));
        assert_eq!(
            filter.check_link("http://tickets.example"),
            Err(Reason::InsecureLink)
        );
        assert_eq!(filter.check_link("https://"), Err(Reason::InsecureLink));
        assert_eq!(
            filter.check_link("tickets.example"),
            Err(Reason::InsecureLink)
        );
    }

    #[test]
    fn a_link_field_cannot_hide_a_blocked_host() {
        let filter = filter();
        for url in [
            "https://good.example@blocked.example/",
            "https://blocked.example:443/x",
            "https://sub.blocked.example?x=1",
        ] {
            assert_eq!(filter.check_link(url), Err(Reason::BlockedDomain), "{url}");
        }
    }

    // Reasons

    #[test]
    fn a_reason_message_never_repeats_the_matched_word() {
        for reason in [
            Reason::BlockedWord,
            Reason::FlaggedWord,
            Reason::InsecureLink,
            Reason::BlockedDomain,
        ] {
            assert!(!reason.message().contains("yasakli"));
            assert!(!reason.message().is_empty());
        }
    }

    // Content kinds

    #[test]
    fn content_kinds_use_snake_case_names() {
        assert_eq!(ContentKind::MovieNight.as_str(), "movie_night");
        assert_eq!(ContentKind::List.as_str(), "list");
        assert_eq!(
            serde_json::to_string(&ContentKind::FilmEvent).unwrap(),
            "\"film_event\""
        );
        assert_eq!(ContentKind::ALL.len(), 7);
    }
}
