//! Pure moderation rules: plain Rust text processing, no database, HTTP or async.

/// Result of checking a piece of user content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Clean,
    Blocked { matched: String },
}

/// Word-based content filter. Matching is case-insensitive and on whole words.
pub struct Filter {
    blocked_words: Vec<String>,
}

impl Filter {
    pub fn new<I, S>(blocked_words: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        Self {
            blocked_words: blocked_words
                .into_iter()
                .map(|word| word.as_ref().to_lowercase())
                .collect(),
        }
    }

    pub fn check(&self, text: &str) -> Verdict {
        let text = text.to_lowercase();

        text.split(|c: char| !c.is_alphanumeric())
            .find(|word| self.blocked_words.iter().any(|blocked| blocked == word))
            .map_or(Verdict::Clean, |word| Verdict::Blocked {
                matched: word.to_owned(),
            })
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
        assert_eq!(
            serde_json::to_string(&ContentKind::FilmEvent).unwrap(),
            "\"film_event\""
        );
        assert_eq!(ContentKind::ALL.len(), 6);
    }
}
