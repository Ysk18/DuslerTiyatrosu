/// The design IDs of the screens the shell routes to (`design/screen-map.md`). Each screen's
/// root carries its ID as a test id; elements inside it use `<ID>.<element>`.
abstract final class ScreenIds {
  static const launch = 'M-SYSTEM-02';
  static const notFound = 'M-SYSTEM-01';
  static const welcome = 'M-AUTH-01';
  static const createAccount = 'M-AUTH-02';
  static const logIn = 'M-AUTH-04';
  static const suspended = 'M-AUTH-08';
  static const home = 'M-HOME-01';
  static const search = 'M-SEARCH-02';
  static const rooms = 'M-CHAT-01';
  static const visitedCinema = 'M-PROFILE-01';
  static const myCinema = 'M-PROFILE-02';
  static const profilePhoto = 'M-PROFILE-03';
  static const favoritesPicker = 'M-PROFILE-05';
  static const listEditor = 'M-LISTS-03';
  static const listDetail = 'M-LISTS-04';
  static const notifications = 'M-NOTIF-01';
  static const film = 'M-FILM-01';
  static const searchFilters = 'M-SEARCH-01';
  static const person = 'M-PERSON-01';
  static const discoverRooms = 'M-CHAT-02';
  static const roomPreview = 'M-CHAT-03';
  static const createRoom = 'M-CHAT-04';
  static const joinWithCode = 'M-CHAT-06';
  static const invites = 'M-CHAT-05';
  static const roomInfo = 'M-CHAT-07';
  static const members = 'M-CHAT-08';

  /// A state of M-CHAT-08 in the design, with its own route; not in [all].
  static const removedUsers = 'M-CHAT-08.removed-users';
  static const conversation = 'M-CHAT-09';
  static const room = 'M-CHAT-10';

  // Diary (WBS-8.3).
  static const logFilm = 'M-DIARY-01';
  static const reviewEditor = 'M-DIARY-02';
  static const diaryEntry = 'M-DIARY-03';
  static const diary = 'M-DIARY-04';

  /// Yearly statistics: the design has no app frame for it (only W-STATS-01), so the id is ours.
  static const stats = 'M-STATS-01';

  static const all = [
    launch,
    notFound,
    welcome,
    createAccount,
    logIn,
    suspended,
    home,
    search,
    rooms,
    visitedCinema,
    myCinema,
    profilePhoto,
    favoritesPicker,
    listEditor,
    listDetail,
    notifications,
    film,
    searchFilters,
    person,
    discoverRooms,
    roomPreview,
    createRoom,
    joinWithCode,
    invites,
    roomInfo,
    members,
    conversation,
    room,
    logFilm,
    reviewEditor,
    diaryEntry,
    diary,
    stats,
  ];
}
