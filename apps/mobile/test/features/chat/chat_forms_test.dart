import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/core/api/api_error.dart';
import 'package:solaris/features/chat/data.dart';
import 'package:solaris/features/chat/room_info_screen.dart';

import '../../support/app.dart';
import 'fixtures.dart';

/// Forms and lists of the chat screens (UI audit, MCB-023, 025 to 028, 031, 032).
void main() {
  Finder within(String id, String text) =>
      find.descendant(of: byId(id), matching: find.textContaining(text));

  group('a refused room text names its field (MCB-025)', () {
    ({bool name, bool description, String text}) refused(
      String message, {
      String name = 'Club',
      String description = '',
    }) => refusedRoomText(
      ApiError(status: 422, code: 'validation', message: message),
      name: name,
      description: description,
    );

    test('the name, the description, or either', () {
      const word = 'This text is not allowed.';
      expect(refused(word).name, isTrue);
      expect(
        refused(word, description: 'Long takes').text,
        "This name or description can't be used: it contains a word that is not allowed.",
      );
      const http = 'Links must use https.';
      expect(
        refused(http, description: 'See http://a.example').description,
        isTrue,
      );
      expect(
        refused(http, name: 'http://a.example', description: 'x').name,
        isTrue,
      );
      expect(
        refused('A room name has 3 to 50 characters.', description: 'x').name,
        isTrue,
      );
    });
  });

  group('M-CHAT-04', () {
    final base = {
      'GET /api/verification/me': {'application': null},
    };

    testWidgets('a refused description is not blamed on the name; the name '
        'has at most 50 characters (MCB-025, MCB-026)', (tester) async {
      await openChat(tester, Paths.createRoom, {
        ...base,
        'POST /api/rooms': apiError(422, 'validation', 'Links must use https.'),
      });
      await tester.enterText(byId('M-CHAT-04.name'), 'a' * 55);
      expect(find.text('a' * 50), findsOne);
      await tester.enterText(byId('M-CHAT-04.name'), 'Good club');
      await tester.enterText(
        byId('M-CHAT-04.description'),
        'See http://a.example',
      );
      await tapOn(tester, byId('M-CHAT-04.create'));
      expect(within('M-CHAT-04.name', "can't be used"), findsNothing);
      expect(
        within('M-CHAT-04.description', "This description can't be used"),
        findsOne,
      );
    });

    testWidgets('a status that did not load says nothing about being '
        'verified, and Public asks again (MCB-027)', (tester) async {
      final app = await openChat(tester, Paths.createRoom, {
        'GET /api/verification/me': (RequestOptions _) =>
            apiError(500, 'internal', 'Something went wrong.'),
      });
      expect(find.textContaining('Only verified accounts'), findsNothing);
      final asked = app.to('/api/verification/me').length;
      await tapOn(tester, byId('M-CHAT-04.public'));
      expect(app.to('/api/verification/me').length, greaterThan(asked));
      expect(find.textContaining('Only verified accounts'), findsNothing);
      expect(byId('M-CHAT-04.error'), findsOne);
    });
  });

  testWidgets('Room info reads the next owner again after Members (MCB-023)', (
    tester,
  ) async {
    var next = deniz;
    await openChat(tester, Paths.roomInfo('r-club'), {
      ...roomAnswers(),
      'GET /api/rooms/r-club': (RequestOptions _) =>
          json(200, details(club, set: {'successor': next})),
      'GET /api/rooms/r-club/members': (RequestOptions _) => json(200, members),
      'GET /api/rooms/r-club/invites': (RequestOptions _) =>
          json(200, <Object?>[]),
      'GET /api/rooms/r-club/removals': (RequestOptions _) =>
          json(200, <Object?>[]),
      'GET /api/matches': {'matches': <Object?>[]},
    });
    final router = GoRouter.of(tester.element(find.byType(RoomInfoScreen)));
    await tapOn(tester, byId('M-CHAT-07.members'));
    next = selin;
    router.pop();
    await tester.pumpAndSettle();
    await tapOn(tester, byId('M-CHAT-07.leave'));
    expect(find.textContaining('selin becomes the owner'), findsOne);
  });

  testWidgets('Members: owner, room moderators, members with their number, '
      'and a search (MCB-031)', (tester) async {
    await openChat(tester, Paths.roomMembers('r-club'), {
      ...roomAnswers(),
      'GET /api/matches': {'matches': <Object?>[]},
    });
    Finder heading(String text) => find.byWidgetPredicate(
      (w) => w is Text && (w.data ?? '').toUpperCase() == text,
    );
    expect(heading('MEMBERS · 1'), findsOne);
    expect(heading('ROOM MODERATORS'), findsOne);
    expect(heading('OWNER'), findsExactly(2), reason: 'heading and badge');

    await tapOn(tester, byId('M-CHAT-08.search'));
    await tester.enterText(byId('M-CHAT-08.search-field'), 'SEL');
    await tester.pumpAndSettle();
    expect(find.text('selin'), findsOne);
    expect(find.text('deniz'), findsNothing);
    await tester.enterText(byId('M-CHAT-08.search-field'), 'zz');
    await tester.pumpAndSettle();
    expect(find.text('Nothing for "zz"'), findsOne);
    await tapOn(tester, byId('M-CHAT-08.search'));
    expect(find.text('deniz'), findsOne);
  });

  testWidgets('× in Search rooms brings every room back (MCB-032)', (
    tester,
  ) async {
    await openChat(tester, Paths.discoverRooms, {
      'GET /api/rooms/mine': <Object?>[],
      'GET /api/rooms/public': (RequestOptions request) => json(200, [
        if (request.queryParameters['search'] == null)
          publicRoom('r-1', 'All of them')
        else
          publicRoom('r-2', 'Only this'),
      ]),
    });
    await tester.enterText(byId('M-CHAT-02.search'), 'only');
    await tester.testTextInput.receiveAction(TextInputAction.search);
    await tester.pumpAndSettle();
    expect(find.text('Only this'), findsOne);
    await tapOn(tester, find.byTooltip('Clear'));
    expect(find.text('All of them'), findsOne);
  });

  testWidgets('the spoiler film picker suggests the room’s films, and says '
      'when it found nothing or failed (MCB-028)', (tester) async {
    var fail = false;
    await openChat(tester, Paths.room('r-club'), {
      ...roomAnswers(
        messages: [message('m-1', selin, 'x', spoilerFilm: 27205)],
      ),
      'GET /api/films/27205': filmPage(27205, 'Perfect Days'),
      'GET /api/films': (RequestOptions request) {
        if (fail) return apiError(500, 'internal', 'Something went wrong.');
        return json(200, {
          'films': <Object?>[],
          'has_more': false,
          'page': 1,
          'total': 0,
        });
      },
    });
    const sheet = 'M-CHAT-10.spoiler-film';
    await tapOn(tester, byId('M-CHAT-10.composer.spoiler'));
    expect(byId('$sheet.film.27205'), findsOne);

    Future<void> search(String text) async {
      await tester.enterText(byId('$sheet.search'), text);
      await tester.pump(const Duration(milliseconds: 400));
      await tester.pumpAndSettle();
    }

    await search('zzzz');
    expect(find.text('Nothing for "zzzz"'), findsOne);
    fail = true;
    await search('yyyy');
    expect(find.text('Something went wrong.'), findsOne);
  });

  testWidgets('a refusal goes with the text it is about (MOB-031)', (
    tester,
  ) async {
    await openChat(tester, Paths.room('r-club'), {
      ...roomAnswers(messages: [message('m-1', selin, 'x')]),
      'POST /api/rooms/r-club/messages': (RequestOptions _) =>
          apiError(422, 'validation', 'Links must use https.'),
    });
    await tester.enterText(
      byId('M-CHAT-10.composer.field'),
      'http://x.example',
    );
    await tester.pumpAndSettle();
    await tapOn(tester, byId('M-CHAT-10.composer.send'));
    expect(byId('M-CHAT-10.refusal'), findsOne);
    await tester.enterText(byId('M-CHAT-10.composer.field'), '');
    await tester.pumpAndSettle();
    expect(byId('M-CHAT-10.refusal'), findsNothing);
  });
}
