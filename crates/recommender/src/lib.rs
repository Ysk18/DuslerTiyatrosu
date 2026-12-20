//! Taste matching and recommendations: rating matrix, user similarity, film twins, personal,
//! "also liked" and group (Movie Night) recommendations.
//!
//! Plan tasks: T-09, T-10. See `CLAUDE.md` in this crate for the rules.

mod domain;
mod http;
mod jobs;
mod service;
mod store;

pub use domain::Ratings;
pub use domain::relation::Relation;
pub use http::{
    AlsoLikedFilms, ApiDoc, MatchRequestResult, MatchRequestSent, NewMatchRequest, RelationView,
    router,
};
pub use jobs::RECOMPUTE_EVERY;
pub use service::{
    BecauseYouLiked, FallbackReason, FilmCard, ForYou, GroupScore, MatchEntry, MatchList,
    MatchLookup, MatchRequestOutcome, MatchRequests, PopularFilms, RatingsSource,
    RecommendationSource, Recommendations, RecommendedFilm, RecommendedFilms, RecommenderService,
    RequestEntry, TwinCard, TwinDetail, TwinList, TwinListStatus, UserCard,
};

/// The pure engine. Public only because this crate's `examples/` (the accuracy and scale
/// measurements) and `tests/` are compiled as separate crates and need it; hidden from the docs.
/// Other crates use [`RecommenderService`]: only the service, DTOs, `router` and `ApiDoc` are
/// public (root `CLAUDE.md`).
#[doc(hidden)]
pub use domain::{
    baseline, evaluation, favorites, matrix, recommend, rsvd, similarity, sparse, taste,
    thresholds, twin_index,
};
