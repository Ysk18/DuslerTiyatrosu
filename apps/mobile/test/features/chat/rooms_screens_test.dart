import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/screen_ids.dart';

import '../../core/api/fake_http.dart';
import 'chat_kit.dart';

const _otherRoom = '00000000-0000-4000-8000-0000000000bb';
const _dm = '00000000-0000-4000-8000-0000000000cc';

Map<String, Object?> _roomPage() => {
  'GET /api/rooms/$roomId': details(),
  'GET /api/auth/me': meAnswer(),
  'GET /api/rooms/$roomId/messages': <Object>[],
  'POST /api/rooms/$roomId/read': json(204, {}),
};

Map<String, Object?> _public(
  String id,
  String name,
  int members, {
  String? description,
}) => {
  'id': id,
  'name': name,
  'description': ?description,
  'members': members,
  'owner': deniz,
};

void main() {
  group('M-CHAT-01 Rooms', () {
    testWidgets('rooms and conversations, each tab with its unread total', (
      tester,
    ) async {
      await pumpChat(
        tester,
        '/rooms',
        answers({
          'GET /api/rooms/mine': [
            myRoom(roomId, 'Slow Cinema Club', unread: 3),
            myRoom(
              _otherRoom,
              'Moda Thursday Screenings',
              kind: 'public',
              unread: 12,
              members: 88,
            ),
            myRoom(_dm, '', kind: 'direct', unread: 1, other: selin),
          ],
        }),
      );

      const id = ScreenIds.rooms;
      expect(byId(id), findsOneWidget);
      expect(byId('$id.bell'), findsOneWidget);
      expect(find.text('Slow Cinema Club'), findsOneWidget);
      expect(find.text('Public room · 88/100'), findsOneWidget);
      expect(find.text('15'), findsOneWidget); // Rooms tab total
      expect(find.text('selin'), findsNothing);

      await tester.tap(byId('$id.messages'));
      await tester.pumpAndSettle();
      expect(find.text('selin'), findsOneWidget);
      expect(find.text('Slow Cinema Club'), findsNothing);
      expect(byId('$id.create'), findsNothing);
    });

    testWidgets('a room opens, and the list reloads on the way back', (
      tester,
    ) async {
      var unread = 3;
      final page = answers(_roomPage());
      final adapter = await pumpChat(tester, '/rooms', (request) {
        if (request.path == '/api/rooms/mine') {
          return json(200, [
            myRoom(roomId, 'Slow Cinema Club', unread: unread),
          ]);
        }
        return page(request);
      });
      expect(find.text('3'), findsWidgets);
      final badge = '${ScreenIds.rooms}.room.$roomId.unread';
      expect(byId(badge), findsOneWidget);

      unread = 0;
      await tester.tap(byId('${ScreenIds.rooms}.room.$roomId'));
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.room), findsOneWidget);

      await tester.pageBack();
      await tester.pumpAndSettle();
      expect(
        adapter.requests.where((r) => r.path == '/api/rooms/mine'),
        hasLength(2),
      );
      expect(find.text('3'), findsNothing);
      expect(byId(badge), findsNothing);
    });

    // The create and join screens put the room in their own place, so Back skips them (UI-090).
    for (final (name, button, screen, route) in [
      ('created', 'create', ScreenIds.createRoom, 'POST /api/rooms'),
      ('joined', 'join-code', ScreenIds.joinWithCode, 'POST /api/invites/join'),
    ]) {
      testWidgets('a room just $name is in the list on the way back', (
        tester,
      ) async {
        final rooms = <Object>[];
        await pumpChat(
          tester,
          '/rooms',
          answers({
            'GET /api/rooms/mine': (RequestOptions _) => json(200, rooms),
            route: (RequestOptions _) {
              rooms.add(myRoom(roomId, 'Slow Cinema Club'));
              return name == 'created'
                  ? json(201, details(role: 'owner'))
                  : json(200, {
                      'room': roomId,
                      'kind': 'private',
                      'role': 'member',
                    });
            },
            ..._roomPage(),
          }),
        );
        expect(find.text('No rooms yet'), findsOneWidget);

        await tester.tap(byId('${ScreenIds.rooms}.$button'));
        await tester.pumpAndSettle();
        if (name == 'created') {
          await tester.enterText(byId('$screen.name'), 'Slow Cinema Club');
        } else {
          await tester.enterText(byId('$screen.code'), 'K7Q2M9XA');
        }
        await tester.pump();
        await tester.tap(
          byId(name == 'created' ? '$screen.create' : '$screen.join'),
        );
        await tester.pumpAndSettle();
        expect(byId(ScreenIds.room), findsOneWidget);

        await tester.pageBack();
        await tester.pumpAndSettle();
        expect(byId('${ScreenIds.rooms}.room.$roomId'), findsOneWidget);
        expect(find.text('No rooms yet'), findsNothing);
      });
    }

    testWidgets('no rooms yet leads to Discover', (tester) async {
      await pumpChat(
        tester,
        '/rooms',
        answers({
          'GET /api/rooms/mine': <Object>[],
          'GET /api/rooms/public': <Object>[],
        }),
      );

      expect(find.text('No rooms yet'), findsOneWidget);
      await tester.tap(byId('${ScreenIds.rooms}.empty-action'));
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.discoverRooms), findsOneWidget);
    });

    testWidgets('no conversations yet', (tester) async {
      await pumpChat(
        tester,
        '/rooms',
        answers({
          'GET /api/rooms/mine': [myRoom(roomId, 'Slow Cinema Club')],
        }),
      );

      await tester.tap(byId('${ScreenIds.rooms}.messages'));
      await tester.pumpAndSettle();
      expect(find.text('No conversations yet'), findsOneWidget);
    });

    testWidgets('Create and Join code open their screens', (tester) async {
      await pumpChat(
        tester,
        '/rooms',
        answers({'GET /api/rooms/mine': <Object>[]}),
      );

      await tester.tap(byId('${ScreenIds.rooms}.create'));
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.createRoom), findsOneWidget);
      await tester.tap(byId('${ScreenIds.createRoom}.close'));
      await tester.pumpAndSettle();

      await tester.tap(byId('${ScreenIds.rooms}.join-code'));
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.joinWithCode), findsOneWidget);
    });
  });

  group('M-CHAT-02 Discover and M-CHAT-03 preview', () {
    testWidgets('public rooms with members, FULL and a search', (tester) async {
      final adapter = await pumpChat(
        tester,
        '/rooms/discover',
        answers({
          'GET /api/rooms/public': [
            _public(_otherRoom, 'Kadıköy Film Society', 100),
            _public(
              roomId,
              'Moda Thursday Screenings',
              87,
              description: 'Tonight: The Cow (1969) at 20:00.',
            ),
          ],
          'GET /api/rooms/public?search=tarkovsky': <Object>[],
        }),
      );

      const id = ScreenIds.discoverRooms;
      expect(byId(id), findsOneWidget);
      expect(find.text('100 / 100'), findsOneWidget);
      expect(find.text('FULL'), findsOneWidget);
      expect(find.text('87 / 100'), findsOneWidget);

      await tester.enterText(byId('$id.search'), 'tarkovsky');
      await tester.pump(const Duration(milliseconds: 400));
      await tester.pumpAndSettle();
      expect(find.text('No public rooms found'), findsOneWidget);
      expect(adapter.requests.last.queryParameters, {'search': 'tarkovsky'});
    });

    testWidgets('Join room opens the room and says so', (tester) async {
      final adapter = await pumpChat(
        tester,
        '/rooms/discover',
        answers({
          'GET /api/rooms/public': [
            _public(roomId, 'Moda Thursday Screenings', 87),
          ],
          'POST /api/rooms/$roomId/join': {
            'created': false,
            'room': roomId,
            'kind': 'public',
            'role': 'member',
          },
          ..._roomPage(),
        }),
      );

      await tester.tap(byId('${ScreenIds.discoverRooms}.room.$roomId'));
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.roomPreview), findsOneWidget);
      expect(find.text('87 / 100 members'), findsOneWidget);

      await tester.tap(byId('${ScreenIds.roomPreview}.join'));
      await tester.pumpAndSettle();
      expect(writes(adapter), contains('POST /api/rooms/$roomId/join'));
      expect(byId(ScreenIds.room), findsOneWidget);
      expect(find.text('You joined the room'), findsOneWidget);
    });

    testWidgets('a full room cannot be joined', (tester) async {
      await pumpChat(
        tester,
        '/rooms/discover',
        answers({
          'GET /api/rooms/public': [
            _public(roomId, 'Kadıköy Film Society', 100),
          ],
        }),
      );

      await tester.tap(byId('${ScreenIds.discoverRooms}.room.$roomId'));
      await tester.pumpAndSettle();
      expect(find.text('This room is full'), findsOneWidget);
      final join = tester.widget<FilledButton>(
        find.descendant(
          of: byId('${ScreenIds.roomPreview}.join'),
          matching: find.byType(FilledButton),
        ),
      );
      expect(join.onPressed, isNull);
    });

    testWidgets('a room that filled up meanwhile says so', (tester) async {
      await pumpChat(
        tester,
        '/rooms/discover',
        answers({
          'GET /api/rooms/public': [_public(roomId, 'Moda', 99)],
          'POST /api/rooms/$roomId/join': apiError(
            409,
            'conflict',
            'room is full',
          ),
        }),
      );

      await tester.tap(byId('${ScreenIds.discoverRooms}.room.$roomId'));
      await tester.pumpAndSettle();
      await tester.tap(byId('${ScreenIds.roomPreview}.join'));
      await tester.pumpAndSettle();
      expect(find.text('This room is full (100 / 100).'), findsOneWidget);
    });

    testWidgets('scrolling to the end loads the next page', (tester) async {
      final adapter = await pumpChat(
        tester,
        '/rooms/discover',
        answers({
          'GET /api/rooms/public': [
            for (var i = 0; i < 20; i++)
              _public(
                '00000000-0000-4000-8000-0000000001${i.toString().padLeft(2, '0')}',
                'Room $i',
                90 - i,
              ),
          ],
          'GET /api/rooms/public?page=2': [
            _public(_otherRoom, 'The last room', 2),
          ],
        }),
      );

      await tester.scrollUntilVisible(
        find.text('The last room'),
        300,
        scrollable: find.byType(Scrollable).last,
      );
      expect(
        adapter.requests.where((r) => r.queryParameters['page'] == 2),
        hasLength(1),
      );
    });
  });

  group('M-CHAT-06 Join with code', () {
    testWidgets('the code is written in capitals with the dash', (
      tester,
    ) async {
      Map<String, Object?>? body;
      await pumpChat(
        tester,
        '/rooms/join',
        answers({
          'POST /api/invites/join': (RequestOptions request) {
            body = bodyOf(request);
            return json(200, {
              'created': false,
              'room': roomId,
              'kind': 'private',
              'role': 'member',
            });
          },
          ..._roomPage(),
        }),
      );

      const id = ScreenIds.joinWithCode;
      await tester.enterText(byId('$id.code'), 'k7q2m9xa');
      await tester.pump();
      expect(find.text('K7Q2-M9XA'), findsOneWidget);

      await tester.tap(byId('$id.join'));
      await tester.pumpAndSettle();
      expect(body, {'code': 'K7Q2M9XA'});
      expect(byId(ScreenIds.room), findsOneWidget);
    });

    testWidgets('a wrong, expired or revoked code gets one message', (
      tester,
    ) async {
      await pumpChat(
        tester,
        '/rooms/join',
        answers({
          'POST /api/invites/join': apiError(422, 'validation', 'invalid'),
        }),
      );

      const id = ScreenIds.joinWithCode;
      await tester.enterText(byId('$id.code'), 'K7Q2M9XB');
      await tester.pump();
      await tester.tap(byId('$id.join'));
      await tester.pumpAndSettle();
      expect(
        find.text('Invalid invite code. Check it with the person who sent it.'),
        findsOneWidget,
      );
    });

    testWidgets('Join waits for all 8 characters', (tester) async {
      await pumpChat(tester, '/rooms/join', answers({}));

      const id = ScreenIds.joinWithCode;
      await tester.enterText(byId('$id.code'), 'K7Q2M9X');
      await tester.pump();
      final join = tester.widget<FilledButton>(
        find.descendant(
          of: byId('$id.join'),
          matching: find.byType(FilledButton),
        ),
      );
      expect(join.onPressed, isNull);
    });

    testWidgets('Paste code takes the code from the clipboard', (tester) async {
      tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
        SystemChannels.platform,
        (call) async => switch (call.method) {
          'Clipboard.hasStrings' => {'value': true},
          'Clipboard.getData' => {
            'text': 'Join Moda Night Owls on Solaris with code K7Q2-M9XA.',
          },
          _ => null,
        },
      );
      addTearDown(
        () => tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
          SystemChannels.platform,
          null,
        ),
      );
      await pumpChat(tester, '/rooms/join', answers({}));

      const id = ScreenIds.joinWithCode;
      expect(find.text('Paste code'), findsOneWidget);
      await tester.tap(byId('$id.paste'));
      await tester.pump();
      expect(find.text('K7Q2-M9XA'), findsOneWidget);
    });
  });

  group('M-CHAT-04 Create room', () {
    testWidgets('a private room is created and opened', (tester) async {
      Map<String, Object?>? body;
      await pumpChat(
        tester,
        '/rooms/new',
        answers({
          'POST /api/rooms': (RequestOptions request) {
            body = bodyOf(request);
            return json(201, details(name: 'Moda Night Owls', role: 'owner'));
          },
          ..._roomPage(),
        }),
      );

      const id = ScreenIds.createRoom;
      await tester.enterText(byId('$id.name'), '  Moda Night Owls ');
      await tester.enterText(byId('$id.description'), 'Late screenings.');
      await tester.tap(byId('$id.create'));
      await tester.pumpAndSettle();

      expect(body, {
        'kind': 'private',
        'name': 'Moda Night Owls',
        'description': 'Late screenings.',
      });
      expect(byId(ScreenIds.room), findsOneWidget);
    });

    testWidgets('a name under 3 characters is stopped before the call', (
      tester,
    ) async {
      final adapter = await pumpChat(tester, '/rooms/new', answers({}));

      const id = ScreenIds.createRoom;
      await tester.enterText(byId('$id.name'), 'ab');
      await tester.tap(byId('$id.create'));
      await tester.pumpAndSettle();
      expect(find.text('A room name has 3 to 50 characters.'), findsOneWidget);
      expect(adapter.requests, isEmpty);
    });

    testWidgets('a public room needs the blue tick', (tester) async {
      await pumpChat(
        tester,
        '/rooms/new',
        answers({'POST /api/rooms': apiError(403, 'forbidden')}),
      );

      const id = ScreenIds.createRoom;
      await tester.enterText(byId('$id.name'), 'Moda Night Owls');
      await tester.tap(byId('$id.public'));
      await tester.tap(byId('$id.create'));
      await tester.pumpAndSettle();
      expect(
        find.text('Only verified accounts can create public rooms.'),
        findsOneWidget,
      );
    });

    testWidgets('a refused name says why', (tester) async {
      await pumpChat(
        tester,
        '/rooms/new',
        answers({
          'POST /api/rooms': apiError(
            422,
            'validation',
            'it contains offensive language.',
          ),
        }),
      );

      const id = ScreenIds.createRoom;
      await tester.enterText(byId('$id.name'), 'Some bad name');
      await tester.tap(byId('$id.create'));
      await tester.pumpAndSettle();
      expect(
        find.text("This name can't be used: it contains offensive language."),
        findsOneWidget,
      );
    });
  });
}
