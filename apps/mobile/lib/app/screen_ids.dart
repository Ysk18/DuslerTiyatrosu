/// The design IDs of the screens the shell routes to (`design/screen-map.md`). Each screen's
/// root carries its ID as a test id; elements inside it use `<ID>.<element>`.
abstract final class ScreenIds {
  static const launch = 'M-SYSTEM-02';
  static const notFound = 'M-SYSTEM-01';
  static const welcome = 'M-AUTH-01';
  static const createAccount = 'M-AUTH-02';
  static const checkInbox = 'M-AUTH-03';
  static const logIn = 'M-AUTH-04';
  static const chooseUsername = 'M-AUTH-06';
  static const forgotPassword = 'M-AUTH-07';
  static const suspended = 'M-AUTH-08';
  static const home = 'M-HOME-01';
  static const search = 'M-SEARCH-02';
  static const rooms = 'M-CHAT-01';
  static const visitedCinema = 'M-PROFILE-01';
  static const myCinema = 'M-PROFILE-02';
  static const profilePhoto = 'M-PROFILE-03';
  static const aboutEditor = 'M-PROFILE-04';
  static const favoritesPicker = 'M-PROFILE-05';
  static const addToList = 'M-LISTS-01';
  static const listEditor = 'M-LISTS-03';
  static const listDetail = 'M-LISTS-04';
  static const notifications = 'M-NOTIF-01';
  static const twins = 'M-TWINS-02';
  static const twinDetail = 'M-TWINS-01';
  static const settings = 'M-SETTINGS-01';
  static const region = 'M-SETTINGS-02';
  static const account = 'M-ACCOUNT-01';
  static const changeUsername = 'M-ACCOUNT-02';
  static const changePassword = 'M-ACCOUNT-03';
  static const setPassword = 'M-ACCOUNT-04';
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
  static const newPlan = 'M-NIGHT-01';
  static const createNight = 'M-NIGHT-02';
  static const movieNight = 'M-NIGHT-03';
  static const swipeVoting = 'M-NIGHT-04';
  static const nightResult = 'M-NIGHT-05';
  static const createEvent = 'M-EVENT-01';
  static const filmEvent = 'M-EVENT-02';
  static const privacy = 'M-PRIVACY-01';
  static const privacyPreview = 'M-PRIVACY-02';
  static const blockSheet = 'M-SAFETY-01';
  static const reportSheet = 'M-SAFETY-02';
  static const blockedUsers = 'M-SAFETY-03';
  static const comingSoon = 'M-SOON-01';

  // Diary (WBS-8.3).
  static const logFilm = 'M-DIARY-01';
  static const reviewEditor = 'M-DIARY-02';
  static const diaryEntry = 'M-DIARY-03';
  static const diary = 'M-DIARY-04';

  static const verifiedIntro = 'M-VERIFIED-02';
  static const verifiedForm = 'M-VERIFIED-03';
  static const verifiedStatus = 'M-VERIFIED-04';

  static const all = [
    launch,
    notFound,
    welcome,
    createAccount,
    checkInbox,
    logIn,
    chooseUsername,
    forgotPassword,
    suspended,
    home,
    search,
    rooms,
    visitedCinema,
    myCinema,
    profilePhoto,
    aboutEditor,
    favoritesPicker,
    addToList,
    listEditor,
    listDetail,
    notifications,
    twins,
    twinDetail,
    settings,
    region,
    account,
    changeUsername,
    changePassword,
    setPassword,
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
    privacy,
    privacyPreview,
    blockSheet,
    reportSheet,
    blockedUsers,
    comingSoon,
    logFilm,
    reviewEditor,
    diaryEntry,
    diary,
    newPlan,
    createNight,
    movieNight,
    swipeVoting,
    nightResult,
    createEvent,
    filmEvent,
    verifiedIntro,
    verifiedForm,
    verifiedStatus,
  ];
}
