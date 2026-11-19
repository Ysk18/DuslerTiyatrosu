import '../session/token_store.dart';

/// The refresh token is no longer valid (401): the session is over.
class RefreshRejected implements Exception {
  const RefreshRejected();
}

/// The API answered `403 account_suspended`.
class AccountSuspended implements Exception {
  const AccountSuspended();
}

/// Exchanges a refresh token for new tokens.
abstract interface class TokenRefresher {
  Future<Tokens> refresh(String refreshToken);
}
