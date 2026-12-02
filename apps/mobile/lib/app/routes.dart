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
  static const verified = '/settings/verified';

  /// Reachable without a session.
  static const public = {welcome, logIn, createAccount};
}
