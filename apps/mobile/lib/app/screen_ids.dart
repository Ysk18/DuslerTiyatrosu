/// The design IDs of the app's screens (`design/screen-map.md`, 71 mobile IDs). Each screen's
/// root carries its ID as a test id; elements inside it use `<ID>.<element>`. Sheets, cards and
/// overlays have IDs too: they put them on their root the same way.
abstract final class ScreenIds {
  // SYSTEM
  /// Launch screen.
  static const launch = 'M-SYSTEM-02';

  /// Not found.
  static const notFound = 'M-SYSTEM-01';

  // AUTH
  /// Welcome.
  static const welcome = 'M-AUTH-01';

  /// Create account.
  static const createAccount = 'M-AUTH-02';

  /// Check your inbox.
  static const checkInbox = 'M-AUTH-03';

  /// Log in.
  static const logIn = 'M-AUTH-04';

  /// Google account picker.
  static const googlePicker = 'M-AUTH-05';

  /// Choose your username.
  static const chooseUsername = 'M-AUTH-06';

  /// Forgot password.
  static const forgotPassword = 'M-AUTH-07';

  /// Account suspended.
  static const suspended = 'M-AUTH-08';

  // ACCOUNT
  /// Account and security.
  static const account = 'M-ACCOUNT-01';

  /// Change username.
  static const changeUsername = 'M-ACCOUNT-02';

  /// Change password.
  static const changePassword = 'M-ACCOUNT-03';

  /// Set a password.
  static const setPassword = 'M-ACCOUNT-04';

  // SETTINGS
  /// Settings hub.
  static const settings = 'M-SETTINGS-01';

  /// Region picker.
  static const region = 'M-SETTINGS-02';

  // PRIVACY
  /// Privacy settings.
  static const privacy = 'M-PRIVACY-01';

  /// Profile preview.
  static const privacyPreview = 'M-PRIVACY-02';

  // SAFETY
  /// Block sheet.
  static const blockSheet = 'M-SAFETY-01';

  /// Report sheet.
  static const reportSheet = 'M-SAFETY-02';

  /// Blocked users.
  static const blockedUsers = 'M-SAFETY-03';

  // HOME
  /// Home.
  static const home = 'M-HOME-01';

  // SEARCH
  /// Filters sheet.
  static const searchFilters = 'M-SEARCH-01';

  /// Search.
  static const search = 'M-SEARCH-02';

  // FILM
  /// Film page.
  static const film = 'M-FILM-01';

  // PERSON
  /// Person page.
  static const person = 'M-PERSON-01';

  // SOON
  /// Coming Soon.
  static const comingSoon = 'M-SOON-01';

  // PROFILE
  /// Visited cinema.
  static const visitedCinema = 'M-PROFILE-01';

  /// My cinema.
  static const myCinema = 'M-PROFILE-02';

  /// Profile photo.
  static const profilePhoto = 'M-PROFILE-03';

  /// Edit name and bio.
  static const aboutEditor = 'M-PROFILE-04';

  /// Favorites picker.
  static const favoritesPicker = 'M-PROFILE-05';

  // LISTS
  /// Add to list sheet.
  static const addToList = 'M-LISTS-01';

  /// Lists.
  static const lists = 'M-LISTS-02';

  /// List editor.
  static const listEditor = 'M-LISTS-03';

  /// List detail.
  static const listDetail = 'M-LISTS-04';

  // DIARY
  /// Log sheet.
  static const logFilm = 'M-DIARY-01';

  /// Review editor.
  static const reviewEditor = 'M-DIARY-02';

  /// Diary entry.
  static const diaryEntry = 'M-DIARY-03';

  /// Diary.
  static const diary = 'M-DIARY-04';

  /// Watchlist.
  static const watchlist = 'M-DIARY-05';

  // TWINS
  /// Twin detail.
  static const twinDetail = 'M-TWINS-01';

  /// Film twins.
  static const twins = 'M-TWINS-02';

  // VERIFIED
  /// Verified account entry.
  static const verifiedEntry = 'M-VERIFIED-01';

  /// Verified intro.
  static const verifiedIntro = 'M-VERIFIED-02';

  /// Verification form.
  static const verifiedForm = 'M-VERIFIED-03';

  /// Verification status.
  static const verifiedStatus = 'M-VERIFIED-04';

  /// Blue tick sheet.
  static const blueTickSheet = 'M-VERIFIED-05';

  // NOTIF
  /// Notification center.
  static const notifications = 'M-NOTIF-01';

  /// In-app banner.
  static const notificationBanner = 'M-NOTIF-02';

  // CHAT
  /// Rooms.
  static const rooms = 'M-CHAT-01';

  /// Discover public rooms.
  static const discoverRooms = 'M-CHAT-02';

  /// Room preview.
  static const roomPreview = 'M-CHAT-03';

  /// Create room.
  static const createRoom = 'M-CHAT-04';

  /// Invite codes.
  static const invites = 'M-CHAT-05';

  /// Join with code.
  static const joinWithCode = 'M-CHAT-06';

  /// Room info.
  static const roomInfo = 'M-CHAT-07';

  /// Members.
  static const members = 'M-CHAT-08';

  /// A state of M-CHAT-08 in the design, with its own route; not in [all].
  static const removedUsers = 'M-CHAT-08.removed-users';

  /// Private conversation.
  static const conversation = 'M-CHAT-09';

  /// Room.
  static const room = 'M-CHAT-10';

  // NIGHT
  /// New… menu.
  static const newPlan = 'M-NIGHT-01';

  /// Create Movie Night.
  static const createNight = 'M-NIGHT-02';

  /// Movie Night detail.
  static const movieNight = 'M-NIGHT-03';

  /// Swipe voting.
  static const swipeVoting = 'M-NIGHT-04';

  /// Result.
  static const nightResult = 'M-NIGHT-05';

  /// Countdown.
  static const nightCountdown = 'M-NIGHT-06';

  /// Live night.
  static const liveNight = 'M-NIGHT-07';

  /// Movie Night card.
  static const nightCard = 'M-NIGHT-08';

  // EVENT
  /// Create Film Event.
  static const createEvent = 'M-EVENT-01';

  /// Film Event detail.
  static const filmEvent = 'M-EVENT-02';

  /// Film Event card.
  static const eventCard = 'M-EVENT-03';

  /// Every mobile screen ID of the design.
  static const all = [
    launch,
    notFound,
    welcome,
    createAccount,
    checkInbox,
    logIn,
    googlePicker,
    chooseUsername,
    forgotPassword,
    suspended,
    account,
    changeUsername,
    changePassword,
    setPassword,
    settings,
    region,
    privacy,
    privacyPreview,
    blockSheet,
    reportSheet,
    blockedUsers,
    home,
    searchFilters,
    search,
    film,
    person,
    comingSoon,
    visitedCinema,
    myCinema,
    profilePhoto,
    aboutEditor,
    favoritesPicker,
    addToList,
    lists,
    listEditor,
    listDetail,
    logFilm,
    reviewEditor,
    diaryEntry,
    diary,
    watchlist,
    twinDetail,
    twins,
    verifiedEntry,
    verifiedIntro,
    verifiedForm,
    verifiedStatus,
    blueTickSheet,
    notifications,
    notificationBanner,
    rooms,
    discoverRooms,
    roomPreview,
    createRoom,
    invites,
    joinWithCode,
    roomInfo,
    members,
    conversation,
    room,
    newPlan,
    createNight,
    movieNight,
    swipeVoting,
    nightResult,
    nightCountdown,
    liveNight,
    nightCard,
    createEvent,
    filmEvent,
    eventCard,
  ];

  /// The screen names of `design/screen-map.md`, for placeholders and tests.
  static const names = {
    launch: 'Launch screen',
    notFound: 'Not found',
    welcome: 'Welcome',
    createAccount: 'Create account',
    checkInbox: 'Check your inbox',
    logIn: 'Log in',
    googlePicker: 'Google account picker',
    chooseUsername: 'Choose your username',
    forgotPassword: 'Forgot password',
    suspended: 'Account suspended',
    account: 'Account and security',
    changeUsername: 'Change username',
    changePassword: 'Change password',
    setPassword: 'Set a password',
    settings: 'Settings hub',
    region: 'Region picker',
    privacy: 'Privacy settings',
    privacyPreview: 'Profile preview',
    blockSheet: 'Block sheet',
    reportSheet: 'Report sheet',
    blockedUsers: 'Blocked users',
    home: 'Home',
    searchFilters: 'Filters sheet',
    search: 'Search',
    film: 'Film page',
    person: 'Person page',
    comingSoon: 'Coming Soon',
    visitedCinema: 'Visited cinema',
    myCinema: 'My cinema',
    profilePhoto: 'Profile photo',
    aboutEditor: 'Edit name and bio',
    favoritesPicker: 'Favorites picker',
    addToList: 'Add to list sheet',
    lists: 'Lists',
    listEditor: 'List editor',
    listDetail: 'List detail',
    logFilm: 'Log sheet',
    reviewEditor: 'Review editor',
    diaryEntry: 'Diary entry',
    diary: 'Diary',
    watchlist: 'Watchlist',
    twinDetail: 'Twin detail',
    twins: 'Film twins',
    verifiedEntry: 'Verified account entry',
    verifiedIntro: 'Verified intro',
    verifiedForm: 'Verification form',
    verifiedStatus: 'Verification status',
    blueTickSheet: 'Blue tick sheet',
    notifications: 'Notification center',
    notificationBanner: 'In-app banner',
    rooms: 'Rooms',
    discoverRooms: 'Discover public rooms',
    roomPreview: 'Room preview',
    createRoom: 'Create room',
    invites: 'Invite codes',
    joinWithCode: 'Join with code',
    roomInfo: 'Room info',
    members: 'Members',
    conversation: 'Private conversation',
    room: 'Room',
    newPlan: 'New… menu',
    createNight: 'Create Movie Night',
    movieNight: 'Movie Night detail',
    swipeVoting: 'Swipe voting',
    nightResult: 'Result',
    nightCountdown: 'Countdown',
    liveNight: 'Live night',
    nightCard: 'Movie Night card',
    createEvent: 'Create Film Event',
    filmEvent: 'Film Event detail',
    eventCard: 'Film Event card',
  };
}
