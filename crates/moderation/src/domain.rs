//! Pure moderation rules: plain Rust text processing, no database, HTTP or async.

use std::collections::HashMap;

use kernel::{AppError, RoomId, UserId};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::{IntoParams, ToSchema};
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

    /// The kind named by [`Self::as_str`].
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == name)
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

impl ReportReason {
    pub const ALL: [ReportReason; 6] = [
        Self::Spam,
        Self::Harassment,
        Self::HateSpeech,
        Self::SexualContent,
        Self::Spoiler,
        Self::Other,
    ];

    /// The `snake_case` name, as in JSON and in the database.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Spam => "spam",
            Self::Harassment => "harassment",
            Self::HateSpeech => "hate_speech",
            Self::SexualContent => "sexual_content",
            Self::Spoiler => "spoiler",
            Self::Other => "other",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|reason| reason.as_str() == name)
    }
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

/// What a word list entry does when it matches. In JSON and in the database: `block`, `flag`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum WordAction {
    /// The text is refused with a reason.
    Block,
    /// The text is published and sent to the queue.
    Flag,
}

impl WordAction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Block => "block",
            Self::Flag => "flag",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "block" => Some(Self::Block),
            "flag" => Some(Self::Flag),
            _ => None,
        }
    }

    /// As the screens write it ("Flag").
    pub fn label(self) -> &'static str {
        match self {
            Self::Block => "Block",
            Self::Flag => "Flag",
        }
    }
}

/// The word lists (W-MOD-06 tabs). In JSON and in the database: `en`, `tr`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum WordList {
    En,
    Tr,
}

impl WordList {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Tr => "tr",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "en" => Some(Self::En),
            "tr" => Some(Self::Tr),
            _ => None,
        }
    }

    /// As the screens write it ("English").
    pub fn name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Tr => "Turkish",
        }
    }
}

/// The longest word list entry, in characters (W1).
pub const ENTRY_MAX_CHARS: usize = 60;
/// The most words in one entry (W1); the filter looks for phrases up to this length.
pub const ENTRY_MAX_WORDS: usize = 4;
/// The most entries in one word list, and the most blocked domains (W4).
pub const LIST_MAX_ENTRIES: i64 = 2_000;

/// W1: the key that tells two entries of `list` apart. Its words, lower-cased the list's way
/// (Turkish: `I` → `ı`, `İ` → `i`), joined by one space; `Casino` and `casino` have one key.
pub fn word_key(list: WordList, entry: &str) -> Result<String, AppError> {
    let entry = entry.trim();
    if entry.chars().any(char::is_control) {
        return Err(AppError::Validation(
            "A word or phrase can't hold special characters.".into(),
        ));
    }
    if entry.chars().count() > ENTRY_MAX_CHARS {
        return Err(AppError::Validation(format!(
            "A word or phrase can be at most {ENTRY_MAX_CHARS} characters."
        )));
    }
    let words: Vec<&str> = words_of(entry).collect();
    if words.is_empty() {
        return Err(AppError::Validation(
            "Type a word or phrase with letters or digits.".into(),
        ));
    }
    if words.len() > ENTRY_MAX_WORDS {
        return Err(AppError::Validation(format!(
            "A phrase can be at most {ENTRY_MAX_WORDS} words."
        )));
    }
    let lowered: Vec<String> = words
        .iter()
        .map(|word| match list {
            WordList::Tr => turkish_lower(word),
            WordList::En => default_lower(word),
        })
        .collect();
    if too_common_entry(list, entry) {
        return Err(too_common_refusal());
    }
    Ok(lowered.join(" "))
}

/// Whether `entry` would match almost every text (SR-02): one of the forms the filter matches
/// has only common or very short words. The filter tries the list's lower case and the default
/// one (`phrase_forms`), so `BIR` on the Turkish list is `bır` and also `bir` (#422 review).
pub fn too_common_entry(list: WordList, entry: &str) -> bool {
    let words: Vec<&str> = words_of(entry.trim()).collect();
    !words.is_empty()
        && words.iter().all(|word| {
            let own = match list {
                WordList::Tr => turkish_lower(word),
                WordList::En => default_lower(word),
            };
            too_common(&own) || lower_case_forms(word).iter().any(|form| too_common(form))
        })
}

/// The refusal of an entry that is too common (SR-02).
pub fn too_common_refusal() -> AppError {
    AppError::Validation(
        "This entry is too common: it would match almost every text. Use a longer word or a phrase with one."
            .into(),
    )
}

/// The fewest characters a word needs to stand alone as an entry (SR-02).
pub const ENTRY_MIN_WORD_CHARS: usize = 3;

/// Words in nearly every Turkish or English text, film talk included, lower case. An entry of
/// only these (or of words under [`ENTRY_MIN_WORD_CHARS`]) would flag almost every private
/// message into the queue or refuse almost every text (SR-02, #255).
const COMMON_WORDS: &[&str] = &[
    // Turkish
    "acaba", "ama", "ancak", "artık", "aslında", "bana", "bazı", "belki", "ben", "beni", "benim",
    "bile", "bir", "biraz", "birçok", "biri", "birkaç", "biz", "bize", "bizi", "bizim", "böyle",
    "bu", "buna", "bunu", "bunun", "burada", "bütün", "çok", "çünkü", "daha", "değil", "diye",
    "film", "filmi", "filmin", "gece", "gibi", "göre", "hem", "hep", "hepsi", "her", "hiç", "için",
    "ile", "ise", "işte", "kadar", "kendi", "kim", "kimse", "mı", "mi", "mu", "mü", "nasıl", "ne",
    "neden", "nerede", "o", "olan", "olarak", "oldu", "olduğu", "olsun", "on", "ona", "onu",
    "onun", "orada", "öyle", "sadece", "sana", "sen", "seni", "senin", "siz", "size", "sizi",
    "şey", "şimdi", "şu", "şunu", "tamam", "tüm", "var", "ve", "veya", "ya", "yani", "yok",
    "zaten", // English
    "about", "after", "all", "also", "and", "any", "are", "because", "been", "but", "can", "could",
    "did", "does", "film", "films", "for", "from", "get", "good", "had", "has", "have", "her",
    "him", "his", "how", "just", "like", "more", "movie", "movies", "night", "not", "now", "one",
    "only", "our", "out", "really", "see", "she", "some", "than", "that", "the", "their", "them",
    "then", "there", "they", "this", "too", "very", "was", "watch", "were", "what", "when",
    "which", "who", "will", "with", "would", "yes", "you", "your",
];

fn too_common(word: &str) -> bool {
    word.chars().count() < ENTRY_MIN_WORD_CHARS || COMMON_WORDS.contains(&word)
}

/// W3: a blocked domain as staff type it: `example.com` or `*.example.com`, without scheme,
/// path, port or user info. Stored in the ASCII form browsers resolve (UTS-46, SR-49):
/// lower case, `bücher.example` as `xn--bcher-kva.example`, fullwidth letters as ASCII.
pub fn parse_domain(input: &str) -> Result<String, AppError> {
    let refused = || {
        AppError::Validation("Enter a domain like example.com, without https:// or a path.".into())
    };
    let trimmed = input.trim();
    let domain = trimmed.strip_prefix("*.").unwrap_or(trimmed);
    if domain.contains(['/', ':', '@', '%']) || domain.contains(char::is_whitespace) {
        return Err(refused());
    }
    let ascii = to_ascii_host(domain).ok_or_else(refused)?;
    let domain = ascii.strip_suffix('.').unwrap_or(&ascii);
    if domain.is_empty() || domain.len() > 253 || !domain.contains('.') {
        return Err(refused());
    }
    let label_ok = |label: &str| {
        !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    };
    if !domain.split('.').all(label_ok) {
        return Err(refused());
    }
    Ok(domain.to_owned())
}

/// Why a text was flagged or blocked. In JSON and in the database: `blocked_word`,
/// `flagged_word`, `insecure_link`, `blocked_domain`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    BlockedWord,
    FlaggedWord,
    /// A link that does not use `https://`.
    InsecureLink,
    /// A link to a blocked domain or one of its subdomains.
    BlockedDomain,
}

impl Reason {
    pub const ALL: [Reason; 4] = [
        Self::BlockedWord,
        Self::FlaggedWord,
        Self::InsecureLink,
        Self::BlockedDomain,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::BlockedWord => "blocked_word",
            Self::FlaggedWord => "flagged_word",
            Self::InsecureLink => "insecure_link",
            Self::BlockedDomain => "blocked_domain",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|reason| reason.as_str() == name)
    }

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

/// How a word list entry matched a text (#467): a single word as a whole word, or a phrase as
/// consecutive whole words (W2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MatchHow {
    WholeWord,
    Phrase,
}

impl MatchHow {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::WholeWord => "whole_word",
            Self::Phrase => "phrase",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "whole_word" => Some(Self::WholeWord),
            "phrase" => Some(Self::Phrase),
            _ => None,
        }
    }
}

/// The word list entry a filter flag matched, as it was when the flag was made (#467). Stored
/// with the flag, so a later change of the list does not rewrite it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct FlagMatch {
    /// `null` for a filter built without lists (tests).
    pub list: Option<WordList>,
    /// The entry as it is written on the list.
    pub entry: String,
    pub how: MatchHow,
    pub action: WordAction,
}

/// What one lower-case form of the lists stands for: the entry that decides it.
#[derive(Debug, Clone)]
struct WordHit {
    action: WordAction,
    list: Option<WordList>,
    entry: String,
}

/// Word, spam and link filter. Runs in memory on every text (NFR-31).
#[derive(Debug, Clone, Default)]
pub struct Filter {
    /// Lower-case forms of every entry; a phrase's words are joined by one space.
    words: HashMap<String, WordHit>,
    /// The most words in one entry: 1 when there is no phrase.
    longest_entry: usize,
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
        Self::build(
            words
                .into_iter()
                .map(|(word, action)| (None, word.as_ref().to_owned(), action)),
            blocked_domains,
        )
    }

    /// [`Self::new`] with each entry's list, so a flag can name the list it matched (#467).
    pub fn from_lists<W, S, D, T>(words: W, blocked_domains: D) -> Self
    where
        W: IntoIterator<Item = (WordList, S, WordAction)>,
        S: AsRef<str>,
        D: IntoIterator<Item = T>,
        T: AsRef<str>,
    {
        Self::build(
            words
                .into_iter()
                .map(|(list, word, action)| (Some(list), word.as_ref().to_owned(), action)),
            blocked_domains,
        )
    }

    fn build<D, T>(
        words: impl IntoIterator<Item = (Option<WordList>, String, WordAction)>,
        blocked_domains: D,
    ) -> Self
    where
        D: IntoIterator<Item = T>,
        T: AsRef<str>,
    {
        let mut entries: HashMap<String, WordHit> = HashMap::new();
        let mut longest_entry = 1;
        for (list, word, action) in words {
            let parts: Vec<&str> = words_of(&word).collect();
            if parts.is_empty() {
                continue;
            }
            longest_entry = longest_entry.max(parts.len());
            for form in phrase_forms(&parts) {
                let hit = WordHit {
                    action,
                    list,
                    entry: word.clone(),
                };
                // Two entries with the same form: block wins over flag.
                match entries.get_mut(&form) {
                    None => {
                        entries.insert(form, hit);
                    }
                    Some(kept) if kept.action != WordAction::Block => *kept = hit,
                    Some(_) => {}
                }
            }
        }
        Self {
            words: entries,
            longest_entry,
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

        self.each_hit(text, |hit, _| match hit.action {
            WordAction::Block => add(Reason::BlockedWord),
            WordAction::Flag => add(Reason::FlaggedWord),
        });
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

    /// The word list entries `text` matches, each once (#467): the single words in the text's
    /// order, then the phrases. What a flag stores so the queue can say why it was raised; links
    /// and spam patterns name no entry.
    pub fn matches(&self, text: &str) -> Vec<FlagMatch> {
        let mut found: Vec<FlagMatch> = Vec::new();
        self.each_hit(text, |hit, phrase| {
            let seen = found
                .iter()
                .any(|kept| kept.list == hit.list && kept.entry == hit.entry);
            if !seen {
                found.push(FlagMatch {
                    list: hit.list,
                    entry: hit.entry.clone(),
                    how: if phrase {
                        MatchHow::Phrase
                    } else {
                        MatchHow::WholeWord
                    },
                    action: hit.action,
                });
            }
        });
        found
    }

    /// Calls `found` for every list entry `text` matches, single words first, then phrases
    /// (`true`); an entry matched twice is passed twice.
    fn each_hit(&self, text: &str, mut found: impl FnMut(&WordHit, bool)) {
        let mut lookup = |form: &str, phrase: bool| {
            if let Some(hit) = self.words.get(form) {
                found(hit, phrase);
            }
        };
        for word in words_of(text) {
            // Most words are already lower case: look them up without allocating (NFR-31).
            if !word.chars().any(char::is_uppercase) {
                lookup(word, false);
                continue;
            }
            for form in lower_case_forms(word) {
                lookup(&form, false);
            }
        }
        // Phrases (W2): consecutive whole words, only when the lists have one.
        if self.longest_entry > 1 {
            let words: Vec<&str> = words_of(text).collect();
            for start in 0..words.len() {
                let longest = self.longest_entry.min(words.len() - start);
                for count in 2..=longest {
                    for form in phrase_forms(&words[start..start + count]) {
                        lookup(&form, true);
                    }
                }
            }
        }
    }

    /// The link rule for a field that must hold one URL, such as a ticket link.
    pub fn check_link(&self, url: &str) -> Result<(), Reason> {
        let url = url.trim().to_lowercase();
        if url.contains(char::is_whitespace) {
            return Err(Reason::InsecureLink);
        }
        let rest = url.strip_prefix("https://").ok_or(Reason::InsecureLink)?;
        self.check_hosts(rest)?;
        // A user part shows one name and opens another: `https://tickets.example@evil.example`.
        let authority = rest.split(['/', '?', '#', '\\']).next().unwrap_or_default();
        if authority.contains('@') {
            return Err(Reason::InsecureLink);
        }
        Ok(())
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
            self.check_hosts(&token[at + 3..])?;
        }
        for scheme in UNSAFE_SCHEMES {
            if starts_at_word(&token, scheme).next().is_some() {
                return Err(Reason::InsecureLink);
            }
        }
        for at in starts_at_word(&token, "www.") {
            self.check_hosts(&token[at..])?;
        }
        Ok(())
    }

    /// Both readings of the host after `rest` (#417 review): blocked when either is.
    fn check_hosts(&self, rest: &str) -> Result<(), Reason> {
        self.check_host(&host(rest).ok_or(Reason::InsecureLink)?)?;
        match wide_host(rest) {
            Some(wide) => self.check_host(&wide),
            None => Ok(()),
        }
    }

    fn check_host(&self, host: &str) -> Result<(), Reason> {
        let host = host.trim_end_matches('.');
        if host.is_empty() {
            return Err(Reason::InsecureLink);
        }
        let blocked = self
            .blocked_domains
            .iter()
            .any(|domain| host_is_under(host, domain));
        if blocked {
            Err(Reason::BlockedDomain)
        } else {
            Ok(())
        }
    }
}

/// The hosts of every link in `text`, lower case, in order and without repeats, read the way
/// the link rule reads them (`Filter::check_token`). The linked content index keeps them, so a
/// domain blocked later finds the content that links to it (FR-15.4).
pub fn link_hosts(text: &str) -> Vec<String> {
    let mut hosts: Vec<String> = Vec::new();
    let mut add = |found: String| {
        if !found.is_empty() && !hosts.contains(&found) {
            hosts.push(found);
        }
    };
    for token in text.split_whitespace() {
        let token = token.to_lowercase();
        for (at, _) in token.match_indices("://") {
            add(host(&token[at + 3..]).unwrap_or_default());
            add(wide_host(&token[at + 3..]).unwrap_or_default());
        }
        for at in starts_at_word(&token, "www.") {
            add(host(&token[at..]).unwrap_or_default());
            add(wide_host(&token[at..]).unwrap_or_default());
        }
    }
    hosts
}

/// Whether `host` is `domain` or one of its subdomains: the blocked-domain rule.
pub fn host_is_under(host: &str, domain: &str) -> bool {
    host == domain
        || host
            .strip_suffix(domain)
            .is_some_and(|sub| sub.ends_with('.'))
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

/// Characters UTS-46 removes from a host name (soft hyphen, zero-width space, word joiner,
/// variation selectors, byte order mark, …): `bl\u{AD}ocked.example` opens `blocked.example`,
/// so they do not end the host (SR-49). The zero-width joiners are kept for the conversion to
/// judge.
fn kept_in_host(c: char) -> bool {
    matches!(c,
        '\u{AD}' | '\u{34F}' | '\u{180B}'..='\u{180F}' | '\u{200B}'..='\u{200D}'
        | '\u{2060}' | '\u{2064}' | '\u{FE00}'..='\u{FE0F}' | '\u{FEFF}'
        | '\u{1BCA0}'..='\u{1BCA3}' | '\u{E0100}'..='\u{E01EF}')
}

/// The host of a URL without its scheme, as a browser opens it: no path, query, user info or
/// port. A backslash ends the host as `/` does, `%xx` is decoded, and characters that cannot be
/// in a host (`)`, `,`, `"`) end it. The result is the ASCII form browsers resolve (UTS-46,
/// SR-49): fullwidth letters and other dots mapped, ignored characters dropped, other scripts
/// as punycode. `None` when the host is not a valid name, which browsers refuse to open.
fn host(rest: &str) -> Option<String> {
    let authority = rest.split(['/', '?', '#', '\\']).next().unwrap_or_default();
    let host_port = authority.rsplit('@').next().unwrap_or_default();
    let raw: &str = host_port
        .split(|c: char| {
            !(c.is_alphanumeric()
                || matches!(c, '.' | '-' | '_' | '%')
                || OTHER_DOTS.contains(&c)
                || kept_in_host(c))
        })
        .next()
        .unwrap_or_default();
    let decoded = percent_decode(raw).replace(OTHER_DOTS, ".");
    if decoded.is_empty() {
        return Some(String::new());
    }
    to_ascii_host(&decoded).map(|ascii| ascii.trim_end_matches('.').to_owned())
}

/// The host as [`host`] reads it, cut only at ASCII characters that cannot be in a host (a
/// port's `:`, `)`, `,`, `"`, …), so every other character reaches the UTS-46 conversion: a
/// list of characters browsers ignore or map always misses some (#417 review: U+2061, a
/// fullwidth hyphen, a decomposed `ü`). `None` when that form is not a valid name; then only
/// [`host`]'s form is checked, so text after a link in the same word is not refused for it.
fn wide_host(rest: &str) -> Option<String> {
    let authority = rest.split(['/', '?', '#', '\\']).next().unwrap_or_default();
    let host_port = authority.rsplit('@').next().unwrap_or_default();
    let raw: &str = host_port
        .split(|c: char| {
            c.is_ascii() && !(c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '%'))
        })
        .next()
        .unwrap_or_default();
    let decoded = percent_decode(raw);
    if decoded.is_empty() {
        return None;
    }
    to_ascii_host(&decoded).map(|ascii| ascii.trim_end_matches('.').to_owned())
}

/// UTS-46 ToASCII as the URL standard runs it (forbidden code points refused); `None` when it
/// fails or the name is empty.
fn to_ascii_host(name: &str) -> Option<String> {
    idna::domain_to_ascii_cow(name.as_bytes(), idna::AsciiDenyList::URL)
        .ok()
        .map(|ascii| ascii.into_owned())
        .filter(|ascii| !ascii.is_empty())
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

/// `word` lower-cased the default way, without the dot `İ` leaves (`İ` → `i`).
fn default_lower(word: &str) -> String {
    let lowered = word.to_lowercase();
    if lowered.contains('\u{307}') {
        lowered.replace('\u{307}', "")
    } else {
        lowered
    }
}

/// `word` lower-cased the Turkish way: `I` → `ı`, `İ` → `i`.
fn turkish_lower(word: &str) -> String {
    let mut lowered = String::with_capacity(word.len());
    for c in word.chars() {
        match c {
            'I' => lowered.push('ı'),
            'İ' => lowered.push('i'),
            c => lowered.extend(c.to_lowercase()),
        }
    }
    lowered
}

/// The whole words of `text`: runs of letters and digits.
fn words_of(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
}

/// Every lower-case form of the phrase `words`, its words joined by one space. Most words have
/// one form; an upper-case `I` or `İ` gives two (see [`lower_case_forms`]).
fn phrase_forms(words: &[&str]) -> Vec<String> {
    let mut forms = vec![String::new()];
    for (n, word) in words.iter().enumerate() {
        let word_forms = lower_case_forms(word);
        let mut next = Vec::with_capacity(forms.len() * word_forms.len());
        for form in &forms {
            for word_form in &word_forms {
                let mut joined = form.clone();
                if n > 0 {
                    joined.push(' ');
                }
                joined.push_str(word_form);
                next.push(joined);
            }
        }
        forms = next;
    }
    forms
}

/// The lower-case forms of `word` that are compared with the lists: the Turkish one (`I` → `ı`,
/// `İ` → `i`) and the default one (`I` → `i`). An upper-case word can be either language, so
/// both are tried; a lower-case `ı` and `i` stay different.
fn lower_case_forms(word: &str) -> Vec<String> {
    if word.is_empty() {
        return Vec::new();
    }
    let default = default_lower(word);
    if !word.contains(['I', 'İ']) {
        return vec![default];
    }
    let turkish = turkish_lower(word);
    if turkish == default {
        vec![default]
    } else {
        vec![default, turkish]
    }
}

// Queue (FR-15.5)

/// Items per queue page.
pub const QUEUE_PAGE: usize = 50;

/// The messages before and after a reported one that the item panel shows (BG-STAFF-05,
/// SEC-MOD-08). A private conversation shows none: its source gives the target only.
pub const PANEL_AROUND: u8 = 3;

/// Reports one user may send per hour (SEC-MOD-01).
pub const REPORTS_PER_HOUR: u32 = 20;

/// Decisions one staff member may make per hour (SR-19): enough for a long queue session, too
/// few to clear or remove the whole queue in a burst.
pub const DECISIONS_PER_HOUR: u32 = 100;

/// Which open items to list. Without `kind`, every kind; `after` is the `next` of the page
/// before.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct QueueQuery {
    /// Only items of this kind.
    pub kind: Option<ContentKind>,
    /// The id of the last item of the previous page.
    pub after: Option<Uuid>,
    /// Only items with at least one signal of this source.
    pub source: Option<QueueSource>,
    /// Only items with at least one report of this reason.
    pub report_reason: Option<ReportReason>,
    /// Only items with at least one filter flag of this reason.
    pub filter_reason: Option<Reason>,
}

/// Where a queue item's signals come from (W-MOD-01 Source menu; BG-STAFF-03).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum QueueSource {
    /// Users' reports.
    Reports,
    /// The content filter's flags (words, links, blocked domains).
    Filter,
    /// Room moderators' spoiler marks (`user` items, FR-15.12).
    SpoilerMarks,
}

/// One page of open items, oldest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct QueuePage {
    pub items: Vec<QueueItem>,
    /// Pass as `after` for the next page; `null` on the last page.
    pub next: Option<Uuid>,
    /// Open items matching `kind`, `source` and the reasons, all pages together.
    pub total: u64,
}

/// A user as the moderation tools show them (W-MOD-01 panel, W-MOD-04 header; BG-STAFF-04,
/// BG-STAFF-07).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ModeratedUser {
    pub id: Uuid,
    /// Current username.
    pub username: String,
    /// `null`: no display name set, or the profile is hidden from this staff viewer.
    pub display_name: Option<String>,
    /// `null`: no photo, or hidden from this staff viewer.
    pub photo_version: Option<String>,
    pub role: identity::UserRole,
    #[serde(with = "time::serde::rfc3339")]
    pub joined_at: OffsetDateTime,
    /// Removal decisions about this user's content; on a queue item, the item itself is not
    /// counted.
    pub removals: i64,
    /// Suspensions ever given (from identity).
    pub suspensions: i64,
    pub suspended_now: bool,
}

/// What surrounds an open item's content (W-MOD-01 panel; BG-STAFF-05).
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct ItemContext {
    /// Messages and rooms.
    pub room: Option<ContextRoomView>,
    /// Messages: oldest first, the reported one marked `target`. Empty otherwise.
    pub around: Vec<ContextMessage>,
    /// Reviews.
    pub review: Option<ReviewContext>,
    /// Movie Nights and Film Events (#468): when it takes place and how many take part. `null` in
    /// a private conversation, whose room is named only by its kind.
    pub screening: Option<ScreeningContext>,
}

/// When a reported Movie Night or Film Event takes place (W-MOD-01, #468).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ScreeningContext {
    #[serde(with = "time::serde::rfc3339")]
    pub starts_at: OffsetDateTime,
    /// A night's participants, an event's people going.
    pub participants: i64,
}

/// The room of a message or room item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ContextRoomView {
    pub id: Uuid,
    pub kind: ContextRoomKind,
    /// `null` for a private conversation.
    pub name: Option<String>,
}

/// What kind of room a context room is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ContextRoomKind {
    Public,
    Private,
    Direct,
}

/// A message around the reported one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ContextMessage {
    pub id: Uuid,
    /// `null`: a card whose creator deleted their account.
    pub author_id: Option<Uuid>,
    /// Current username; `null` with `author_id`.
    pub author_name: Option<String>,
    #[serde(with = "time::serde::rfc3339")]
    pub sent_at: OffsetDateTime,
    /// Plain text; `null` for a card or a deleted message.
    pub text: Option<String>,
    pub deleted: bool,
    pub removed: bool,
    /// The reported message.
    pub target: bool,
}

/// The film, rating and spoiler mark of a reported review.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct ReviewContext {
    pub diary_entry_id: Uuid,
    pub film_id: i64,
    pub film_title: String,
    pub release_year: Option<i32>,
    /// Stars of that log (half steps); `null`: not rated.
    pub rating: Option<f32>,
    pub spoiler: bool,
    #[schema(format = Date)]
    pub watched_on: String,
}

/// An open queue item: every report and flag on one target (FR-15.5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct QueueItem {
    pub id: Uuid,
    pub target: ContentRef,
    /// `null` after the author deleted the account; `author_name` stays.
    pub author_id: Option<Uuid>,
    pub author_name: String,
    /// The newest copy of the content.
    pub text: String,
    /// Distinct, in the order they first arrived.
    pub report_reasons: Vec<ReportReason>,
    /// Distinct, in the order they first arrived.
    pub filter_reasons: Vec<Reason>,
    pub report_count: i64,
    pub flag_count: i64,
    /// Counted spoiler marks of a `user` item's author (FR-15.12, contract K6).
    pub spoiler_mark_count: i64,
    #[serde(with = "time::serde::rfc3339")]
    pub opened_at: OffsetDateTime,
    /// The newest report or flag.
    #[serde(with = "time::serde::rfc3339")]
    pub updated_at: OffsetDateTime,
    /// The author's current username, for links; `null` after the account was deleted.
    pub author_username: Option<String>,
    /// `message` and `room` items: the room; `null` for other kinds or when it is gone.
    pub room: Option<ContextRoomView>,
    /// `review` items: the diary entry the review belongs to; `null` for other kinds or when
    /// gone.
    pub diary_entry_id: Option<Uuid>,
}

/// A queue item with its reports, flags and spoiler marks, oldest first. Reporters and room
/// moderators are shown only here, on a staff route (FR-02.8, FR-15.12).
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct QueueItemDetail {
    pub item: QueueItem,
    pub reports: Vec<QueueReport>,
    pub flags: Vec<QueueFlag>,
    /// Only on a `user` item: the author's counted spoiler marks (FR-15.12).
    pub spoiler_marks: Vec<QueueSpoilerMark>,
    /// The author now; `null` after the account was deleted (`item.author_name` stays).
    pub author: Option<ModeratedUser>,
    /// What surrounds the content, while the item is open: `null` for closed items and for
    /// kinds without context (users, lists).
    pub context: Option<ItemContext>,
}

/// One counted spoiler mark of a `user` item's author, as `chat` handed it over (FR-15.12,
/// contract K6). Shown even after the author deleted the message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct QueueSpoilerMark {
    pub message_id: Uuid,
    pub room_id: Uuid,
    /// The room's name when the mark was handed over.
    pub room_name: String,
    /// The message as the room moderator saw it. Plain text.
    pub text: String,
    /// `null` after the room moderator deleted the account; `marked_by_name` stays.
    pub marked_by: Option<Uuid>,
    pub marked_by_name: String,
    #[serde(with = "time::serde::rfc3339")]
    pub marked_at: OffsetDateTime,
}

/// One counted spoiler mark of a user, as `chat` hands it to
/// [`ModerationService::spoiler_marks`](crate::ModerationService::spoiler_marks) (contract K6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpoilerMark {
    pub message: Uuid,
    pub room: RoomId,
    pub room_name: String,
    /// The message text. `chat` keeps the text of deleted messages, so a deleted message still
    /// arrives with its text.
    pub text: String,
    /// `None` after the room moderator deleted their account.
    pub marked_by: Option<UserId>,
    pub marked_at: OffsetDateTime,
}

/// The text of a `user` queue item that spoiler marks opened. A report on the profile later
/// replaces it with the profile, as for any item (contract §5).
pub const SPOILER_ITEM_TEXT: &str = "Room moderators marked messages of this user as spoilers.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct QueueReport {
    /// `null` after the reporter deleted the account; `reporter_name` stays.
    pub reporter_id: Option<Uuid>,
    pub reporter_name: String,
    pub reason: ReportReason,
    /// Plain text: show it without making links clickable.
    pub comment: Option<String>,
    /// The content as the reporter saw it.
    pub text: String,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct QueueFlag {
    pub reasons: Vec<Reason>,
    /// The text that was flagged.
    pub text: String,
    /// The word list entries it matched, as they were then (#467). Empty for a flag of links
    /// or spam patterns only, and for flags stored before matches were kept.
    pub matches: Vec<FlagMatch>,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
}

/// `items` without repeats, in the order they first appear.
pub(crate) fn distinct_in_order<T: PartialEq>(items: impl IntoIterator<Item = T>) -> Vec<T> {
    let mut seen = Vec::new();
    for item in items {
        if !seen.contains(&item) {
            seen.push(item);
        }
    }
    seen
}

/// What a decision does with a queue item (FR-15.6, design D2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum DecisionAction {
    /// The content stays.
    Dismiss,
    /// The content is hidden from everyone except staff.
    Remove,
}

impl DecisionAction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dismiss => "dismiss",
            Self::Remove => "remove",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        [Self::Dismiss, Self::Remove]
            .into_iter()
            .find(|action| action.as_str() == name)
    }
}

/// The reason as the author reads it in the removal notice (FR-12.2): the reason's label,
/// then the moderator's details, e.g. "Spam. Ticket spam.".
pub fn removal_notice(reason: ReportReason, details: Option<&str>) -> String {
    let label = match reason {
        ReportReason::Spam => "Spam",
        ReportReason::Harassment => "Harassment",
        ReportReason::HateSpeech => "Hate speech",
        ReportReason::SexualContent => "Sexual content",
        ReportReason::Spoiler => "Spoiler",
        ReportReason::Other => "Breaks the community rules",
    };
    match details {
        Some(details) => format!("{label}. {details}"),
        None => format!("{label}."),
    }
}

/// Longest explanation for the author, in characters (D3).
pub const DECISION_DETAILS_MAX: usize = 500;
/// Longest suspension a Moderator gives from the queue, in days (FR-15.7).
pub const QUEUE_SUSPENSION_MAX_DAYS: u16 = 30;

/// A staff member's decision on a queue item (`POST /api/moderation/queue/{id}/decision`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, ToSchema)]
pub struct DecisionInput {
    pub action: DecisionAction,
    /// Required to remove or to suspend; the author sees it.
    pub reason: Option<ReportReason>,
    /// Optional explanation for the author, at most 500 characters.
    pub details: Option<String>,
    /// Also suspends the author for this many days (1–30, FR-15.7).
    pub suspend_days: Option<u16>,
}

/// D3: the decision's own rules, before anything is stored. Returns the trimmed details.
pub fn check_decision(input: &DecisionInput) -> Result<Option<String>, AppError> {
    let needs_reason = input.action == DecisionAction::Remove || input.suspend_days.is_some();
    if needs_reason && input.reason.is_none() {
        return Err(AppError::Validation(
            "Choose a reason. The author sees it.".into(),
        ));
    }
    if let Some(days) = input.suspend_days
        && !(1..=QUEUE_SUSPENSION_MAX_DAYS).contains(&days)
    {
        return Err(AppError::Validation(
            "A suspension from the queue lasts 1 to 30 days.".into(),
        ));
    }
    let details = input
        .details
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty());
    if details.is_some_and(|text| text.chars().count() > DECISION_DETAILS_MAX) {
        return Err(AppError::Validation(
            "The details can be at most 500 characters.".into(),
        ));
    }
    Ok(details.map(str::to_owned))
}

/// A recorded decision (FR-15.8). Staff see it; the author sees the reason with the notice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct Decision {
    pub id: Uuid,
    pub item_id: Uuid,
    pub action: DecisionAction,
    pub reason: Option<ReportReason>,
    pub details: Option<String>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub suspended_until: Option<OffsetDateTime>,
    /// `null` after the staff member's account was deleted; the name stays (ADR 0020).
    pub decided_by: Option<Uuid>,
    pub decided_by_name: String,
    #[serde(with = "time::serde::rfc3339")]
    pub decided_at: OffsetDateTime,
    /// Set once an Admin restored the removed content (SR-19); `null` otherwise.
    #[serde(with = "time::serde::rfc3339::option")]
    pub restored_at: Option<OffsetDateTime>,
    /// The Admin who restored it, kept after their account is deleted (ADR 0020).
    pub restored_by_name: Option<String>,
}

/// Decisions, items and reports per history page (FR-15.8).
pub const HISTORY_PAGE: usize = 50;

/// `before` is the `next` of the page before; without it, the newest page.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct HistoryQuery {
    pub before: Option<Uuid>,
}

/// A decision with the content it was about, as staff read it in a user's history (W-MOD-04).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct DecisionEntry {
    pub decision: Decision,
    pub target: ContentRef,
    /// The author's name when the item was opened; it outlives the account (ADR 0020).
    pub author_name: String,
    /// The content as it was when staff decided.
    pub text: String,
}

/// A word or phrase staff add to a list (W-MOD-06).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, ToSchema)]
pub struct NewWord {
    pub list: WordList,
    /// One to four words, at most 60 characters (design W1).
    pub word: String,
    pub action: WordAction,
}

/// A new action for a list entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
pub struct WordChange {
    pub action: WordAction,
}

/// One word list entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct WordEntry {
    pub id: Uuid,
    pub list: WordList,
    /// As staff typed it.
    pub word: String,
    pub action: WordAction,
    /// `null` after that account was deleted; the name stays (ADR 0020).
    pub added_by: Option<Uuid>,
    pub added_by_name: String,
    #[serde(with = "time::serde::rfc3339")]
    pub added_at: OffsetDateTime,
}

/// A whole word list, newest first (at most [`LIST_MAX_ENTRIES`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct WordListPage {
    pub list: WordList,
    pub entries: Vec<WordEntry>,
}

/// The `list` of `GET /api/moderation/words`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct WordListQuery {
    /// `en` or `tr`.
    pub list: WordList,
}

/// A domain staff block (W-MOD-07).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, ToSchema)]
pub struct NewBlockedDomain {
    /// `example.com`, without `https://` or a path; subdomains are included (design W3).
    pub domain: String,
}

/// One blocked domain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct BlockedDomain {
    pub domain: String,
    pub added_by: Option<Uuid>,
    pub added_by_name: String,
    #[serde(with = "time::serde::rfc3339")]
    pub added_at: OffsetDateTime,
    /// Stored content is still being searched for links to it (FR-15.4, W-MOD-07
    /// `.scanning-existing-content`).
    pub scanning: bool,
    /// How many items that search added to the queue.
    pub scan_queued: i64,
}

/// Every blocked domain, newest first (at most [`LIST_MAX_ENTRIES`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct BlockedDomainList {
    pub entries: Vec<BlockedDomain>,
}

/// The filter's mode (W-MOD-08).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ModerationSettings {
    /// Nothing is refused; every match is flagged instead (FR-15.2).
    pub flag_only: bool,
    /// Who changed the mode last; `null` before anyone did.
    pub changed_by_name: Option<String>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub changed_at: Option<OffsetDateTime>,
}

/// An Admin's change of the mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
pub struct SettingsChange {
    pub flag_only: bool,
}

/// One page of a user's history, newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct DecisionPage {
    pub decisions: Vec<DecisionEntry>,
    /// Pass as `before` for the next (older) page; `null` on the last page.
    pub next: Option<Uuid>,
    /// The user whose history this is (W-MOD-04 header). `removals` counts all removal
    /// decisions.
    pub user: ModeratedUser,
}

/// One queue item of a content item, open or closed, with its decision (W-MOD-05).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ItemHistory {
    pub item: QueueItem,
    #[serde(with = "time::serde::rfc3339::option")]
    pub closed_at: Option<OffsetDateTime>,
    /// `null` while the item is open.
    pub decision: Option<Decision>,
}

/// Where a report stands for its reporter (FR-15.8): never the decision itself (D7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReportStatus {
    Open,
    Reviewed,
}

/// One of the caller's own reports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct MyReport {
    pub id: Uuid,
    pub target: ContentRef,
    pub reason: ReportReason,
    /// The content as the reporter saw it.
    pub text: String,
    #[serde(with = "time::serde::rfc3339")]
    pub created_at: OffsetDateTime,
    pub status: ReportStatus,
}

/// One page of the caller's reports, newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct MyReportPage {
    pub reports: Vec<MyReport>,
    /// Pass as `before` for the next (older) page; `null` on the last page.
    pub next: Option<Uuid>,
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

    // Phrases and list entries (word lists design W1, W2)

    #[test]
    fn a_phrase_matches_consecutive_words_in_any_case_and_punctuation() {
        let filter = Filter::new([("free tickets", WordAction::Flag)], [] as [&str; 0]);
        assert_eq!(
            filter.check("Get FREE-Tickets! now"),
            Verdict::Flag(vec![Reason::FlaggedWord])
        );
        assert_eq!(filter.check("free and tickets"), Verdict::Allow);
        assert_eq!(filter.check("tickets free"), Verdict::Allow);
        assert_eq!(filter.check("free"), Verdict::Allow);
    }

    #[test]
    fn a_phrase_of_four_words_and_a_turkish_phrase_match() {
        let filter = Filter::new(
            [
                ("win a free ticket", WordAction::Block),
                ("bedava bilet", WordAction::Flag),
            ],
            [] as [&str; 0],
        );
        assert_eq!(
            filter.check("click to Win A Free Ticket"),
            Verdict::Block(Reason::BlockedWord)
        );
        assert_eq!(
            filter.check("BEDAVA BİLET burada"),
            Verdict::Flag(vec![Reason::FlaggedWord])
        );
    }

    #[test]
    fn an_entry_key_lowers_the_lists_way() {
        assert_eq!(word_key(WordList::En, "  Casino ").unwrap(), "casino");
        assert_eq!(word_key(WordList::Tr, "IŞIK").unwrap(), "ışık");
        assert_eq!(word_key(WordList::En, "IŞIK").unwrap(), "işik");
        assert_eq!(
            word_key(WordList::En, "Free-Tickets").unwrap(),
            "free tickets"
        );
        assert_eq!(
            word_key(WordList::Tr, "Bedava   Bilet").unwrap(),
            "bedava bilet"
        );
    }

    #[test]
    fn an_entry_is_one_to_four_words_of_at_most_60_characters() {
        for bad in ["", "   ", "!!!", "one two three four five", "a\u{7}b"] {
            assert!(word_key(WordList::En, bad).is_err(), "{bad:?}");
        }
        assert!(word_key(WordList::En, &"a".repeat(61)).is_err());
        assert!(word_key(WordList::En, &"a".repeat(60)).is_ok());
        assert!(word_key(WordList::En, "one two three four").is_ok());
    }

    #[test]
    fn an_entry_of_only_common_or_very_short_words_is_refused() {
        // SR-02 (#255): such an entry would copy almost every private message into the queue
        // (flag) or refuse almost every text (block).
        for (list, entry) in [
            (WordList::Tr, "bir"),
            (WordList::Tr, "Ve"),
            (WordList::Tr, "ve bu"),
            (WordList::Tr, "film"),
            // #422 review: the filter also tries the default lower case, so `BIR` matches `bir`.
            (WordList::Tr, "BIR"),
            (WordList::Tr, "FILM"),
            (WordList::Tr, "am"),
            (WordList::En, "the"),
            (WordList::En, "You"),
            (WordList::En, "to the"),
            (WordList::En, "movie"),
            (WordList::En, "ok"),
        ] {
            let refused = word_key(list, entry);
            assert!(
                matches!(&refused, Err(AppError::Validation(message)) if message.contains("too common")),
                "{entry}: {refused:?}"
            );
        }
        for (list, entry) in [
            (WordList::Tr, "kumar"),
            (WordList::Tr, "bir kumar sitesi"),
            (WordList::Tr, "sik"),
            (WordList::En, "free tickets"),
            (WordList::En, "casino"),
        ] {
            assert!(word_key(list, entry).is_ok(), "{entry}");
        }
    }

    // Blocked domains (W3)

    #[test]
    fn a_domain_is_entered_without_scheme_path_or_port() {
        assert_eq!(parse_domain(" Example.COM ").unwrap(), "example.com");
        assert_eq!(
            parse_domain("*.tix-free.example").unwrap(),
            "tix-free.example"
        );
        assert_eq!(parse_domain("example.com.").unwrap(), "example.com");
        assert_eq!(
            parse_domain("b\u{FC}cher.example").unwrap(),
            "xn--bcher-kva.example"
        );
        assert_eq!(
            parse_domain("*.B\u{DC}CHER.example").unwrap(),
            "xn--bcher-kva.example"
        );
        assert_eq!(parse_domain("\u{FF45}xample.com").unwrap(), "example.com");
        assert_eq!(
            parse_domain("xn--bcher-kva.example").unwrap(),
            "xn--bcher-kva.example"
        );
        for bad in [
            "",
            "localhost",
            "https://betking.example/promo",
            "betking.example/promo",
            "example.com:8080",
            "user@example.com",
            "exa mple.com",
            "a..b",
            "-bad.example",
            "bad-.example",
            "bad_label.example",
        ] {
            assert!(parse_domain(bad).is_err(), "{bad:?}");
        }
        assert!(parse_domain(&format!("{}.example", "a".repeat(64))).is_err());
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

    #[test]
    fn a_unicode_spelling_of_a_blocked_host_is_compared_as_the_browser_opens_it() {
        // SR-49: browsers map fullwidth letters to ASCII and drop the characters UTS-46
        // ignores (soft hyphen, zero-width space) before they resolve a host.
        for url in [
            "https://\u{FF42}locked.example/",
            "https://\u{FF22}LOCKED.EXAMPLE/",
            "https://bl\u{AD}ocked.example/",
            "https://blocked\u{200B}.example/",
            "https://www.bl\u{AD}ocked.example/promo",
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

    #[test]
    fn a_host_is_not_cut_at_a_character_the_browser_ignores_or_maps() {
        // #417 review: Chrome opens each of these as the blocked host. A list of kept
        // characters always misses some, so the whole authority is converted too.
        let filter = Filter::new(
            Vec::<(&str, WordAction)>::new(),
            [
                "blocked.example",
                "bet-king.example",
                "xn--bcher-kva.example",
            ],
        );
        for url in [
            "https://bl\u{2061}ocked.example/",
            "https://bl\u{2062}ocked.example/",
            "https://bl\u{2063}ocked.example/",
            "https://bl\u{206A}ocked.example/",
            "https://bl\u{206F}ocked.example/",
            "https://bl\u{17B4}ocked.example/",
            "https://bet\u{FF0D}king.example/",
            "https://bet\u{FE63}king.example/",
            "https://bu\u{308}cher.example/",
        ] {
            assert_eq!(filter.check_link(url), Err(Reason::BlockedDomain), "{url}");
            assert_eq!(
                filter.check(url),
                Verdict::Block(Reason::BlockedDomain),
                "{url}"
            );
            assert!(
                link_hosts(&format!("see {url}"))
                    .iter()
                    .any(|host| filter.check_link(&format!("https://{host}/")).is_err()),
                "{url}"
            );
        }
        // A link followed by other text in the same word stays allowed when its host is fine.
        assert_eq!(
            filter.check("(https://good.example)\u{3001}ok"),
            Verdict::Allow
        );
    }

    #[test]
    fn an_idn_blocked_as_punycode_is_blocked_in_its_unicode_spelling() {
        let filter = Filter::new(Vec::<(&str, WordAction)>::new(), ["xn--bcher-kva.example"]);
        for url in [
            "https://b\u{FC}cher.example/",
            "https://B\u{DC}CHER.example/",
            "https://shop.b\u{FC}cher.example/",
            "https://xn--bcher-kva.example/",
        ] {
            assert_eq!(filter.check_link(url), Err(Reason::BlockedDomain), "{url}");
            assert_eq!(
                filter.check(url),
                Verdict::Block(Reason::BlockedDomain),
                "{url}"
            );
        }
        assert_eq!(filter.check_link("https://bucher.example/"), Ok(()));
    }

    #[test]
    fn a_link_whose_host_is_not_a_valid_name_is_refused() {
        for url in ["https://xn--a.example/", "https://xn--.example/"] {
            assert_eq!(filter().check_link(url), Err(Reason::InsecureLink), "{url}");
            assert_eq!(
                filter().check(url),
                Verdict::Block(Reason::InsecureLink),
                "{url}"
            );
        }
    }

    #[test]
    fn a_link_field_refuses_a_user_part() {
        // `https://biletix.example@evil.example/` opens evil.example (SEC-VER-02 does the same).
        assert_eq!(
            filter().check_link("https://biletix.example@evil.example/"),
            Err(Reason::InsecureLink)
        );
        assert_eq!(
            filter().check_link("https://tickets.example/e/1?by=@ada"),
            Ok(())
        );
    }

    #[test]
    fn link_hosts_keeps_the_ascii_form_of_a_host() {
        assert_eq!(
            link_hosts("see https://\u{FF42}locked.example and https://b\u{FC}cher.example/x"),
            ["blocked.example", "xn--bcher-kva.example"]
        );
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

    // Queue

    #[test]
    fn names_round_trip_and_match_json() {
        for kind in ContentKind::ALL {
            assert_eq!(ContentKind::parse(kind.as_str()), Some(kind));
            assert_eq!(serde_json::to_value(kind).unwrap(), kind.as_str());
        }
        for reason in ReportReason::ALL {
            assert_eq!(ReportReason::parse(reason.as_str()), Some(reason));
            assert_eq!(serde_json::to_value(reason).unwrap(), reason.as_str());
        }
        for reason in Reason::ALL {
            assert_eq!(Reason::parse(reason.as_str()), Some(reason));
            assert_eq!(serde_json::to_value(reason).unwrap(), reason.as_str());
        }
        assert_eq!(ContentKind::parse("Message"), None);
    }

    #[test]
    fn distinct_keeps_the_first_arrival_order() {
        assert_eq!(distinct_in_order([3, 1, 3, 2, 1]), [3, 1, 2]);
        assert!(distinct_in_order(Vec::<u8>::new()).is_empty());
    }

    fn decision(action: DecisionAction, reason: Option<ReportReason>) -> DecisionInput {
        DecisionInput {
            action,
            reason,
            details: None,
            suspend_days: None,
        }
    }

    #[test]
    fn a_dismissal_needs_nothing_and_a_removal_needs_a_reason() {
        assert_eq!(
            check_decision(&decision(DecisionAction::Dismiss, None)).unwrap(),
            None
        );
        assert!(check_decision(&decision(DecisionAction::Remove, None)).is_err());
        assert!(
            check_decision(&decision(DecisionAction::Remove, Some(ReportReason::Spam))).is_ok()
        );
    }

    #[test]
    fn a_suspension_needs_a_reason_and_1_to_30_days() {
        let with = |days, reason| DecisionInput {
            suspend_days: Some(days),
            ..decision(DecisionAction::Dismiss, reason)
        };
        assert!(check_decision(&with(7, None)).is_err());
        assert!(check_decision(&with(0, Some(ReportReason::Spam))).is_err());
        assert!(check_decision(&with(31, Some(ReportReason::Spam))).is_err());
        assert!(check_decision(&with(30, Some(ReportReason::Spam))).is_ok());
    }

    #[test]
    fn details_are_trimmed_empty_is_none_and_501_characters_are_refused() {
        let with = |details: &str| DecisionInput {
            details: Some(details.into()),
            ..decision(DecisionAction::Remove, Some(ReportReason::Spam))
        };
        assert_eq!(
            check_decision(&with("  Spam.  ")).unwrap(),
            Some("Spam.".into())
        );
        assert_eq!(check_decision(&with("   ")).unwrap(), None);
        assert!(check_decision(&with(&"ç".repeat(500))).is_ok());
        assert!(check_decision(&with(&"ç".repeat(501))).is_err());
    }

    #[test]
    fn link_hosts_reads_every_link_of_a_text_like_the_link_rule() {
        // FR-15.4 (linked content design L1): the hosts the scan looks for later.
        let text = "Trailer:https://Videos.Example.com/watch?v=1 and \
                    [tickets](https://tickets.example/a), www.cinema.example/x \
                    https://user@host.example:8443/p https://bad%2Eexample/ \
                    again https://videos.example.com/other";
        assert_eq!(
            link_hosts(text),
            vec![
                "videos.example.com",
                "tickets.example",
                "www.cinema.example",
                "host.example",
                "bad.example",
            ]
        );
    }

    #[test]
    fn a_text_without_links_has_no_hosts() {
        assert!(link_hosts("No links here, just example.com in words.").is_empty());
        assert!(link_hosts("").is_empty());
    }

    #[test]
    fn a_host_matches_its_domain_and_subdomains_only() {
        assert!(host_is_under("example.com", "example.com"));
        assert!(host_is_under("a.b.example.com", "example.com"));
        assert!(!host_is_under("notexample.com", "example.com"));
        assert!(!host_is_under("example.com.evil", "example.com"));
    }
}
