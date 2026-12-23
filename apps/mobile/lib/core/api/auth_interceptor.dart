import 'dart:convert';

import 'package:dio/dio.dart';

import '../session/session_controller.dart';
import '../session/token_store.dart';
import 'token_refresher.dart';

/// Adds the access token, refreshes it on a 401 and follows the session rules of ADR 0013.
///
/// - One refresh at a time: refresh tokens rotate strictly, and the API treats a second use of
///   the same refresh token as theft and ends every session. Parallel 401s wait for the same
///   refresh.
/// - A 401 for a token that is no longer the stored one (another request refreshed meanwhile)
///   is retried with the stored token, without a refresh.
/// - A rejected refresh ends the session (Log in then says so, M-AUTH-04.session-expired); `403 account_suspended` shows the suspended screen.
///   A network error keeps the session, so the user is not logged out offline.
/// - Each request is retried at most once.
/// - Work belongs to the session it started in (SR-64): a request carries the session's
///   [SessionController.epoch] from its first send. A refresh that answers after the session
///   changed (log out, another login, suspension) is dropped, never stored; an answer to a
///   request of an earlier session is passed on as it is, without a refresh, a retry or a
///   suspension; a request whose session changed before it went out is not sent (cancelled).
/// - A request marked [sendOnce] is never sent again after a `401` (SEC-MOB-06): password
///   change answers `401` for a wrong current password, and a second try would use another of
///   its five attempts. Its access token is refreshed before the call instead when it expires
///   within a minute, like the web's `callWithFreshToken` (spec §24). If that refresh ends or
///   suspends the session, the request is not sent and fails as cancelled.
class AuthInterceptor extends Interceptor {
  AuthInterceptor({
    required this.session,
    required this.refresher,
    required this.dio,
  });

  /// `Options.extra` key: send the request once, refreshing first if the token expires soon.
  static const sendOnce = 'solaris.send_once';

  /// How close to its expiry a [sendOnce] request refreshes the access token first.
  static const _refreshAhead = Duration(minutes: 1);

  final SessionController session;
  final TokenRefresher refresher;

  /// The client the retries go through.
  final Dio dio;

  static const _retried = 'solaris.retried';

  /// `Options.extra` key: the [SessionController.epoch] the request was first sent in.
  static const _epoch = 'solaris.session_epoch';

  Future<Tokens>? _refreshing;

  /// The session [_refreshing] belongs to.
  int? _refreshingEpoch;

  @override
  Future<void> onRequest(
    RequestOptions options,
    RequestInterceptorHandler handler,
  ) async {
    // A retry keeps the session of its first send.
    options.extra.putIfAbsent(_epoch, () => session.epoch);
    var tokens = await session.tokens.read();
    if (tokens != null &&
        options.extra[sendOnce] == true &&
        _expiresSoon(tokens.accessToken)) {
      try {
        tokens = await _refreshOnce(tokens.refreshToken);
      } on _SessionChanged {
        return handler.reject(_sessionEnded(options));
      } on RefreshRejected {
        await session.expire();
        return handler.reject(_sessionEnded(options));
      } on AccountSuspended {
        await session.markSuspended();
        return handler.reject(_sessionEnded(options));
      } on Object {
        // Offline or a server error: send with the current token; the API decides.
      }
      tokens = await session.tokens.read();
    }
    // The session changed while this request waited: it is not sent for the next one.
    if (!_current(options)) return handler.reject(_sessionEnded(options));
    if (tokens != null) {
      options.headers['Authorization'] = 'Bearer ${tokens.accessToken}';
    }
    handler.next(options);
  }

  @override
  Future<void> onError(
    DioException err,
    ErrorInterceptorHandler handler,
  ) async {
    final response = err.response;
    final request = err.requestOptions;
    // An answer to a request of an earlier session says nothing about this one.
    if (!_current(request)) return handler.next(err);
    if (response?.statusCode == 403 &&
        _errorCode(response?.data) == 'account_suspended') {
      await session.markSuspended();
      return handler.next(err);
    }
    if (response?.statusCode != 401 ||
        request.extra[_retried] == true ||
        request.extra[sendOnce] == true) {
      return handler.next(err);
    }

    var tokens = await session.tokens.read();
    if (tokens == null) return handler.next(err);
    if (_bearer(request) == tokens.accessToken) {
      try {
        tokens = await _refreshOnce(tokens.refreshToken);
      } on _SessionChanged {
        return handler.next(err);
      } on RefreshRejected {
        await session.expire();
        return handler.next(err);
      } on AccountSuspended {
        await session.markSuspended();
        return handler.next(err);
      } on Object {
        // Offline or a server error: keep the session and report the original failure.
        return handler.next(err);
      }
    }

    if (!_current(request)) return handler.next(err);
    request
      ..extra[_retried] = true
      ..headers['Authorization'] = 'Bearer ${tokens.accessToken}';
    try {
      handler.resolve(await dio.fetch<Object?>(request));
    } on DioException catch (retryError) {
      handler.next(retryError);
    }
  }

  /// Refreshes with [refreshToken], shared by every caller of the same session. The answer is
  /// stored only if the session is still the one the refresh started in; otherwise it is
  /// dropped, whatever it was, and [_SessionChanged] is thrown (SR-64).
  Future<Tokens> _refreshOnce(String refreshToken) {
    final epoch = session.epoch;
    final running = _refreshing;
    if (running != null && _refreshingEpoch == epoch) return running;
    _refreshingEpoch = epoch;
    return _refreshing = () async {
      try {
        final Tokens tokens;
        try {
          tokens = await refresher.refresh(refreshToken);
        } on Object {
          if (session.epoch != epoch) throw const _SessionChanged();
          rethrow;
        }
        if (session.epoch != epoch) throw const _SessionChanged();
        await session.tokens.write(tokens);
        return tokens;
      } finally {
        if (_refreshingEpoch == epoch) _refreshing = null;
      }
    }();
  }

  /// Whether [request] was first sent in the current session.
  bool _current(RequestOptions request) =>
      request.extra[_epoch] == session.epoch;

  /// Whether the access token (a JWT) expires within [_refreshAhead]. Reads only its `exp`;
  /// the phone does not check the signature. A token it cannot read counts as not expiring,
  /// so the API decides.
  static bool _expiresSoon(String accessToken) {
    final parts = accessToken.split('.');
    if (parts.length != 3) return false;
    try {
      final payload = jsonDecode(
        utf8.decode(base64Url.decode(base64Url.normalize(parts[1]))),
      );
      final exp = payload is Map ? payload['exp'] : null;
      if (exp is! int) return false;
      final expiresAt = DateTime.fromMillisecondsSinceEpoch(exp * 1000);
      return expiresAt.difference(DateTime.now()) < _refreshAhead;
    } on FormatException {
      return false;
    }
  }

  /// The session ended (or was suspended) before a [sendOnce] request went out: it is not
  /// sent, so no `401` reaches the screen, and the router shows Log in or the suspended screen.
  static DioException _sessionEnded(RequestOptions options) => DioException(
    requestOptions: options,
    type: DioExceptionType.cancel,
    message: 'The session ended before the request was sent.',
  );

  static String? _bearer(RequestOptions request) {
    final header = request.headers['Authorization'];
    return header is String && header.startsWith('Bearer ')
        ? header.substring(7)
        : null;
  }

  static String? _errorCode(Object? body) {
    if (body is Map && body['error'] is Map) {
      final code = (body['error'] as Map)['code'];
      return code is String ? code : null;
    }
    return null;
  }
}

/// A refresh answered after the session it started in had ended.
class _SessionChanged implements Exception {
  const _SessionChanged();
}
