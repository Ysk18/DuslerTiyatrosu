/// The chat screens with the fields of the backend gaps contract (`docs/backend-gaps/chat.md`):
/// each test says which BG-CHAT item and frame it pins. The contract placeholders answer the
/// fields empty; these tests give them as the owner's build will.
library;

import 'dart:typed_data';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/live_updates.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/live/live_connection.dart';
import 'package:solaris/features/chat/members_screen.dart';
import 'package:solaris/features/chat/room_info_screen.dart';
import 'package:solaris/features/chat/room_screen.dart';

import '../../support/app.dart';
import 'fixtures.dart';

/// A 1×1 PNG, the photo the fake API answers.
final _png = Uint8List.fromList([
  0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, //
  0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01,
  0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4, 0x89, 0x00, 0x00, 0x00,
  0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0x60, 0x00, 0x02, 0x00,
  0x00, 0x05, 0x00, 0x01, 0xe9, 0xfa, 0xdc, 0xd8, 0x00, 0x00, 0x00, 0x00,
  0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
]);

ResponseBody _photo(RequestOptions request) => ResponseBody.fromBytes(
  _png,
  200,
  headers: {
    Headers.contentTypeHeader: ['image/png'],
  },
);

/// [user] with a profile photo at `?v=[version]` (BG-CHAT-01).
Map<String, Object?> withPhoto(Map<String, Object?> user, String version) => {
  ...user,
  'photo_version': version,
};

Finder _imageIn(String id) =>
    find.descendant(of: byId(id), matching: find.byType(Image));

void main() {
  group('BG-CHAT-01 profile photos on ChatUser', () {
    testWidgets('a bubble shows its author\'s photo (M-CHAT-10, UI-095)', (
      tester,
    ) async {
      final app = await openChat(tester, Paths.room('r-club'), {
        ...roomAnswers(
          messages: [
            message('m-1', withPhoto(deniz, 'v1'), 'Fallen Leaves tonight?'),
            message('m-2', selin, 'Yes!', minute: 5),
          ],
        ),
        'GET /api/profiles/deniz/photo': _photo,
      });

      final asked = app.to('/api/profiles/deniz/photo');
      expect(asked, isNotEmpty);
      expect(asked.first.queryParameters['v'], 'v1');
      expect(_imageIn('M-CHAT-10.message.m-1'), findsOneWidget);
      // Without a version: the initials, and nothing is asked.
      expect(_imageIn('M-CHAT-10.message.m-2'), findsNothing);
      expect(app.to('/api/profiles/selin/photo'), isEmpty);
    });

    testWidgets('member rows show the photo (M-CHAT-08)', (tester) async {
      await openChat(tester, Paths.roomMembers('r-club'), {
        ...roomAnswers(
          roomMembers: [
            {'user': ece, 'role': 'owner', 'joined_at': '2026-09-02T10:00:00Z'},
            {
              'user': withPhoto(selin, 'v7'),
              'role': 'member',
              'joined_at': '2026-10-12T10:00:00Z',
            },
          ],
        ),
        'GET /api/profiles/selin/photo': _photo,
      });

      expect(_imageIn('M-CHAT-08.member.u-selin'), findsOneWidget);
      expect(_imageIn('M-CHAT-08.member.$meId'), findsNothing);
    });

    testWidgets('a conversation row shows the other person\'s photo '
        '(M-CHAT-01)', (tester) async {
      await openChat(tester, Paths.rooms, {
        ...roomAnswers(
          rooms: [
            myRoom(
              id: 'r-deniz',
              kind: 'direct',
              name: null,
              role: 'member',
              members: 2,
              other: withPhoto(deniz, 'v2'),
            ),
          ],
        ),
        'GET /api/profiles/deniz/photo': _photo,
      });

      expect(_imageIn('M-CHAT-01.room.r-deniz'), findsOneWidget);
    });
  });

  group('BG-CHAT-06 the other person of a conversation in RoomDetails', () {
    testWidgets('the header names them from the room, without the members '
        '(M-CHAT-09)', (tester) async {
      await openChat(tester, Paths.room('r-deniz'), {
        ...roomAnswers(room: withDeniz),
        'GET /api/rooms/r-deniz': details(
          withDeniz,
          set: {'other': withPhoto(deniz, 'v3')},
        ),
        'GET /api/rooms/r-deniz/members': (RequestOptions request) =>
            apiError(500, 'internal'),
        'GET /api/profiles/deniz/photo': _photo,
      });

      expect(byId(ScreenIds.conversation), findsOneWidget);
      expect(
        find.descendant(
          of: byId('M-CHAT-09.name'),
          matching: find.text('deniz'),
        ),
        findsOneWidget,
      );
      expect(byId('M-CHAT-09.cinema'), findsOneWidget);
      expect(_imageIn(ScreenIds.conversation), findsWidgets);
    });
  });

  group('BG-CHAT-04 member join date', () {
    testWidgets('member rows say since when (M-CHAT-08.on-mert)', (
      tester,
    ) async {
      final year = DateTime.now().year;
      await openChat(
        tester,
        Paths.roomMembers('r-club'),
        roomAnswers(
          roomMembers: [
            {
              'user': ece,
              'role': 'owner',
              'joined_at': '$year-09-02T10:00:00Z',
            },
            {
              'user': selin,
              'role': 'member',
              'joined_at': '$year-09-04T10:00:00Z',
            },
            {
              'user': deniz,
              'role': 'moderator',
              'joined_at': '${year - 1}-11-03T10:00:00Z',
            },
          ],
        ),
      );

      Finder since(String id, String text) => find.descendant(
        of: byId('M-CHAT-08.member.$id'),
        matching: find.text(text),
      );
      expect(since(meId, 'Since 2 Sep'), findsOneWidget);
      expect(since('u-selin', 'Since 4 Sep'), findsOneWidget);
      expect(since('u-deniz', 'Since 3 Nov ${year - 1}'), findsOneWidget);
    });
  });

  group('BG-CHAT-05 the next owner from the server', () {
    testWidgets('the owner\'s leave confirmation names the server\'s successor '
        '(M-CHAT-07.owner-leaving)', (tester) async {
      await openChat(tester, Paths.roomInfo('r-club'), {
        ...roomAnswers(),
        'GET /api/rooms/r-club': details(club, set: {'successor': selin}),
      });

      await tapOn(tester, byId('M-CHAT-07.leave'));
      expect(find.text('selin becomes the owner.'), findsOneWidget);
    });

    testWidgets('with members left but no successor, the owner is told the '
        'room will be closed (SR-42, #518)', (tester) async {
      // Only suspended members are left, so nobody may inherit; the list still shows them, and
      // naming one would promise what the server will not do.
      await openChat(tester, Paths.roomInfo('r-club'), {
        ...roomAnswers(),
        'GET /api/rooms/r-club': details(club, set: {'successor': null}),
      });

      await tapOn(tester, byId('M-CHAT-07.leave'));
      expect(find.text('The room will be closed.'), findsOneWidget);
      expect(find.textContaining('becomes the owner'), findsNothing);
    });

    testWidgets(
      'a room moderator as successor is named as the longest-standing '
      'one (M-CHAT-07.owner-leaving)',
      (tester) async {
        await openChat(tester, Paths.roomInfo('r-club'), {
          ...roomAnswers(),
          'GET /api/rooms/r-club': details(club, set: {'successor': deniz}),
        });

        await tapOn(tester, byId('M-CHAT-07.leave'));
        expect(
          find.text(
            'deniz becomes the owner: the room moderator who has been here longest.',
          ),
          findsOneWidget,
        );
      },
    );
  });

  group('BG-CHAT-07 removed users: date and "removed by"', () {
    testWidgets('each row says when and by whom (M-CHAT-08.removed-users)', (
      tester,
    ) async {
      final year = DateTime.now().year;
      final at = '$year-11-04T10:00:00Z';
      await openChat(tester, Paths.removedUsers('r-club'), {
        ...roomAnswers(),
        'GET /api/rooms/r-club/removals': [
          removal(chatUser('u-a', 'arda'), removedAt: at, by: deniz),
          removal(chatUser('u-b', 'bora'), removedAt: at, by: ece),
          removal(chatUser('u-c', 'cem'), removedAt: at, byName: 'mert'),
          removal(chatUser('u-d', 'derya'), removedAt: at),
        ],
      });

      expect(find.text('Removed by deniz · 4 Nov'), findsOneWidget);
      expect(find.text('Removed by you · 4 Nov'), findsOneWidget);
      expect(find.text('Removed by mert (deleted) · 4 Nov'), findsOneWidget);
      expect(find.text('Removed 4 Nov'), findsOneWidget);
    });
  });

  group('BG-CHAT-08 earlier invite codes', () {
    testWidgets('revoked and expired codes are listed under the active one '
        '(M-CHAT-05)', (tester) async {
      final year = DateTime.now().year;
      await openChat(tester, Paths.roomInvites('r-club'), {
        ...roomAnswers(),
        'GET /api/rooms/r-club/invites': [invite('K7QM2X9P')],
        'GET /api/rooms/r-club/earlier-invites': [
          {
            'code': 'P3WD8TNE',
            'room': 'r-club',
            'ended': 'revoked',
            'ended_at': '$year-11-10T10:00:00Z',
          },
          {
            'code': 'Q8RA2KMZ',
            'room': 'r-club',
            'ended': 'expired',
            'ended_at': '$year-11-03T10:00:00Z',
          },
        ],
      });

      expect(findText('Earlier codes'), findsOneWidget);
      expect(byId('M-CHAT-05.earlier.p3wd8tne'), findsOneWidget);
      expect(find.text('P3WD-8TNE'), findsOneWidget);
      expect(find.text('Revoked 10 Nov'), findsOneWidget);
      expect(find.text('Q8RA-2KMZ'), findsOneWidget);
      expect(find.text('Expired 3 Nov'), findsOneWidget);
    });

    testWidgets('no earlier codes (or no answer) leaves the section out', (
      tester,
    ) async {
      await openChat(tester, Paths.roomInvites('r-club'), {
        ...roomAnswers(),
        'GET /api/rooms/r-club/invites': [invite('K7QM2X9P')],
      });

      expect(find.text('K7QM-2X9P'), findsOneWidget);
      expect(findText('Earlier codes'), findsNothing);
    });
  });

  group('BG-CHAT-10 last message and its time in the room list', () {
    Map<String, Object?> last(
      Map<String, Object?>? author,
      DateTime at, {
      String kind = 'text',
      String? preview,
      int? spoilerFilm,
      String? card,
    }) => {
      'id': 'm-last',
      'author': author,
      'created_at': at.toUtc().toIso8601String(),
      'kind': kind,
      'preview': ?preview,
      if (spoilerFilm != null) 'spoiler': {'film': spoilerFilm},
      if (card != null) 'card': {'type': card, 'id': 'c-1'},
    };

    String two(int n) => n.toString().padLeft(2, '0');

    testWidgets('rows read "{author | You}: {preview}" with the time '
        '(M-CHAT-01.rooms-tab, UI-036)', (tester) async {
      final now = DateTime.now();
      final today = now.subtract(const Duration(minutes: 1));
      final yesterday = now.subtract(const Duration(days: 1));
      await openChat(tester, Paths.rooms, {
        ...roomAnswers(
          rooms: [
            {
              ...club,
              'last_message': last(
                deniz,
                today,
                preview: 'Fallen Leaves is 81 minutes.',
              ),
            },
            {
              ...kadikoy,
              'last_message': last(selin, yesterday, spoilerFilm: 42),
            },
            myRoom(id: 'r-old', name: 'Ceylan Marathon', role: 'member')
              ..['last_message'] = last(
                ece,
                now.subtract(const Duration(days: 30)),
                kind: 'deleted',
              ),
            myRoom(id: 'r-plan', name: 'Moda Night Owls', role: 'member')
              ..['last_message'] = last(
                deniz,
                yesterday,
                kind: 'card',
                card: 'movie_night',
              ),
            {
              ...withDeniz,
              'last_message': last(ece, today, preview: 'the karaoke scene!!'),
            },
          ],
        ),
        'GET /api/films/42': filmPage(42, 'Aftersun'),
      });

      Finder inRow(String id, String text) => find.descendant(
        of: byId('M-CHAT-01.room.$id'),
        matching: find.text(text, findRichText: true),
      );
      expect(inRow('r-club', 'deniz: Fallen Leaves is 81 minutes.'), findsOne);
      expect(
        inRow('r-club', '${two(today.hour)}:${two(today.minute)}'),
        findsOne,
      );
      expect(inRow('r-kadikoy', 'selin: Spoiler · Aftersun'), findsOne);
      expect(inRow('r-kadikoy', 'Yesterday'), findsOne);
      expect(inRow('r-old', 'You: Message deleted'), findsOne);
      expect(inRow('r-plan', 'deniz: Movie Night'), findsOne);

      await tester.tap(byId('M-CHAT-01.tab.messages'));
      await tester.pumpAndSettle();
      // A conversation's own lines carry no name; mine say "You:".
      expect(inRow('r-deniz', 'You: the karaoke scene!!'), findsOne);
    });

    testWidgets('without last_message a row keeps the room\'s kind and size', (
      tester,
    ) async {
      await openChat(tester, Paths.rooms, roomAnswers());

      expect(
        find.descendant(
          of: byId('M-CHAT-01.room.r-club'),
          matching: find.text('Private · 3 / 100 · Owner'),
        ),
        findsOne,
      );
    });
  });

  group('BG-CHAT-12 muting a room\'s counters', () {
    testWidgets('a muted room keeps its counter but stays out of the tab '
        'total (M-CHAT-01)', (tester) async {
      await openChat(
        tester,
        Paths.rooms,
        roomAnswers(
          rooms: [
            {...club, 'unread': 4, 'muted': true},
            kadikoy,
          ],
        ),
      );

      expect(byId('M-CHAT-01.room.r-club.unread'), findsOne);
      expect(byId('M-CHAT-01.room.r-club.muted'), findsOne);
      expect(
        find.descendant(
          of: byId('M-CHAT-01.tab.rooms'),
          matching: find.text('4'),
        ),
        findsNothing,
      );
    });

    testWidgets('Mute room in the room\'s ⋯ menu (M-CHAT-10.room-header)', (
      tester,
    ) async {
      final app = await openChat(tester, Paths.room('r-club'), {
        ...roomAnswers(),
        'PUT /api/rooms/r-club/mute': noContent(),
      });

      await tapOn(tester, byId('M-CHAT-10.more'));
      expect(byId('M-CHAT-10.menu.info'), findsOne);
      expect(byId('M-CHAT-10.menu.report'), findsOne);
      await tapOn(tester, byId('M-CHAT-10.menu.mute'));

      expect(
        app.to('/api/rooms/r-club/mute').where((r) => r.method == 'PUT'),
        hasLength(1),
      );
      await tapOn(tester, byId('M-CHAT-10.more'));
      expect(byId('M-CHAT-10.menu.unmute'), findsOne);
    });

    testWidgets('Room info switches Mute counters (M-CHAT-07.owner)', (
      tester,
    ) async {
      final app = await openChat(tester, Paths.roomInfo('r-club'), {
        ...roomAnswers(),
        'GET /api/rooms/r-club': details(club, set: {'muted': true}),
        'DELETE /api/rooms/r-club/mute': noContent(),
      });

      Finder value(String text) => find.descendant(
        of: byId('M-CHAT-07.mute'),
        matching: find.text(text),
      );
      expect(value('On'), findsOne);
      await tapOn(tester, byId('M-CHAT-07.mute'));

      expect(
        app.to('/api/rooms/r-club/mute').where((r) => r.method == 'DELETE'),
        hasLength(1),
      );
      expect(value('Off'), findsOne);
    });
  });

  group('BG-CHAT-11 replies quoting a message', () {
    Map<String, Object?> replyTo(
      String state, {
      Map<String, Object?>? author,
      String? preview,
      bool spoiler = false,
    }) => {
      'id': 'm-1',
      'state': state,
      'author': author,
      'preview': ?preview,
      if (spoiler) 'spoiler': true,
    };

    testWidgets('Reply in the long-press sheet quotes the message over the '
        'composer and sends reply_to (M-CHAT-10.chat-message-long-press)', (
      tester,
    ) async {
      final sent = {
        ...message('m-new', ece, 'Agreed.', minute: 30),
        'reply_to': replyTo('text', author: selin, preview: 'Perfect Days?'),
      };
      final app = await openChat(tester, Paths.room('r-club'), {
        ...roomAnswers(messages: [message('m-1', selin, 'Perfect Days?')]),
        'POST /api/rooms/r-club/messages': json(201, sent),
      });

      await tester.longPress(byId('M-CHAT-10.message.m-1'));
      await tester.pumpAndSettle();
      await tapOn(tester, byId('M-CHAT-10.menu.reply'));
      expect(byId('M-CHAT-10.reply'), findsOne);
      expect(find.text('Replying to selin'), findsOne);

      await tester.enterText(byId('M-CHAT-10.composer.field'), 'Agreed.');
      await tapOn(tester, byId('M-CHAT-10.composer.send'));

      final posts = app
          .to('/api/rooms/r-club/messages')
          .where((r) => r.method == 'POST');
      expect(TestApp.body(posts.single), {
        'text': 'Agreed.',
        'reply_to': 'm-1',
      });
      expect(byId('M-CHAT-10.reply'), findsNothing);
      expect(byId('M-CHAT-10.message.m-new.quote'), findsOne);
    });

    testWidgets('Cancel reply takes the quote away', (tester) async {
      await openChat(
        tester,
        Paths.room('r-club'),
        roomAnswers(messages: [message('m-1', selin, 'Perfect Days?')]),
      );

      await tester.longPress(byId('M-CHAT-10.message.m-1'));
      await tester.pumpAndSettle();
      await tapOn(tester, byId('M-CHAT-10.menu.reply'));
      await tapOn(tester, byId('M-CHAT-10.reply.cancel'));
      expect(byId('M-CHAT-10.reply'), findsNothing);
    });

    testWidgets('a reply shows its quote as the reader may see it', (
      tester,
    ) async {
      Map<String, Object?> reply(String id, Map<String, Object?> quote) => {
        ...message(id, deniz, 'Answer $id', minute: 10),
        'reply_to': quote,
      };
      await openChat(
        tester,
        Paths.room('r-club'),
        roomAnswers(
          messages: [
            reply(
              'm-a',
              replyTo('text', author: selin, preview: 'Perfect Days?'),
            ),
            reply('m-b', replyTo('text', author: selin, spoiler: true)),
            reply('m-c', replyTo('deleted')),
            reply('m-d', replyTo('unavailable')),
            message('m-e', deniz, 'No quote here', minute: 20),
          ],
        ),
      );

      Finder quote(String id, String text) => find.descendant(
        of: byId('M-CHAT-10.message.$id.quote'),
        matching: find.text(text),
      );
      expect(quote('m-a', 'selin'), findsOne);
      expect(quote('m-a', 'Perfect Days?'), findsOne);
      expect(quote('m-b', 'Spoiler'), findsOne);
      expect(quote('m-c', 'Message deleted'), findsOne);
      expect(quote('m-d', 'This message is unavailable'), findsOne);
      expect(byId('M-CHAT-10.message.m-e.quote'), findsNothing);
    });

    testWidgets('a refused reply keeps the text and drops the quote', (
      tester,
    ) async {
      await openChat(tester, Paths.room('r-club'), {
        ...roomAnswers(messages: [message('m-1', selin, 'Perfect Days?')]),
        'POST /api/rooms/r-club/messages': apiError(
          422,
          'validation',
          "You can't reply to this message.",
        ),
      });

      await tester.longPress(byId('M-CHAT-10.message.m-1'));
      await tester.pumpAndSettle();
      await tapOn(tester, byId('M-CHAT-10.menu.reply'));
      await tester.enterText(byId('M-CHAT-10.composer.field'), 'Agreed.');
      await tapOn(tester, byId('M-CHAT-10.composer.send'));

      expect(find.text("You can't reply to this message."), findsOne);
      expect(byId('M-CHAT-10.reply'), findsNothing);
      final field = tester.widget<TextField>(
        find.descendant(
          of: byId('M-CHAT-10.composer.field'),
          matching: find.byType(TextField),
        ),
      );
      expect(field.controller!.text, 'Agreed.');
    });
  });

  group('BG-CHAT-09 public room preview for a non-member', () {
    testWidgets('a room link opened without the room shows the server\'s '
        'preview (M-CHAT-03, UI-032)', (tester) async {
      await openChat(tester, Paths.roomPreview('r-lounge'), {
        'GET /api/rooms/r-lounge/preview': publicRoom('r-lounge', 'The foyer'),
      });

      expect(byId(ScreenIds.roomPreview), findsOne);
      expect(findText('The foyer'), findsWidgets);
      expect(byId('M-CHAT-03.join'), findsOne);
    });

    testWidgets('a 404 preview (private, closed, unknown) stays Not found', (
      tester,
    ) async {
      await openChat(tester, Paths.roomPreview('r-hidden'), const {});

      expect(byId(ScreenIds.notFound), findsOne);
      expect(byId('M-CHAT-03.join'), findsNothing);
    });
  });

  group('BG-CHAT-13 the new owner after an owner leaves', () {
    void frame(WidgetTester tester, Type screen, Map<String, Object?> data) {
      final state = tester.state(find.byType(screen));
      (state as LiveUpdates).onLiveFrame(LiveFrame('chat.member_left', data));
    }

    testWidgets('chat.member_left with owner makes me the owner in the open '
        'room (M-CHAT-10)', (tester) async {
      var role = 'member';
      await openChat(
        tester,
        Paths.room('r-kadikoy'),
        roomAnswers(
          room: kadikoy,
          messages: [message('m-1', selin, 'hi', room: 'r-kadikoy')],
          extra: {
            'GET /api/rooms/r-kadikoy': (RequestOptions _) =>
                json(200, details({...kadikoy, 'role': role})),
          },
        ),
      );

      role = 'owner';
      frame(tester, RoomScreen, {
        'room': 'r-kadikoy',
        'user': 'u-deniz',
        'owner': meId,
      });
      await tester.pumpAndSettle();
      await tester.longPress(byId('M-CHAT-10.message.m-1'));
      await tester.pumpAndSettle();
      expect(byId('M-CHAT-10.menu.delete'), findsOne);
    });

    testWidgets('the owner badge moves to the new owner', (tester) async {
      Map<String, Object?> person(Map<String, Object?> user, String role) => {
        'user': user,
        'role': role,
        'joined_at': '2026-09-02T10:00:00Z',
      };
      var people = [
        person(deniz, 'owner'),
        person(ece, 'member'),
        person(selin, 'member'),
      ];
      await openChat(
        tester,
        Paths.room('r-club'),
        roomAnswers(
          room: {...club, 'role': 'member'},
          messages: [message('m-1', selin, 'hi')],
          extra: {
            'GET /api/rooms/r-club/members': (RequestOptions _) =>
                json(200, people),
          },
        ),
      );
      expect(
        find.descendant(
          of: byId('M-CHAT-10.message.m-1'),
          matching: find.text('OWNER'),
        ),
        findsNothing,
      );

      people = [person(ece, 'member'), person(selin, 'owner')];
      frame(tester, RoomScreen, {
        'room': 'r-club',
        'user': 'u-deniz',
        'owner': 'u-selin',
      });
      await tester.pumpAndSettle();
      expect(
        find.descendant(
          of: byId('M-CHAT-10.message.m-1'),
          matching: find.text('OWNER'),
        ),
        findsOne,
      );
    });

    testWidgets('Room info reads the room again and offers the owner\'s tools '
        '(M-CHAT-07)', (tester) async {
      var reads = 0;
      await openChat(tester, Paths.roomInfo('r-kadikoy'), {
        ...roomAnswers(room: kadikoy),
        'GET /api/rooms/r-kadikoy': (RequestOptions request) {
          reads++;
          return json(
            200,
            details(kadikoy, set: {'role': reads == 1 ? 'member' : 'owner'}),
          );
        },
      });
      expect(byId('M-CHAT-07.edit'), findsNothing);

      frame(tester, RoomInfoScreen, {
        'room': 'r-kadikoy',
        'user': 'u-deniz',
        'owner': meId,
      });
      await tester.pumpAndSettle();
      expect(byId('M-CHAT-07.edit'), findsOne);
    });
  });
  // #466 (WSO-004, WSO-005, WSO-006): the server tells the open room that somebody joined, a
  // role changed or it was renamed, with `chat.room_changed` carrying only the room.
  group('chat.room_changed reads the open room again', () {
    void changed(WidgetTester tester, Type screen, String room) {
      final state = tester.state(find.byType(screen));
      (state as LiveUpdates).onLiveFrame(
        LiveFrame('chat.room_changed', {'room': room}),
      );
    }

    testWidgets('the room shows its new name and my new tools (M-CHAT-10)', (
      tester,
    ) async {
      var room = {...kadikoy, 'role': 'member'};
      await openChat(
        tester,
        Paths.room('r-kadikoy'),
        roomAnswers(
          room: kadikoy,
          messages: [message('m-1', selin, 'hi', room: 'r-kadikoy')],
          extra: {
            'GET /api/rooms/r-kadikoy': (RequestOptions _) =>
                json(200, details(room)),
          },
        ),
      );
      expect(findText('Slower Cinema Club'), findsNothing);

      room = {...kadikoy, 'role': 'moderator', 'name': 'Slower Cinema Club'};
      changed(tester, RoomScreen, 'r-kadikoy');
      await tester.pumpAndSettle();
      expect(findText('Slower Cinema Club'), findsWidgets);
      await tester.longPress(byId('M-CHAT-10.message.m-1'));
      await tester.pumpAndSettle();
      expect(byId('M-CHAT-10.menu.delete'), findsOne);
    });

    // SEC-CHAT-16: after a block the server sends the same frame, without saying why; the
    // messages read again no longer have the blocker's.
    testWidgets('the room reads its messages again (SEC-CHAT-16)', (
      tester,
    ) async {
      var messages = [
        message('m-1', selin, 'The ending is a dream', room: 'r-kadikoy'),
        message('m-2', deniz, 'hi', room: 'r-kadikoy'),
      ];
      await openChat(
        tester,
        Paths.room('r-kadikoy'),
        roomAnswers(
          room: kadikoy,
          extra: {
            'GET /api/rooms/r-kadikoy/messages': (RequestOptions _) =>
                json(200, messages.reversed.toList()),
          },
        ),
      );
      expect(byId('M-CHAT-10.message.m-1'), findsOne);

      messages = [message('m-2', deniz, 'hi', room: 'r-kadikoy')];
      changed(tester, RoomScreen, 'r-kadikoy');
      await tester.pumpAndSettle();
      expect(byId('M-CHAT-10.message.m-1'), findsNothing);
      expect(findText('The ending is a dream'), findsNothing);
      expect(byId('M-CHAT-10.message.m-2'), findsOne);
    });

    testWidgets('Members shows who joined (M-CHAT-08)', (tester) async {
      Map<String, Object?> person(Map<String, Object?> user) => {
        'user': user,
        'role': 'member',
        'joined_at': '2026-09-02T10:00:00Z',
      };
      var people = [person(deniz), person(selin)];
      await openChat(tester, Paths.roomMembers('r-club'), {
        ...roomAnswers(room: club),
        'GET /api/rooms/r-club/members': (RequestOptions _) =>
            json(200, people),
      });
      final newcomer = chatUser('u-new', 'newcomer');
      final row = byId('${ScreenIds.members}.member.u-new');
      expect(row, findsNothing);

      people = [person(deniz), person(selin), person(newcomer)];
      changed(tester, MembersScreen, 'r-other');
      await tester.pumpAndSettle();
      expect(row, findsNothing);

      changed(tester, MembersScreen, 'r-club');
      await tester.pumpAndSettle();
      expect(row, findsOne);
    });

    testWidgets('Room info shows the new name (M-CHAT-07)', (tester) async {
      var room = kadikoy;
      await openChat(tester, Paths.roomInfo('r-kadikoy'), {
        ...roomAnswers(room: kadikoy),
        'GET /api/rooms/r-kadikoy': (RequestOptions _) =>
            json(200, details(room)),
      });
      expect(findText('Slower Cinema Club'), findsNothing);

      room = {...kadikoy, 'name': 'Slower Cinema Club'};
      changed(tester, RoomInfoScreen, 'r-kadikoy');
      await tester.pumpAndSettle();
      expect(findText('Slower Cinema Club'), findsWidgets);
    });
  });
}
