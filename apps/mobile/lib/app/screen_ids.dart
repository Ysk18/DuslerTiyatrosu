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
  static const myCinema = 'M-PROFILE-02';
  static const notifications = 'M-NOTIF-01';
  static const film = 'M-FILM-01';
  static const searchFilters = 'M-SEARCH-01';
  static const person = 'M-PERSON-01';
  static const createNight = 'M-NIGHT-02';
  static const movieNight = 'M-NIGHT-03';
  static const swipeVoting = 'M-NIGHT-04';
  static const nightResult = 'M-NIGHT-05';
  static const createEvent = 'M-EVENT-01';
  static const filmEvent = 'M-EVENT-02';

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
    myCinema,
    notifications,
    film,
    searchFilters,
    person,
    createNight,
    movieNight,
    swipeVoting,
    nightResult,
    createEvent,
    filmEvent,
  ];
}
