//! Pure business rules of the catalog area: plain Rust, no database, HTTP or async.

use kernel::{FilmId, PersonId};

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
}
