/**
 * Path builders of the web app: every link to a screen is built here, so a page never
 * hand-writes an address. The strings are the app's addresses since the first release (e-mails,
 * bookmarks and the acceptance tests use them); `routes.test.tsx` checks they all open.
 */
const part = encodeURIComponent;

/** The tabs of the film twins page. */
export type TwinsTab = 'twins' | 'requests' | 'matches';

export const paths = {
  home: () => '/',
  login: (next?: string) => (next ? `/login?next=${part(next)}` : '/login'),
  register: () => '/register',
  /** Check your inbox after Create account (W-AUTH-04); the address goes in the router state. */
  checkInbox: () => '/register/check-inbox',
  forgotPassword: () => '/forgot-password',
  /** Check your inbox after Forgot password (W-AUTH-04). */
  resetSent: () => '/forgot-password/sent',
  /** W-AUTH-06, only after a first Google sign-in (router state `{ firstGoogleSignIn: true }`). */
  chooseUsername: () => '/welcome/username',
  film: (id: number | string) => `/film/${part(String(id))}`,
  person: (id: number | string) => `/person/${part(String(id))}`,
  /** A cinema (profile); `?tab=` opens one of its tabs. */
  cinema: (username: string, tab?: 'diary' | 'watchlist' | 'lists' | 'stats') =>
    tab ? `/u/${part(username)}?tab=${tab}` : `/u/${part(username)}`,
  diary: (username: string) => `/u/${part(username)}?tab=diary`,
  /** One diary entry, opened in the diary tab. */
  diaryEntry: (username: string, entryId: string) =>
    `/u/${part(username)}?tab=diary&entry=${part(entryId)}`,
  /** The statistics tab, of one year when given. */
  stats: (username: string, year?: number) =>
    `/u/${part(username)}?tab=stats` + (year ? `&year=${year}` : ''),
  watched: (username: string) => `/u/${part(username)}/watched`,
  list: (id: string) => `/lists/${part(id)}`,
  newList: () => '/lists/new',
  editList: (id: string) => `/lists/${part(id)}/edit`,
  night: (id: string) => `/movie-nights/${part(id)}`,
  event: (id: string) => `/film-events/${part(id)}`,
  /** A room or a private conversation (both open in the rooms page). */
  room: (id: string) => `/rooms/${part(id)}`,
  /** The rooms page, or one conversation in it. */
  chat: (conversationId?: string) => (conversationId ? `/rooms/${part(conversationId)}` : '/rooms'),
  roomPlans: (roomId: string) => `/rooms/${part(roomId)}/plans`,
  newNight: (roomId: string) => `/rooms/${part(roomId)}/movie-nights/new`,
  newEvent: (roomId: string) => `/rooms/${part(roomId)}/film-events/new`,
  discoverRooms: () => '/rooms/discover',
  newRoom: () => '/rooms/new',
  joinRoom: () => '/rooms/join',
  /** Film twins (W-TWINS-02), on one of its tabs; Twins is the default. */
  twins: (tab?: TwinsTab) => (tab && tab !== 'twins' ? `/twins?tab=${tab}` : '/twins'),
  /** One twin's detail beside (or, under 1280 px, instead of) the tab's list. */
  twin: (userId: string, tab?: TwinsTab) =>
    `/twins/${part(userId)}${tab && tab !== 'twins' ? `?tab=${tab}` : ''}`,
  /** Opens (or starts) the private conversation with a match, then goes there (UI-028). */
  message: (userId: string) => `/twins/${part(userId)}/message`,
  notifications: () => '/notifications',
  search: (q?: string) => (q ? `/search?q=${part(q)}` : '/search'),
  soon: () => '/coming-soon',
  settings: (section: 'account' | 'privacy' | 'blocked' | 'region' | 'verified' = 'account') =>
    `/settings/${section}`,
  admin: () => '/admin',
  moderation: () => '/moderation',
} as const;
