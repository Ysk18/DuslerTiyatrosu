import '../session/token_store.dart';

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
  /// (network, server error) is rethrown and keeps the session.
  Future<Tokens> refresh(String refreshToken);
}

/// Used until the auth routes are in `contracts/openapi.json` (#69): every refresh is rejected,
/// so a 401 ends the session. Replace it with a refresher over the generated `AuthClient`.
class PendingTokenRefresher implements TokenRefresher {
  const PendingTokenRefresher();

  @override
  Future<Tokens> refresh(String refreshToken) async =>
      throw const RefreshRejected();
}
