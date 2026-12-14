import 'package:dio/dio.dart';

import '../../api/generated/auth/auth_client.dart';
import '../../api/generated/auth/models/refresh_request.dart';
import '../../api/generated/auth/models/token_response.dart';
import '../session/token_store.dart';
import 'api_error.dart';

/// The refresh token is no longer valid (401): the session is over.
class RefreshRejected implements Exception {
  const RefreshRejected();
}

/// The API answered `403 account_suspended`.
class AccountSuspended implements Exception {
  const AccountSuspended();
}

/// Exchanges a refresh token for new tokens (`POST /api/auth/refresh`).
abstract interface class TokenRefresher {
  /// Throws [RefreshRejected] or [AccountSuspended] for those answers; any other failure
  /// (network, rate limit, server error) is rethrown and keeps the session.
  Future<Tokens> refresh(String refreshToken);
}

/// The refresher over the generated [AuthClient]. Give it a client over `createBaseDio`, never
/// over the app's client: the refresh call must not carry the session or trigger a refresh.
class ApiTokenRefresher implements TokenRefresher {
  const ApiTokenRefresher(this._auth);

  final AuthClient _auth;

  @override
  Future<Tokens> refresh(String refreshToken) async {
    final response = await _call(refreshToken);
    final next = response.refreshToken;
    // The old refresh token is spent by now, so without a new one the session cannot go on.
    if (next == null) throw const RefreshRejected();
    return Tokens(accessToken: response.accessToken, refreshToken: next);
  }

  Future<TokenResponse> _call(String refreshToken) async {
    try {
      return await _auth.refresh(
        body: RefreshRequest(refreshToken: refreshToken),
      );
    } on DioException catch (error) {
      final status = error.response?.statusCode;
      if (status == 401) throw const RefreshRejected();
      if (status == 403 && ApiError.from(error).code == 'account_suspended') {
        throw const AccountSuspended();
      }
      rethrow;
    }
  }
}
