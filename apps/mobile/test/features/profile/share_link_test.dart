import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/features/profile/share_link.dart';

import 'harness.dart';

void main() {
  test('a web link keeps the base path and encodes the page', () {
    expect(
      webLink('/u/ada', webBaseUrl: 'https://solaris.example').toString(),
      'https://solaris.example/u/ada',
    );
    expect(
      webLink('/lists/l-1', webBaseUrl: 'https://example.org/app/').toString(),
      'https://example.org/app/lists/l-1',
    );
  });

  testWidgets(
    'Share cinema copies the link where no share sheet opens (W-PROFILE-01.link-copied)',
    (tester) async {
      String? copied;
      tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
        SystemChannels.platform,
        (call) async {
          if (call.method == 'Clipboard.setData') {
            copied = (call.arguments as Map)['text'] as String?;
          }
          return null;
        },
      );
      addTearDown(
        () => tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
          SystemChannels.platform,
          null,
        ),
      );
      final api = FakeApi({
        'GET /api/auth/me': [ok(me('deniz'))],
        'GET /api/profiles/ada': [ok(lobby())],
        'GET /api/profiles/ada/shelves': [ok(shelves([]))],
      });
      await pumpAt(tester, '/u/ada', api);

      await tester.tap(byId('M-PROFILE-01.more'));
      await tester.pumpAndSettle();
      await tester.tap(byId('M-PROFILE-01.more.share'));
      await settle(tester);

      expect(copied, endsWith('/u/ada'));
      expect(find.text('Link copied'), findsOneWidget);
    },
  );
}
