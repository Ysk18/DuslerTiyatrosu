import 'dart:io' show Platform;

import 'package:flutter/foundation.dart';

/// Where the API is. Set it at build time:
/// `flutter run --dart-define=API_BASE_URL=https://staging.example`.
abstract final class ApiConfig {
  static const _fromBuild = String.fromEnvironment('API_BASE_URL');
  static const _webFromBuild = String.fromEnvironment('WEB_BASE_URL');

  /// The build's API address. Without one, debug builds use the dev proxy on the developer's
  /// machine; a release build without an `https://` address fails at start (SEC-MOB-02).
  static String baseUrl() => resolve(
    fromBuild: _fromBuild,
    release: kReleaseMode,
    android: Platform.isAndroid,
  );

  /// [baseUrl] with the build settings passed in (tests). Flutter lets Dart's own HTTP client
  /// and WebSocket reach any `http://` address, whatever the Android manifest or iOS ATS say,
  /// so a release build refuses every address that is not `https://` here.
  static String resolve({
    required String fromBuild,
    required bool release,
    required bool android,
  }) {
    if (release) {
      if (fromBuild.isEmpty) {
        throw StateError(
          'Release builds need --dart-define=API_BASE_URL=https://…',
        );
      }
      return _httpsOnly('API_BASE_URL', fromBuild);
    }
    return fromBuild.isNotEmpty ? fromBuild : devBaseUrl(android: android);
  }

  /// The Caddy proxy of the dev container (`yarn dev`) as an emulator reaches it: the Android
  /// emulator sees the host as 10.0.2.2, the iOS simulator as localhost.
  static String devBaseUrl({required bool android}) =>
      android ? 'http://10.0.2.2:8080' : 'http://localhost:8080';

  /// The web app's address (`PUBLIC_BASE_URL` of the server), for pages the app opens in the
  /// browser: `--dart-define=WEB_BASE_URL=https://…`. Without one it is the API address: Caddy
  /// serves the web app and `/api` from one origin.
  static String webBaseUrl() => resolveWeb(
    fromBuild: _webFromBuild,
    api: baseUrl(),
    release: kReleaseMode,
  );

  /// [webBaseUrl] with the build settings passed in (tests): `https://` only in a release build.
  static String resolveWeb({
    required String fromBuild,
    required String api,
    required bool release,
  }) {
    if (fromBuild.isEmpty) return api;
    return release ? _httpsOnly('WEB_BASE_URL', fromBuild) : fromBuild;
  }

  static String _httpsOnly(String name, String address) {
    final uri = Uri.tryParse(address);
    if (uri == null ||
        uri.scheme != 'https' ||
        uri.host.isEmpty ||
        !address.startsWith('https://')) {
      throw StateError('Release builds need --dart-define=$name=https://…');
    }
    return address;
  }
}
