/// The paths of the app. Feature screens add theirs here.
abstract final class Routes {
  static const launch = '/launch';
  static const welcome = '/welcome';
  static const logIn = '/login';
  static const createAccount = '/register';

  /// M-AUTH-06, after a first Google sign-in (`SessionController.choosingUsername`).
  static const chooseUsername = '/welcome/username';

  /// M-AUTH-07; the e-mail typed on Log in comes as `extra` (a `String`).
  static const forgotPassword = '/login/forgot';

  /// M-AUTH-03; the e-mail comes as `extra` (a `CheckInbox`), never in the path.
  static const checkInbox = '/inbox';
  static const suspended = '/suspended';
  static const home = '/home';
  static const search = '/search';
  static const rooms = '/rooms';
  static const profile = '/profile';
  static const notifications = '/notifications';
  static const twins = '/twins';
  static const verified = '/settings/verified';

  /// Settings (M-SETTINGS-01) and its screens, above the tabs.
  static const settings = '/settings';
  static const account = '/settings/account';
  static const changeUsername = '/settings/account/username';
  static const changePassword = '/settings/account/password';
  static const setPassword = '/settings/account/set-password';
  static const region = '/settings/region';

  /// M-PRIVACY-01 and its preview M-PRIVACY-02 (the settings and viewer come as `extra`, a
  /// `PrivacyPreview`).
  static const privacy = '/settings/privacy';
  static const privacyPreview = '/settings/privacy/preview';

  /// M-SAFETY-03.
  static const blockedUsers = '/settings/blocked';

  /// Anyone's cinema (T-07); the signed-in user's own is also [profile].
  static String cinema(String username) =>
      '/u/${Uri.encodeComponent(username)}';

  /// A custom list (FR-07.7).
  static String list(String id) => '/lists/${Uri.encodeComponent(id)}';

  /// Log a film (M-DIARY-01); `extra` may carry the film as a `FilmCardDto`.
  static const logFilm = '/log';

  /// A diary (M-DIARY-04): the caller's own, or `?user=<username>`'s.
  static const diary = '/diary';

  /// The film page of a TMDB film id (M-FILM-01).
  static const film = '/film/:id';
  static String filmOf(int id) => '/film/$id';

  /// The person page of a TMDB person id (M-PERSON-01).
  static const person = '/person/:id';
  static String personOf(int id) => '/person/$id';

  /// Public rooms to join (M-CHAT-02).
  static const discoverRooms = '/rooms/discover';

  /// A new room (M-CHAT-04).
  static const createRoom = '/rooms/new';

  /// Joining a private room with an invite code (M-CHAT-06).
  static const joinWithCode = '/rooms/join';

  /// A room or private conversation (M-CHAT-10, M-CHAT-09). The id stays one path segment.
  static const room = '/rooms/:id';
  static String roomOf(String id) => '/rooms/${Uri.encodeComponent(id)}';

  /// A room's details, members and leaving (M-CHAT-07).
  static const roomInfo = '/rooms/:id/info';
  static String roomInfoOf(String id) => '${roomOf(id)}/info';

  /// A room's members and their roles (M-CHAT-08).
  static const roomMembers = '/rooms/:id/members';
  static String roomMembersOf(String id) => '${roomOf(id)}/members';

  /// The users removed from a room (M-CHAT-08.removed-users).
  static const removedUsers = '/rooms/:id/removed';
  static String removedUsersOf(String id) => '${roomOf(id)}/removed';

  /// A private room's invite codes (M-CHAT-05).
  static const roomInvites = '/rooms/:id/invites';
  static String roomInvitesOf(String id) => '${roomOf(id)}/invites';

  /// Upcoming films by release date (M-SOON-01).
  static const comingSoon = '/coming-soon';

  /// Reachable without a session.
  static const public = {
    welcome,
    logIn,
    createAccount,
    forgotPassword,
    checkInbox,
  };
}
