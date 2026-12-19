import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/screen_ids.dart';

import '../../support/app.dart' show TestApp, storedTokens;
import '../../core/api/fake_http.dart';
import 'chat_kit.dart';

/// The Rooms tab inside the whole app, with its bottom bar: the tab stays alive behind the
/// screens above it and behind the other tabs, so it has to notice when it is shown again.
void main() {
  late List<Object> rooms;

  Future<TestApp> openRooms(WidgetTester tester) async {
    final app = await TestApp.pump(
      tester,
      stored: storedTokens,
      handler: answers({
        'GET /api/auth/me': meAnswer(),
        'GET /api/rooms/mine': (RequestOptions _) => json(200, rooms),
        'POST /api/rooms': (RequestOptions _) {
          rooms = [myRoom(roomId, 'Slow Cinema Club')];
          return json(201, details(role: 'owner'));
        },
        'POST /api/rooms/$roomId/leave': (RequestOptions _) {
          rooms = [];
          return json(204, {});
        },
        'GET /api/rooms/$roomId': details(),
        'GET /api/rooms/$roomId/members': [
          member(deniz, 'owner'),
          member(me, 'member'),
        ],
        'GET /api/rooms/$roomId/messages': <Object>[],
        'POST /api/rooms/$roomId/read': (RequestOptions _) => json(204, {}),
      }),
    );
    await tester.tap(byId('C-BOTTOM-NAV.rooms'));
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.rooms), findsOneWidget);
    return app;
  }

  final row = byId('${ScreenIds.rooms}.room.$roomId');

  testWidgets('shows a room created from it after Back', (tester) async {
    rooms = [];
    await openRooms(tester);
    expect(row, findsNothing);

    await tester.tap(byId('${ScreenIds.rooms}.create'));
    await tester.pumpAndSettle();
    await tester.enterText(
      byId('${ScreenIds.createRoom}.name'),
      'Slow Cinema Club',
    );
    await tester.tap(byId('${ScreenIds.createRoom}.create'));
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.room), findsOneWidget);

    await tester.pageBack();
    await tester.pumpAndSettle();
    expect(row, findsOneWidget);
  });

  testWidgets('drops a room the user left', (tester) async {
    rooms = [myRoom(roomId, 'Slow Cinema Club')];
    await openRooms(tester);
    await tester.tap(row);
    await tester.pumpAndSettle();
    await tester.tap(byId('${ScreenIds.room}.info'));
    await tester.pumpAndSettle();

    const info = ScreenIds.roomInfo;
    await tester.scrollUntilVisible(byId('$info.leave'), 200);
    await tester.tap(byId('$info.leave'));
    await tester.pumpAndSettle();
    await tester.tap(byId('$info.leave-confirmation.confirm'));
    await tester.pumpAndSettle();

    expect(byId(ScreenIds.rooms), findsOneWidget);
    expect(row, findsNothing);
  });

  testWidgets('reads the list again when the tab is opened again', (
    tester,
  ) async {
    rooms = [];
    final app = await openRooms(tester);
    expect(app.to('/api/rooms/mine'), hasLength(1));

    rooms = [myRoom(roomId, 'Slow Cinema Club')];
    await tester.tap(byId('C-BOTTOM-NAV.home'));
    await tester.pumpAndSettle();
    expect(app.to('/api/rooms/mine'), hasLength(1));
    await tester.tap(byId('C-BOTTOM-NAV.rooms'));
    await tester.pumpAndSettle();

    expect(app.to('/api/rooms/mine'), hasLength(2));
    expect(row, findsOneWidget);
  });
}
