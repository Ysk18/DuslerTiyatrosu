//! TMDB API client: the only code that talks to TMDB. Requests are throttled to TMDB's rate
//! limit, and "too many requests" and server errors are retried. The API key is sent only to
//! TMDB and never logged (reqwest errors are stripped of their URL, which holds the key).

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
        // The URL carries the API key in its query string.
        Self::Http(error.without_url())
    }
}

#[derive(Debug, Clone)]
pub struct TmdbConfig {
    pub api_key: String,
    pub base_url: String,
    /// Upper bound of requests per second (TMDB allows around 50; we stay well below).
    pub requests_per_second: u32,
    /// First wait before a retry; doubled on each attempt unless TMDB sends `Retry-After`.
    pub retry_base_delay: Duration,
}

impl TmdbConfig {
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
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

    /// A film with its credits, watch providers and release dates, in one request.
    pub async fn movie(&self, id: i64) -> Result<MovieDetails, TmdbError> {
        let params = [(
            "append_to_response",
            "credits,watch/providers,release_dates".to_owned(),
        )];
        self.get(&format!("/movie/{id}"), &params).await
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
                .query(&[
                    ("api_key", self.config.api_key.as_str()),
                    ("language", LANGUAGE),
                ])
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

            let wait = retry_after(&response).unwrap_or(delay);
            tracing::warn!(%status, path, attempt, ?wait, "TMDB request failed, retrying");
            sleep(wait).await;
            delay *= 2;
        }
        unreachable!("the last attempt always returns")
    }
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
