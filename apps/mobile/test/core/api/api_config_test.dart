import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/core/api/api_config.dart';

// SEC-MOB-02 (SR-63): Flutter lets Dart's own HTTP client and WebSocket reach any `http://`
// address, whatever the Android manifest or iOS ATS say, so the app itself refuses one in a
// release build.
void main() {
  group('the API address', () {
    test('a release build takes an https address', () {
      expect(
        ApiConfig.resolve(
          fromBuild: 'https://solaris.example',
          release: true,
          android: true,
        ),
        'https://solaris.example',
      );
    });

    test('a release build refuses an http address', () {
      expect(
        () => ApiConfig.resolve(
          fromBuild: 'http://192.168.1.20:8080',
          release: true,
          android: true,
        ),
        throwsStateError,
      );
    });

    test(
      'a release build refuses an address that is not a URL with a scheme',
      () {
        for (final address in [
          'solaris.example',
          'HTTP://solaris.example',
          'ws://x',
        ]) {
          expect(
            () => ApiConfig.resolve(
              fromBuild: address,
              release: true,
              android: false,
            ),
            throwsStateError,
            reason: address,
          );
        }
      },
    );

    test('a release build without an address does not start', () {
      expect(
        () => ApiConfig.resolve(fromBuild: '', release: true, android: true),
        throwsStateError,
      );
    });

    test('a debug build may use plain http, and defaults to the dev proxy', () {
      expect(
        ApiConfig.resolve(
          fromBuild: 'http://192.168.1.20:8080',
          release: false,
          android: true,
        ),
        'http://192.168.1.20:8080',
      );
      expect(
        ApiConfig.resolve(fromBuild: '', release: false, android: true),
        'http://10.0.2.2:8080',
      );
      expect(
        ApiConfig.resolve(fromBuild: '', release: false, android: false),
        'http://localhost:8080',
      );
    });
  });

  group('the web address', () {
    test('a release build refuses an http web address', () {
      expect(
        () => ApiConfig.resolveWeb(
          fromBuild: 'http://solaris.example',
          api: 'https://solaris.example',
          release: true,
        ),
        throwsStateError,
      );
    });

    test('without its own address it is the API address', () {
      expect(
        ApiConfig.resolveWeb(
          fromBuild: '',
          api: 'https://solaris.example',
          release: true,
        ),
        'https://solaris.example',
      );
      expect(
        ApiConfig.resolveWeb(
          fromBuild: 'https://web.example',
          api: 'https://solaris.example',
          release: true,
        ),
        'https://web.example',
      );
    });
  });
}
