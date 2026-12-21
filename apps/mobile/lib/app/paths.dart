/// Every path of the app, in one place: the route patterns go_router matches (`*Pattern`) and
/// the builders screens navigate with. The names follow the web's `paths` (`home`, `film(id)`,
/// `cinema(username)`, …); the strings are the app's own (unchanged from before the rebuild).
///
/// Navigate with `context.push(Paths.film(27205))` from a pushed screen, or through the link
/// widgets (`FilmLink`, `PersonLink`, `UserLink` in `lib/design/links.dart`).
abstract final class Paths {
  static String _e(String segment) => Uri.encodeComponent(segment);

  // ── Launch and signed out (identity) ──
  static const launch = '/launch';
  static const welcome = '/welcome';
  static const logIn = '/login';
  static const createAccount = '/register';

  /// M-AUTH-06, after a first Google sign-in (`SessionController.choosingUsername`).
  static const chooseUsername = '/welcome/username';

  /// M-AUTH-07; the e-mail typed on Log in comes as `extra` (a `String`).
  static const forgotPassword = '/login/forgot';

  /// M-AUTH-03; the e-mail comes as `extra`, never in the path.
  static const checkInbox = '/inbox';
  static const suspended = '/suspended';

  /// Reachable without a session.
  static const public = {
    welcome,
    logIn,
    createAccount,
    forgotPassword,
    checkInbox,
  };

  // ── The four tabs ──
  static const home = '/home';
  static const searchPattern = '/search';

  /// Search (M-SEARCH-02), with a query when given.
  static String search([String? query]) => query == null || query.isEmpty
      ? searchPattern
      : '$searchPattern?q=${Uri.encodeQueryComponent(query)}';

  /// The Rooms tab (M-CHAT-01).
  static const rooms = '/rooms';

  /// My own cinema (M-PROFILE-02).
  static const profile = '/profile';

  // ── Discovery ──
  static const filmPattern = '/film/:id';

  /// The film page of a TMDB film id (M-FILM-01).
  static String film(int id) => '/film/$id';
  static const personPattern = '/person/:id';

  /// The person page of a TMDB person id (M-PERSON-01).
  static String person(int id) => '/person/$id';

  /// Upcoming films by release date (M-SOON-01).
  static const soon = '/coming-soon';

  // ── Profile, lists, diary ──
  static const cinemaPattern = '/u/:username';

  /// Anyone's cinema (M-PROFILE-01); my own is also [profile].
  static String cinema(String username) => '/u/${_e(username)}';
  static const listsPattern = '/u/:username/lists';

  /// Someone's lists (M-LISTS-02).
  static String lists(String username) => '${cinema(username)}/lists';
  static const listPattern = '/lists/:listId';

  /// A list (M-LISTS-04).
  static String list(String id) => '/lists/${_e(id)}';
  static const newList = '/lists/new';
  static const listEditPattern = '/lists/:listId/edit';

  /// The list editor (M-LISTS-03) of an existing list.
  static String listEdit(String id) => '${list(id)}/edit';

  /// My profile photo (M-PROFILE-03), name and bio (M-PROFILE-04), favorites (M-PROFILE-05).
  static const profilePhoto = '/profile/photo';
  static const profileEdit = '/profile/edit';
  static const favorites = '/profile/favorites';

  /// Log a film (M-DIARY-01); `extra` may carry the film.
  static const logFilm = '/log';
  static const diaryPattern = '/diary';

  /// A diary (M-DIARY-04): mine, or `?user=<username>`'s.
  static String diary([String? username]) => username == null
      ? diaryPattern
      : '$diaryPattern?user=${Uri.encodeQueryComponent(username)}';
  static const diaryEntryPattern = '/diary/entries/:entryId';

  /// One diary entry (M-DIARY-03).
  static String diaryEntry(String id) => '/diary/entries/${_e(id)}';
  static const reviewPattern = '/film/:id/review';

  /// The review editor of a film (M-DIARY-02).
  static String review(int filmId) => '${film(filmId)}/review';
  static const watchlistPattern = '/watchlist';

  /// A watchlist (M-DIARY-05): mine, or `?user=<username>`'s.
  static String watchlist([String? username]) => username == null
      ? watchlistPattern
      : '$watchlistPattern?user=${Uri.encodeQueryComponent(username)}';

  // ── Social ──
  static const twinsPattern = '/twins';

  /// Film twins (M-TWINS-02); `tab` opens `requests` or `matches`.
  static String twins([String? tab]) => tab == null
      ? twinsPattern
      : '$twinsPattern?tab=${Uri.encodeQueryComponent(tab)}';
  static const notifications = '/notifications';
  static const verified = '/settings/verified';
  static const verifiedApply = '/settings/verified/apply';
  static const verifiedStatus = '/settings/verified/status';

  // ── Chat ──
  static const discoverRooms = '/rooms/discover';
  static const createRoom = '/rooms/new';
  static const joinWithCode = '/rooms/join';
  static const roomPattern = '/rooms/:id';

  /// A room or a private conversation (M-CHAT-10, M-CHAT-09). The id stays one path segment.
  static String room(String id) => '/rooms/${_e(id)}';

  /// The Rooms tab, or one conversation when [conversationId] is given (the web's `chat`).
  static String chat([String? conversationId]) =>
      conversationId == null ? rooms : room(conversationId);
  static const roomPreviewPattern = '/rooms/:id/preview';
  static String roomPreview(String id) => '${room(id)}/preview';
  static const roomInfoPattern = '/rooms/:id/info';
  static String roomInfo(String id) => '${room(id)}/info';
  static const roomMembersPattern = '/rooms/:id/members';
  static String roomMembers(String id) => '${room(id)}/members';
  static const removedUsersPattern = '/rooms/:id/removed';
  static String removedUsers(String id) => '${room(id)}/removed';
  static const roomInvitesPattern = '/rooms/:id/invites';
  static String roomInvites(String id) => '${room(id)}/invites';

  // ── Screenings ──
  static const nightPattern = '/movie-nights/:id';

  /// A Movie Night (M-NIGHT-03).
  static String night(String id) => '/movie-nights/${_e(id)}';
  static String nightVote(String id) => '${night(id)}/vote';
  static String nightResult(String id) => '${night(id)}/result';
  static String nightCountdown(String id) => '${night(id)}/countdown';
  static String nightLive(String id) => '${night(id)}/live';
  static const eventPattern = '/film-events/:id';

  /// A Film Event (M-EVENT-02).
  static String event(String id) => '/film-events/${_e(id)}';
  static const newNightPattern = '/rooms/:room/movie-nights/new';
  static String newNight(String roomId) => '${room(roomId)}/movie-nights/new';
  static const newEventPattern = '/rooms/:room/film-events/new';
  static String newEvent(String roomId) => '${room(roomId)}/film-events/new';

  // ── Settings (identity) ──
  static const settings = '/settings';
  static const account = '/settings/account';
  static const changeUsername = '/settings/account/username';
  static const changePassword = '/settings/account/password';
  static const setPassword = '/settings/account/set-password';
  static const region = '/settings/region';
  static const privacy = '/settings/privacy';
  static const privacyPreview = '/settings/privacy/preview';
  static const blockedUsers = '/settings/blocked';
}
