//! The port for checking TMDB text that nobody at TMDB has to have approved (SEC-CAT-06).

/// Decides whether a film's text may appear on Solaris. `services/api` implements it with
/// moderation's word and link filter: moderation is above catalog, so catalog cannot call it.
pub trait FilmTextScreen: Send + Sync {
    /// `false`: the text has a blocked word or link.
    fn allows(&self, text: &str) -> bool;
}

/// Refuses nothing: the default of a `CatalogService` without a screen, for tests.
pub struct AnyText;

impl FilmTextScreen for AnyText {
    fn allows(&self, _text: &str) -> bool {
        true
    }
}
