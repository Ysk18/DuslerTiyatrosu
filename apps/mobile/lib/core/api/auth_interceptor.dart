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
class AuthInterceptor extends Interceptor {
  AuthInterceptor({
    required this.session,
    required this.refresher,
    required this.dio,
  });

  final SessionController session;
  final TokenRefresher refresher;

  /// The client the retries go through.
  final Dio dio;

  static const _retried = 'solaris.retried';
  Future<Tokens>? _refreshing;

  @override
  Future<void> onRequest(
    RequestOptions options,
    RequestInterceptorHandler handler,
  ) async {
    final tokens = await session.tokens.read();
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
    if (response?.statusCode == 403 &&
        _errorCode(response?.data) == 'account_suspended') {
      await session.markSuspended();
      return handler.next(err);
    }
    final request = err.requestOptions;
    if (response?.statusCode != 401 || request.extra[_retried] == true) {
      return handler.next(err);
    }

    var tokens = await session.tokens.read();
    if (tokens == null) return handler.next(err);
    if (_bearer(request) == tokens.accessToken) {
      try {
        tokens = await _refreshOnce(tokens.refreshToken);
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

    request
      ..extra[_retried] = true
      ..headers['Authorization'] = 'Bearer ${tokens.accessToken}';
    try {
      handler.resolve(await dio.fetch<Object?>(request));
    } on DioException catch (retryError) {
      handler.next(retryError);
    }
  }

  Future<Tokens> _refreshOnce(String refreshToken) => _refreshing ??= () async {
    try {
      final tokens = await refresher.refresh(refreshToken);
      await session.tokens.write(tokens);
      return tokens;
    } finally {
      _refreshing = null;
    }
  }();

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
