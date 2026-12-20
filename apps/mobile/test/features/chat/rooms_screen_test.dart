import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';

import '../../support/app.dart';
import 'fixtures.dart';

void main() {
  group('M-CHAT-01 rooms tab', () {
    testWidgets(
      'lists my rooms with unread counters; Messages lists conversations',
      (tester) async {
        await openChat(tester, Paths.rooms, roomAnswers());

        expect(byId(ScreenIds.rooms), findsOneWidget);
        expect(byId('M-CHAT-01.room.r-club'), findsOneWidget);
        expect(find.text('Slow Cinema Club'), findsOneWidget);
        expect(byId('M-CHAT-01.room.r-club.unread'), findsOneWidget);
        expect(byId('M-CHAT-01.room.r-kadikoy'), findsOneWidget);
        expect(byId('M-CHAT-01.room.r-deniz'), findsNothing);

        await tester.tap(byId('M-CHAT-01.tab.messages'));
        await tester.pumpAndSettle();
        expect(byId('M-CHAT-01.room.r-deniz'), findsOneWidget);
        expect(find.text('deniz'), findsOneWidget);
      },
    );

    testWidgets(
      'signed out, a room link goes to Welcome and nothing is asked',
      (tester) async {
        final app = await TestApp.pump(
          tester,
          handler: (request) => apiError(401, 'unauthorized'),
        );
        await app.go(tester, Paths.room('r-club'));

        expect(byId(ScreenIds.room), findsNothing);
        expect(byId(ScreenIds.welcome), findsOneWidget);
        expect(app.to('/api/rooms/r-club'), isEmpty);
      },
    );

    testWidgets('a room opens the room screen', (tester) async {
      await openChat(tester, Paths.rooms, roomAnswers());

      await tapOn(tester, byId('M-CHAT-01.room.r-club'));
      expect(byId(ScreenIds.room), findsOneWidget);
    });

    testWidgets('Create, Join code and Discover open their screens', (
      tester,
    ) async {
      await openChat(tester, Paths.rooms, {
        ...roomAnswers(),
        'GET /api/rooms/public': <Object?>[],
      });

      await tapOn(tester, byId('M-CHAT-01.create'));
      expect(byId(ScreenIds.createRoom), findsOneWidget);
      await tester.pageBack();
      await tester.pumpAndSettle();
      await tapOn(tester, byId('M-CHAT-01.join-code'));
      expect(byId(ScreenIds.joinWithCode), findsOneWidget);
      await tester.tap(byId('M-CHAT-06.close'));
      await tester.pumpAndSettle();
      await tapOn(tester, byId('M-CHAT-01.discover'));
      expect(byId(ScreenIds.discoverRooms), findsOneWidget);
    });

    // Joining replaces the Join code screen with the room (pushReplacement), so the push that
    // opened Join code never completes: the list must reload when it is shown again (found in
    // the Android acceptance run: the joined room was missing after Back).
    testWidgets('a room joined with a code is listed after Back', (
      tester,
    ) async {
      var joined = false;
      await openChat(tester, Paths.rooms, {
        ...roomAnswers(),
        'GET /api/rooms/mine': (RequestOptions _) =>
            json(200, joined ? [club] : <Object?>[]),
        'POST /api/invites/join': (RequestOptions _) {
          joined = true;
          return json(200, {
            'room': 'r-club',
            'kind': 'private',
            'role': 'member',
          });
        },
      });
      expect(findText('No rooms yet'), findsOneWidget);

      await tapOn(tester, byId('M-CHAT-01.join-code'));
      await tester.enterText(byId('M-CHAT-06.code'), 'K7QM2X9P');
      await tapOn(tester, byId('M-CHAT-06.join'));
      expect(byId(ScreenIds.room), findsOneWidget);
      await tester.pageBack();
      await tester.pumpAndSettle();

      expect(byId(ScreenIds.rooms), findsOneWidget);
      expect(byId('M-CHAT-01.room.r-club'), findsOneWidget);
    });

    testWidgets('no rooms yet: the empty state offers Discover rooms', (
      tester,
    ) async {
      await openChat(tester, Paths.rooms, roomAnswers(rooms: []));

      expect(findText('No rooms yet'), findsOneWidget);
      expect(byId('M-CHAT-01.empty.action'), findsOneWidget);
    });

    testWidgets('only conversations: opens on Messages (UI-148)', (
      tester,
    ) async {
      await openChat(tester, Paths.rooms, roomAnswers(rooms: [withDeniz]));

      expect(byId('M-CHAT-01.room.r-deniz'), findsOneWidget);
      expect(findText('No rooms yet'), findsNothing);
    });

    testWidgets(
      'unread only in conversations: opens on Messages; the user may switch (UI-148)',
      (tester) async {
        final quiet = myRoom(unread: 0);
        await openChat(
          tester,
          Paths.rooms,
          roomAnswers(rooms: [quiet, withDeniz]),
        );
        expect(byId('M-CHAT-01.room.r-deniz'), findsOneWidget);

        await tester.tap(byId('M-CHAT-01.tab.rooms'));
        await tester.pumpAndSettle();
        expect(byId('M-CHAT-01.room.r-club'), findsOneWidget);
      },
    );

    testWidgets('rooms with unread messages: opens on Rooms (UI-148)', (
      tester,
    ) async {
      await openChat(tester, Paths.rooms, roomAnswers());
      expect(byId('M-CHAT-01.room.r-club'), findsOneWidget);
      expect(byId('M-CHAT-01.room.r-deniz'), findsNothing);
    });

    testWidgets('no conversations: find film twins', (tester) async {
      await openChat(tester, Paths.rooms, roomAnswers(rooms: [club]));

      await tester.tap(byId('M-CHAT-01.tab.messages'));
      await tester.pumpAndSettle();
      expect(findText('No conversations yet'), findsOneWidget);
    });

    testWidgets('a long room name without spaces stays on one line', (
      tester,
    ) async {
      final long = myRoom(
        name: 'Averyveryverylongroomnamewithoutanyspacesatall',
      );
      await openChat(tester, Paths.rooms, roomAnswers(rooms: [long]));

      expect(tester.takeException(), isNull);
      final text = tester.widget<Text>(find.text(long['name']! as String));
      expect(text.overflow, TextOverflow.ellipsis);
    });
  });

  group('M-CHAT-02 discover and M-CHAT-03 preview', () {
    final lounge = publicRoom('r-lounge', 'The foyer');
    final full = publicRoom(
      'r-full',
      'Kadıköy Thursday Screenings',
      members: 100,
    );

    testWidgets('lists public rooms; a full one says so', (tester) async {
      await openChat(tester, Paths.discoverRooms, {
        ...roomAnswers(),
        'GET /api/rooms/public': [lounge, full],
      });

      expect(byId('M-CHAT-02.room.r-lounge'), findsOneWidget);
      expect(find.text('64 / 100'), findsOneWidget);
      expect(find.text('FULL'), findsOneWidget);
    });

    testWidgets('asks for page 0 first and the next page after it (RR-002)', (
      tester,
    ) async {
      final first = [
        for (var i = 0; i < 20; i++) publicRoom('r-$i', 'Room $i'),
      ];
      final app = await openChat(tester, Paths.discoverRooms, {
        ...roomAnswers(),
        'GET /api/rooms/public': (RequestOptions request) => json(
          200,
          request.queryParameters['page'].toString() == '0' ? first : [lounge],
        ),
      });

      expect(
        app.to('/api/rooms/public').first.queryParameters['page'].toString(),
        '0',
      );
      expect(byId('M-CHAT-02.room.r-0'), findsOneWidget);
      await tester.scrollUntilVisible(
        byId('M-CHAT-02.more'),
        200,
        scrollable: find.byType(Scrollable).first,
      );
      await tapOn(tester, byId('M-CHAT-02.more'));
      expect(
        app.to('/api/rooms/public').last.queryParameters['page'].toString(),
        '1',
      );
    });

    testWidgets('searching asks the server', (tester) async {
      final app = await openChat(tester, Paths.discoverRooms, {
        ...roomAnswers(),
        'GET /api/rooms/public': [lounge, full],
      });

      await tester.enterText(byId('M-CHAT-02.search'), 'foyer');
      await tester.testTextInput.receiveAction(TextInputAction.search);
      await tester.pumpAndSettle();
      expect(
        app.to('/api/rooms/public').last.queryParameters['search'],
        'foyer',
      );
    });

    testWidgets('no results offers Create a room', (tester) async {
      await openChat(tester, Paths.discoverRooms, {
        ...roomAnswers(),
        'GET /api/rooms/public': <Object?>[],
      });

      expect(findText('No rooms found'), findsOneWidget);
      expect(byId('M-CHAT-02.empty.action'), findsOneWidget);
    });

    testWidgets('the preview joins the room and opens it with a toast', (
      tester,
    ) async {
      final app = await openChat(tester, Paths.discoverRooms, {
        ...roomAnswers(
          room: myRoom(
            id: 'r-lounge',
            kind: 'public',
            name: 'The foyer',
            role: 'member',
          ),
        ),
        'GET /api/rooms/public': [lounge],
        'POST /api/rooms/r-lounge/join': {
          'room': 'r-lounge',
          'kind': 'public',
          'role': 'member',
        },
      });

      await tapOn(tester, byId('M-CHAT-02.room.r-lounge'));
      expect(byId(ScreenIds.roomPreview), findsOneWidget);
      expect(find.text('Only members can read the messages.'), findsOneWidget);
      await tapOn(tester, byId('M-CHAT-03.join'));

      expect(app.to('/api/rooms/r-lounge/join'), hasLength(1));
      expect(byId(ScreenIds.room), findsOneWidget);
      expect(find.text('You joined the room'), findsOneWidget);
    });

    testWidgets('a full room cannot be joined', (tester) async {
      await openChat(tester, Paths.discoverRooms, {
        ...roomAnswers(),
        'GET /api/rooms/public': [full],
      });

      await tapOn(tester, byId('M-CHAT-02.room.r-full'));
      expect(find.text('This room is full (100 / 100).'), findsOneWidget);
      expect(byId('M-CHAT-03.join'), findsNothing);
    });
  });

  group('M-CHAT-04 create a room', () {
    testWidgets('leaving with a typed name asks first (UI-184)', (
      tester,
    ) async {
      await openChat(tester, Paths.rooms, {
        'GET /api/verification/me': {'application': null},
      });
      // Pushed over Rooms, as the New room button does.
      final context = tester.element(find.byType(Scaffold).first);
      unawaited(GoRouter.of(context).push(Paths.createRoom));
      await tester.pumpAndSettle();
      await tester.enterText(byId('M-CHAT-04.name'), 'Sunday Noir');
      await tester.pump();
      await tester.binding.handlePopRoute();
      await tester.pumpAndSettle();
      expect(byId('M-CHAT-04.discard'), findsOneWidget);
    });

    testWidgets('a private room is created and opens', (tester) async {
      final created = details(
        myRoom(id: 'r-new', name: 'Sunday Noir', members: 1),
      );
      final app = await openChat(tester, Paths.createRoom, {
        ...roomAnswers(
          room: myRoom(id: 'r-new', name: 'Sunday Noir', members: 1),
        ),
        'GET /api/verification/me': {'application': null},
        'POST /api/rooms': json(201, created),
      });

      await tester.enterText(byId('M-CHAT-04.name'), 'Sunday Noir');
      await tester.enterText(
        byId('M-CHAT-04.description'),
        'Shadows and rain.',
      );
      await tapOn(tester, byId('M-CHAT-04.private'));
      await tapOn(tester, byId('M-CHAT-04.create'));

      expect(TestApp.body(app.to('/api/rooms').single), {
        'kind': 'private',
        'name': 'Sunday Noir',
        'description': 'Shadows and rain.',
      });
      expect(byId(ScreenIds.room), findsOneWidget);
    });

    testWidgets(
      'an unverified account is told public rooms need verification',
      (tester) async {
        final app = await openChat(tester, Paths.createRoom, {
          ...roomAnswers(),
          'GET /api/verification/me': {'application': null},
        });

        expect(
          find.textContaining(
            'Only verified accounts can create public rooms.',
          ),
          findsWidgets,
        );
        await tester.enterText(byId('M-CHAT-04.name'), 'Open Noir');
        await tapOn(tester, byId('M-CHAT-04.public'));
        expect(byId('M-CHAT-04.error'), findsOneWidget);
        expect(byId('M-CHAT-04.get-verified'), findsOneWidget);
        expect(app.to('/api/rooms'), isEmpty);
      },
    );

    testWidgets('a refused name says why under the field', (tester) async {
      await openChat(tester, Paths.createRoom, {
        ...roomAnswers(),
        'GET /api/verification/me': {'application': null},
        'POST /api/rooms': apiError(
          422,
          'validation',
          'This text contains a word that is not allowed.',
        ),
      });

      await tester.enterText(byId('M-CHAT-04.name'), 'Bad words');
      await tapOn(tester, byId('M-CHAT-04.create'));
      expect(
        find.text(
          "This name can't be used: it contains a word that is not allowed.",
        ),
        findsOneWidget,
      );
    });
  });

  group('M-CHAT-06 join with a code', () {
    testWidgets('a valid code opens the room', (tester) async {
      final app = await openChat(tester, Paths.joinWithCode, {
        ...roomAnswers(),
        'POST /api/invites/join': {
          'room': 'r-club',
          'kind': 'private',
          'role': 'member',
        },
      });

      await tester.enterText(byId('M-CHAT-06.code'), 'k7qm-2x9p');
      await tapOn(tester, byId('M-CHAT-06.join'));

      expect(TestApp.body(app.to('/api/invites/join').single), {
        'code': 'K7QM2X9P',
      });
      expect(byId(ScreenIds.room), findsOneWidget);
    });

    testWidgets('an invalid code says so', (tester) async {
      await openChat(tester, Paths.joinWithCode, {
        ...roomAnswers(),
        'POST /api/invites/join': apiError(
          422,
          'validation',
          'Invalid invite code.',
        ),
      });

      await tester.enterText(byId('M-CHAT-06.code'), 'AAAABBBB');
      await tapOn(tester, byId('M-CHAT-06.join'));
      expect(
        find.text('Invalid invite code. Check it with the person who sent it.'),
        findsOneWidget,
      );
    });

    testWidgets('a full room says so', (tester) async {
      await openChat(tester, Paths.joinWithCode, {
        ...roomAnswers(),
        'POST /api/invites/join': apiError(409, 'conflict', 'room is full'),
      });

      await tester.enterText(byId('M-CHAT-06.code'), 'AAAABBBB');
      await tapOn(tester, byId('M-CHAT-06.join'));
      expect(find.text('This room is full (100 / 100).'), findsOneWidget);
    });
  });
}
