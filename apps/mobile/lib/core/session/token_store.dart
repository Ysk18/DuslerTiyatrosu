import 'package:flutter_secure_storage/flutter_secure_storage.dart';

/// The two tokens of a mobile session (ADR 0013). The API returns the refresh token in the
/// body because the app sends `X-Client: mobile`.
class Tokens {
  const Tokens({required this.accessToken, required this.refreshToken});

  final String accessToken;
  final String refreshToken;

  @override
  bool operator ==(Object other) =>
      other is Tokens &&
      other.accessToken == accessToken &&
      other.refreshToken == refreshToken;

  @override
  int get hashCode => Object.hash(accessToken, refreshToken);

  /// Never prints the tokens (NFR-09).
  @override
  String toString() => 'Tokens(…)';
}

/// Where the tokens are kept between app starts, and whether the account was suspended
/// (UI-162: a restart shows M-AUTH-08 again, not Welcome). The marker is a flag only, no
/// token and no personal data.
abstract interface class TokenStore {
  Future<Tokens?> read();
  Future<void> write(Tokens tokens);

  /// Forgets the tokens (the suspended marker stays).
  Future<void> clear();

  Future<bool> readSuspended();
  Future<void> writeSuspended(bool suspended);
}

/// The device's secure storage: Keychain on iOS, Keystore-backed storage on Android
/// (FR-01.18, NFR-05). Never plain preferences.
class SecureTokenStore implements TokenStore {
  SecureTokenStore([FlutterSecureStorage? storage])
    : _storage =
          storage ??
          const FlutterSecureStorage(
            // Not restored onto another device from a backup.
            iOptions: IOSOptions(
              accessibility: KeychainAccessibility.first_unlock_this_device,
            ),
          );

  static const _access = 'solaris.access_token';
  static const _refresh = 'solaris.refresh_token';
  static const _suspended = 'solaris.suspended';

  final FlutterSecureStorage _storage;

  @override
  Future<Tokens?> read() async {
    final access = await _storage.read(key: _access);
    final refresh = await _storage.read(key: _refresh);
    if (access == null || refresh == null) return null;
    return Tokens(accessToken: access, refreshToken: refresh);
  }

  @override
  Future<void> write(Tokens tokens) async {
    await _storage.write(key: _access, value: tokens.accessToken);
    await _storage.write(key: _refresh, value: tokens.refreshToken);
  }

  @override
  Future<void> clear() async {
    await _storage.delete(key: _access);
    await _storage.delete(key: _refresh);
  }

  @override
  Future<bool> readSuspended() async =>
      await _storage.read(key: _suspended) == '1';

  @override
  Future<void> writeSuspended(bool suspended) => suspended
      ? _storage.write(key: _suspended, value: '1')
      : _storage.delete(key: _suspended);
}

/// Keeps the tokens in memory only; for tests.
class MemoryTokenStore implements TokenStore {
  MemoryTokenStore([this._tokens]);

  Tokens? _tokens;
  bool _suspended = false;

  @override
  Future<Tokens?> read() async => _tokens;

  @override
  Future<void> write(Tokens tokens) async => _tokens = tokens;

  @override
  Future<void> clear() async => _tokens = null;

  @override
  Future<bool> readSuspended() async => _suspended;

  @override
  Future<void> writeSuspended(bool suspended) async => _suspended = suspended;
}
