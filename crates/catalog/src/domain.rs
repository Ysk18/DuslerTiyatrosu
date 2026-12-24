//! Pure business rules of the catalog area: plain Rust, no database, HTTP or async.

use std::collections::{BTreeSet, HashMap};

use kernel::{AppError, FilmId, PersonId};
use serde::Serialize;
use utoipa::ToSchema;

/// What other areas need to show or count a film (FR-05.12): the film list's data, plus the
/// runtime and directors when the film's details are stored (FR-05.14). For a film without
/// stored details `runtime_minutes` is `None` and `directors` is empty.
#[derive(Debug, Clone, PartialEq)]
pub struct FilmSummary {
    pub id: FilmId,
    pub title: String,
    pub original_title: String,
    pub release_year: Option<i32>,
    /// TMDB image path (`/abc.jpg`); clients build the image URL.
    pub poster_path: Option<String>,
    /// Genre names in TMDB's order.
    pub genres: Vec<String>,
    pub runtime_minutes: Option<i32>,
    /// In credit order.
    pub directors: Vec<Director>,
    /// The Turkish release date when known, else TMDB's primary date; `None` when TMDB has
    /// neither. Same rule as Coming Soon (BG-CAT-01).
    pub release_date: Option<time::Date>,
    /// `release_date` is the Turkish release date.
    pub turkish_date: bool,
}

/// The date "Coming Soon" and the film page use: the Turkish release date when catalog has one
/// (`catalog.releases_tr`), else TMDB's primary date (`films.release_date`) (BG-CAT-12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReleaseDate {
    pub date: time::Date,
    /// `date` is the Turkish release date.
    pub turkish: bool,
}

/// The release date to show for a film: the Turkish one when known, else TMDB's primary date,
/// `None` without either. The one rule behind every release date catalog gives (BG-CAT-12).
/// Whether a film dated `date` is still to come on `today` (Istanbul): a release today is out
/// (BG-CAT-01's "Releases in Turkey on …" banner); no date is not upcoming.
pub fn is_upcoming(date: Option<time::Date>, today: time::Date) -> bool {
    date.is_some_and(|date| date > today)
}

pub fn release_date(
    turkish: Option<time::Date>,
    primary: Option<time::Date>,
) -> Option<ReleaseDate> {
    match (turkish, primary) {
        (Some(date), _) => Some(ReleaseDate {
            date,
            turkish: true,
        }),
        (None, Some(date)) => Some(ReleaseDate {
            date,
            turkish: false,
        }),
        (None, None) => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Director {
    pub id: PersonId,
    pub name: String,
}

/// A film enters the catalogue with at least this many TMDB votes (FR-05.13).
pub const MIN_VOTES: u32 = 20;
/// Turkish films get a lower bar, so older and less known Turkish films are not lost (FR-05.13).
pub const MIN_VOTES_TURKISH: u32 = 3;
/// Shorter films are short films, not feature films (FR-05.13).
pub const MIN_RUNTIME_MINUTES: u32 = 40;
/// The most popular films whose details are always kept (FR-05.14).
pub const PERMANENT_TOP_FILMS: i64 = 10_000;
/// TMDB answers at most this many pages for one discover query.
pub const MAX_DISCOVER_PAGES: u32 = 500;
/// First year the initial import asks TMDB about.
pub const FIRST_RELEASE_YEAR: i32 = 1895;
/// Cast members kept per film, in billing order ("main cast", FR-05.3).
pub const MAIN_CAST_SIZE: i32 = 15;
/// Crew jobs kept per film; the rest of the crew is not shown anywhere.
pub const KEY_CREW_JOBS: &[&str] = &[
    "Director",
    "Screenplay",
    "Writer",
    "Novel",
    "Original Music Composer",
    "Director of Photography",
    "Editor",
];

/// Popular films shown instead of recommendations (FR-10.4, NFR-22, R-05) need at least this
/// many TMDB votes and this average, so a briefly hyped or poorly rated film is not suggested.
pub const POPULAR_MIN_VOTES: i32 = 100;
pub const POPULAR_MIN_AVERAGE: f32 = 6.0;
/// Most popular films one call can ask for.
pub const POPULAR_MAX_LIMIT: u32 = 100;

/// "Coming Soon" (WBS-6.1, design `docs/superpowers/specs/2026-11-25-catalog-upcoming-releases-design.md`
/// §3): the most popular Turkish theatrical releases and the world's most popular films out
/// within [`UPCOMING_WINDOW_DAYS`]. Chosen by the catalog owner to start small.
pub const UPCOMING_TR_TOP: usize = 50;
pub const UPCOMING_WORLD_TOP: usize = 50;
pub const UPCOMING_WINDOW_DAYS: i64 = 30;
/// The upcoming sync runs when its last successful run is at least this old (§8).
pub const UPCOMING_SYNC_EVERY_HOURS: i32 = 24;
/// An unreleased film the sync added is deleted after this many days off the list (§5).
pub const UPCOMING_DROP_DAYS: i64 = 7;
/// A released film the sync added is decided on this many days after its release (§5).
pub const UPCOMING_KEEP_AFTER_RELEASE_DAYS: i64 = 30;
/// Details fetched when a page was opened (`permanent = false`) are trimmed after this many
/// days without a view (`film_details.last_viewed_at`; SR-11, #264).
pub const DETAILS_KEEP_DAYS: i32 = 30;
/// At most this many films keep details fetched when a page was opened: the clean-up trims
/// those viewed longest ago first, so one visitor opening every film cannot fill the database
/// (SR-11; provisional number, as many as the permanent top films).
pub const MAX_ON_DEMAND_DETAILS: i64 = 10_000;
/// Films whose details one transaction of that clean-up trims, so no run holds locks long.
pub const DETAILS_EVICTION_BATCH: i64 = 500;

/// What the clean-up does with a film the upcoming sync added that is off tonight's list
/// (design §5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CleanupAction {
    /// Not yet decided.
    Wait,
    /// Delete the film, unless another area uses it.
    Delete,
    /// It has [`MIN_VOTES`] votes: a normal catalogue film now; stop tracking it.
    KeepAsCatalogue,
}

/// `release` is the Turkish date, else the primary date; `None` counts as not released.
pub fn upcoming_cleanup_action(
    today: time::Date,
    release: Option<time::Date>,
    last_listed: time::Date,
    votes: i32,
) -> CleanupAction {
    match release {
        Some(release) if release < today => {
            if (today - release).whole_days() <= UPCOMING_KEEP_AFTER_RELEASE_DAYS {
                CleanupAction::Wait
            } else if votes >= MIN_VOTES as i32 {
                CleanupAction::KeepAsCatalogue
            } else {
                CleanupAction::Delete
            }
        }
        _ if (today - last_listed).whole_days() >= UPCOMING_DROP_DAYS => CleanupAction::Delete,
        _ => CleanupAction::Wait,
    }
}

/// Most film ids one batch lookup for another area takes (`release_dates`, `platform_links`).
pub const BATCH_MAX_FILMS: usize = 1000;

/// The distinct ids of a batch lookup; more than [`BATCH_MAX_FILMS`] ids, repeated ones
/// included, are refused.
pub fn batch_ids(films: &[FilmId]) -> Result<Vec<i64>, AppError> {
    if films.len() > BATCH_MAX_FILMS {
        return Err(invalid(format!(
            "at most {BATCH_MAX_FILMS} films can be looked up at once"
        )));
    }
    let mut ids: Vec<i64> = films.iter().map(|film| film.0).collect();
    ids.sort_unstable();
    ids.dedup();
    Ok(ids)
}

/// The number of popular films to return: at least 1, at most [`POPULAR_MAX_LIMIT`].
pub fn popular_limit(requested: u32) -> i64 {
    i64::from(requested.clamp(1, POPULAR_MAX_LIMIT))
}

/// A slice of release dates for one discover query. TMDB returns at most
/// [`MAX_DISCOVER_PAGES`] pages, so a year with more films is split into months.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseSlice {
    Year(i32),
    Month(i32, u32),
}

impl ReleaseSlice {
    /// First day of the slice, as `YYYY-MM-DD`.
    pub fn first_day(self) -> String {
        match self {
            Self::Year(year) => format!("{year:04}-01-01"),
            Self::Month(year, month) => format!("{year:04}-{month:02}-01"),
        }
    }

    /// Last day of the slice, as `YYYY-MM-DD`.
    pub fn last_day(self) -> String {
        match self {
            Self::Year(year) => format!("{year:04}-12-31"),
            Self::Month(year, month) => {
                format!("{year:04}-{month:02}-{:02}", days_in_month(year, month))
            }
        }
    }

    /// The months of a year slice; a month slice cannot be split further.
    pub fn split(self) -> Vec<Self> {
        match self {
            Self::Year(year) => (1..=12).map(|month| Self::Month(year, month)).collect(),
            Self::Month(..) => Vec::new(),
        }
    }
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Calendar year of a Unix timestamp (UTC).
pub fn year_of_unix_seconds(seconds: i64) -> i32 {
    // Civil-from-days (Howard Hinnant), valid for every date after 1970.
    let days = seconds.div_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    i32::try_from(year).unwrap_or(i32::MAX)
}

/// TMDB dates are `YYYY-MM-DD`, an empty string or a timestamp starting with the date.
/// Returns the date part, or `None` when there is no valid date.
pub fn date_part(value: &str) -> Option<String> {
    let date = value.get(..10)?;
    let bytes = date.as_bytes();
    let valid = bytes.iter().enumerate().all(|(i, b)| match i {
        4 | 7 => *b == b'-',
        _ => b.is_ascii_digit(),
    });
    valid.then(|| date.to_owned())
}

/// How a film can be watched on a platform, grouped as the film page shows it (FR-05.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProviderKind {
    Stream,
    Rent,
    Buy,
}

impl ProviderKind {
    /// TMDB's watch-provider groups. Free and ad-supported streaming are shown as stream.
    pub fn from_tmdb(group: &str) -> Option<Self> {
        match group {
            "flatrate" | "free" | "ads" => Some(Self::Stream),
            "rent" => Some(Self::Rent),
            "buy" => Some(Self::Buy),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stream => "stream",
            Self::Rent => "rent",
            Self::Buy => "buy",
        }
    }

    /// The kind stored as [`Self::as_str`].
    pub fn from_stored(kind: &str) -> Option<Self> {
        [Self::Stream, Self::Rent, Self::Buy]
            .into_iter()
            .find(|known| known.as_str() == kind)
    }
}

/// Picks the Turkish release date shown on "Coming Soon" (FR-06.1): the earliest theatrical
/// release (TMDB type 3), else the earliest limited theatrical release (type 2), else the
/// earliest release of any type. Input: `(date, type)` pairs of the TR releases.
pub fn pick_turkish_release(releases: &[(String, i16)]) -> Option<(String, i16)> {
    let valid: Vec<(String, i16)> = releases
        .iter()
        .filter(|(_, kind)| (1..=6).contains(kind))
        .filter_map(|(date, kind)| date_part(date).map(|date| (date, *kind)))
        .collect();
    let earliest_of = |kind: Option<i16>| {
        valid
            .iter()
            .filter(|(_, k)| kind.is_none_or(|kind| *k == kind))
            .min_by(|a, b| a.0.cmp(&b.0))
            .cloned()
    };
    earliest_of(Some(3))
        .or_else(|| earliest_of(Some(2)))
        .or_else(|| earliest_of(None))
}

/// Whether a cast credit is kept: the first [`MAIN_CAST_SIZE`] in billing order.
pub fn keeps_cast_credit(order: i32) -> bool {
    (0..MAIN_CAST_SIZE).contains(&order)
}

/// Whether a crew credit is kept: only the [`KEY_CREW_JOBS`].
pub fn keeps_crew_credit(job: &str) -> bool {
    KEY_CREW_JOBS.contains(&job)
}

// ---------------------------------------------------------------------------------------------
// Film API (WBS-5.2; design: docs/superpowers/specs/2026-11-21-catalog-film-api-design.md)
// ---------------------------------------------------------------------------------------------

/// Longest search text, in characters after trimming.
pub const SEARCH_MAX_CHARS: usize = 100;
/// Searches of films and people that run at once; the API has 10 database connections for
/// everything, so slow searches never take them all (SR-26; provisional number).
pub const MAX_CONCURRENT_SEARCHES: usize = 3;
/// How long a search waits for its turn before it is refused.
pub const SEARCH_WAIT: std::time::Duration = std::time::Duration::from_secs(2);
/// Film cards per page of `GET /api/films`.
pub const FILMS_PER_PAGE: i64 = 20;
/// Last page of `GET /api/films`, so a search can never walk the whole catalogue.
pub const MAX_FILM_PAGE: u32 = 50;
/// People returned by `GET /api/people`.
pub const PEOPLE_RESULTS: i64 = 20;
/// Most genres one search can combine.
pub const MAX_GENRE_FILTERS: usize = 10;
/// Release years a filter may name.
pub const FILTER_YEARS: std::ops::RangeInclusive<i32> = 1870..=2100;
/// "Where to watch" country when the client names none (FR-05.10).
pub const DEFAULT_COUNTRY: &str = "TR";

/// A validated `GET /api/films` request (FR-05.5, FR-05.6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilmSearch {
    /// Trimmed search text; `None` lists by popularity.
    pub text: Option<String>,
    /// A film matches when it has every one of these genres.
    pub genres: Vec<i32>,
    pub year_from: Option<i32>,
    pub year_to: Option<i32>,
    pub director: Option<PersonId>,
    pub actor: Option<PersonId>,
    /// 1-based.
    pub page: u32,
    /// The order of the results (BG-CAT-03).
    pub sort: FilmSort,
    /// How several genres combine (BG-CAT-04).
    pub genre_match: GenreMatch,
}

/// The order of `GET /api/films` (BG-CAT-03).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FilmSort {
    /// Text matches first, then popularity (no text: popularity).
    #[default]
    Relevance,
    /// Newest release first.
    Newest,
    /// TMDB's average rating, highest first.
    Rating,
}

impl FilmSort {
    /// `relevance`, `newest` or `rating`.
    pub fn parse(value: &str) -> Result<Self, AppError> {
        match value.trim() {
            "relevance" => Ok(Self::Relevance),
            "newest" => Ok(Self::Newest),
            "rating" => Ok(Self::Rating),
            _ => Err(invalid("sort must be relevance, newest or rating")),
        }
    }
}

/// How several genre filters combine (BG-CAT-04). `Any` by default, the design's any-of
/// (UI-117, decided 2026-12-15); `all` asks for every genre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GenreMatch {
    /// A film matches with any one of the genres.
    #[default]
    Any,
    /// A film matches only with every one of the genres.
    All,
}

impl GenreMatch {
    /// `any` or `all`.
    pub fn parse(value: &str) -> Result<Self, AppError> {
        match value.trim() {
            "any" => Ok(Self::Any),
            "all" => Ok(Self::All),
            _ => Err(invalid("genre_match must be any or all")),
        }
    }
}

/// The role filter of `GET /api/people` (BG-CAT-05).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonRole {
    /// People with a director credit.
    Director,
    /// People with a cast credit.
    Actor,
}

/// Reads the `role` parameter of `GET /api/people`: absent or empty is no filter.
pub fn person_role(value: Option<&str>) -> Result<Option<PersonRole>, AppError> {
    match value.map(str::trim) {
        None | Some("") => Ok(None),
        Some("director") => Ok(Some(PersonRole::Director)),
        Some("actor") => Ok(Some(PersonRole::Actor)),
        Some(_) => Err(invalid("role must be director or actor")),
    }
}

impl FilmSearch {
    /// Rows to skip before this page.
    pub fn offset(&self) -> i64 {
        i64::from(self.page - 1) * FILMS_PER_PAGE
    }
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::Validation(message.into())
}

/// Reads `GET /api/films` query pairs. Unknown keys are ignored. `genre` may repeat and may hold
/// a comma-separated list.
pub fn film_search(pairs: &[(String, String)]) -> Result<FilmSearch, AppError> {
    let mut search = FilmSearch {
        text: None,
        genres: Vec::new(),
        year_from: None,
        year_to: None,
        director: None,
        actor: None,
        page: 1,
        sort: FilmSort::default(),
        genre_match: GenreMatch::default(),
    };
    for (key, value) in pairs {
        match key.as_str() {
            "q" => search.text = search_text(value)?,
            "genre" => {
                for part in value.split(',').map(str::trim).filter(|p| !p.is_empty()) {
                    let genre = part
                        .parse::<i32>()
                        .ok()
                        .filter(|id| *id > 0)
                        .ok_or_else(|| invalid("genre must be a genre id"))?;
                    if !search.genres.contains(&genre) {
                        search.genres.push(genre);
                    }
                }
            }
            "year_from" => search.year_from = Some(year(value, "year_from")?),
            "year_to" => search.year_to = Some(year(value, "year_to")?),
            "director" => search.director = Some(person_param(value, "director")?),
            "actor" => search.actor = Some(person_param(value, "actor")?),
            "page" => search.page = page(value)?,
            "sort" => search.sort = FilmSort::parse(value)?,
            "genre_match" => search.genre_match = GenreMatch::parse(value)?,
            _ => {}
        }
    }
    if search.genres.len() > MAX_GENRE_FILTERS {
        return Err(invalid(format!(
            "at most {MAX_GENRE_FILTERS} genres can be combined"
        )));
    }
    if let (Some(from), Some(to)) = (search.year_from, search.year_to)
        && from > to
    {
        return Err(invalid("year_from must not be after year_to"));
    }
    Ok(search)
}

/// Trimmed search text of at most [`SEARCH_MAX_CHARS`] characters; empty means none.
pub fn search_text(value: &str) -> Result<Option<String>, AppError> {
    let text = value.trim();
    if text.chars().count() > SEARCH_MAX_CHARS {
        return Err(invalid(format!(
            "q must be at most {SEARCH_MAX_CHARS} characters"
        )));
    }
    if text.chars().any(char::is_control) {
        return Err(invalid("q must not contain control characters"));
    }
    Ok((!text.is_empty()).then(|| text.to_owned()))
}

fn year(value: &str, name: &str) -> Result<i32, AppError> {
    value
        .trim()
        .parse::<i32>()
        .ok()
        .filter(|year| FILTER_YEARS.contains(year))
        .ok_or_else(|| {
            invalid(format!(
                "{name} must be a year from {} to {}",
                FILTER_YEARS.start(),
                FILTER_YEARS.end()
            ))
        })
}

fn person_param(value: &str, name: &str) -> Result<PersonId, AppError> {
    parse_id(value)
        .map(PersonId)
        .ok_or_else(|| invalid(format!("{name} must be a person id")))
}

/// A TMDB id from a path or query: a positive whole number. `None` for anything else, so an
/// unknown or malformed id in a path is simply "not found".
pub fn parse_id(value: &str) -> Option<i64> {
    let value = value.trim();
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    value.parse::<i64>().ok().filter(|id| *id > 0)
}

/// The two `ILIKE` patterns of a search, either of which may match, with `\`, `%` and `_` in
/// `text` taken literally. Text of three or more characters is found anywhere. Shorter text is in
/// nearly every title and no trigram index helps, so "anywhere" would read the whole table
/// (SR-26): one character matches a whole title or name, two the start of a word.
pub fn search_patterns(text: &str) -> [String; 2] {
    let mut literal = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '\\' | '%' | '_') {
            literal.push('\\');
        }
        literal.push(c);
    }
    match text.chars().count() {
        0 | 1 => [literal.clone(), literal],
        2 => [format!("{literal}%"), format!("% {literal}%")],
        _ => [format!("%{literal}%"), format!("%{literal}%")],
    }
}

/// The "Where to watch" country: an ISO 3166-1 code of two capital letters, [`DEFAULT_COUNTRY`]
/// when the client names none (FR-05.10).
pub fn country(value: Option<&str>) -> Result<String, AppError> {
    match value.map(str::trim).filter(|v| !v.is_empty()) {
        None => Ok(DEFAULT_COUNTRY.to_owned()),
        Some(code) if code.len() == 2 && code.bytes().all(|b| b.is_ascii_uppercase()) => {
            Ok(code.to_owned())
        }
        Some(_) => Err(invalid(
            "country must be two capital letters, for example TR",
        )),
    }
}

/// A validated `GET /api/releases/upcoming` request (FR-06.4; design §7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpcomingRequest {
    /// Only films of this genre.
    pub genre: Option<i32>,
    /// 1-based, 20 films per page.
    pub page: u32,
}

impl UpcomingRequest {
    /// Rows to skip before this page.
    pub fn offset(&self) -> i64 {
        i64::from(self.page - 1) * FILMS_PER_PAGE
    }
}

/// Reads `GET /api/releases/upcoming` query pairs. Unknown keys are ignored.
pub fn upcoming_request(pairs: &[(String, String)]) -> Result<UpcomingRequest, AppError> {
    let mut request = UpcomingRequest {
        genre: None,
        page: 1,
    };
    for (key, value) in pairs {
        match key.as_str() {
            "genre" => {
                request.genre = Some(
                    value
                        .trim()
                        .parse::<i32>()
                        .ok()
                        .filter(|id| *id > 0)
                        .ok_or_else(|| invalid("genre must be one genre id"))?,
                );
            }
            "page" => request.page = page(value)?,
            _ => {}
        }
    }
    Ok(request)
}

fn page(value: &str) -> Result<u32, AppError> {
    value
        .trim()
        .parse::<u32>()
        .ok()
        .filter(|page| (1..=MAX_FILM_PAGE).contains(page))
        .ok_or_else(|| invalid(format!("page must be 1 to {MAX_FILM_PAGE}")))
}

/// A film on "Coming Soon" (FR-06.2, FR-06.3).
#[derive(Debug, Clone, PartialEq)]
pub struct UpcomingFilm {
    pub id: FilmId,
    pub title: String,
    pub original_title: String,
    pub poster_path: Option<String>,
    /// Genre names in TMDB's order.
    pub genres: Vec<String>,
    /// The Turkish release date when it is known, else the primary release date.
    pub release_date: time::Date,
    /// `release_date` is the Turkish date (FR-06.3).
    pub turkish_date: bool,
}

/// The release of a film that is still ahead in Turkey, or, without a Turkish date, anywhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpcomingRelease {
    pub date: time::Date,
    /// `date` is the Turkish date (FR-06.3).
    pub turkish_date: bool,
    /// The film is already out elsewhere, so people may have seen it.
    pub released: bool,
}

/// What is ahead for a film with these dates on `today`; `None` when it is out, also when no
/// date is known. A film counts as out on its release day.
pub fn upcoming_release(
    today: time::Date,
    turkish: Option<time::Date>,
    primary: Option<time::Date>,
) -> Option<UpcomingRelease> {
    let date = turkish.or(primary).filter(|date| *date > today)?;
    Some(UpcomingRelease {
        date,
        turkish_date: turkish.is_some(),
        released: primary.is_some_and(|date| date <= today),
    })
}

/// One page of "Coming Soon".
#[derive(Debug, Clone, PartialEq)]
pub struct UpcomingFilms {
    pub films: Vec<UpcomingFilm>,
    pub page: u32,
    pub has_more: bool,
}

/// A film in a list: what `catalog.films` alone can show (FR-05.12, FR-05.13).
#[derive(Debug, Clone, PartialEq)]
pub struct FilmCard {
    pub id: FilmId,
    pub title: String,
    pub original_title: String,
    pub release_year: Option<i32>,
    pub poster_path: Option<String>,
    pub genres: Vec<String>,
    /// In credit order; empty when the film's details are not stored (BG-CAT-02).
    pub directors: Vec<Director>,
}

/// One page of film search results.
#[derive(Debug, Clone, PartialEq)]
pub struct FilmCards {
    pub films: Vec<FilmCard>,
    pub page: u32,
    pub has_more: bool,
    /// Films matching the search and filters, all pages together (BG-CAT-03).
    pub total: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonCard {
    pub id: PersonId,
    pub name: String,
    pub profile_path: Option<String>,
    pub known_for_department: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Genre {
    pub id: i32,
    pub name: String,
}

/// The film page (FR-05.3, FR-05.7).
#[derive(Debug, Clone, PartialEq)]
pub struct FilmPage {
    pub film: FilmSummary,
    /// `None` when the details are not stored and cannot be loaded right now (NFR-21).
    pub details: Option<FilmDetails>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FilmDetails {
    pub overview: String,
    pub backdrop_path: Option<String>,
    /// The directors with their photos, in credit order (`character` is `None`).
    pub directors: Vec<CastMember>,
    /// Main cast in billing order.
    pub cast: Vec<CastMember>,
    /// The platforms of the requested country, in [`Platform::ALL`] order; empty hides
    /// "Where to watch" (FR-05.11).
    pub platforms: Vec<PlatformLink>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CastMember {
    pub id: PersonId,
    pub name: String,
    pub character: Option<String>,
    pub profile_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformLink {
    pub platform: Platform,
    /// A search for the film on the platform (FR-05.8, FR-05.9).
    pub search_url: String,
    /// How the film is offered there, in the order stream, rent, buy; at least one (BG-CAT-08).
    pub kinds: Vec<WatchKind>,
    /// TMDB logo path of the platform's main provider in the country; `None`: the client's own
    /// icon for the platform's key.
    pub logo_path: Option<String>,
}

/// How a platform offers a film (FR-05.7; BG-CAT-08). TMDB's "free" and "ads" count as stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum WatchKind {
    Stream,
    Rent,
    Buy,
}

impl From<ProviderKind> for WatchKind {
    fn from(kind: ProviderKind) -> Self {
        match kind {
            ProviderKind::Stream => Self::Stream,
            ProviderKind::Rent => Self::Rent,
            ProviderKind::Buy => Self::Buy,
        }
    }
}

/// The person page (FR-05.4).
#[derive(Debug, Clone, PartialEq)]
pub struct PersonPage {
    pub id: PersonId,
    pub name: String,
    pub biography: String,
    pub profile_path: Option<String>,
    /// `YYYY-MM-DD`.
    pub birthday: Option<String>,
    pub deathday: Option<String>,
    /// TMDB's department, for example `Directing` or `Acting` (BG-CAT-06).
    pub known_for_department: Option<String>,
    /// Newest release first.
    pub directed: Vec<FilmCard>,
    pub acted: Vec<ActedFilm>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ActedFilm {
    pub film: FilmCard,
    pub character: Option<String>,
}

/// The platforms "Where to watch" shows (design §3). Every other provider in TMDB's data is left
/// out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Platform {
    Netflix,
    PrimeVideo,
    DisneyPlus,
    AppleTv,
    HboMax,
    Mubi,
}

impl Platform {
    /// The order of the icons on the film page.
    pub const ALL: [Self; 6] = [
        Self::Netflix,
        Self::PrimeVideo,
        Self::DisneyPlus,
        Self::AppleTv,
        Self::HboMax,
        Self::Mubi,
    ];

    /// The platform of a TMDB provider, by its name. TMDB splits some platforms into several
    /// providers ("Apple TV+" and "Apple TV", "Amazon Prime Video" and "Amazon Video",
    /// "Netflix basic with Ads"); they map to one platform. Amazon and Apple "channels" are
    /// other services sold through those stores and are left out.
    pub fn from_provider_name(name: &str) -> Option<Self> {
        let name = name.trim().to_lowercase();
        if name.contains("channel") {
            return None;
        }
        if name.starts_with("netflix") {
            Some(Self::Netflix)
        } else if name.starts_with("amazon prime video") || name == "amazon video" {
            Some(Self::PrimeVideo)
        } else if name.starts_with("disney plus") || name.starts_with("disney+") {
            Some(Self::DisneyPlus)
        } else if name.starts_with("apple tv") {
            Some(Self::AppleTv)
        } else if name.starts_with("hbo max") || name == "max" {
            Some(Self::HboMax)
        } else if name == "mubi" {
            Some(Self::Mubi)
        } else {
            None
        }
    }

    /// Stable key the clients use to pick the icon.
    pub fn key(self) -> &'static str {
        match self {
            Self::Netflix => "netflix",
            Self::PrimeVideo => "prime_video",
            Self::DisneyPlus => "disney_plus",
            Self::AppleTv => "apple_tv",
            Self::HboMax => "hbo_max",
            Self::Mubi => "mubi",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Netflix => "Netflix",
            Self::PrimeVideo => "Prime Video",
            Self::DisneyPlus => "Disney+",
            Self::AppleTv => "Apple TV",
            Self::HboMax => "HBO Max",
            Self::Mubi => "MUBI",
        }
    }

    /// The platform's website on a search for `title`.
    pub fn search_url(self, title: &str) -> String {
        let base = match self {
            Self::Netflix => "https://www.netflix.com/search?q=",
            Self::PrimeVideo => "https://www.primevideo.com/search?phrase=",
            Self::DisneyPlus => "https://www.disneyplus.com/search?q=",
            Self::AppleTv => "https://tv.apple.com/search?term=",
            Self::HboMax => "https://play.hbomax.com/search?q=",
            Self::Mubi => "https://mubi.com/search/films?query=",
        };
        format!("{base}{}", percent_encode(title))
    }
}

/// One way one TMDB provider offers a film in a country (`catalog.film_providers` with its
/// provider).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderOffer {
    pub name: String,
    pub kind: ProviderKind,
    pub logo_path: Option<String>,
    /// TMDB's order of providers, lowest first.
    pub display_priority: i32,
    pub provider_id: i32,
}

/// The platforms among a film's offers in one country: each once, in [`Platform::ALL`] order,
/// with a search for `title`, every kind of its providers, and the logo of its main provider
/// (the lowest `display_priority`, then the lowest id). The order of `offers` does not matter.
pub fn platform_links(offers: &[ProviderOffer], title: &str) -> Vec<PlatformLink> {
    Platform::ALL
        .into_iter()
        .filter_map(|platform| {
            let offers: Vec<&ProviderOffer> = offers
                .iter()
                .filter(|offer| Platform::from_provider_name(&offer.name) == Some(platform))
                .collect();
            let main = offers
                .iter()
                .min_by_key(|offer| (offer.display_priority, offer.provider_id))?;
            let kinds: BTreeSet<WatchKind> = offers.iter().map(|offer| offer.kind.into()).collect();
            Some(PlatformLink {
                platform,
                search_url: platform.search_url(title),
                kinds: kinds.into_iter().collect(),
                logo_path: main.logo_path.clone(),
            })
        })
        .collect()
}

/// Percent-encodes everything except RFC 3986's unreserved characters, so any title is safe
/// inside a query string.
fn percent_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// On-demand TMDB fetches when a page is opened (FR-05.14): how long one may take, and how many
/// all users together and one client may start per minute (design §2.3; provisional numbers).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnDemandFetch {
    pub timeout: std::time::Duration,
    pub per_minute: u32,
    /// One client's share of `per_minute`, so nobody uses it up for everyone (SR-11).
    pub per_client: u32,
}

impl Default for OnDemandFetch {
    fn default() -> Self {
        Self {
            timeout: std::time::Duration::from_secs(5),
            per_minute: 30,
            per_client: 10,
        }
    }
}

/// After a failed on-demand fetch the page does not ask TMDB again for this long (SR-11). Short,
/// so pages fill soon after an outage.
pub const RETRY_FAILED_FETCH_MINUTES: i32 = 10;
/// The same after TMDB answered that it does not know the film or person: a day.
pub const RETRY_UNKNOWN_MINUTES: i32 = 24 * 60;

/// Who opened a page, as the key of their share of the on-demand fetches. `services/api` sets it
/// from the visitor's address (identity's `ClientIp`, a crate of the same layer). The default is
/// a caller whose address is not known: they all share one client's budget.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct FetchClient(String);

impl FetchClient {
    pub fn new(key: impl Into<String>) -> Self {
        Self(key.into())
    }
}

/// The on-demand fetches started in a fixed one-minute window, in total and per client. It holds
/// at most `per_minute` clients: only a fetch that may start is counted.
#[derive(Debug)]
pub struct FetchWindow {
    start: std::time::Instant,
    total: u32,
    by_client: HashMap<FetchClient, u32>,
}

impl FetchWindow {
    pub fn new(now: std::time::Instant) -> Self {
        Self {
            start: now,
            total: 0,
            by_client: HashMap::new(),
        }
    }

    /// Whether `client` may start one more fetch at `now`; counts it when so.
    pub fn take(
        &mut self,
        client: &FetchClient,
        now: std::time::Instant,
        limits: &OnDemandFetch,
    ) -> bool {
        if now.duration_since(self.start) >= std::time::Duration::from_secs(60) {
            *self = Self::new(now);
        }
        let used = self.by_client.get(client).copied().unwrap_or(0);
        if self.total >= limits.per_minute || used >= limits.per_client {
            return false;
        }
        self.total += 1;
        self.by_client.insert(client.clone(), used + 1);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn popular_limit_stays_between_one_and_the_maximum() {
        assert_eq!(popular_limit(0), 1);
        assert_eq!(popular_limit(20), 20);
        assert_eq!(popular_limit(100), 100);
        assert_eq!(popular_limit(10_000), 100);
    }

    #[test]
    fn year_slice_covers_the_whole_year() {
        assert_eq!(ReleaseSlice::Year(2010).first_day(), "2010-01-01");
        assert_eq!(ReleaseSlice::Year(2010).last_day(), "2010-12-31");
    }

    #[test]
    fn year_splits_into_twelve_months_and_months_do_not_split() {
        let months = ReleaseSlice::Year(2024).split();
        assert_eq!(months.len(), 12);
        assert_eq!(months[0], ReleaseSlice::Month(2024, 1));
        assert!(ReleaseSlice::Month(2024, 1).split().is_empty());
    }

    #[test]
    fn month_slice_ends_on_the_last_day_of_the_month() {
        assert_eq!(ReleaseSlice::Month(2024, 2).last_day(), "2024-02-29");
        assert_eq!(ReleaseSlice::Month(2023, 2).last_day(), "2023-02-28");
        assert_eq!(ReleaseSlice::Month(1900, 2).last_day(), "1900-02-28");
        assert_eq!(ReleaseSlice::Month(2000, 2).last_day(), "2000-02-29");
        assert_eq!(ReleaseSlice::Month(2024, 4).last_day(), "2024-04-30");
        assert_eq!(ReleaseSlice::Month(2024, 12).last_day(), "2024-12-31");
    }

    #[test]
    fn year_of_unix_seconds_handles_year_boundaries() {
        assert_eq!(year_of_unix_seconds(0), 1970);
        // 2026-12-31T23:59:59Z and 2027-01-01T00:00:00Z
        assert_eq!(year_of_unix_seconds(1_798_761_599), 2026);
        assert_eq!(year_of_unix_seconds(1_798_761_600), 2027);
        // 2024-02-29T12:00:00Z
        assert_eq!(year_of_unix_seconds(1_709_208_000), 2024);
    }

    #[test]
    fn date_part_accepts_dates_and_timestamps_only() {
        assert_eq!(date_part("2010-07-15").as_deref(), Some("2010-07-15"));
        assert_eq!(
            date_part("2010-07-30T00:00:00.000Z").as_deref(),
            Some("2010-07-30")
        );
        assert_eq!(date_part(""), None);
        assert_eq!(date_part("2010-7-15"), None);
        assert_eq!(date_part("not a date"), None);
    }

    #[test]
    fn provider_groups_map_to_stream_rent_buy() {
        assert_eq!(
            ProviderKind::from_tmdb("flatrate"),
            Some(ProviderKind::Stream)
        );
        assert_eq!(ProviderKind::from_tmdb("free"), Some(ProviderKind::Stream));
        assert_eq!(ProviderKind::from_tmdb("ads"), Some(ProviderKind::Stream));
        assert_eq!(ProviderKind::from_tmdb("rent"), Some(ProviderKind::Rent));
        assert_eq!(ProviderKind::from_tmdb("buy"), Some(ProviderKind::Buy));
        assert_eq!(ProviderKind::from_tmdb("link"), None);
        assert_eq!(ProviderKind::Stream.as_str(), "stream");
    }

    #[test]
    fn turkish_release_prefers_the_earliest_theatrical_date() {
        let releases = vec![
            ("2010-07-01T00:00:00.000Z".to_owned(), 1),
            ("2010-08-06T00:00:00.000Z".to_owned(), 3),
            ("2010-07-30T00:00:00.000Z".to_owned(), 3),
            ("2010-07-20T00:00:00.000Z".to_owned(), 2),
        ];
        assert_eq!(
            pick_turkish_release(&releases),
            Some(("2010-07-30".to_owned(), 3))
        );
    }

    #[test]
    fn turkish_release_falls_back_to_limited_then_any_type() {
        let limited = vec![("2011-01-10".to_owned(), 4), ("2011-02-01".to_owned(), 2)];
        assert_eq!(
            pick_turkish_release(&limited),
            Some(("2011-02-01".to_owned(), 2))
        );

        let digital_only = vec![("2012-03-05".to_owned(), 4), ("2012-01-05".to_owned(), 5)];
        assert_eq!(
            pick_turkish_release(&digital_only),
            Some(("2012-01-05".to_owned(), 5))
        );

        assert_eq!(pick_turkish_release(&[]), None);
        assert_eq!(pick_turkish_release(&[("".to_owned(), 3)]), None);
        assert_eq!(pick_turkish_release(&[("2012-01-05".to_owned(), 9)]), None);
    }

    #[test]
    fn keeps_main_cast_and_key_crew_only() {
        assert!(keeps_cast_credit(0));
        assert!(keeps_cast_credit(14));
        assert!(!keeps_cast_credit(15));
        assert!(!keeps_cast_credit(-1));
        assert!(keeps_crew_credit("Director"));
        assert!(keeps_crew_credit("Original Music Composer"));
        assert!(!keeps_crew_credit("Gaffer"));
    }

    fn query(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    #[test]
    fn film_search_reads_every_parameter() {
        let search = film_search(&query(&[
            ("q", "  Başlangıç "),
            ("genre", "28,878"),
            ("genre", "28"),
            ("year_from", "2000"),
            ("year_to", "2010"),
            ("director", "525"),
            ("actor", "6193"),
            ("page", "3"),
            ("unknown", "ignored"),
        ]))
        .unwrap();
        assert_eq!(search.text.as_deref(), Some("Başlangıç"));
        assert_eq!(search.genres, [28, 878]);
        assert_eq!((search.year_from, search.year_to), (Some(2000), Some(2010)));
        assert_eq!(search.director, Some(PersonId(525)));
        assert_eq!(search.actor, Some(PersonId(6193)));
        assert_eq!(search.offset(), 40);
    }

    #[test]
    fn film_search_defaults_and_limits() {
        let empty = film_search(&[]).unwrap();
        assert_eq!(empty.page, 1);
        assert_eq!(empty.text, None);
        assert_eq!(film_search(&query(&[("q", "   ")])).unwrap().text, None);

        let eleven_genres: String = (1..=11)
            .map(|g| g.to_string())
            .collect::<Vec<_>>()
            .join(",");
        for bad in [
            vec![("page", "0")],
            vec![("page", "51")],
            vec![("page", "x")],
            vec![("year_from", "1869")],
            vec![("year_to", "2101")],
            vec![("year_from", "2011"), ("year_to", "2010")],
            vec![("genre", "0")],
            vec![("genre", eleven_genres.as_str())],
            vec![("actor", "12a")],
            vec![("q", "bad\u{0}text")],
        ] {
            assert!(film_search(&query(&bad)).is_err(), "{bad:?}");
        }
        assert!(search_text(&"ç".repeat(SEARCH_MAX_CHARS)).is_ok());
        assert!(search_text(&"ç".repeat(SEARCH_MAX_CHARS + 1)).is_err());
    }

    #[test]
    fn ids_are_positive_whole_numbers() {
        assert_eq!(parse_id("27205"), Some(27205));
        assert_eq!(parse_id("0"), None);
        assert_eq!(parse_id("-5"), None);
        assert_eq!(parse_id("+5"), None);
        assert_eq!(parse_id("1e3"), None);
        assert_eq!(parse_id("99999999999999999999"), None);
    }

    #[test]
    fn search_patterns_escape_like_wildcards_and_narrow_short_text() {
        assert_eq!(search_patterns("nolan"), ["%nolan%", "%nolan%"]);
        assert_eq!(
            search_patterns("50%_off\\"),
            ["%50\\%\\_off\\\\%", "%50\\%\\_off\\\\%"]
        );
        assert_eq!(search_patterns("up"), ["up%", "% up%"]);
        assert_eq!(search_patterns("şu"), ["şu%", "% şu%"]);
        assert_eq!(search_patterns("%"), ["\\%", "\\%"]);
    }

    #[test]
    fn country_defaults_to_turkey_and_needs_two_capitals() {
        assert_eq!(country(None).unwrap(), "TR");
        assert_eq!(country(Some(" ")).unwrap(), "TR");
        assert_eq!(country(Some("DE")).unwrap(), "DE");
        for bad in ["de", "DEU", "D", "1A", "ÇÖ"] {
            assert!(country(Some(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn tmdb_providers_map_to_the_platforms() {
        let cases = [
            ("Netflix", Some(Platform::Netflix)),
            ("Netflix basic with Ads", Some(Platform::Netflix)),
            ("Amazon Prime Video", Some(Platform::PrimeVideo)),
            ("Amazon Prime Video with Ads", Some(Platform::PrimeVideo)),
            ("Amazon Video", Some(Platform::PrimeVideo)),
            ("Disney Plus", Some(Platform::DisneyPlus)),
            ("Apple TV", Some(Platform::AppleTv)),
            ("Apple TV Plus", Some(Platform::AppleTv)),
            ("Apple TV+", Some(Platform::AppleTv)),
            ("HBO Max", Some(Platform::HboMax)),
            ("Max", Some(Platform::HboMax)),
            ("HBO Max Amazon Channel", None),
            ("Apple TV Plus Amazon Channel", None),
            ("MUBI", Some(Platform::Mubi)),
            ("BluTV", None),
            ("Maxdome", None),
        ];
        for (name, platform) in cases {
            assert_eq!(Platform::from_provider_name(name), platform, "{name}");
        }
    }

    fn offer(
        name: &str,
        kind: ProviderKind,
        logo_path: Option<&str>,
        display_priority: i32,
        provider_id: i32,
    ) -> ProviderOffer {
        ProviderOffer {
            name: name.to_owned(),
            kind,
            logo_path: logo_path.map(str::to_owned),
            display_priority,
            provider_id,
        }
    }

    #[test]
    fn platform_links_are_unique_ordered_and_encode_the_title() {
        let offers = [
            offer("Apple TV", ProviderKind::Rent, None, 4, 2),
            offer("MUBI", ProviderKind::Stream, None, 9, 11),
            offer("BluTV", ProviderKind::Stream, None, 5, 341),
            offer(
                "Netflix basic with Ads",
                ProviderKind::Stream,
                None,
                7,
                1796,
            ),
            offer("Apple TV Plus", ProviderKind::Stream, None, 3, 350),
            offer("Netflix", ProviderKind::Stream, None, 1, 8),
        ];
        let links = platform_links(&offers, "Kış Uykusu & 2");
        let keys: Vec<&str> = links.iter().map(|l| l.platform.key()).collect();
        assert_eq!(keys, ["netflix", "apple_tv", "mubi"]);
        assert_eq!(
            links[1].search_url,
            "https://tv.apple.com/search?term=K%C4%B1%C5%9F%20Uykusu%20%26%202"
        );
        assert!(platform_links(&[], "x").is_empty());
    }

    #[test]
    fn platform_links_collect_kinds_in_order() {
        let offers = [
            offer("Apple TV", ProviderKind::Buy, None, 4, 2),
            offer("Apple TV", ProviderKind::Rent, None, 4, 2),
            offer("Apple TV Plus", ProviderKind::Stream, None, 3, 350),
            offer("Netflix", ProviderKind::Stream, None, 1, 8),
            offer(
                "Netflix basic with Ads",
                ProviderKind::Stream,
                None,
                7,
                1796,
            ),
            offer("Amazon Video", ProviderKind::Buy, None, 6, 10),
        ];
        let kinds: Vec<(Platform, Vec<WatchKind>)> = platform_links(&offers, "x")
            .into_iter()
            .map(|link| (link.platform, link.kinds))
            .collect();
        assert_eq!(
            kinds,
            [
                (Platform::Netflix, vec![WatchKind::Stream]),
                (Platform::PrimeVideo, vec![WatchKind::Buy]),
                (
                    Platform::AppleTv,
                    vec![WatchKind::Stream, WatchKind::Rent, WatchKind::Buy]
                ),
            ]
        );
    }

    #[test]
    fn logo_from_lowest_display_priority() {
        let logo = |offers: &[ProviderOffer]| platform_links(offers, "x")[0].logo_path.clone();

        let ads = offer(
            "Netflix basic with Ads",
            ProviderKind::Stream,
            Some("/ads.png"),
            7,
            1796,
        );
        let main = offer("Netflix", ProviderKind::Stream, Some("/netflix.png"), 1, 8);
        assert_eq!(
            logo(&[ads.clone(), main.clone()]).as_deref(),
            Some("/netflix.png")
        );
        assert_eq!(logo(&[main, ads]).as_deref(), Some("/netflix.png"));

        // The same priority: the lowest provider id.
        let plus = offer(
            "Apple TV Plus",
            ProviderKind::Stream,
            Some("/plus.png"),
            3,
            350,
        );
        let store = offer("Apple TV", ProviderKind::Rent, Some("/store.png"), 3, 2);
        assert_eq!(logo(&[plus, store]).as_deref(), Some("/store.png"));

        // Another service's logo is never used, even with a lower priority.
        let channel = offer(
            "HBO Max Amazon Channel",
            ProviderKind::Stream,
            Some("/ch.png"),
            0,
            1825,
        );
        let hbo = offer("HBO Max", ProviderKind::Stream, None, 5, 1899);
        assert_eq!(logo(&[channel, hbo]), None);
    }

    #[test]
    fn mubi_maps_and_its_channel_does_not() {
        assert_eq!(Platform::from_provider_name("MUBI"), Some(Platform::Mubi));
        assert_eq!(Platform::from_provider_name(" mubi "), Some(Platform::Mubi));
        assert_eq!(Platform::from_provider_name("MUBI Amazon Channel"), None);
        assert_eq!(Platform::ALL.last(), Some(&Platform::Mubi));
    }

    #[test]
    fn mubi_search_url_encodes_the_title() {
        assert_eq!(
            Platform::Mubi.search_url("Kış Uykusu & 2"),
            "https://mubi.com/search/films?query=K%C4%B1%C5%9F%20Uykusu%20%26%202"
        );
    }

    #[test]
    fn stored_provider_kinds_are_read_back() {
        for kind in [ProviderKind::Stream, ProviderKind::Rent, ProviderKind::Buy] {
            assert_eq!(ProviderKind::from_stored(kind.as_str()), Some(kind));
        }
        assert_eq!(ProviderKind::from_stored("flatrate"), None);
    }

    fn day(year: i32, month: time::Month, day: u8) -> time::Date {
        time::Date::from_calendar_date(year, month, day).unwrap()
    }

    fn search(query: &[(&str, &str)]) -> Result<FilmSearch, AppError> {
        let pairs: Vec<(String, String)> = query
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        film_search(&pairs)
    }

    #[test]
    fn film_search_reads_sort() {
        assert_eq!(search(&[]).unwrap().sort, FilmSort::Relevance);
        assert_eq!(
            search(&[("sort", "newest")]).unwrap().sort,
            FilmSort::Newest
        );
        assert_eq!(
            search(&[("sort", "rating")]).unwrap().sort,
            FilmSort::Rating
        );
    }

    #[test]
    fn unknown_sort_is_422() {
        assert!(matches!(
            search(&[("sort", "random")]),
            Err(AppError::Validation(_))
        ));
    }

    #[test]
    fn genre_match_defaults_to_any() {
        assert_eq!(search(&[]).unwrap().genre_match, GenreMatch::Any);
        assert_eq!(
            search(&[("genre_match", "all")]).unwrap().genre_match,
            GenreMatch::All
        );
    }

    #[test]
    fn unknown_genre_match_is_422() {
        assert!(matches!(
            search(&[("genre_match", "some")]),
            Err(AppError::Validation(_))
        ));
    }

    #[test]
    fn person_role_reads_director_and_actor() {
        assert_eq!(person_role(None).unwrap(), None);
        assert_eq!(
            person_role(Some("director")).unwrap(),
            Some(PersonRole::Director)
        );
        assert_eq!(person_role(Some("actor")).unwrap(), Some(PersonRole::Actor));
        assert!(matches!(
            person_role(Some("writer")),
            Err(AppError::Validation(_))
        ));
    }

    #[test]
    fn is_upcoming_only_after_today() {
        let today = time::macros::date!(2026 - 12 - 18);
        assert!(is_upcoming(
            Some(time::macros::date!(2026 - 12 - 19)),
            today
        ));
        assert!(!is_upcoming(Some(today), today), "a release today is out");
        assert!(!is_upcoming(
            Some(time::macros::date!(2026 - 12 - 17)),
            today
        ));
        assert!(!is_upcoming(None, today));
    }

    #[test]
    fn release_date_prefers_turkish() {
        let turkish = day(2010, time::Month::July, 30);
        let primary = day(2010, time::Month::July, 15);
        let expected = Some(ReleaseDate {
            date: turkish,
            turkish: true,
        });
        assert_eq!(release_date(Some(turkish), Some(primary)), expected);
        assert_eq!(release_date(Some(turkish), None), expected);
    }

    #[test]
    fn release_date_falls_back_to_primary() {
        let primary = day(2014, time::Month::November, 5);
        assert_eq!(
            release_date(None, Some(primary)),
            Some(ReleaseDate {
                date: primary,
                turkish: false,
            })
        );
    }

    #[test]
    fn none_without_dates() {
        assert_eq!(release_date(None, None), None);
    }

    #[test]
    fn fetch_window_allows_per_minute_and_per_client_then_resets() {
        let start = std::time::Instant::now();
        let minute = std::time::Duration::from_secs(60);
        let limits = OnDemandFetch {
            per_minute: 3,
            per_client: 2,
            ..OnDemandFetch::default()
        };
        let [ada, ben, cem] = ["a", "b", "c"].map(FetchClient::new);
        let mut window = FetchWindow::new(start);
        assert!(window.take(&ada, start, &limits));
        assert!(window.take(&ada, start, &limits));
        assert!(!window.take(&ada, start, &limits), "Ada's share is used");
        assert!(window.take(&ben, start, &limits));
        assert!(
            !window.take(&cem, start + minute / 2, &limits),
            "the budget of everyone is used"
        );
        assert!(window.take(&ada, start + minute, &limits));
        assert_eq!((window.total, window.by_client.len()), (1, 1));
    }
}
