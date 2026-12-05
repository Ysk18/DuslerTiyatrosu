import 'dart:io' show Platform;

import 'package:flutter/foundation.dart';

/// Where the API is. Set it at build time:
/// `flutter run --dart-define=API_BASE_URL=https://staging.example`.
abstract final class ApiConfig {
  static const _fromBuild = String.fromEnvironment('API_BASE_URL');
  static const _webFromBuild = String.fromEnvironment('WEB_BASE_URL');

  /// The build's API address. Without one, debug builds use the dev proxy on the developer's
  /// machine; a release build without an address fails at start.
  static String baseUrl() {
    if (_fromBuild.isNotEmpty) return _fromBuild;
    if (kReleaseMode) {
      throw StateError(
        'Release builds need --dart-define=API_BASE_URL=https://…',
      );
    }
    return devBaseUrl(android: Platform.isAndroid);
  }

  /// The Caddy proxy of the dev container (`yarn dev`) as an emulator reaches it: the Android
  /// emulator sees the host as 10.0.2.2, the iOS simulator as localhost.
  static String devBaseUrl({required bool android}) =>
      android ? 'http://10.0.2.2:8080' : 'http://localhost:8080';

  /// The web app's address (`PUBLIC_BASE_URL` of the server), for pages the app opens in the
  /// browser: `--dart-define=WEB_BASE_URL=https://…`. Without one it is the API address: Caddy
  /// serves the web app and `/api` from one origin.
  static String webBaseUrl() =>
      _webFromBuild.isNotEmpty ? _webFromBuild : baseUrl();
}
