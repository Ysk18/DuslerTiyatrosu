/// The paths of the app. Feature screens add theirs here.
abstract final class Routes {
  static const launch = '/launch';
  static const welcome = '/welcome';
  static const logIn = '/login';
  static const createAccount = '/register';
  static const suspended = '/suspended';
  static const home = '/home';
  static const search = '/search';
  static const rooms = '/rooms';
  static const profile = '/profile';
  static const notifications = '/notifications';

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

  /// Reachable without a session.
  static const public = {welcome, logIn, createAccount};
}
