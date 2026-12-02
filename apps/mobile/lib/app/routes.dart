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

  /// Log a film (M-DIARY-01); `extra` may carry the film as a `FilmCardDto`.
  static const logFilm = '/log';

  /// A diary (M-DIARY-04): the caller's own, or `?user=<username>`'s.
  static const diary = '/diary';

  /// Yearly statistics (M-STATS-01): `?user=<username>&year=<year>`, both optional.
  static const stats = '/stats';

  /// Reachable without a session.
  static const public = {welcome, logIn, createAccount};
}
