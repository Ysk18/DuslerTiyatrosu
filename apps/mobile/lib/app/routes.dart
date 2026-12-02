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

  /// Anyone's cinema (T-07); the signed-in user's own is also [profile].
  static String cinema(String username) =>
      '/u/${Uri.encodeComponent(username)}';

  /// A custom list (FR-07.7).
  static String list(String id) => '/lists/${Uri.encodeComponent(id)}';

  /// Reachable without a session.
  static const public = {welcome, logIn, createAccount};
}
