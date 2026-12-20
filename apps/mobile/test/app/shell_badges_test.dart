import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/design/design.dart';

import '../support/accounts.dart';
import '../support/app.dart';

Map<String, Object?> _room(String id, int unread, {bool muted = false}) => {
  'id': id,
  'kind': 'private',
  'name': 'Room $id',
  'role': 'member',
  'members': 3,
  'unread': unread,
  'muted': muted,
};

void main() {
  testWidgets('the Rooms badge is read at start, before the Rooms tab opens', (
    tester,
  ) async {
    final app = await TestApp.pump(
      tester,
      stored: storedTokens,
      badges: true,
      handler: (request) {
        if (request.path == '/api/auth/me') return json(200, meJson());
        if (request.path == '/api/rooms/mine') {
          return json(200, [_room('a', 2), _room('b', 1)]);
        }
        return apiError(404, 'not_found');
      },
    );

    expect(byId(ScreenIds.home), findsOneWidget);
    // Home reads the list too (its Movie Nights); the badge does not wait for the Rooms tab.
    expect(app.to('/api/rooms/mine'), isNotEmpty);
    expect(tester.widget<BottomNav>(find.byType(BottomNav)).roomsUnread, 3);
  });

  testWidgets('signed out, nothing is asked', (tester) async {
    final app = await TestApp.pump(
      tester,
      badges: true,
      handler: (request) => apiError(401, 'unauthorized'),
    );
    expect(app.to('/api/rooms/mine'), isEmpty);
  });

  testWidgets('a muted room stays out of the Rooms badge (BG-CHAT-12)', (
    tester,
  ) async {
    await TestApp.pump(
      tester,
      stored: storedTokens,
      badges: true,
      handler: (request) {
        if (request.path == '/api/auth/me') return json(200, meJson());
        if (request.path == '/api/rooms/mine') {
          return json(200, [_room('a', 2), _room('b', 5, muted: true)]);
        }
        return apiError(404, 'not_found');
      },
    );

    expect(tester.widget<BottomNav>(find.byType(BottomNav)).roomsUnread, 2);
  });
}
