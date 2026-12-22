import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/app/live_updates.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/live/live_connection.dart';
import 'package:solaris/features/chat/room_screen.dart';

import '../../support/app.dart';
import '../screenings/fixtures.dart' as screenings;
import 'fixtures.dart';

void main() {
  final hello = message(
    'm-1',
    selin,
    'Who else watched Perfect Days this week?',
    minute: 2,
  );
  final link = message(
    'm-2',
    deniz,
    'Trailer: https://www.perfectdays-movie.jp',
    minute: 5,
  );

  group('M-CHAT-10 room', () {
    testWidgets(
      'shows the messages with names and 24-hour times, and marks it read',
      (tester) async {
        final app = await openChat(
          tester,
          Paths.room('r-club'),
          roomAnswers(messages: [hello, link]),
        );

        expect(byId(ScreenIds.room), findsOneWidget);
        expect(find.text('Slow Cinema Club'), findsOneWidget);
        expect(byId('M-CHAT-10.message.m-1'), findsOneWidget);
        expect(
          find.text('Who else watched Perfect Days this week?'),
          findsOneWidget,
        );
        expect(find.text('22:02'), findsOneWidget);
        expect(find.text('selin'), findsOneWidget);
        expect(app.to('/api/rooms/r-club/read'), hasLength(1));
      },
    );

    testWidgets('a spoiler stays veiled until shown', (tester) async {
      final spoiler = message(
        'm-s',
        selin,
        'The last shot is his face.',
        spoilerFilm: 27205,
      );
      await openChat(tester, Paths.room('r-club'), {
        ...roomAnswers(messages: [spoiler]),
        'GET /api/films/27205': filmPage(27205, 'Perfect Days'),
      });

      expect(byId('M-CHAT-10.message.m-s.show-spoiler'), findsOneWidget);
      expect(find.text('The last shot is his face.'), findsNothing);
      await tapOn(tester, byId('M-CHAT-10.message.m-s.show-spoiler'));
      expect(byId('M-CHAT-10.message.m-s.text'), findsOneWidget);
      expect(find.text('The last shot is his face.'), findsOneWidget);
    });

    testWidgets(
      'the owner sees a blocked member\'s message collapsed, with its actions (SR-16)',
      (tester) async {
        final spam = message(
          'm-b',
          deniz,
          'Buy followers here',
          minute: 3,
          fromBlocked: true,
        );
        await openChat(
          tester,
          Paths.room('r-club'),
          roomAnswers(messages: [spam]),
        );

        expect(byId('M-CHAT-10.message.m-b.blocked'), findsOneWidget);
        expect(find.text('Message from a blocked user'), findsOneWidget);
        expect(find.text('Buy followers here'), findsNothing);

        await tester.longPress(byId('M-CHAT-10.message.m-b'));
        await tester.pumpAndSettle();
        expect(byId('M-CHAT-10.menu.delete'), findsOneWidget);
        await tester.tapAt(const Offset(5, 5));
        await tester.pumpAndSettle();

        await tapOn(tester, byId('M-CHAT-10.message.m-b.show-blocked'));
        expect(find.text('Buy followers here'), findsOneWidget);
      },
    );

    testWidgets('sending posts the text and shows the message', (tester) async {
      final sent = message('m-new', ece, 'Same. That ending.', minute: 30);
      final app = await openChat(tester, Paths.room('r-club'), {
        ...roomAnswers(messages: [hello]),
        'POST /api/rooms/r-club/messages': json(201, sent),
      });

      await tester.enterText(
        byId('M-CHAT-10.composer.field'),
        'Same. That ending.',
      );
      await tapOn(tester, byId('M-CHAT-10.composer.send'));

      final posts = app
          .to('/api/rooms/r-club/messages')
          .where((r) => r.method == 'POST');
      expect(TestApp.body(posts.single), {'text': 'Same. That ending.'});
      expect(byId('M-CHAT-10.message.m-new'), findsOneWidget);
    });

    testWidgets('a refused message keeps the text and says why', (
      tester,
    ) async {
      await openChat(tester, Paths.room('r-club'), {
        ...roomAnswers(),
        'POST /api/rooms/r-club/messages': apiError(
          422,
          'validation',
          'Links must use https.',
        ),
      });

      await tester.enterText(
        byId('M-CHAT-10.composer.field'),
        'Watch http://free.example',
      );
      await tapOn(tester, byId('M-CHAT-10.composer.send'));

      expect(
        find.text(
          "This message can't be sent: use a secure https:// link. Your text is still here.",
        ),
        findsOneWidget,
      );
      final field = tester.widget<TextField>(
        find.descendant(
          of: byId('M-CHAT-10.composer.field'),
          matching: find.byType(TextField),
        ),
      );
      expect(field.controller!.text, 'Watch http://free.example');
    });

    testWidgets('a refused message leaves a newer draft alone', (tester) async {
      final answer = Completer<ResponseBody>();
      await openChat(tester, Paths.room('r-club'), {
        ...roomAnswers(),
        'POST /api/rooms/r-club/messages': (RequestOptions _) => answer.future,
      });
      final field = byId('M-CHAT-10.composer.field');

      await tester.enterText(field, 'Watch http://free.example');
      await tapOn(tester, byId('M-CHAT-10.composer.send'));
      await tester.enterText(field, 'Next message');
      answer.complete(apiError(422, 'validation', 'Links must use https.'));
      await tester.pumpAndSettle();
      expect(find.textContaining('use a secure https:// link'), findsOneWidget);

      final text = tester.widget<TextField>(
        find.descendant(of: field, matching: find.byType(TextField)),
      );
      expect(text.controller!.text, 'Next message');
    });

    testWidgets('a message that cannot reach the server offers Retry', (
      tester,
    ) async {
      var calls = 0;
      final sent = message('m-r', ece, 'Popcorn is on me', minute: 40);
      await openChat(tester, Paths.room('r-club'), {
        ...roomAnswers(),
        'POST /api/rooms/r-club/messages': (RequestOptions request) {
          calls++;
          if (calls == 1) offline(request);
          return json(201, sent);
        },
      });

      await tester.enterText(
        byId('M-CHAT-10.composer.field'),
        'Popcorn is on me',
      );
      await tapOn(tester, byId('M-CHAT-10.composer.send'));
      expect(find.text('Not sent'), findsOneWidget);
      await tapOn(tester, find.text('Retry'));
      expect(byId('M-CHAT-10.message.m-r'), findsOneWidget);
      expect(calls, 2);
    });

    testWidgets(
      'deleting my message asks first and leaves "You deleted this message"',
      (tester) async {
        final mine = message(
          'm-mine',
          ece,
          'Winter Sleep is 196 minutes of joy.',
          minute: 20,
        );
        final app = await openChat(tester, Paths.room('r-club'), {
          ...roomAnswers(messages: [mine]),
          'DELETE /api/rooms/r-club/messages/m-mine': noContent(),
        });

        await tester.longPress(byId('M-CHAT-10.message.m-mine'));
        await tester.pumpAndSettle();
        await tapOn(tester, byId('M-CHAT-10.menu.delete'));
        expect(
          find.text('Everyone in the room will see "Message deleted".'),
          findsOneWidget,
        );
        await tapOn(tester, byId('M-CHAT-10.delete.confirm'));

        expect(app.to('/api/rooms/r-club/messages/m-mine'), hasLength(1));
        expect(find.text('You deleted this message'), findsOneWidget);
      },
    );

    testWidgets(
      'a member’s menu on someone else’s message has Report and Block, not Delete',
      (tester) async {
        await openChat(
          tester,
          Paths.room('r-kadikoy'),
          roomAnswers(
            room: kadikoy,
            messages: [message('m-1', selin, 'hi', room: 'r-kadikoy')],
          ),
        );

        await tester.longPress(byId('M-CHAT-10.message.m-1'));
        await tester.pumpAndSettle();
        expect(byId('M-CHAT-10.menu.report'), findsOneWidget);
        expect(byId('M-CHAT-10.menu.block'), findsOneWidget);
        expect(byId('M-CHAT-10.menu.delete'), findsNothing);
      },
    );

    // #383: the room and its first page are still on their way when these come.
    group('while the room loads', () {
      final arrived = message('m-live', selin, 'Doors at 19:30', minute: 50);

      /// Opens the room with its messages held, lets [during] happen, then answers [page]
      /// (newest first); a later read answers [later].
      Future<void> opening(
        WidgetTester tester, {
        required void Function(LiveUpdates room) during,
        required List<Map<String, Object?>> page,
        List<Map<String, Object?>> later = const [],
      }) async {
        final held = Completer<ResponseBody>();
        var asked = 0;
        // Typed, so `openChat` knows it as a function that may answer later.
        FutureOr<ResponseBody> history(RequestOptions _) =>
            asked++ == 0 ? held.future : json(200, later);
        await openChat(tester, Paths.rooms, {
          ...roomAnswers(),
          'GET /api/rooms/r-club/messages': history,
          // A new answer each time: what is read again is marked read again.
          'POST /api/rooms/r-club/read': (RequestOptions _) => noContent(),
        });
        // The loading placeholder never settles, so the room opens frame by frame.
        final context = tester.element(find.byType(Scaffold).first);
        GoRouter.of(context).go(Paths.room('r-club'));
        for (var i = 0; i < 20 && asked == 0; i++) {
          await tester.pump(const Duration(milliseconds: 50));
        }
        expect(asked, 1);
        during(tester.state(find.byType(RoomScreen)) as LiveUpdates);
        held.complete(json(200, page));
        await tester.pumpAndSettle();
      }

      testWidgets('a message that arrives then is shown after', (tester) async {
        await opening(
          tester,
          during: (room) =>
              room.onLiveFrame(LiveFrame('chat.message', arrived)),
          page: [hello],
        );

        expect(find.text('Doors at 19:30'), findsOneWidget);
        expect(byId('M-CHAT-10.message.m-1'), findsOneWidget);
      });

      testWidgets('a message the page already has is not doubled', (
        tester,
      ) async {
        await opening(
          tester,
          during: (room) =>
              room.onLiveFrame(LiveFrame('chat.message', arrived)),
          page: [arrived, hello],
        );

        expect(find.text('Doors at 19:30'), findsOneWidget);
      });

      testWidgets('a message deleted then does not come back', (tester) async {
        await opening(
          tester,
          during: (room) => room.onLiveFrame(
            const LiveFrame('chat.message_deleted', {
              'room': 'r-club',
              'id': 'm-1',
            }),
          ),
          page: [hello],
        );

        expect(byId('M-CHAT-10.message.m-1'), findsOneWidget);
        expect(
          find.text('Who else watched Perfect Days this week?'),
          findsNothing,
        );
      });

      testWidgets('a message missed before the connection keeps its place', (
        tester,
      ) async {
        final missed = message(
          'm-0',
          deniz,
          'Who has the tickets?',
          minute: 40,
        );
        await opening(
          tester,
          during: (room) => room
            ..onLiveResync()
            ..onLiveFrame(LiveFrame('chat.message', arrived)),
          page: [hello],
          later: [arrived, missed, hello],
        );

        double top(String text) => tester.getTopLeft(find.text(text)).dy;
        expect(top('Who has the tickets?'), lessThan(top('Doors at 19:30')));
        // Nobody was offline: this was the first connection.
        expect(find.textContaining('Back online'), findsNothing);
      });

      testWidgets('the connection opening then reads the messages again', (
        tester,
      ) async {
        await opening(
          tester,
          during: (room) => room.onLiveResync(),
          page: [hello],
          later: [arrived, hello],
        );

        expect(find.text('Doors at 19:30'), findsOneWidget);
      });
    });

    testWidgets('a hidden or missing room is Not found', (tester) async {
      await openChat(tester, Paths.room('r-gone'), roomAnswers());

      expect(byId(ScreenIds.notFound), findsOneWidget);
    });

    testWidgets('a send answered 404 means I was removed', (tester) async {
      await openChat(tester, Paths.room('r-club'), {
        ...roomAnswers(),
        'POST /api/rooms/r-club/messages': apiError(404, 'not_found'),
      });

      await tester.enterText(byId('M-CHAT-10.composer.field'), 'hello?');
      await tapOn(tester, byId('M-CHAT-10.composer.send'));
      expect(
        find.text(
          "You were removed from this room. You can't send messages here any more.",
        ),
        findsOneWidget,
      );
      expect(byId('M-CHAT-10.composer.field'), findsNothing);
    });

    testWidgets('a new private room asks its owner to invite people', (
      tester,
    ) async {
      await openChat(tester, Paths.room('r-club'), roomAnswers());

      expect(findText("It's quiet in here"), findsOneWidget);
      await tapOn(tester, byId('M-CHAT-10.empty.action'));
      expect(byId(ScreenIds.invites), findsOneWidget);
    });

    testWidgets('a member of a room without messages is asked to say hello', (
      tester,
    ) async {
      await openChat(
        tester,
        Paths.room('r-kadikoy'),
        roomAnswers(room: kadikoy),
      );

      expect(findText('No messages yet'), findsOneWidget);
      expect(byId('M-CHAT-10.composer.field'), findsOneWidget);
    });

    testWidgets('a Movie Night card opens the night', (tester) async {
      final card = message(
        'm-card',
        deniz,
        '',
        kind: 'card',
        card: {'type': 'movie_night', 'id': 'n-1'},
      );
      await openChat(
        tester,
        Paths.room('r-club'),
        roomAnswers(messages: [card]),
      );

      expect(byId('M-CHAT-10.message.m-card'), findsOneWidget);
      await tapOn(tester, byId('M-CHAT-10.message.m-card.open'));
      expect(byId(ScreenIds.movieNight), findsOneWidget);
    });

    testWidgets('a Movie Night card is the night\'s own card (M-NIGHT-08)', (
      tester,
    ) async {
      final card = message(
        'm-card',
        deniz,
        '',
        kind: 'card',
        card: {'type': 'movie_night', 'id': 'n-1'},
      );
      await openChat(
        tester,
        Paths.room('r-club'),
        roomAnswers(
          messages: [card],
          extra: {
            'GET /api/movie-nights/n-1': screenings.night(
              id: 'n-1',
              title: 'Friday Kaurismäki?',
            ),
          },
        ),
      );

      expect(byId('M-NIGHT-08.n-1'), findsOneWidget);
      expect(
        find.textContaining(RegExp('Friday Kaurismäki', caseSensitive: false)),
        findsWidgets,
      );
    });

    testWidgets('a Film Event card is the event\'s own card (M-EVENT-03)', (
      tester,
    ) async {
      // A phone: on a tablet the body is a 600 dp column (UI-067).
      tester.view.physicalSize = const Size(390, 844);
      tester.view.devicePixelRatio = 1;
      addTearDown(tester.view.reset);
      final card = message(
        'm-card',
        deniz,
        '',
        kind: 'card',
        card: {'type': 'film_event', 'id': 'e-1'},
      );
      await openChat(
        tester,
        Paths.room('r-club'),
        roomAnswers(
          messages: [card],
          extra: {'GET /api/film-events/e-1': screenings.event(id: 'e-1')},
        ),
      );

      // A full-width card under a system line, not a bubble next to an avatar (RR-025).
      expect(find.text('DENIZ CREATED A FILM EVENT'), findsOneWidget);
      final shown = tester.getRect(byId('M-EVENT-03.e-1'));
      final room = tester.getRect(byId(ScreenIds.room));
      expect(shown.left - room.left, lessThanOrEqualTo(24));
      expect(room.right - shown.right, lessThanOrEqualTo(24));
    });

    testWidgets('the composer\'s + opens New… (M-NIGHT-01)', (tester) async {
      await openChat(tester, Paths.room('r-club'), roomAnswers());

      await tapOn(tester, byId('M-CHAT-10.composer.add'));
      expect(byId('M-NIGHT-01.new-movie-night'), findsOneWidget);
      expect(byId('M-NIGHT-01.new-film-event'), findsOneWidget);
    });

    testWidgets('a 40-character word wraps inside the bubble', (tester) async {
      final long = message('m-l', selin, 'A' * 60, minute: 3);
      await openChat(
        tester,
        Paths.room('r-club'),
        roomAnswers(messages: [long]),
      );

      expect(tester.takeException(), isNull);
      expect(byId('M-CHAT-10.message.m-l'), findsOneWidget);
    });
  });

  group('M-CHAT-09 private conversation', () {
    Map<String, Object?> answers() => {
      ...roomAnswers(
        room: withDeniz,
        roomMembers: [
          {'user': ece, 'role': 'member', 'joined_at': '2026-09-02T10:00:00Z'},
          {
            'user': deniz,
            'role': 'member',
            'joined_at': '2026-09-02T10:00:00Z',
          },
        ],
      ),
      'GET /api/matches/twins/u-deniz': {
        'user': deniz,
        'match_percent': 81,
        'relation': 'matched',
        'shared_favorites': <Object?>[],
        'loved_unseen': <Object?>[],
        'films_hidden': false,
      },
    };

    testWidgets('shows the match with the score and its own composer', (
      tester,
    ) async {
      await openChat(tester, Paths.room('r-deniz'), answers());

      expect(byId(ScreenIds.conversation), findsOneWidget);
      expect(find.text('deniz'), findsWidgets);
      expect(find.textContaining('81% match'), findsOneWidget);
      expect(byId('M-CHAT-09.composer.field'), findsOneWidget);
    });

    testWidgets("a tap on the other's blue tick explains it (M-VERIFIED-05)", (
      tester,
    ) async {
      await openChat(tester, Paths.room('r-deniz'), answers());

      await tapOn(tester, byId('M-CHAT-09.verified'));
      expect(byId('M-VERIFIED-05'), findsOneWidget);
      expect(find.textContaining('deniz'), findsWidgets);
    });

    testWidgets('the menu offers View cinema, Report and Block', (
      tester,
    ) async {
      await openChat(tester, Paths.room('r-deniz'), answers());

      await tapOn(tester, byId('M-CHAT-09.more'));
      expect(byId('M-CHAT-09.menu.cinema'), findsOneWidget);
      expect(byId('M-CHAT-09.menu.report'), findsOneWidget);
      expect(byId('M-CHAT-09.menu.block'), findsOneWidget);
    });
  });
}
