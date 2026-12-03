/// The design IDs of the screens the shell routes to (`design/screen-map.md`). Each screen's
/// root carries its ID as a test id; elements inside it use `<ID>.<element>`.
abstract final class ScreenIds {
  static const launch = 'M-SYSTEM-02';
  static const notFound = 'M-SYSTEM-01';
  static const welcome = 'M-AUTH-01';
  static const createAccount = 'M-AUTH-02';
  static const checkInbox = 'M-AUTH-03';
  static const logIn = 'M-AUTH-04';
  static const forgotPassword = 'M-AUTH-07';
  static const suspended = 'M-AUTH-08';
  static const home = 'M-HOME-01';
  static const search = 'M-SEARCH-02';
  static const rooms = 'M-CHAT-01';
  static const myCinema = 'M-PROFILE-02';
  static const notifications = 'M-NOTIF-01';
  static const settings = 'M-SETTINGS-01';
  static const region = 'M-SETTINGS-02';
  static const account = 'M-ACCOUNT-01';
  static const changeUsername = 'M-ACCOUNT-02';
  static const changePassword = 'M-ACCOUNT-03';
  static const setPassword = 'M-ACCOUNT-04';
  static const film = 'M-FILM-01';
  static const searchFilters = 'M-SEARCH-01';
  static const person = 'M-PERSON-01';
  static const privacy = 'M-PRIVACY-01';
  static const privacyPreview = 'M-PRIVACY-02';
  static const blockSheet = 'M-SAFETY-01';
  static const reportSheet = 'M-SAFETY-02';
  static const blockedUsers = 'M-SAFETY-03';

  static const all = [
    launch,
    notFound,
    welcome,
    createAccount,
    checkInbox,
    logIn,
    forgotPassword,
    suspended,
    home,
    search,
    rooms,
    myCinema,
    notifications,
    settings,
    region,
    account,
    changeUsername,
    changePassword,
    setPassword,
    film,
    searchFilters,
    person,
    privacy,
    privacyPreview,
    blockSheet,
    reportSheet,
    blockedUsers,
  ];
}
