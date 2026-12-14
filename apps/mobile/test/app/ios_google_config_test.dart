import 'dart:io';

import 'package:flutter_test/flutter_test.dart';

/// Google Sign-In on iOS reads its client id and the reversed client id URL scheme from
/// `ios/Runner/Info.plist` (google_sign_in_ios README). Both ids are public.
void main() {
  test(
    'Info.plist carries the iOS client id, the URL scheme and the server id',
    () {
      final plist = File('ios/Runner/Info.plist').readAsStringSync();
      const ios = '819688777968-oui3om6l5tuk4meg0uqg883c6pi6lk7u';
      expect(
        plist,
        matches(
          RegExp(
            r'<key>GIDClientID</key>\s*<string>'
            '$ios'
            r'\.apps\.googleusercontent\.com</string>',
          ),
        ),
      );
      expect(
        plist,
        contains('<string>com.googleusercontent.apps.$ios</string>'),
      );
      expect(
        plist,
        matches(
          RegExp(
            r'<key>GIDServerClientID</key>\s*<string>819688777968-vcsf4hi9geh2q0ub4hsiq2mhmli9c3q2'
            r'\.apps\.googleusercontent\.com</string>',
          ),
        ),
      );
    },
  );
}
