import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/app/connection.dart';
import 'package:solaris/app/live_updates.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/live/live_connection.dart';
import 'package:solaris/features/chat/room_screen.dart';

import '../../support/accounts.dart';
import '../../support/app.dart';
import 'fixtures.dart';

/// The room after something changed without telling it, or while it was offline (UI audit,
/// MCB-004 to 011, 017 to 022, 024, 029, 030).
void main() {
  const club = '/api/rooms/r-club';

  LiveUpdates live(WidgetTester tester) =>
      tester.state(find.byType(RoomScreen, skipOffstage: false)) as LiveUpdates;

  Future<void> frame(
    WidgetTester tester,
    String type,
    Map<String, Object?> data,
  ) async {
    live(tester).onLiveFrame(LiveFrame(type, data));
    await tester.pumpAndSettle();
  }

  Map<String, Object?> replyOf(
    Map<String, Object?> quoted,
    String id,
    Map<String, Object?> author,
    String body, {
    int minute = 10,
  }) => {
    ...message(id, author, body, minute: minute),
    'reply_to': {
      'id': quoted['id'],
      'state': 'text',
      'author': quoted['author'],
      'preview': quoted['body'],
    },
  };

  /// A room whose timeline is what [timeline] holds now, oldest first, in pages of 50.
  Map<String, Object?> paged(List<Map<String, Object?>> Function() timeline) =>
      {
        ...roomAnswers(),
        'GET $club/messages': (RequestOptions request) {
          final before = request.queryParameters['before'];
          var all = timeline();
          if (before != null) {
            all = all.takeWhile((m) => m['id'] != before).toList();
          }
          final start = all.length > 50 ? all.length - 50 : 0;
          return json(200, all.sublist(start).reversed.toList());
        },
        'GET $club/members': (RequestOptions _) => json(200, members),
        'POST $club/read': (RequestOptions _) => noContent(),
      };

  String typed(WidgetTester tester) => tester
      .widget<TextField>(
        find.descendant(
          of: byId('M-CHAT-10.composer.field'),
          matching: find.byType(TextField),
        ),
      )
      .controller!
      .text;

  group('after a reconnect', () {
    testWidgets('deletions and spoiler marks that were missed show (MCB-004)', (
      tester,
    ) async {
      var now = [
        message('m-1', selin, 'A secret', minute: 1),
        message('m-2', deniz, 'He dies', minute: 2),
      ];
      await openChat(tester, Paths.room('r-club'), paged(() => now));
      expect(find.text('A secret'), findsOne);
      now = [
        message('m-1', selin, '', minute: 1, kind: 'deleted'),
        message('m-2', deniz, 'He dies', minute: 2, marked: true),
      ];
      live(tester).onLiveResync();
      await tester.pumpAndSettle();

      expect(find.text('A secret'), findsNothing);
      expect(find.text('He dies'), findsNothing);
      expect(byId('M-CHAT-10.message.m-2.show-spoiler'), findsOne);
    });

    testWidgets('more than one page of messages leaves no gap (MCB-005), and '
        'they are read (MCB-017)', (tester) async {
      Map<String, Object?> at(int i) =>
          message('m-${1000 + i}', selin, 'line $i', minute: i ~/ 3);
      var count = 10;
      final app = await openChat(
        tester,
        Paths.room('r-club'),
        paged(() => [for (var i = 0; i < count; i++) at(i)]),
      );
      final read = app.to('$club/read').length;
      count = 130;
      live(tester).onLiveResync();
      await tester.pumpAndSettle();

      expect(app.to('$club/read').length, greaterThan(read));
      final asked = [
        for (final request in app.to('$club/messages'))
          request.queryParameters['before'],
      ];
      expect(asked, containsAllInOrder([null, 'm-1080', 'm-1030']));
    });
  });

  group('quotes follow the message (MCB-009)', () {
    final first = message('m-1', selin, 'The butler did it', minute: 1);

    testWidgets('deleted: every quote and the bar over the composer', (
      tester,
    ) async {
      await openChat(
        tester,
        Paths.room('r-club'),
        roomAnswers(messages: [first, replyOf(first, 'm-2', deniz, 'What?')]),
      );
      await tester.longPress(byId('M-CHAT-10.message.m-1'));
      await tester.pumpAndSettle();
      await tapOn(tester, byId('M-CHAT-10.menu.reply'));
      expect(find.text('The butler did it'), findsExactly(3));
      await frame(tester, 'chat.message_deleted', {
        'room': 'r-club',
        'id': 'm-1',
      });

      expect(find.text('The butler did it'), findsNothing);
      expect(byId('M-CHAT-10.reply'), findsNothing);
      expect(
        find.descendant(
          of: byId('M-CHAT-10.message.m-2.quote'),
          matching: find.text('Message deleted'),
        ),
        findsOne,
      );
    });

    testWidgets('marked as a spoiler: the quote says Spoiler', (tester) async {
      await openChat(
        tester,
        Paths.room('r-club'),
        roomAnswers(messages: [first, replyOf(first, 'm-2', deniz, 'What?')]),
      );
      await frame(tester, 'chat.spoiler_mark', {
        'room': 'r-club',
        'id': 'm-1',
        'marked': true,
      });
      expect(find.text('The butler did it'), findsNothing);
      await frame(tester, 'chat.spoiler_mark', {
        'room': 'r-club',
        'id': 'm-1',
        'marked': false,
      });
      expect(find.text('The butler did it'), findsExactly(2));
    });
  });

  group('blocks', () {
    testWidgets('coming back from their cinema, their words are gone '
        '(MCB-008, M-CHAT-10.back-in-the-room-deniz-gone)', (tester) async {
      final theirs = message('m-1', selin, 'From selin', minute: 1);
      var now = [theirs, message('m-2', deniz, 'From deniz', minute: 2)];
      await openChat(tester, Paths.room('r-club'), paged(() => now));
      final context = tester.element(find.byType(RoomScreen));
      unawaited(GoRouter.of(context).push(Paths.settings));
      await tester.pumpAndSettle();
      now = [now.last];
      GoRouter.of(context).pop();
      await tester.pumpAndSettle();

      expect(byId(ScreenIds.room), findsOne);
      expect(find.text('From selin'), findsNothing);
      expect(find.text('From deniz'), findsOne);
    });

    testWidgets('a conversation gone by a block is Not found, not "removed" '
        '(MCB-007)', (tester) async {
      await openChat(tester, Paths.room('r-deniz'), {
        ...roomAnswers(
          room: withDeniz,
          messages: [message('m-1', deniz, 'Hi', room: 'r-deniz')],
        ),
        'POST /api/rooms/r-deniz/messages': apiError(404, 'not_found'),
      });
      await tester.enterText(byId('M-CHAT-09.composer.field'), 'hello?');
      await tapOn(tester, byId('M-CHAT-09.composer.send'));

      expect(find.textContaining('removed'), findsNothing);
      expect(find.text('Hi'), findsNothing);
      expect(byId(ScreenIds.notFound), findsOne);
    });

    testWidgets('a blocked member’s collapsed message stays collapsed in its '
        'menu and after a mark (MCB-029, SR-16)', (tester) async {
      await openChat(tester, Paths.room('r-club'), {
        ...roomAnswers(
          messages: [message('m-b', deniz, 'Buy this', fromBlocked: true)],
        ),
        'PUT $club/messages/m-b/spoiler-mark': noContent(),
      });
      await tester.longPress(byId('M-CHAT-10.message.m-b'));
      await tester.pumpAndSettle();
      expect(find.text('Buy this'), findsNothing);
      await tapOn(tester, byId('M-CHAT-10.menu.mark-spoiler'));

      expect(byId('M-CHAT-10.message.m-b.blocked'), findsOne);
    });
  });

  group('my words', () {
    testWidgets('a refused message stays when I am already typing the next '
        '(MCB-006)', (tester) async {
      final answer = Completer<ResponseBody>();
      await openChat(tester, Paths.room('r-club'), {
        ...roomAnswers(),
        'POST $club/messages': (RequestOptions _) => answer.future,
      });
      final field = byId('M-CHAT-10.composer.field');
      await tester.enterText(field, 'Watch http://free.example');
      await tapOn(tester, byId('M-CHAT-10.composer.send'));
      await tester.enterText(field, 'Next message');
      answer.complete(apiError(422, 'validation', 'Links must use https.'));
      await tester.pumpAndSettle();

      expect(typed(tester), 'Next message');
      expect(find.text('Watch http://free.example'), findsOne);
    });

    testWidgets('Retry after a timeout does not send a stored message twice '
        '(MCB-018)', (tester) async {
      final timeline = [message('m-1', selin, 'Hi', minute: 1)];
      var posts = 0;
      await openChat(tester, Paths.room('r-club'), {
        ...paged(() => timeline),
        'POST $club/messages': (RequestOptions request) {
          posts++;
          timeline.add(message('m-2', ece, 'Popcorn is on me', minute: 2));
          throw DioException.receiveTimeout(
            timeout: const Duration(seconds: 20),
            requestOptions: request,
          );
        },
      });
      await tester.enterText(
        byId('M-CHAT-10.composer.field'),
        'Popcorn is on me',
      );
      await tapOn(tester, byId('M-CHAT-10.composer.send'));
      await tapOn(tester, find.text('Retry'));

      expect(posts, 1);
      expect(find.text('Popcorn is on me'), findsOne);
      expect(byId('M-CHAT-10.message.m-2'), findsOne);
    });

    testWidgets('a message written offline waits and goes when I am back '
        '(MCB-019, M-CHAT-10.offline)', (tester) async {
      final connection = ConnectionMonitor();
      addTearDown(connection.dispose);
      var down = true;
      final answers = {
        ...paged(() => const []),
        'POST $club/messages': (RequestOptions request) {
          if (down) offline(request);
          return json(201, message('m-9', ece, 'See you all at nine'));
        },
      };
      final app = await TestApp.pump(
        tester,
        stored: storedTokens,
        connection: connection,
        handler: (request) {
          if (request.path == '/api/auth/me') return json(200, meJson());
          return switch (answers['${request.method} ${request.path}']) {
            final ResponseBody Function(RequestOptions) answer => answer(
              request,
            ),
            null => apiError(404, 'not_found'),
            final body => json(200, body),
          };
        },
      );
      await app.go(tester, Paths.room('r-club'));
      await tester.enterText(
        byId('M-CHAT-10.composer.field'),
        'See you all at nine',
      );
      await tapOn(tester, byId('M-CHAT-10.composer.send'));
      expect(find.text('Not sent'), findsNothing);
      expect(find.text('Sending…'), findsOne);

      down = false;
      connection.reportOnline();
      await tester.pumpAndSettle();
      expect(byId('M-CHAT-10.message.m-9'), findsOne);
      expect(find.text('Sending…'), findsNothing);
      await tester.pump(const Duration(seconds: 4));
    });

    testWidgets('sending goes to the newest message; Jump to latest counts '
        'what came (MCB-010)', (tester) async {
      Map<String, Object?> at(int i) =>
          message('m-$i', i.isEven ? selin : deniz, 'line $i', minute: i);
      await openChat(tester, Paths.room('r-club'), {
        ...roomAnswers(messages: [for (var i = 0; i < 40; i++) at(i)]),
        'POST $club/messages': json(
          201,
          message('m-me', ece, 'Mine', minute: 50),
        ),
      });
      expect(byId('M-CHAT-10.jump-to-latest'), findsNothing);
      await tester.drag(find.text('line 39'), const Offset(0, 900));
      await tester.pumpAndSettle();
      expect(find.text('line 39'), findsNothing);
      final shown = find.textContaining('line ').evaluate().first.widget;
      final reading = find.text((shown as Text).data!);
      final place = tester.getTopLeft(reading);

      await frame(tester, 'chat.message', at(41));
      await frame(tester, 'chat.message', at(42));
      expect(
        tester.getTopLeft(reading),
        place,
        reason: 'the reader keeps their place',
      );
      expect(find.text('2 new'), findsOne);

      await tester.tap(byId('M-CHAT-10.jump-to-latest'));
      await tester.pumpAndSettle();
      expect(find.text('line 42'), findsOne);
      expect(byId('M-CHAT-10.jump-to-latest'), findsNothing);

      await tester.drag(find.text('line 42'), const Offset(0, 900));
      await tester.pumpAndSettle();
      await tester.enterText(byId('M-CHAT-10.composer.field'), 'Mine');
      await tapOn(tester, byId('M-CHAT-10.composer.send'));
      expect(byId('M-CHAT-10.message.m-me'), findsOne);
      expect(byId('M-CHAT-10.jump-to-latest'), findsNothing);
    });
  });

  testWidgets('a new message leaves a card as it is (MCB-011)', (tester) async {
    final card = message(
      'm-card',
      selin,
      '',
      minute: 1,
      kind: 'card',
      card: {'type': 'movie_night', 'id': 'n-1'},
    );
    final app = await openChat(
      tester,
      Paths.room('r-club'),
      roomAnswers(messages: [card]),
    );
    final asked = app.to('/api/movie-nights/n-1').length;
    expect(asked, 1);
    await frame(
      tester,
      'chat.message',
      message('m-2', deniz, 'Nice', minute: 2),
    );
    expect(app.to('/api/movie-nights/n-1'), hasLength(asked));
  });

  testWidgets('a card offers no Delete, which is always refused (MCB-030)', (
    tester,
  ) async {
    await openChat(
      tester,
      Paths.room('r-club'),
      roomAnswers(
        messages: [
          message(
            'm-card',
            selin,
            '',
            kind: 'card',
            card: {'type': 'movie_night', 'id': 'n-1'},
          ),
        ],
      ),
    );
    await tester.longPress(byId('M-CHAT-10.message.m-card'));
    await tester.pumpAndSettle();
    expect(byId('M-CHAT-10.menu.report'), findsOne);
    expect(byId('M-CHAT-10.menu.delete'), findsNothing);
  });

  group('the room itself', () {
    testWidgets('a member who leaves changes the count (MCB-020)', (
      tester,
    ) async {
      var count = 3;
      await openChat(tester, Paths.room('r-club'), {
        ...roomAnswers(),
        'GET $club': (RequestOptions _) =>
            json(200, details(myRoom(members: count))),
        'GET $club/members': (RequestOptions _) => json(200, members),
      });
      expect(find.text('Private · 3 / 100'), findsOne);
      count = 2;
      await frame(tester, 'chat.member_left', {
        'room': 'r-club',
        'user': 'u-selin',
      });
      await tester.pump(const Duration(milliseconds: 200));
      await tester.pumpAndSettle();
      expect(find.text('Private · 2 / 100'), findsOne);
    });

    testWidgets(
      'a new name and role show after coming back (MCB-021, MCB-022)',
      (tester) async {
        var room = details(myRoom(role: 'member'));
        final answers = paged(() => [message('m-1', selin, 'Hi')]);
        await openChat(tester, Paths.room('r-club'), {
          ...answers,
          'GET $club': (RequestOptions _) => json(200, room),
        });
        final context = tester.element(find.byType(RoomScreen));
        unawaited(GoRouter.of(context).push(Paths.settings));
        await tester.pumpAndSettle();
        room = details(myRoom(role: 'moderator', name: 'Slower Cinema Club'));
        GoRouter.of(context).pop();
        await tester.pumpAndSettle();

        expect(find.text('Slower Cinema Club'), findsOne);
        await tester.longPress(byId('M-CHAT-10.message.m-1'));
        await tester.pumpAndSettle();
        expect(byId('M-CHAT-10.menu.delete'), findsOne);
      },
    );

    testWidgets('leaving elsewhere is not called removed; a removal is '
        '(MCB-024)', (tester) async {
      await openChat(tester, Paths.room('r-club'), roomAnswers());
      await frame(tester, 'chat.member_left', {'room': 'r-club', 'user': meId});
      expect(find.text("You're no longer a member of this room."), findsOne);
      expect(find.textContaining('removed'), findsNothing);

      await frame(tester, 'notification.created', {
        'unread': 1,
        'notification': {
          'id': 'n-1',
          'kind': 'removed_from_room',
          'count': 1,
          'parts': <Object?>[],
          'read': false,
          'target_id': 'r-club',
          'target_kind': 'room',
          'text': 'You were removed from Slow Cinema Club',
          'time': '2026-11-14T20:00:00Z',
        },
      });
      expect(find.textContaining('You were removed'), findsOne);
    });
  });
}
