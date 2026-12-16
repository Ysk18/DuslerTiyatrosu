import 'dart:io';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/features/chat/room_screen.dart';

import '../../core/api/fake_http.dart';
import 'chat_kit.dart';

const _room = '/api/rooms/$roomId';
const _id = ScreenIds.room;

Map<String, Object?> _base({
  Object? room,
  List<Object?> history = const [],
  Map<String, Object?> more = const {},
}) => {
  'GET $_room': room ?? details(),
  'GET /api/auth/me': meAnswer(),
  'GET $_room/messages': history,
  'POST $_room/read': json(204, {}),
  ...more,
};

void main() {
  testWidgets(
    'M-CHAT-10: the timeline, mine on the right, marked read on open',
    (tester) async {
      final adapter = await pumpChat(
        tester,
        '/rooms/$roomId',
        answers(
          _base(
            history: [
              message('m3', me, 'Winter Sleep is 196 minutes of pure joy.'),
              message('m2', deniz, 'Voting is open until 20:45.'),
              message(
                'm1',
                selin,
                'Old one',
                at: '2026-11-09T19:10:00Z',
                kind: 'deleted',
              ),
            ],
          ),
        ),
      );

      expect(byId(_id), findsOneWidget);
      expect(find.text('Slow Cinema Club'), findsOneWidget);
      expect(find.text('Private · 12/100'), findsOneWidget);
      expect(find.text('Voting is open until 20:45.'), findsOneWidget);
      expect(find.text('deniz'), findsOneWidget);
      // My own name is not repeated on my bubbles.
      expect(find.text('ece'), findsNothing);
      expect(find.text('Message deleted'), findsOneWidget);
      expect(find.text('MON 9 NOV'), findsOneWidget);
      expect(writes(adapter), ['POST $_room/read']);

      final mine = tester.getCenter(
        find.text('Winter Sleep is 196 minutes of pure joy.'),
      );
      final theirs = tester.getCenter(find.text('Voting is open until 20:45.'));
      expect(mine.dx, greaterThan(theirs.dx));
    },
  );

  testWidgets('a room with no messages invites the first one', (tester) async {
    await pumpChat(tester, '/rooms/$roomId', answers(_base()));

    expect(find.text('No messages yet'), findsOneWidget);
    expect(byId('$_id.composer'), findsOneWidget);
  });

  testWidgets(
    'M-CHAT-09: a private conversation is named after the other person',
    (tester) async {
      await pumpChat(
        tester,
        '/rooms/$roomId',
        answers(
          _base(
            room: details(kind: 'direct'),
            more: {
              'GET $_room/members': [
                {
                  'joined_at': '2026-11-01T10:00:00Z',
                  'user': me,
                  'role': 'member',
                },
                {
                  'joined_at': '2026-11-01T10:00:00Z',
                  'user': selin,
                  'role': 'member',
                },
              ],
            },
          ),
        ),
      );

      expect(byId(ScreenIds.conversation), findsOneWidget);
      expect(find.text('selin'), findsOneWidget);
      expect(find.text('Private conversation'), findsOneWidget);
    },
  );

  testWidgets('an unknown or hidden room shows Nothing here', (tester) async {
    await pumpChat(tester, '/rooms/$roomId', answers({}));

    expect(find.text('Nothing here'), findsOneWidget);
  });

  testWidgets('a failed load offers Try again', (tester) async {
    var down = true;
    final ok = answers(_base());
    await pumpChat(tester, '/rooms/$roomId', (request) {
      if (down) {
        throw DioException.connectionError(
          requestOptions: request,
          reason: 'down',
          error: const SocketException('down'),
        );
      }
      return ok(request);
    });

    expect(find.text("Couldn't load this."), findsOneWidget);
    down = false;
    await tester.tap(byId('$_id.try-again'));
    await tester.pumpAndSettle();
    expect(find.text('No messages yet'), findsOneWidget);
  });

  testWidgets('sending shows the message and posts the text', (tester) async {
    Map<String, Object?>? body;
    final adapter = await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(
        _base(
          more: {
            'POST $_room/messages': (RequestOptions request) {
              body = bodyOf(request);
              return json(201, message('m9', me, 'See you all at nine'));
            },
          },
        ),
      ),
    );

    await tester.enterText(byId('$_id.composer'), 'See you all at nine');
    await tester.pump();
    await tester.tap(byId('$_id.send'));
    await tester.pumpAndSettle();

    expect(body, {'text': 'See you all at nine'});
    expect(byId('$_id.message.m9'), findsOneWidget);
    expect(find.text('Sending…'), findsNothing);
    expect(writes(adapter), contains('POST $_room/messages'));
  });

  testWidgets('a refused message comes back to the composer with the reason', (
    tester,
  ) async {
    await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(
        _base(
          more: {
            'POST $_room/messages': apiError(
              422,
              'validation',
              'it contains offensive language.',
            ),
          },
        ),
      ),
    );

    await tester.enterText(byId('$_id.composer'), 'Honestly the director');
    await tester.pump();
    await tester.tap(byId('$_id.send'));
    await tester.pumpAndSettle();

    expect(
      find.text(
        "This message can't be sent: it contains offensive language. Your text is still here.",
      ),
      findsOneWidget,
    );
    expect(find.text('Honestly the director'), findsOneWidget);
    expect(find.text('Sending…'), findsNothing);

    // Editing clears the reason.
    await tester.enterText(byId('$_id.composer'), 'Honestly the director!');
    await tester.pump();
    expect(byId('$_id.refusal'), findsNothing);
  });

  testWidgets('a message that could not be sent offers Retry', (tester) async {
    var down = true;
    await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(
        _base(
          more: {
            'POST $_room/messages': (RequestOptions request) {
              if (down) {
                throw DioException.connectionError(
                  requestOptions: request,
                  reason: 'down',
                  error: const SocketException('down'),
                );
              }
              return json(201, message('m9', me, 'Who has the MUBI link?'));
            },
          },
        ),
      ),
    );

    await tester.enterText(byId('$_id.composer'), 'Who has the MUBI link?');
    await tester.pump();
    await tester.tap(byId('$_id.send'));
    await tester.pumpAndSettle();
    expect(find.text('Not sent. Retry'), findsOneWidget);

    down = false;
    await tester.tap(byId('$_id.retry'));
    await tester.pumpAndSettle();
    expect(find.text('Not sent. Retry'), findsNothing);
    expect(byId('$_id.message.m9'), findsOneWidget);
  });

  testWidgets('removed while inside: the composer is replaced', (tester) async {
    await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(
        _base(more: {'POST $_room/messages': apiError(404, 'not_found')}),
      ),
    );

    expect(byId('$_id.new'), findsOneWidget);
    await tester.enterText(byId('$_id.composer'), 'Hello?');
    await tester.pump();
    await tester.tap(byId('$_id.send'));
    await tester.pumpAndSettle();

    expect(byId('$_id.removed'), findsOneWidget);
    expect(byId('$_id.composer'), findsNothing);
    // Nothing can be planned here any more (#209 review).
    expect(byId('$_id.new'), findsNothing);
    expect(
      find.text(
        "You were removed from this room. You can't send messages here any more.",
      ),
      findsOneWidget,
    );
  });

  testWidgets('the counter shows from 1,800 and stops Send past 2,000', (
    tester,
  ) async {
    await pumpChat(tester, '/rooms/$roomId', answers(_base()));

    await tester.enterText(byId('$_id.composer'), 'a' * 1799);
    await tester.pump();
    expect(find.text('1,799 / 2,000'), findsNothing);

    await tester.enterText(byId('$_id.composer'), 'a' * 1800);
    await tester.pump();
    expect(find.text('1,800 / 2,000'), findsOneWidget);

    await tester.enterText(byId('$_id.composer'), 'a' * 2034);
    await tester.pump();
    expect(find.text('2,034 / 2,000'), findsOneWidget);
    expect(
      find.text('Messages can be up to 2,000 characters.'),
      findsOneWidget,
    );
    final send = tester.widget<IconButton>(
      find.descendant(of: byId('$_id.send'), matching: find.byType(IconButton)),
    );
    expect(send.onPressed, isNull);
  });

  testWidgets('my message: long-press, Delete, confirm', (tester) async {
    final adapter = await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(
        _base(
          history: [message('m3', me, 'Winter Sleep is 196 minutes.')],
          more: {'DELETE $_room/messages/m3': json(204, {})},
        ),
      ),
    );

    await tester.longPress(find.text('Winter Sleep is 196 minutes.'));
    await tester.pumpAndSettle();
    expect(byId('$_id.copy'), findsOneWidget);
    await tester.tap(byId('$_id.delete'));
    await tester.pumpAndSettle();
    expect(find.text('Delete this message?'), findsOneWidget);
    await tester.tap(byId('$_id.delete-confirmation.confirm'));
    await tester.pumpAndSettle();

    expect(writes(adapter), contains('DELETE $_room/messages/m3'));
    expect(find.text('You deleted this message'), findsOneWidget);
  });

  testWidgets('a member cannot delete what someone else wrote', (tester) async {
    await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(_base(history: [message('m2', deniz, 'Voting is open.')])),
    );

    await tester.longPress(find.text('Voting is open.'));
    await tester.pumpAndSettle();
    expect(byId('$_id.copy'), findsOneWidget);
    expect(byId('$_id.delete'), findsNothing);
  });

  testWidgets('a room moderator can delete anyone\'s message (FR-11.10)', (
    tester,
  ) async {
    await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(
        _base(
          room: details(role: 'moderator'),
          history: [message('m2', deniz, 'Voting is open.')],
        ),
      ),
    );

    await tester.longPress(find.text('Voting is open.'));
    await tester.pumpAndSettle();
    expect(find.text('Delete message'), findsOneWidget);
  });

  testWidgets('Copy text puts the message on the clipboard', (tester) async {
    String? copied;
    tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
      SystemChannels.platform,
      (call) async {
        if (call.method == 'Clipboard.setData') {
          copied = (call.arguments as Map)['text'] as String;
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
    await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(_base(history: [message('m2', deniz, 'Voting is open.')])),
    );

    await tester.longPress(find.text('Voting is open.'));
    await tester.pumpAndSettle();
    await tester.tap(byId('$_id.copy'));
    await tester.pumpAndSettle();
    expect(copied, 'Voting is open.');
  });

  testWidgets('a spoiler stays veiled with its film until tapped', (
    tester,
  ) async {
    await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(
        _base(
          history: [
            message(
              'm4',
              deniz,
              'The last shot is the whole film.',
              spoiler: {'film': 965150},
            ),
          ],
          more: {
            'GET /api/films/965150': {
              'film': {
                'turkish_date': false,
                'platforms': <Object?>[],
                'id': 965150,
                'title': 'Aftersun',
                'original_title': 'Aftersun',
                'release_year': 2022,
                'poster_path': null,
                'genres': <String>[],
                'directors': <Object>[],
                'upcoming': false,
              },
              'details': null,
            },
          },
        ),
      ),
    );

    expect(find.text('The last shot is the whole film.'), findsNothing);
    expect(find.text('Spoiler: Aftersun · Tap to show'), findsOneWidget);

    // The acceptance tests find the veil and the shown text by their test ids.
    await tester.tap(
      find.byKey(const ValueKey('M-CHAT-10.message.m4.show-spoiler')),
    );
    await tester.pump();
    expect(find.text('The last shot is the whole film.'), findsOneWidget);
    expect(
      find.byKey(const ValueKey('M-CHAT-10.message.m4.text')),
      findsOneWidget,
    );
  });

  // Spoiler marks (FR-11.17)

  testWidgets('a room moderator marks a message as a spoiler', (tester) async {
    final adapter = await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(
        _base(
          room: details(role: 'moderator'),
          history: [message('m2', deniz, 'Rosebud is the sled.')],
          more: {'PUT $_room/messages/m2/spoiler-mark': json(204, {})},
        ),
      ),
    );

    await tester.longPress(find.text('Rosebud is the sled.'));
    await tester.pumpAndSettle();
    expect(byId('$_id.unmark-spoiler'), findsNothing);
    await tester.tap(byId('$_id.mark-spoiler'));
    await tester.pumpAndSettle();

    expect(writes(adapter), contains('PUT $_room/messages/m2/spoiler-mark'));
    expect(find.text('Rosebud is the sled.'), findsNothing);
    expect(find.text('Marked as spoiler · Tap to show'), findsOneWidget);
  });

  testWidgets('the owner removes a spoiler mark', (tester) async {
    final adapter = await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(
        _base(
          room: details(role: 'owner'),
          history: [
            message(
              'm2',
              deniz,
              'Rosebud is the sled.',
              spoiler: {'film': null},
              spoilerMarked: true,
            ),
          ],
          more: {'DELETE $_room/messages/m2/spoiler-mark': json(204, {})},
        ),
      ),
    );

    await tester.longPress(find.text('Marked as spoiler · Tap to show'));
    await tester.pumpAndSettle();
    expect(byId('$_id.mark-spoiler'), findsNothing);
    await tester.tap(byId('$_id.unmark-spoiler'));
    await tester.pumpAndSettle();

    expect(writes(adapter), contains('DELETE $_room/messages/m2/spoiler-mark'));
    expect(find.text('Rosebud is the sled.'), findsOneWidget);
  });

  testWidgets('a member reads a marked message hidden and gets no mark', (
    tester,
  ) async {
    await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(
        _base(
          history: [
            message(
              'm2',
              deniz,
              'Rosebud is the sled.',
              spoiler: {'film': null},
              spoilerMarked: true,
            ),
            message('m1', me, 'My own words.'),
          ],
        ),
      ),
    );

    // A member reads a marked message hidden, without a film.
    expect(find.text('Marked as spoiler · Tap to show'), findsOneWidget);
    await tester.longPress(find.text('Marked as spoiler · Tap to show'));
    await tester.pumpAndSettle();
    expect(byId('$_id.unmark-spoiler'), findsNothing);
    expect(byId('$_id.mark-spoiler'), findsNothing);
  });

  testWidgets('a room moderator cannot mark their own message', (tester) async {
    await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(
        _base(
          room: details(role: 'moderator'),
          history: [message('m1', me, 'My own words.')],
        ),
      ),
    );

    await tester.longPress(find.text('My own words.'));
    await tester.pumpAndSettle();
    expect(byId('$_id.mark-spoiler'), findsNothing);
  });

  testWidgets('a room moderator gets no unmark on their own marked message', (
    tester,
  ) async {
    // The author never removes a mark (FR-11.17), also when they moderate the room.
    await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(
        _base(
          room: details(role: 'moderator'),
          history: [
            message(
              'm1',
              me,
              'The twist is in the title.',
              spoiler: {'film': null},
              spoilerMarked: true,
            ),
          ],
        ),
      ),
    );

    await tester.longPress(find.text('Marked as spoiler · Tap to show'));
    await tester.pumpAndSettle();
    expect(find.text('Remove spoiler mark'), findsNothing);
    expect(find.text('Mark as spoiler'), findsNothing);
  });

  testWidgets('a private conversation has no mark actions', (tester) async {
    await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(
        _base(
          room: details(kind: 'direct', role: 'owner'),
          history: [message('m2', deniz, 'Rosebud is the sled.')],
          more: {
            'GET $_room/members': [
              {
                'joined_at': '2026-11-01T10:00:00Z',
                'user': me,
                'role': 'member',
              },
              {
                'joined_at': '2026-11-01T10:00:00Z',
                'user': deniz,
                'role': 'member',
              },
            ],
          },
        ),
      ),
    );

    await tester.longPress(find.text('Rosebud is the sled.'));
    await tester.pumpAndSettle();
    expect(find.text('Mark as spoiler'), findsNothing);
    expect(find.text('Remove spoiler mark'), findsNothing);
  });

  testWidgets('a mark that fails says so and changes nothing', (tester) async {
    await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(
        _base(
          room: details(role: 'moderator'),
          history: [message('m2', deniz, 'Rosebud is the sled.')],
          more: {
            'PUT $_room/messages/m2/spoiler-mark': apiError(500, 'internal'),
          },
        ),
      ),
    );

    await tester.longPress(find.text('Rosebud is the sled.'));
    await tester.pumpAndSettle();
    await tester.tap(byId('$_id.mark-spoiler'));
    await tester.pumpAndSettle();

    expect(
      find.text("Couldn't mark the message as a spoiler. Try again."),
      findsOneWidget,
    );
    expect(find.text('Rosebud is the sled.'), findsOneWidget);
  });

  testWidgets('a removal that fails says so and keeps the mark', (
    tester,
  ) async {
    await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(
        _base(
          room: details(role: 'owner'),
          history: [
            message(
              'm2',
              deniz,
              'Rosebud is the sled.',
              spoiler: {'film': null},
              spoilerMarked: true,
            ),
          ],
          more: {
            'DELETE $_room/messages/m2/spoiler-mark': apiError(500, 'internal'),
          },
        ),
      ),
    );

    await tester.longPress(find.text('Marked as spoiler · Tap to show'));
    await tester.pumpAndSettle();
    await tester.tap(byId('$_id.unmark-spoiler'));
    await tester.pumpAndSettle();

    expect(
      find.text("Couldn't remove the spoiler mark. Try again."),
      findsOneWidget,
    );
    expect(find.text('Marked as spoiler · Tap to show'), findsOneWidget);
  });

  testWidgets('a spoiler is sent with the film picked for it', (tester) async {
    Map<String, Object?>? body;
    await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(
        _base(
          more: {
            'GET /api/films?q=anatomy': {
              'total': 0,
              'films': [
                {
                  'directors': <Object?>[],
                  'turkish_date': false,
                  'platforms': <Object?>[],
                  'id': 915935,
                  'title': 'Anatomy of a Fall',
                  'original_title': 'Anatomie d’une chute',
                  'release_year': 2023,
                  'poster_path': null,
                  'genres': <String>[],
                },
              ],
              'page': 1,
              'has_more': false,
            },
            'POST $_room/messages': (RequestOptions request) {
              body = bodyOf(request);
              return json(
                201,
                message(
                  'm9',
                  me,
                  'The son at the piano',
                  spoiler: {'film': 915935},
                ),
              );
            },
          },
        ),
      ),
    );

    await tester.tap(byId('$_id.spoiler'));
    await tester.pumpAndSettle();
    expect(find.text('Spoiler about which film?'), findsOneWidget);
    await tester.enterText(byId('$_id.spoiler-search'), 'anatomy');
    await tester.pump(const Duration(milliseconds: 400));
    await tester.pumpAndSettle();
    await tester.tap(byId('$_id.spoiler-film.915935'));
    await tester.pump();
    await tester.tap(byId('$_id.tag-spoiler'));
    await tester.pumpAndSettle();
    expect(find.text('Spoiler: Anatomy of a Fall'), findsOneWidget);

    await tester.enterText(byId('$_id.composer'), 'The son at the piano');
    await tester.pump();
    await tester.tap(byId('$_id.send'));
    await tester.pumpAndSettle();

    expect(body, {
      'text': 'The son at the piano',
      'spoiler': {'film': 915935},
    });
  });

  testWidgets('scrolling up loads the older page', (tester) async {
    final first = [
      for (var i = 50; i > 0; i--) message('m$i', deniz, 'Message $i'),
    ];
    final adapter = await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(
        _base(
          history: first,
          more: {
            'GET $_room/messages?before=m1': [
              message('m0', selin, 'The very first one'),
            ],
          },
        ),
      ),
    );

    await tester.scrollUntilVisible(
      find.text('The very first one'),
      500,
      scrollable: find.byType(Scrollable).first,
    );
    expect(
      adapter.requests.where((r) => r.queryParameters['before'] == 'm1'),
      hasLength(1),
    );
  });

  test('day labels: today, yesterday, this year and older', () {
    final now = DateTime(2026, 12, 3, 21);
    expect(dayLabel(DateTime(2026, 12, 3), now), 'TODAY');
    expect(dayLabel(DateTime(2026, 12, 2), now), 'YESTERDAY');
    expect(dayLabel(DateTime(2026, 11, 9), now), 'MON 9 NOV');
    expect(dayLabel(DateTime(2025, 11, 9), now), 'SUN 9 NOV 2025');
  });

  testWidgets('Room info opens from the header', (tester) async {
    await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(
        _base(
          more: {
            'GET $_room/members': [member(me, 'member')],
          },
        ),
      ),
    );

    await tester.tap(byId('$_id.info'));
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.roomInfo), findsOneWidget);
  });

  testWidgets('a private conversation has no Room info', (tester) async {
    await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(
        _base(
          room: details(kind: 'direct'),
          more: {
            'GET $_room/members': [
              {
                'joined_at': '2026-11-01T10:00:00Z',
                'user': me,
                'role': 'member',
              },
              {
                'joined_at': '2026-11-01T10:00:00Z',
                'user': selin,
                'role': 'member',
              },
            ],
          },
        ),
      ),
    );

    expect(byId('${ScreenIds.conversation}.info'), findsNothing);
    expect(find.byTooltip('Room info'), findsNothing);
  });

  testWidgets(
    'M-CHAT-04.new-room-invite-prompt: an empty private room asks its owner to invite people',
    (tester) async {
      await pumpChat(
        tester,
        '/rooms/$roomId',
        answers(
          _base(
            room: details(role: 'owner'),
            more: {'GET $_room/invites': <Object?>[]},
          ),
        ),
      );

      expect(find.text("It's quiet in here"), findsOneWidget);
      expect(
        find.text('Invite people with a code. It works for 7 days.'),
        findsOneWidget,
      );
      await tester.tap(byId('$_id.empty-action'));
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.invites), findsOneWidget);
    },
  );

  // Movie Nights and Film Events from the room (FR-11.15, M-NIGHT-01)

  testWidgets('a Movie Night card opens the night', (tester) async {
    await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(
        _base(
          history: [
            message(
              'm1',
              deniz,
              null,
              kind: 'card',
              card: {'type': 'movie_night', 'id': 'n1'},
            ),
          ],
        ),
      ),
    );

    await tester.tap(find.text('Movie Night'));
    await tester.pumpAndSettle();

    expect(find.text('page /movie-nights/n1'), findsOneWidget);
  });

  testWidgets('a Film Event card opens the event', (tester) async {
    await pumpChat(
      tester,
      '/rooms/$roomId',
      answers(
        _base(
          history: [
            message(
              'm1',
              deniz,
              null,
              kind: 'card',
              card: {'type': 'film_event', 'id': 'e1'},
            ),
          ],
        ),
      ),
    );

    await tester.tap(find.text('Film Event'));
    await tester.pumpAndSettle();

    expect(find.text('page /film-events/e1'), findsOneWidget);
  });

  testWidgets('M-NIGHT-01: New… plans a Movie Night in this room', (
    tester,
  ) async {
    await pumpChat(tester, '/rooms/$roomId', answers(_base()));

    // #209 review: the room's button is the room's (M-CHAT-10.new); the sheet is M-NIGHT-01
    // with the frame's texts.
    await tester.tap(byId('$_id.new'));
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.newPlan), findsOneWidget);
    expect(find.text('New…'), findsOneWidget);
    expect(
      find.text('Vote on a film, then watch together online'),
      findsOneWidget,
    );
    expect(find.text('Meet at a real screening'), findsOneWidget);
    expect(byId('M-NIGHT-01.film-event'), findsOneWidget);
    await tester.tap(find.text('New Movie Night'));
    await tester.pumpAndSettle();

    expect(find.text('page /rooms/$roomId/movie-nights/new'), findsOneWidget);
  });

  testWidgets('M-NIGHT-01: New… plans a Film Event in this room', (
    tester,
  ) async {
    await pumpChat(tester, '/rooms/$roomId', answers(_base()));

    await tester.tap(byId('$_id.new'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('New Film Event'));
    await tester.pumpAndSettle();

    expect(find.text('page /rooms/$roomId/film-events/new'), findsOneWidget);
  });

  testWidgets(
    'M-NIGHT-01: in a private conversation New… offers only a Movie Night',
    (tester) async {
      // #209 review: screenings refuses a Film Event in a private conversation (422).
      await pumpChat(
        tester,
        '/rooms/$roomId',
        answers(
          _base(
            room: details(kind: 'direct'),
            more: {
              'GET $_room/members': [
                {
                  'joined_at': '2026-11-01T10:00:00Z',
                  'user': me,
                  'role': 'member',
                },
                {
                  'joined_at': '2026-11-01T10:00:00Z',
                  'user': selin,
                  'role': 'member',
                },
              ],
            },
          ),
        ),
      );

      await tester.tap(byId('${ScreenIds.conversation}.new'));
      await tester.pumpAndSettle();

      // M-NIGHT-01.private-conversation-menu.
      expect(byId('M-NIGHT-01.movie-night'), findsOneWidget);
      expect(find.text('Just you and selin'), findsOneWidget);
      expect(find.text('Film Events can be created in rooms.'), findsOneWidget);
      expect(byId('M-NIGHT-01.film-event'), findsNothing);
    },
  );
}
