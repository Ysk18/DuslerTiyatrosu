//! Spam and profanity filtering for messages and reviews.
//!
//! Pure text processing: called synchronously by the API before content is stored.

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

    #[test]
    fn clean_text_passes() {
        let filter = Filter::new(["spoiler"]);
        assert_eq!(filter.check("What a great film!"), Verdict::Clean);
    }

    #[test]
    fn blocked_word_is_caught_case_insensitively() {
        let filter = Filter::new(["Badword"]);
        assert_eq!(
            filter.check("this is a BADWORD, really"),
            Verdict::Blocked {
                matched: "badword".into()
            }
        );
    }

    #[test]
    fn only_whole_words_match() {
        let filter = Filter::new(["ass"]);
        assert_eq!(filter.check("a classic film"), Verdict::Clean);
    }
}
