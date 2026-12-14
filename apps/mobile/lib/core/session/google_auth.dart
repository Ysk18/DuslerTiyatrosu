import 'dart:io' show Platform;

import 'package:flutter/foundation.dart';
import 'package:google_sign_in/google_sign_in.dart';

/// The Google web client id, the `serverClientId` of `google_sign_in` (identity auth spec §27).
/// On Android, Credential Manager needs it and issues ID tokens for it (their `aud`), so the API
/// checks Android tokens against the web id and no Android client id is configured anywhere. On
/// iOS the token's `aud` is the iOS client id from `Info.plist` (`GIDClientID`). Both are in the
/// API's `GOOGLE_CLIENT_IDS`. Public values; `--dart-define=GOOGLE_SERVER_CLIENT_ID=` overrides
/// it, an empty value turns Google off.
const googleServerClientId = String.fromEnvironment(
  'GOOGLE_SERVER_CLIENT_ID',
  defaultValue: '819688777968-vcsf4hi9geh2q0ub4hsiq2mhmli9c3q2.apps.googleusercontent.com',
);

/// Why Google gave no ID token.
enum GoogleFailure {
  /// The user closed the picker (M-AUTH-01.google-cancelled).
  cancelled,

  /// Anything else: no network, a configuration error, no UI (M-AUTH-01.google-failed).
  failed,
}

class GoogleSignInFailed implements Exception {
  const GoogleSignInFailed(this.reason);

  final GoogleFailure reason;

  @override
  String toString() => 'GoogleSignInFailed(${reason.name})';
}

/// The plugin's error, as the screens tell it.
GoogleFailure googleFailureOf(GoogleSignInExceptionCode code) =>
    code == GoogleSignInExceptionCode.canceled
    ? GoogleFailure.cancelled
    : GoogleFailure.failed;

/// Gets a Google ID token through the system picker (M-AUTH-05). Screens reach it through
/// `AppScope.of(context).google`; tests give a fake.
abstract interface class GoogleAuth {
  /// Whether this phone can sign in with Google; when not, no Google button is shown.
  bool get available;

  /// A fresh ID token for the account the user picks. Throws [GoogleSignInFailed].
  Future<String> idToken();
}

/// Google sign-in turned off (tests, and platforms without the plugin).
class NoGoogle implements GoogleAuth {
  const NoGoogle();

  @override
  bool get available => false;

  @override
  Future<String> idToken() =>
      Future.error(const GoogleSignInFailed(GoogleFailure.failed));
}

/// `google_sign_in` (Credential Manager on Android, Google Sign-In on iOS). The token is never
/// logged or stored: it goes straight to the API.
class PluginGoogleAuth implements GoogleAuth {
  PluginGoogleAuth({this.serverClientId = googleServerClientId});

  final String serverClientId;
  Future<void>? _initialized;

  @override
  bool get available =>
      serverClientId.isNotEmpty &&
      !kIsWeb &&
      (Platform.isAndroid || Platform.isIOS);

  @override
  Future<String> idToken() async {
    final google = GoogleSignIn.instance;
    try {
      await (_initialized ??= google.initialize(
        serverClientId: serverClientId,
      ));
      if (!google.supportsAuthenticate()) {
        throw const GoogleSignInFailed(GoogleFailure.failed);
      }
      final account = await google.authenticate();
      final token = account.authentication.idToken;
      if (token == null) throw const GoogleSignInFailed(GoogleFailure.failed);
      return token;
    } on GoogleSignInException catch (error) {
      // An initialisation that failed is tried again next time.
      if (error.code != GoogleSignInExceptionCode.canceled) _initialized = null;
      throw GoogleSignInFailed(googleFailureOf(error.code));
    } on GoogleSignInFailed {
      rethrow;
    } on Object {
      // Anything else (a PlatformException, a plugin error) is a failure the user can retry.
      _initialized = null;
      throw const GoogleSignInFailed(GoogleFailure.failed);
    }
  }
}
