//! TMDB API client: the only code that talks to TMDB. Requests are throttled to TMDB's rate
//! limit, and "too many requests" and server errors are retried.
//!
//! The access token (TMDB's "API Read Access Token") is sent only to TMDB, in a sensitive
//! `Authorization: Bearer` header, never in a URL. It is redacted from `Debug`, and reqwest
//! errors are stripped of their URL before they are logged or stored (SEC-82).

use std::{collections::HashMap, sync::Arc, time::Duration};

use serde::{Deserialize, de::DeserializeOwned};
use tokio::{
    sync::Mutex,
    time::{Instant, sleep, sleep_until},
};

/// TMDB API v3.
pub const DEFAULT_BASE_URL: &str = "https://api.themoviedb.org/3";
/// Titles, overviews and genre names are asked in Turkish; TMDB falls back to the original.
pub const LANGUAGE: &str = "tr-TR";
const MAX_ATTEMPTS: u32 = 5;
/// Longest wait before a retry, whatever `Retry-After` asks for.
const MAX_RETRY_WAIT: Duration = Duration::from_secs(60);

#[derive(Debug, thiserror::Error)]
pub enum TmdbError {
    #[error("TMDB request failed: {0}")]
    Http(reqwest::Error),
    #[error("TMDB answered {status} for {path}")]
    Status { status: u16, path: String },
    #[error("TMDB kept answering 'too many requests' for {0}")]
    RateLimited(String),
}

impl TmdbError {
    /// The film or page does not exist on TMDB (any more).
    pub fn is_not_found(&self) -> bool {
        matches!(self, Self::Status { status: 404, .. })
    }
}

impl From<reqwest::Error> for TmdbError {
    fn from(error: reqwest::Error) -> Self {
        // URLs never carry the token, but keep them out of errors anyway.
        Self::Http(error.without_url())
    }
}

#[derive(Clone)]
pub struct TmdbConfig {
    /// TMDB's API Read Access Token. Secret: redacted from `Debug`.
    pub access_token: String,
    pub base_url: String,
    /// Upper bound of requests per second (TMDB allows around 50; we stay well below).
    pub requests_per_second: u32,
    /// First wait before a retry; doubled on each attempt unless TMDB sends `Retry-After`.
    pub retry_base_delay: Duration,
}

impl std::fmt::Debug for TmdbConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TmdbConfig")
            .field("access_token", &"[redacted]")
            .field("base_url", &self.base_url)
            .field("requests_per_second", &self.requests_per_second)
            .field("retry_base_delay", &self.retry_base_delay)
            .finish()
    }
}

impl TmdbConfig {
    pub fn new(access_token: impl Into<String>) -> Self {
        Self {
            access_token: access_token.into(),
            base_url: DEFAULT_BASE_URL.to_owned(),
            requests_per_second: 20,
            retry_base_delay: Duration::from_secs(1),
        }
    }
}

/// Spaces requests evenly: at most `requests_per_second`, shared by all clones of the client.
#[derive(Debug)]
struct Throttle {
    interval: Duration,
    next: Mutex<Instant>,
}

impl Throttle {
    fn new(requests_per_second: u32) -> Self {
        Self {
            interval: Duration::from_secs(1) / requests_per_second.max(1),
            next: Mutex::new(Instant::now()),
        }
    }

    async fn wait(&self) {
        let mut next = self.next.lock().await;
        let now = Instant::now();
        if *next > now {
            sleep_until(*next).await;
        }
        *next = (*next).max(now) + self.interval;
    }
}

#[derive(Debug, Clone)]
pub struct TmdbClient {
    http: reqwest::Client,
    config: Arc<TmdbConfig>,
    throttle: Arc<Throttle>,
}

impl TmdbClient {
    pub fn new(config: TmdbConfig) -> Result<Self, TmdbError> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()?;
        Ok(Self {
            http,
            throttle: Arc::new(Throttle::new(config.requests_per_second)),
            config: Arc::new(config),
        })
    }

    /// TMDB's movie genres.
    pub async fn genres(&self) -> Result<Vec<Genre>, TmdbError> {
        let list: GenreList = self.get("/genre/movie/list", &[]).await?;
        Ok(list.genres)
    }

    /// One page of `/discover/movie`.
    pub async fn discover(
        &self,
        query: &DiscoverQuery,
        page: u32,
    ) -> Result<DiscoverPage, TmdbError> {
        let mut params = vec![
            ("include_adult", "false".to_owned()),
            ("include_video", "false".to_owned()),
            ("sort_by", "popularity.desc".to_owned()),
            ("vote_count.gte", query.min_votes.to_string()),
            ("with_runtime.gte", query.min_runtime_minutes.to_string()),
            ("primary_release_date.gte", query.from_date.clone()),
            ("primary_release_date.lte", query.to_date.clone()),
            ("page", page.to_string()),
        ];
        if let Some(language) = &query.original_language {
            params.push(("with_original_language", language.clone()));
        }
        self.get("/discover/movie", &params).await
    }

    /// One page of `/discover/movie` for "Coming Soon" (design §3): most popular first, with no
    /// vote or runtime filter, since films that are not out yet have neither.
    pub async fn discover_upcoming(
        &self,
        query: &UpcomingQuery,
        page: u32,
    ) -> Result<DiscoverPage, TmdbError> {
        let mut params = vec![
            ("include_adult", "false".to_owned()),
            ("include_video", "false".to_owned()),
            ("sort_by", "popularity.desc".to_owned()),
            ("page", page.to_string()),
        ];
        match &query.region {
            // With `region`, the release date filters use that country's dates; `3|2` returns
            // the theatrical date, else the limited theatrical one (TMDB's discover reference).
            Some(region) => params.extend([
                ("region", region.clone()),
                ("with_release_type", "3|2".to_owned()),
                ("release_date.gte", query.from_date.clone()),
                ("release_date.lte", query.to_date.clone()),
            ]),
            None => params.extend([
                ("primary_release_date.gte", query.from_date.clone()),
                ("primary_release_date.lte", query.to_date.clone()),
            ]),
        }
        self.get("/discover/movie", &params).await
    }

    /// A film with its credits, watch providers and release dates, in one request.
    pub async fn movie(&self, id: i64) -> Result<MovieDetails, TmdbError> {
        let params = [(
            "append_to_response",
            "credits,watch/providers,release_dates".to_owned(),
        )];
        self.get(&format!("/movie/{id}"), &params).await
    }

    /// A person's biography and dates, for the person page (FR-05.4).
    /// The person with their film credits (`movie_credits`, BG-CAT-07), in one request.
    pub async fn person(&self, id: i64) -> Result<PersonDetails, TmdbError> {
        self.get(
            &format!("/person/{id}"),
            &[("append_to_response", "movie_credits".to_owned())],
        )
        .await
    }

    async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        params: &[(&str, String)],
    ) -> Result<T, TmdbError> {
        let url = format!("{}{path}", self.config.base_url);
        let mut delay = self.config.retry_base_delay;

        for attempt in 1..=MAX_ATTEMPTS {
            self.throttle.wait().await;
            let response = self
                .http
                .get(&url)
                .bearer_auth(&self.config.access_token)
                .query(&[("language", LANGUAGE)])
                .query(params)
                .send()
                .await?;

            let status = response.status();
            if status.is_success() {
                return Ok(response.json().await?);
            }

            let retryable = status.as_u16() == 429 || status.is_server_error();
            if !retryable || attempt == MAX_ATTEMPTS {
                return Err(if status.as_u16() == 429 {
                    TmdbError::RateLimited(path.to_owned())
                } else {
                    TmdbError::Status {
                        status: status.as_u16(),
                        path: path.to_owned(),
                    }
                });
            }

            let wait = retry_wait(retry_after(&response), delay);
            tracing::warn!(%status, path, attempt, ?wait, "TMDB request failed, retrying");
            sleep(wait).await;
            delay *= 2;
        }
        unreachable!("the last attempt always returns")
    }
}

/// How long to wait before the next attempt: TMDB's `Retry-After` if it sent one, otherwise the
/// backoff delay, and never more than [`MAX_RETRY_WAIT`].
fn retry_wait(retry_after: Option<Duration>, backoff: Duration) -> Duration {
    retry_after.unwrap_or(backoff).min(MAX_RETRY_WAIT)
}

fn retry_after(response: &reqwest::Response) -> Option<Duration> {
    let seconds: u64 = response
        .headers()
        .get(reqwest::header::RETRY_AFTER)?
        .to_str()
        .ok()?
        .trim()
        .parse()
        .ok()?;
    Some(Duration::from_secs(seconds))
}

/// Filters of one discover query (FR-05.13).
#[derive(Debug, Clone)]
pub struct DiscoverQuery {
    pub min_votes: u32,
    pub min_runtime_minutes: u32,
    /// ISO 639-1 language of the original film, e.g. `tr`.
    pub original_language: Option<String>,
    pub from_date: String,
    pub to_date: String,
}

/// Filters of one "Coming Soon" discover query (design §3). Dates are `YYYY-MM-DD`.
#[derive(Debug, Clone)]
pub struct UpcomingQuery {
    /// `Some("TR")`: theatrical releases in that country, by their date there. `None`: films by
    /// their primary release date.
    pub region: Option<String>,
    pub from_date: String,
    pub to_date: String,
}

#[derive(Debug, Deserialize)]
struct GenreList {
    genres: Vec<Genre>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Genre {
    pub id: i32,
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct DiscoverPage {
    #[serde(default)]
    pub total_pages: u32,
    #[serde(default)]
    pub results: Vec<DiscoverFilm>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DiscoverFilm {
    pub id: i64,
    pub title: String,
    pub original_title: String,
    #[serde(default)]
    pub overview: String,
    #[serde(default)]
    pub original_language: String,
    #[serde(default)]
    pub release_date: Option<String>,
    #[serde(default)]
    pub poster_path: Option<String>,
    #[serde(default)]
    pub genre_ids: Vec<i32>,
    #[serde(default)]
    pub popularity: f32,
    #[serde(default)]
    pub vote_average: f32,
    #[serde(default)]
    pub vote_count: i32,
}

#[derive(Debug, Deserialize)]
pub struct MovieDetails {
    pub id: i64,
    // The film-list columns, so a refresh can update the film's row (upcoming sync, §4.1).
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub original_title: Option<String>,
    #[serde(default)]
    pub release_date: Option<String>,
    #[serde(default)]
    pub poster_path: Option<String>,
    #[serde(default)]
    pub genres: Vec<Genre>,
    #[serde(default)]
    pub popularity: f32,
    #[serde(default)]
    pub vote_average: f32,
    #[serde(default)]
    pub vote_count: i32,
    #[serde(default)]
    pub overview: Option<String>,
    #[serde(default)]
    pub runtime: Option<i32>,
    #[serde(default)]
    pub original_language: Option<String>,
    #[serde(default)]
    pub backdrop_path: Option<String>,
    #[serde(default)]
    pub credits: Credits,
    #[serde(default, rename = "watch/providers")]
    pub watch_providers: WatchProviders,
    #[serde(default)]
    pub release_dates: ReleaseDates,
}

#[derive(Debug, Default, Deserialize)]
pub struct Credits {
    #[serde(default)]
    pub cast: Vec<CastCredit>,
    #[serde(default)]
    pub crew: Vec<CrewCredit>,
}

#[derive(Debug, Deserialize)]
pub struct CastCredit {
    pub id: i64,
    pub name: String,
    pub credit_id: String,
    #[serde(default)]
    pub character: Option<String>,
    #[serde(default)]
    pub order: i32,
    #[serde(default)]
    pub profile_path: Option<String>,
    #[serde(default)]
    pub known_for_department: Option<String>,
    #[serde(default)]
    pub popularity: f32,
}

#[derive(Debug, Deserialize)]
pub struct CrewCredit {
    pub id: i64,
    pub name: String,
    pub credit_id: String,
    #[serde(default)]
    pub job: String,
    #[serde(default)]
    pub department: String,
    #[serde(default)]
    pub profile_path: Option<String>,
    #[serde(default)]
    pub known_for_department: Option<String>,
    #[serde(default)]
    pub popularity: f32,
}

#[derive(Debug, Default, Deserialize)]
pub struct WatchProviders {
    /// Keyed by ISO 3166-1 country code, e.g. `TR`.
    #[serde(default)]
    pub results: HashMap<String, CountryProviders>,
}

/// TMDB's provider groups of one country; see [`crate::domain::ProviderKind::from_tmdb`].
#[derive(Debug, Default, Deserialize)]
pub struct CountryProviders {
    #[serde(default)]
    pub flatrate: Vec<Provider>,
    #[serde(default)]
    pub free: Vec<Provider>,
    #[serde(default)]
    pub ads: Vec<Provider>,
    #[serde(default)]
    pub rent: Vec<Provider>,
    #[serde(default)]
    pub buy: Vec<Provider>,
}

impl CountryProviders {
    /// `(TMDB group name, providers)` pairs.
    pub fn groups(&self) -> [(&'static str, &[Provider]); 5] {
        [
            ("flatrate", &self.flatrate),
            ("free", &self.free),
            ("ads", &self.ads),
            ("rent", &self.rent),
            ("buy", &self.buy),
        ]
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Provider {
    pub provider_id: i32,
    pub provider_name: String,
    #[serde(default)]
    pub logo_path: Option<String>,
    #[serde(default)]
    pub display_priority: i32,
}

#[derive(Debug, Default, Deserialize)]
pub struct ReleaseDates {
    #[serde(default)]
    pub results: Vec<CountryReleases>,
}

#[derive(Debug, Deserialize)]
pub struct CountryReleases {
    pub iso_3166_1: String,
    #[serde(default)]
    pub release_dates: Vec<ReleaseDate>,
}

#[derive(Debug, Deserialize)]
pub struct ReleaseDate {
    #[serde(default)]
    pub release_date: String,
    #[serde(rename = "type")]
    pub kind: i16,
}

/// `/person/{id}`: the fields of the person page that the film credits do not carry.
#[derive(Debug, Deserialize)]
pub struct PersonDetails {
    pub id: i64,
    #[serde(default)]
    pub biography: Option<String>,
    #[serde(default)]
    pub birthday: Option<String>,
    #[serde(default)]
    pub deathday: Option<String>,
    /// Every film TMDB credits them with (BG-CAT-07); empty when absent.
    #[serde(default)]
    pub movie_credits: MovieCredits,
}

/// `movie_credits` of `/person/{id}`: only what `catalog.person_films` keeps.
#[derive(Debug, Default, Deserialize)]
pub struct MovieCredits {
    #[serde(default)]
    pub cast: Vec<PersonCastCredit>,
    #[serde(default)]
    pub crew: Vec<PersonCrewCredit>,
}

#[derive(Debug, Deserialize)]
pub struct PersonCastCredit {
    pub id: i64,
    #[serde(default)]
    pub character: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PersonCrewCredit {
    pub id: i64,
    #[serde(default)]
    pub job: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_wait_uses_retry_after_and_caps_it() {
        let backoff = Duration::from_secs(2);
        assert_eq!(retry_wait(None, backoff), backoff);
        assert_eq!(
            retry_wait(Some(Duration::from_secs(5)), backoff),
            Duration::from_secs(5)
        );
        assert_eq!(
            retry_wait(Some(Duration::from_secs(86_400)), backoff),
            MAX_RETRY_WAIT
        );
        assert_eq!(retry_wait(None, Duration::from_secs(600)), MAX_RETRY_WAIT);
    }

    #[test]
    fn debug_never_shows_the_access_token() {
        let config = TmdbConfig::new("very-secret-token");
        let client = TmdbClient::new(config.clone()).unwrap();
        for text in [format!("{config:?}"), format!("{client:?}")] {
            assert!(!text.contains("very-secret-token"), "{text}");
            assert!(text.contains("[redacted]"), "{text}");
        }
    }
}
