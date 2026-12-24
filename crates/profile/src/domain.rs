//! Pure business rules of the profile area: plain Rust, no database, HTTP or async.

use std::collections::{HashMap, HashSet};

use kernel::{AppError, FilmId, UserId};

pub mod photo;
pub mod stats;

/// A rating from 0.5 to 5 stars in half-star steps (FR-08.2), kept as a number of half stars
/// (1–10) so that it is stored and compared without rounding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stars(u8);

impl Stars {
    /// Accepts 0.5, 1.0, …, 5.0 and refuses anything else with the reason.
    pub fn new(stars: f32) -> Result<Self, AppError> {
        let half_stars = stars * 2.0;
        if half_stars.is_finite() && half_stars.fract() == 0.0 && (1.0..=10.0).contains(&half_stars)
        {
            // In 1..=10 and whole, so the cast is exact.
            Ok(Self(half_stars as u8))
        } else {
            Err(AppError::Validation(
                "A rating must be from 0.5 to 5 stars in half-star steps.".to_owned(),
            ))
        }
    }

    /// The stored form: 1 = 0.5 stars … 10 = 5 stars.
    pub fn half_stars(self) -> i16 {
        self.0.into()
    }
}

/// Stars from the stored number of half stars.
pub fn stars_from_half(half_stars: i16) -> f32 {
    f32::from(half_stars) / 2.0
}

/// The diary data of the log a review belongs to.
#[derive(Debug, Clone, PartialEq)]
pub struct Viewing {
    /// `YYYY-MM-DD`.
    pub watched_on: String,
    /// The rating given in that log, in stars.
    pub rating: Option<f32>,
    pub rewatch: bool,
}

/// What a film page shows of the viewing a review belongs to (FR-08.7, SEC-PROF-10): the watch
/// date, the log's rating and the rewatch mark are diary data, so they are shown only when the
/// viewer may see the author's diary (`diary_visible`) or wrote the review (`own`); otherwise
/// none of them. The review's text is governed by the reviews level instead.
pub fn shown_viewing(diary_visible: bool, own: bool, viewing: Viewing) -> Option<Viewing> {
    (diary_visible || own).then_some(viewing)
}

/// A watch date must be written as `YYYY-MM-DD`. Whether the day exists (`2026-02-30`) and
/// whether it is in the future are checked by the database, which knows the calendar and today.
pub fn check_date_format(date: &str) -> Result<(), AppError> {
    let bytes = date.as_bytes();
    let well_formed = bytes.len() == 10
        && bytes.iter().enumerate().all(|(i, byte)| match i {
            4 | 7 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        });
    if well_formed {
        Ok(())
    } else {
        Err(invalid_date())
    }
}

pub fn invalid_date() -> AppError {
    AppError::Validation("The watch date must be a real day written as YYYY-MM-DD.".to_owned())
}

pub fn future_date() -> AppError {
    AppError::Validation("The watch date cannot be in the future.".to_owned())
}

pub fn not_released() -> AppError {
    AppError::Validation("This film is not released yet.".to_owned())
}

/// One question about watched films names at most this many: a person page shows up to 300
/// films they directed and 300 they acted in.
pub const MAX_WATCHED_FILMS: usize = 600;

/// A diary filter: a month (1–12) only together with a year (FR-08.5).
pub fn check_period(year: Option<i32>, month: Option<u32>) -> Result<(), AppError> {
    match (year, month) {
        (None, Some(_)) => Err(AppError::Validation(
            "Choose a year to filter by month.".to_owned(),
        )),
        (_, Some(month)) if !(1..=12).contains(&month) => Err(AppError::Validation(
            "The month must be from 1 to 12.".to_owned(),
        )),
        _ => Ok(()),
    }
}

/// A film's average rating in stars from the average number of half stars, rounded to two
/// decimals (FR-08.7).
pub fn average_stars(average_half_stars: f64) -> f32 {
    ((average_half_stars / 2.0) * 100.0).round() as f32 / 100.0
}

/// The lobby shows at most this many favorite films (FR-07.2): the four poster slots of the
/// lobby design. The table does not check it, so changing it needs no migration.
pub const MAX_FAVORITES: usize = 4;

/// A new list of favorite films is valid when it has at most four films and none twice.
pub fn check_favorites(films: &[FilmId]) -> Result<(), AppError> {
    if films.len() > MAX_FAVORITES {
        return Err(AppError::Validation(format!(
            "You can choose at most {MAX_FAVORITES} favorite films."
        )));
    }
    let mut seen = HashSet::new();
    if !films.iter().all(|film| seen.insert(film)) {
        return Err(AppError::Validation(
            "A film can be a favorite only once.".to_owned(),
        ));
    }
    Ok(())
}

/// SEC-PROF-01: profile writes per user per minute, all write routes together. A user logging a
/// long watch history by hand stays far below it.
pub const WRITES_PER_MINUTE: u32 = 60;

/// SEC-PROF-06: photo uploads per user per hour, on top of the write limit. An upload is up to
/// 5 MB, so it gets its own, smaller budget.
///
/// Provisional — to be reconsidered later.
pub const PHOTO_UPLOADS_PER_HOUR: u32 = 10;

/// SR-13: photo uploads read at the same time on one API instance, all users together. Each
/// may hold about 15 MB for a moment (the received chunks, the one buffer they are copied into
/// and the cleaned copy, up to 5 MB each), so four keep uploads under about 60 MB on the 1 GiB
/// staging VM (ADR 0031) however many accounts send at once. One more is refused at once
/// (`RateLimited`, retry after a second) instead of waiting, so no request sits on an unread
/// body holding a connection and the 120 s upload timeout.
pub const MAX_CONCURRENT_PHOTO_UPLOADS: usize = 4;

/// Items per page of a profile list (diary, watchlist).
pub const PAGE_SIZE: i64 = 30;

/// The last page a list answers, so a request cannot ask the database to skip without end.
pub const MAX_PAGE: u32 = 100;

/// A page number from 1 to [`MAX_PAGE`].
pub fn check_page(page: u32) -> Result<(), AppError> {
    if (1..=MAX_PAGE).contains(&page) {
        Ok(())
    } else {
        Err(AppError::Validation(format!(
            "The page must be from 1 to {MAX_PAGE}."
        )))
    }
}

/// The film page reads at most this many of a film's newest reviews (FR-08.7): every page a
/// request can ask for, plus one to tell whether more follow. The window holds one review per
/// author (their newest) and leaves out suspended authors and those blocked with the viewer,
/// so one account takes one slot at most (SR-12). Reviews of authors whose reviews are private
/// to the viewer still take their slot and are skipped, so a viewer reaches the newest 3000
/// authors' reviews, fewer when some are hidden. It bounds the read for a film with many
/// reviews.
pub const REVIEW_WINDOW: i64 = MAX_PAGE as i64 * PAGE_SIZE + 1;

/// Rows to skip before `page` (1-based).
pub fn offset(page: u32) -> i64 {
    i64::from(page.saturating_sub(1)) * PAGE_SIZE
}

/// Splits rows read with one more than [`PAGE_SIZE`] into the page and whether another page
/// follows.
pub fn split_page<T>(mut rows: Vec<T>) -> (Vec<T>, bool) {
    let has_more = rows.len() as i64 > PAGE_SIZE;
    rows.truncate(PAGE_SIZE as usize);
    (rows, has_more)
}

/// The longest review (FR-08.3), in characters.
pub const MAX_REVIEW_CHARS: usize = 5000;

/// A review without surrounding spaces: 1 to [`MAX_REVIEW_CHARS`] characters.
pub fn review_text(text: &str) -> Result<&str, AppError> {
    let text = text.trim();
    let chars = text.chars().count();
    if chars == 0 {
        Err(AppError::Validation(
            "Write the review, or delete it instead.".to_owned(),
        ))
    } else if chars > MAX_REVIEW_CHARS {
        Err(AppError::Validation(format!(
            "A review can be at most {MAX_REVIEW_CHARS} characters."
        )))
    } else {
        Ok(text)
    }
}

/// How the shelves are sorted (FR-07.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShelfSort {
    /// Most recently watched first.
    #[default]
    Watched,
    /// Highest current rating first; unrated films last.
    Rating,
    /// Newest release first; films without a release year last.
    Release,
}

impl ShelfSort {
    /// `watched`, `rating` or `release`; nothing means `watched`.
    pub fn parse(value: Option<&str>) -> Result<Self, AppError> {
        match value.map(str::trim) {
            None | Some("") | Some("watched") => Ok(Self::Watched),
            Some("rating") => Ok(Self::Rating),
            Some("release") => Ok(Self::Release),
            Some(_) => Err(AppError::Validation(
                "Sort the shelves by `watched`, `rating` or `release`.".to_owned(),
            )),
        }
    }
}

/// How a watchlist is sorted (BG-PROF-05).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WatchlistSort {
    /// Most recently added first.
    #[default]
    Added,
    /// Soonest release first; films without a date last.
    Release,
}

impl WatchlistSort {
    /// `added` or `release`; nothing means `added`.
    pub fn parse(value: Option<&str>) -> Result<Self, AppError> {
        match value.map(str::trim) {
            None | Some("") | Some("added") => Ok(Self::Added),
            Some("release") => Ok(Self::Release),
            Some(_) => Err(AppError::Validation(
                "Sort the watchlist by `added` or `release`.".to_owned(),
            )),
        }
    }
}

/// Most watchlist films the release sort and the Unreleased filter look at: every film any
/// page can show (BG-PROF-05).
pub const MAX_WATCHLIST_SCAN: i64 = MAX_PAGE as i64 * PAGE_SIZE;

/// Most shelf films the release sort looks at: the most recently watched films, as many as
/// every page can show (SR-14). An older viewing past it is left out of that sort only.
pub const MAX_SHELF_SCAN: i64 = MAX_PAGE as i64 * PAGE_SIZE;

/// Most films of one year the statistics read (SR-14, SEC-PROF-09): the most watched, then the
/// most recently watched. Far above a real year (eight different films a day); past it the
/// film figures (films, viewings, minutes, ratings, genres, directors) count those films only,
/// while viewings per month still count every viewing.
pub const MAX_STATS_FILMS: i64 = 3000;

/// Diary entries a user may log in 24 hours (SR-14, SEC-PROF-03), so a diary, and every read
/// over it, grows by a bounded amount a day. A real user logging a long watch history by hand
/// stays far below it.
pub const MAX_LOGS_PER_DAY: i64 = 200;

/// The watchlist (`films` most recently added first) as the sort and the filter show it
/// (BG-PROF-05): with `unreleased`, only films whose date is after `today`; with
/// [`WatchlistSort::Release`], the soonest date first, films without a date last, equal dates
/// keeping the most recently added first.
pub fn watchlist_view(
    films: &[FilmId],
    dates: &HashMap<FilmId, time::Date>,
    sort: WatchlistSort,
    unreleased: bool,
    today: time::Date,
) -> Vec<FilmId> {
    let mut shown: Vec<(usize, FilmId, Option<time::Date>)> = films
        .iter()
        .enumerate()
        .map(|(added, film)| (added, *film, dates.get(film).copied()))
        // A film released today, and a film without a date, are not unreleased.
        .filter(|(_, _, date)| !unreleased || date.is_some_and(|date| date > today))
        .collect();
    if sort == WatchlistSort::Release {
        shown.sort_by_key(|(added, _, date)| (date.is_none(), *date, *added));
    }
    shown.into_iter().map(|(_, film, _)| film).collect()
}

/// Most film ids one `GET /api/profiles/me/films` names (BG-PROF-09).
pub const MAX_FILM_STATES: usize = 100;

/// Reads the `ids` of `GET /api/profiles/me/films`: 1–100 comma-separated positive whole
/// numbers, de-duplicated keeping the first position (BG-PROF-09).
pub fn film_ids(value: Option<&str>) -> Result<Vec<FilmId>, AppError> {
    let invalid = || AppError::Validation("Send 1–100 film ids, separated by commas.".to_owned());
    let value = value
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .ok_or_else(invalid)?;
    if value.split(',').count() > MAX_FILM_STATES {
        return Err(invalid());
    }
    let mut ids: Vec<FilmId> = Vec::new();
    for part in value.split(',') {
        let id = part
            .trim()
            .parse::<i64>()
            .ok()
            .filter(|id| *id > 0)
            .ok_or_else(invalid)?;
        if !ids.contains(&FilmId(id)) {
            ids.push(FilmId(id));
        }
    }
    Ok(ids)
}

/// How long a deleted diary entry can be brought back (BG-PROF-14).
pub const UNDO_WINDOW: std::time::Duration = std::time::Duration::from_secs(10 * 60);

/// Most users one per-viewer lookup for other areas reads (BG-PROF-19).
pub const MAX_LOOKUP_USERS: usize = 200;

/// Most users one staff profile-card lookup reads (BG-STAFF-02; identity's `ProfileCards` doc).
pub const MAX_CARD_USERS: usize = 100;

/// `users` without repeats, in their first order; more than `bound` distinct users is a caller
/// bug (another area asks for a room, a page or a queue), never a client input, so `Internal`.
pub fn distinct_users(users: &[UserId], bound: usize) -> Result<Vec<UserId>, AppError> {
    let mut seen = HashSet::with_capacity(users.len());
    let distinct: Vec<UserId> = users
        .iter()
        .copied()
        .filter(|user| seen.insert(*user))
        .collect();
    if distinct.len() > bound {
        return Err(AppError::internal(format!(
            "profile: at most {bound} users per lookup"
        )));
    }
    Ok(distinct)
}

/// Lists one user can have (abuse limit of FR-07.7).
pub const MAX_LISTS: i64 = 100;

/// Films one list can hold.
pub const MAX_LIST_FILMS: i64 = 500;

/// A list's title and optional description, trimmed: a title of 1–100 characters and a
/// description of at most 1000 (empty means none).
pub fn list_texts<'a>(
    title: &'a str,
    description: Option<&'a str>,
) -> Result<(&'a str, Option<&'a str>), AppError> {
    let title = title.trim();
    if !(1..=100).contains(&title.chars().count()) {
        return Err(AppError::Validation(
            "A list title has 1 to 100 characters.".to_owned(),
        ));
    }
    let description = description.map(str::trim).filter(|text| !text.is_empty());
    if description.is_some_and(|text| text.chars().count() > 1000) {
        return Err(AppError::Validation(
            "A list description can be at most 1000 characters.".to_owned(),
        ));
    }
    Ok((title, description))
}

/// The longest display name (FR-07.3), in characters.
pub const MAX_DISPLAY_NAME_CHARS: usize = 50;

/// The longest bio (FR-07.3), in characters.
pub const MAX_BIO_CHARS: usize = 300;

/// A display name and bio, trimmed (FR-07.3, UC-07.1 E4): a display name of 1–50 characters
/// on one line, and a bio of at most 300 characters; a missing or blank text is none
/// (BG-PROF-06). Control characters are
/// refused (the name also refuses line breaks), so a text cannot break the layout of a lobby,
/// a chat or a notification.
pub fn about_texts<'a>(
    display_name: Option<&'a str>,
    bio: Option<&'a str>,
) -> Result<(Option<&'a str>, Option<&'a str>), AppError> {
    // Blank means none (BG-PROF-06): the apps then show the username.
    let display_name = display_name.map(str::trim).filter(|name| !name.is_empty());
    if let Some(display_name) = display_name {
        if display_name.chars().count() > MAX_DISPLAY_NAME_CHARS {
            return Err(AppError::Validation(format!(
                "A display name can be at most {MAX_DISPLAY_NAME_CHARS} characters."
            )));
        }
        if display_name.chars().any(char::is_control) {
            return Err(AppError::Validation(
                "A display name is one line without special characters.".to_owned(),
            ));
        }
    }
    let bio = bio.map(str::trim).filter(|text| !text.is_empty());
    if let Some(bio) = bio {
        if bio.chars().count() > MAX_BIO_CHARS {
            return Err(AppError::Validation(format!(
                "A bio can be at most {MAX_BIO_CHARS} characters."
            )));
        }
        if bio.chars().any(|c| c.is_control() && c != '\n') {
            return Err(AppError::Validation(
                "A bio can hold line breaks but no other special characters.".to_owned(),
            ));
        }
    }
    Ok((display_name, bio))
}

/// The text moderators see for a reported or flagged profile (moderation contract K5,
/// `ContentKind::User`): the display name, the bio and whether a photo is set. The photo itself
/// is not text; the moderator opens it from the lobby.
pub fn about_snapshot(display_name: Option<&str>, bio: Option<&str>, has_photo: bool) -> String {
    format!(
        "Display name: {}\nBio: {}\nPhoto: {}",
        display_name.unwrap_or("(none)"),
        bio.unwrap_or("(none)"),
        if has_photo { "set" } else { "(none)" }
    )
}

/// A new order of a list is valid when it holds exactly the list's films, each once.
pub fn check_reorder(current: &[FilmId], new_order: &[FilmId]) -> Result<(), AppError> {
    let current: HashSet<&FilmId> = current.iter().collect();
    let mut seen = HashSet::new();
    let same = new_order.len() == current.len()
        && new_order
            .iter()
            .all(|film| current.contains(film) && seen.insert(film));
    if same {
        Ok(())
    } else {
        Err(AppError::Validation(
            "Send every film of the list exactly once, in the new order.".to_owned(),
        ))
    }
}

/// A list's whole new film order (BG-PROF-11): at most [`MAX_LIST_FILMS`] films, none twice.
pub fn check_list_films(films: &[FilmId]) -> Result<(), AppError> {
    let mut seen = HashSet::new();
    let fits = i64::try_from(films.len()).is_ok_and(|count| count <= MAX_LIST_FILMS);
    if fits && films.iter().all(|film| seen.insert(film)) {
        Ok(())
    } else {
        Err(AppError::Validation(format!(
            "A list holds each film once, at most {MAX_LIST_FILMS}."
        )))
    }
}

/// `current` with `film` moved to `position` (1 = first), the others keeping their order
/// (BG-PROF-12).
///
/// - `NotFound`: `film` is not in `current`.
/// - `Validation`: `position` is 0 or beyond the end.
pub fn move_film(current: &[FilmId], film: FilmId, position: u32) -> Result<Vec<FilmId>, AppError> {
    let from = current
        .iter()
        .position(|listed| *listed == film)
        .ok_or(AppError::NotFound)?;
    let to = usize::try_from(position).unwrap_or(usize::MAX);
    if to == 0 || to > current.len() {
        return Err(AppError::Validation(format!(
            "Choose a position from 1 to {}.",
            current.len()
        )));
    }
    let mut order = current.to_vec();
    let moved = order.remove(from);
    order.insert(to - 1, moved);
    Ok(order)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn watchlist_view_filters_and_sorts_by_release() {
        let day = |d: u8| time::Date::from_calendar_date(2026, time::Month::December, d).unwrap();
        let films = [FilmId(1), FilmId(2), FilmId(3), FilmId(4), FilmId(5)];
        let dates = HashMap::from([
            (FilmId(1), day(20)),
            (FilmId(2), day(16)),
            (FilmId(4), day(20)),
            (FilmId(5), day(15)),
        ]);
        let today = day(16);
        let ids = |sort, unreleased| {
            watchlist_view(&films, &dates, sort, unreleased, today)
                .into_iter()
                .map(|film| film.0)
                .collect::<Vec<_>>()
        };

        assert_eq!(ids(WatchlistSort::Added, false), [1, 2, 3, 4, 5]);
        // Today (2) and undated (3) are not unreleased.
        assert_eq!(ids(WatchlistSort::Added, true), [1, 4]);
        // Equal dates keep the most recently added (1) first; undated last.
        assert_eq!(ids(WatchlistSort::Release, false), [5, 2, 1, 4, 3]);
        assert_eq!(ids(WatchlistSort::Release, true), [1, 4]);
    }

    #[test]
    fn move_film_to_first_last_and_middle() {
        let films = [FilmId(1), FilmId(2), FilmId(3), FilmId(4)];
        let ids = |order: Vec<FilmId>| order.iter().map(|film| film.0).collect::<Vec<_>>();
        assert_eq!(ids(move_film(&films, FilmId(3), 1).unwrap()), [3, 1, 2, 4]);
        assert_eq!(ids(move_film(&films, FilmId(1), 4).unwrap()), [2, 3, 4, 1]);
        assert_eq!(ids(move_film(&films, FilmId(4), 2).unwrap()), [1, 4, 2, 3]);
        assert_eq!(ids(move_film(&films, FilmId(2), 2).unwrap()), [1, 2, 3, 4]);
    }

    #[test]
    fn move_film_out_of_range() {
        let films = [FilmId(1), FilmId(2), FilmId(3)];
        for position in [0, 4] {
            assert!(matches!(
                move_film(&films, FilmId(1), position),
                Err(AppError::Validation(message)) if message == "Choose a position from 1 to 3."
            ));
        }
        assert!(matches!(
            move_film(&films, FilmId(9), 1),
            Err(AppError::NotFound)
        ));
    }

    #[test]
    fn check_list_films_refuses_duplicates_and_501() {
        let films: Vec<FilmId> = (1..=500).map(FilmId).collect();
        assert!(check_list_films(&films).is_ok());
        assert!(check_list_films(&[]).is_ok());
        let too_many: Vec<FilmId> = (1..=501).map(FilmId).collect();
        for films in [too_many, vec![FilmId(1), FilmId(2), FilmId(1)]] {
            assert!(matches!(
                check_list_films(&films),
                Err(AppError::Validation(message))
                    if message == "A list holds each film once, at most 500."
            ));
        }
    }

    #[test]
    fn distinct_users_drop_repeats_and_keep_the_bound() {
        let ids: Vec<UserId> = (0..3).map(|_| UserId(uuid::Uuid::now_v7())).collect();
        let asked = [ids[1], ids[0], ids[1], ids[2], ids[0]];
        assert_eq!(
            distinct_users(&asked, 3).unwrap(),
            vec![ids[1], ids[0], ids[2]]
        );
        assert!(matches!(
            distinct_users(&asked, 2),
            Err(AppError::Internal(_))
        ));
        assert!(distinct_users(&[], 0).unwrap().is_empty());
    }

    #[test]
    fn a_review_shows_its_viewing_only_with_the_authors_diary() {
        let viewing = |rating: Option<f32>, rewatch: bool| Viewing {
            watched_on: "2026-11-01".to_owned(),
            rating,
            rewatch,
        };
        // SEC-PROF-10: the date, the log's rating and the rewatch mark belong to the diary.
        assert_eq!(shown_viewing(false, false, viewing(Some(4.5), true)), None);
        assert_eq!(
            shown_viewing(true, false, viewing(Some(4.5), true)),
            Some(viewing(Some(4.5), true))
        );
        assert_eq!(
            shown_viewing(true, false, viewing(None, false)),
            Some(viewing(None, false))
        );
        // The author always sees their own.
        assert_eq!(
            shown_viewing(false, true, viewing(Some(2.0), true)),
            Some(viewing(Some(2.0), true))
        );
    }

    #[test]
    fn the_review_window_covers_the_last_page_and_one_more() {
        assert_eq!(REVIEW_WINDOW, i64::from(MAX_PAGE) * PAGE_SIZE + 1);
        assert_eq!(offset(MAX_PAGE) + PAGE_SIZE + 1, REVIEW_WINDOW);
    }

    #[test]
    fn the_average_is_in_stars_with_two_decimals() {
        assert_eq!(average_stars(10.0), 5.0);
        assert_eq!(average_stars(1.0), 0.5);
        // (9 + 6 + 4) / 3 half stars = 3.1666… stars.
        assert_eq!(average_stars(19.0 / 3.0), 3.17);
    }

    #[test]
    fn list_texts_are_trimmed_and_bounded() {
        assert_eq!(
            list_texts("  Rainy Sunday  ", Some("  ")).unwrap(),
            ("Rainy Sunday", None)
        );
        assert_eq!(
            list_texts("T", Some(" Calm films ")).unwrap(),
            ("T", Some("Calm films"))
        );
        assert!(list_texts(&"ç".repeat(100), Some(&"ş".repeat(1000))).is_ok());
        for (title, description) in [
            ("  ".to_owned(), None),
            ("a".repeat(101), None),
            ("Fine".to_owned(), Some("d".repeat(1001))),
        ] {
            assert!(matches!(
                list_texts(&title, description.as_deref()),
                Err(AppError::Validation(_))
            ));
        }
    }

    #[test]
    fn a_display_name_has_1_to_50_characters_and_a_bio_at_most_300() {
        assert_eq!(
            about_texts(Some("  Ada Lovelace  "), Some("  ")).unwrap(),
            (Some("Ada Lovelace"), None)
        );
        assert_eq!(
            about_texts(Some("Ada"), Some(" Films at night.\nTea after. ")).unwrap(),
            (Some("Ada"), Some("Films at night.\nTea after."))
        );
        assert_eq!(about_texts(Some("Ada"), None).unwrap(), (Some("Ada"), None));
        // Characters, not bytes: two-byte Turkish letters at the limits are fine.
        let name = "ç".repeat(MAX_DISPLAY_NAME_CHARS);
        let bio = "ş".repeat(MAX_BIO_CHARS);
        assert_eq!(
            about_texts(Some(&name), Some(&bio)).unwrap(),
            (Some(name.as_str()), Some(bio.as_str()))
        );
        for (name, bio) in [
            ("a".repeat(MAX_DISPLAY_NAME_CHARS + 1), None),
            ("Ada".to_owned(), Some("b".repeat(MAX_BIO_CHARS + 1))),
            ("Ada\nLovelace".to_owned(), None),
            ("Ada\u{7}".to_owned(), None),
            ("Ada".to_owned(), Some("Tab\there".to_owned())),
        ] {
            assert!(
                matches!(
                    about_texts(Some(&name), bio.as_deref()),
                    Err(AppError::Validation(_))
                ),
                "{name:?} {bio:?}"
            );
        }
    }

    /// BG-PROF-06: a missing or blank display name is no display name, not a refusal.
    #[test]
    fn a_blank_display_name_is_none() {
        assert_eq!(
            about_texts(Some("   "), Some("A bio")).unwrap(),
            (None, Some("A bio"))
        );
        assert_eq!(
            about_texts(None, Some(" A bio ")).unwrap(),
            (None, Some("A bio"))
        );
        assert_eq!(about_texts(Some(""), None).unwrap(), (None, None));
        assert_eq!(about_texts(None, Some("  ")).unwrap(), (None, None));
    }

    #[test]
    fn a_profile_snapshot_names_each_part_and_what_is_missing() {
        assert_eq!(
            about_snapshot(Some("Ada"), Some("Night films.\nTea."), true),
            "Display name: Ada\nBio: Night films.\nTea.\nPhoto: set"
        );
        assert_eq!(
            about_snapshot(None, None, false),
            "Display name: (none)\nBio: (none)\nPhoto: (none)"
        );
    }

    #[test]
    fn a_reorder_holds_every_film_of_the_list_once() {
        let list = [FilmId(1), FilmId(2), FilmId(3)];
        assert!(check_reorder(&list, &[FilmId(3), FilmId(1), FilmId(2)]).is_ok());
        assert!(check_reorder(&[], &[]).is_ok());
        for order in [
            vec![FilmId(1), FilmId(2)],
            vec![FilmId(1), FilmId(2), FilmId(2)],
            vec![FilmId(1), FilmId(2), FilmId(4)],
            vec![FilmId(1), FilmId(2), FilmId(3), FilmId(3)],
        ] {
            assert!(
                matches!(check_reorder(&list, &order), Err(AppError::Validation(_))),
                "{order:?}"
            );
        }
    }

    #[test]
    fn shelves_sort_by_watch_date_unless_told_otherwise() {
        assert_eq!(ShelfSort::parse(None).unwrap(), ShelfSort::Watched);
        assert_eq!(ShelfSort::parse(Some("")).unwrap(), ShelfSort::Watched);
        assert_eq!(ShelfSort::parse(Some("rating")).unwrap(), ShelfSort::Rating);
        assert_eq!(
            ShelfSort::parse(Some(" release ")).unwrap(),
            ShelfSort::Release
        );
        assert!(matches!(
            ShelfSort::parse(Some("title")),
            Err(AppError::Validation(_))
        ));
    }

    #[test]
    fn a_review_is_trimmed_and_holds_1_to_5000_characters() {
        assert_eq!(review_text("  Great.  ").unwrap(), "Great.");
        // Characters, not bytes: 5000 Turkish letters of two bytes each are fine.
        assert!(review_text(&"ğ".repeat(MAX_REVIEW_CHARS)).is_ok());
        for text in ["", "   ", &"a".repeat(MAX_REVIEW_CHARS + 1)] {
            assert!(
                matches!(review_text(text), Err(AppError::Validation(_))),
                "{} characters",
                text.len()
            );
        }
    }

    #[test]
    fn pages_run_from_one_to_the_last_page() {
        assert!(check_page(1).is_ok());
        assert!(check_page(MAX_PAGE).is_ok());
        for page in [0, MAX_PAGE + 1] {
            assert!(
                matches!(check_page(page), Err(AppError::Validation(_))),
                "{page}"
            );
        }
        assert_eq!(offset(1), 0);
        assert_eq!(offset(3), 2 * PAGE_SIZE);
    }

    #[test]
    fn one_row_more_than_a_page_means_another_page_follows() {
        let full: Vec<i64> = (0..PAGE_SIZE).collect();
        assert_eq!(split_page(full.clone()), (full.clone(), false));
        let mut more = full.clone();
        more.push(PAGE_SIZE);
        assert_eq!(split_page(more), (full, true));
    }

    const A: FilmId = FilmId(1);
    const B: FilmId = FilmId(2);
    const C: FilmId = FilmId(3);
    const D: FilmId = FilmId(4);
    const E: FilmId = FilmId(5);

    #[test]
    fn up_to_four_different_films_are_valid() {
        for films in [&[][..], &[A], &[A, B, C, D]] {
            assert!(check_favorites(films).is_ok(), "{films:?}");
        }
    }

    #[test]
    fn five_films_are_too_many() {
        assert!(matches!(
            check_favorites(&[A, B, C, D, E]),
            Err(AppError::Validation(_))
        ));
    }

    #[test]
    fn a_film_cannot_be_a_favorite_twice() {
        assert!(matches!(
            check_favorites(&[A, B, A]),
            Err(AppError::Validation(_))
        ));
    }

    #[test]
    fn every_half_star_from_half_to_five_is_a_rating() {
        for half_stars in 1..=10i16 {
            let stars = stars_from_half(half_stars);
            assert_eq!(
                Stars::new(stars).unwrap().half_stars(),
                half_stars,
                "{stars}"
            );
        }
    }

    #[test]
    fn values_outside_the_range_or_between_half_stars_are_refused() {
        for stars in [
            0.0,
            0.25,
            0.49,
            1.2,
            3.3,
            4.75,
            5.5,
            10.0,
            -0.5,
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
        ] {
            assert!(
                matches!(Stars::new(stars), Err(AppError::Validation(_))),
                "{stars} must be refused"
            );
        }
    }

    #[test]
    fn a_watch_date_is_written_as_year_month_day() {
        assert!(check_date_format("2026-11-01").is_ok());
        for date in [
            "",
            "2026-1-01",
            "01.11.2026",
            "2026/11/01",
            "2026-11-01T20:00",
            "2026-1a-01",
        ] {
            assert!(
                matches!(check_date_format(date), Err(AppError::Validation(_))),
                "{date:?} must be refused"
            );
        }
    }

    #[test]
    fn a_month_filter_needs_a_year_and_a_month_from_1_to_12() {
        assert!(check_period(None, None).is_ok());
        assert!(check_period(Some(2026), None).is_ok());
        assert!(check_period(Some(2026), Some(12)).is_ok());
        for (year, month) in [
            (None, Some(11)),
            (Some(2026), Some(0)),
            (Some(2026), Some(13)),
        ] {
            assert!(
                matches!(check_period(year, month), Err(AppError::Validation(_))),
                "{year:?} {month:?} must be refused"
            );
        }
    }
}
