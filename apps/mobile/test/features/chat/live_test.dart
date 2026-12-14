import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/live/live_connection.dart';

import '../../core/api/fake_http.dart';
import 'chat_kit.dart';

const _room = '/api/rooms/$roomId';
final mert = user('00000000-0000-4000-8000-000000000004', 'mert');
const _id = ScreenIds.room;

Map<String, Object?> _base({
  Object? history,
  Map<String, Object?> more = const {},
}) => {
  'GET $_room': details(),
  'GET /api/auth/me': meAnswer(),
  'GET $_room/messages':
      history ?? [message('m1', deniz, 'Voting is open until 20:45.')],
  'POST $_room/read': noContent,
  ...more,
};

/// A widget test with a live connection: at the end the screens close and the connection's
/// 1 s linger runs out, so no timer is left behind.
void _testLive(String description, Future<void> Function(WidgetTester) body) =>
    testWidgets(description, (tester) async {
      await body(tester);
      await tester.pumpWidget(const SizedBox());
      await tester.pump(LiveConnection.linger);
    });

int _count(FakeAdapter adapter, String key) =>
    adapter.requests.where((r) => '${r.method} ${r.path}' == key).length;

void main() {
  group('M-CHAT-10 live', () {
    _testLive('a spoiler mark hides a message, and its removal shows it', (
      tester,
    ) async {
      final live = LiveRig();
      await pumpChat(tester, '/rooms/$roomId', answers(_base()), live: live);
      expect(find.text('Voting is open until 20:45.'), findsOneWidget);

      live.send('chat.spoiler_mark', {
        'room': roomId,
        'id': 'm1',
        'marked': true,
      });
      await tester.pump();
      await tester.pump();
      expect(find.text('Voting is open until 20:45.'), findsNothing);
      expect(find.text('Marked as spoiler · Tap to show'), findsOneWidget);

      live.send('chat.spoiler_mark', {
        'room': roomId,
        'id': 'm1',
        'marked': false,
      });
      await tester.pump();
      await tester.pump();
      expect(find.text('Voting is open until 20:45.'), findsOneWidget);
    });

    _testLive("another member's message appears and the room stays read", (
      tester,
    ) async {
      final live = LiveRig();
      final adapter = await pumpChat(
        tester,
        '/rooms/$roomId',
        answers(_base()),
        live: live,
      );
      expect(_count(adapter, 'POST $_room/read'), 1);

      live.send(
        'chat.message',
        message('m2', selin, 'On my way', at: '2026-12-03T17:40:00Z'),
      );
      await tester.pump();
      await tester.pump();
      expect(find.text('On my way'), findsOneWidget);
      expect(find.text('selin'), findsOneWidget);

      // Read again at most every half second.
      live.send(
        'chat.message',
        message('m3', selin, 'Popcorn?', at: '2026-12-03T17:41:00Z'),
      );
      await tester.pump(const Duration(milliseconds: 600));
      expect(_count(adapter, 'POST $_room/read'), 2);
    });

    _testLive('a frame for another room changes nothing', (tester) async {
      final live = LiveRig();
      await pumpChat(tester, '/rooms/$roomId', answers(_base()), live: live);

      live.send('chat.message', {
        ...message('x1', selin, 'Elsewhere'),
        'room': '00000000-0000-4000-8000-0000000000bb',
      });
      await tester.pump();
      await tester.pump();

      expect(find.text('Elsewhere'), findsNothing);
    });

    _testLive('my message shows once when its frame beats the answer', (
      tester,
    ) async {
      final live = LiveRig();
      final answer = Completer<void>();
      final sent = message(
        'm9',
        me,
        'See you all at nine',
        at: '2026-12-03T17:50:00Z',
      );
      await pumpChat(
        tester,
        '/rooms/$roomId',
        answers(
          _base(
            more: {
              'POST $_room/messages': (RequestOptions _) async {
                await answer.future;
                return json(201, sent);
              },
            },
          ),
        ),
        live: live,
      );

      await tester.enterText(byId('$_id.composer'), 'See you all at nine');
      await tester.pump();
      await tester.tap(byId('$_id.send'));
      await tester.pump();
      expect(find.text('Sending…'), findsOneWidget);

      live.send('chat.message', sent);
      await tester.pump();
      await tester.pump();
      expect(find.text('See you all at nine'), findsOneWidget);
      expect(find.text('Sending…'), findsNothing);

      answer.complete();
      await tester.pumpAndSettle();
      expect(find.text('See you all at nine'), findsOneWidget);
    });

    _testLive('deleted says "Message deleted"; removed disappears', (
      tester,
    ) async {
      final live = LiveRig();
      await pumpChat(
        tester,
        '/rooms/$roomId',
        answers(
          _base(
            history: [
              message(
                'm2',
                selin,
                'Spoilers ahead',
                at: '2026-12-03T17:40:00Z',
              ),
              message('m1', deniz, 'Voting is open until 20:45.'),
            ],
          ),
        ),
        live: live,
      );

      live.send('chat.message_deleted', {'room': roomId, 'id': 'm1'});
      await tester.pump();
      await tester.pump();
      expect(find.text('Voting is open until 20:45.'), findsNothing);
      expect(find.text('Message deleted'), findsOneWidget);

      live.send('chat.message_removed', {'room': roomId, 'id': 'm2'});
      await tester.pump();
      await tester.pump();
      expect(find.text('Spoilers ahead'), findsNothing);
      expect(find.text('Message deleted'), findsOneWidget);
    });

    _testLive('leaving on another device ends the composer', (tester) async {
      final live = LiveRig();
      await pumpChat(tester, '/rooms/$roomId', answers(_base()), live: live);

      expect(byId('$_id.new'), findsOneWidget);
      live.send('chat.member_left', {'room': roomId, 'user': meId});
      await tester.pump();
      await tester.pump();

      expect(byId('$_id.left'), findsOneWidget);
      // Nothing can be planned here any more (#209 review).
      expect(byId('$_id.new'), findsNothing);
      expect(
        find.text("You're no longer a member of this room."),
        findsOneWidget,
      );
      expect(byId('$_id.composer'), findsNothing);
    });

    _testLive("someone else leaving updates the header's member count", (
      tester,
    ) async {
      final live = LiveRig();
      var members = 12;
      await pumpChat(
        tester,
        '/rooms/$roomId',
        answers(
          _base(
            more: {
              'GET $_room': (RequestOptions _) =>
                  json(200, details(members: members)),
            },
          ),
        ),
        live: live,
      );
      expect(find.text('Private · 12/100'), findsOneWidget);

      members = 11;
      live.send('chat.member_left', {'room': roomId, 'user': selin['id']});
      await tester.pumpAndSettle();

      expect(find.text('Private · 11/100'), findsOneWidget);
      expect(byId('$_id.composer'), findsOneWidget);
    });

    _testLive('a closed room says so', (tester) async {
      final live = LiveRig();
      await pumpChat(tester, '/rooms/$roomId', answers(_base()), live: live);

      live.send('chat.room_closed', {'room': roomId});
      await tester.pump();
      await tester.pump();

      expect(byId('$_id.closed'), findsOneWidget);
      expect(find.text('This room was closed.'), findsOneWidget);
      expect(byId('$_id.new'), findsNothing);
    });

    _testLive(
      'Reconnecting…, then "Back online, 2 new messages" with what was missed',
      (tester) async {
        final live = LiveRig();
        var history = [message('m1', deniz, 'Voting is open until 20:45.')];
        await pumpChat(
          tester,
          '/rooms/$roomId',
          answers(_base(history: (RequestOptions _) => json(200, history))),
          live: live,
        );
        expect(byId('$_id.connection'), findsNothing);

        // The API restarts: no close frame.
        live.socket.end();
        await tester.pump();
        await tester.pump();
        expect(find.text('Reconnecting…'), findsOneWidget);

        history = [
          message(
            'm3',
            selin,
            'Fallen Leaves wins',
            at: '2026-12-03T17:46:00Z',
          ),
          message('m2', mert, 'Popcorn is here', at: '2026-12-03T17:45:00Z'),
          ...history,
        ];
        await tester.pump(const Duration(seconds: 5));
        await tester.pump();

        expect(find.text('Back online, 2 new messages'), findsOneWidget);
        expect(find.text('Fallen Leaves wins'), findsOneWidget);
        expect(find.text('Popcorn is here'), findsOneWidget);
        expect(find.text('Voting is open until 20:45.'), findsOneWidget);

        await tester.pump(const Duration(seconds: 3));
        expect(byId('$_id.connection'), findsNothing);
      },
    );

    _testLive('a deletion during the catch-up is not undone by its answer', (
      tester,
    ) async {
      final live = LiveRig();
      final slow = Completer<void>();
      var reads = 0;
      await pumpChat(
        tester,
        '/rooms/$roomId',
        answers(
          _base(
            history: (RequestOptions _) async {
              if (++reads == 2) await slow.future;
              return json(200, [
                message('m1', deniz, 'Voting is open until 20:45.'),
              ]);
            },
          ),
        ),
        live: live,
      );

      live.socket.end(1013);
      await tester.pump(const Duration(seconds: 5));
      // The catch-up request is out; the deletion comes first.
      live.send('chat.message_deleted', {'room': roomId, 'id': 'm1'});
      await tester.pump();
      await tester.pump();
      slow.complete();
      await tester.pump();
      await tester.pump();

      expect(find.text('Voting is open until 20:45.'), findsNothing);
      expect(find.text('Message deleted'), findsOneWidget);
    });

    _testLive('frames during the first load wait for it', (tester) async {
      final live = LiveRig();
      final slow = Completer<void>();
      await pumpChat(
        tester,
        '/rooms/$roomId',
        answers(
          _base(
            history: (RequestOptions _) async {
              await slow.future;
              return json(200, [
                message('m1', deniz, 'Voting is open until 20:45.'),
              ]);
            },
          ),
        ),
        live: live,
        settle: false,
      );

      live.send(
        'chat.message',
        message('m2', selin, 'Early bird', at: '2026-12-03T17:40:00Z'),
      );
      await tester.pump();
      await tester.pump();
      slow.complete();
      await tester.pumpAndSettle();

      expect(find.text('Early bird'), findsOneWidget);
      expect(find.text('Voting is open until 20:45.'), findsOneWidget);
    });

    _testLive('scrolled up: "1 new" jumps to the latest', (tester) async {
      final live = LiveRig();
      await pumpChat(
        tester,
        '/rooms/$roomId',
        answers(
          _base(
            history: [
              for (var n = 40; n > 0; n--)
                message(
                  'm$n',
                  deniz,
                  'Line $n',
                  at: '2026-12-03T17:${n.toString().padLeft(2, '0')}:00Z',
                ),
            ],
          ),
        ),
        live: live,
      );

      await tester.drag(find.text('Line 38'), const Offset(0, 600));
      await tester.pumpAndSettle();
      live.send(
        'chat.message',
        message('m99', selin, 'Fresh one', at: '2026-12-03T18:00:00Z'),
      );
      await tester.pump();
      await tester.pump();
      expect(find.text('1 new'), findsOneWidget);

      await tester.tap(byId('$_id.jump'));
      await tester.pumpAndSettle();
      expect(byId('$_id.jump'), findsNothing);
      expect(find.text('Fresh one'), findsOneWidget);
    });
  });

  _testLive('M-CHAT-01: a chat frame reloads the list, once per half second', (
    tester,
  ) async {
    final live = LiveRig();
    var unread = 0;
    final adapter = await pumpChat(
      tester,
      '/rooms',
      answers({
        'GET /api/rooms/mine': (RequestOptions _) =>
            json(200, [myRoom(roomId, 'Slow Cinema Club', unread: unread)]),
      }),
      live: live,
    );
    final first = _count(adapter, 'GET /api/rooms/mine');

    unread = 3;
    for (var n = 0; n < 5; n++) {
      live.send('chat.message', message('m$n', selin, 'Hi $n'));
    }
    await tester.pump(const Duration(milliseconds: 600));
    await tester.pump();

    expect(_count(adapter, 'GET /api/rooms/mine'), first + 1);
    expect(find.text('3'), findsWidgets);
  });
}
