import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';

import '../../support/app.dart';
import 'fixtures.dart';

void main() {
  group('M-CHAT-07 room info', () {
    testWidgets(
      'the owner sees Edit, Members, Invite codes, Removed users, Leave and Report',
      (tester) async {
        await openChat(tester, Paths.roomInfo('r-club'), {
          ...roomAnswers(),
          'GET /api/rooms/r-club/invites': [invite('K7QM2X9P')],
          'GET /api/rooms/r-club/removals': <Object?>[],
        });

        expect(byId(ScreenIds.roomInfo), findsOneWidget);
        expect(find.text('Long takes, longer conversations.'), findsOneWidget);
        expect(byId('M-CHAT-07.edit'), findsOneWidget);
        expect(byId('M-CHAT-07.members'), findsOneWidget);
        expect(byId('M-CHAT-07.invites'), findsOneWidget);
        expect(byId('M-CHAT-07.removed'), findsOneWidget);
        expect(byId('M-CHAT-07.leave'), findsOneWidget);
        expect(byId('M-CHAT-07.report'), findsOneWidget);
      },
    );

    testWidgets('a member sees no Edit, Invite codes or Removed users', (
      tester,
    ) async {
      await openChat(
        tester,
        Paths.roomInfo('r-kadikoy'),
        roomAnswers(room: kadikoy),
      );

      expect(byId('M-CHAT-07.members'), findsOneWidget);
      expect(byId('M-CHAT-07.edit'), findsNothing);
      expect(byId('M-CHAT-07.invites'), findsNothing);
      expect(byId('M-CHAT-07.removed'), findsNothing);
    });

    testWidgets(
      'leaving as the owner names the next owner, then goes to Rooms',
      (tester) async {
        final app = await openChat(tester, Paths.roomInfo('r-club'), {
          ...roomAnswers(),
          'GET /api/rooms/r-club': details(club, set: {'successor': deniz}),
          'POST /api/rooms/r-club/leave': noContent(),
        });

        await tapOn(tester, byId('M-CHAT-07.leave'));
        expect(findText('Leave Slow Cinema Club?'), findsOneWidget);
        // The server names the successor (BG-CHAT-05); its role comes from the member list.
        expect(
          find.text(
            'deniz becomes the owner: the room moderator who has been here longest.',
          ),
          findsOneWidget,
        );
        await tapOn(tester, byId('M-CHAT-07.leave.confirm'));

        expect(app.to('/api/rooms/r-club/leave'), hasLength(1));
        expect(byId(ScreenIds.rooms), findsOneWidget);
      },
    );

    testWidgets('the last member is told the room will be closed', (
      tester,
    ) async {
      await openChat(
        tester,
        Paths.roomInfo('r-club'),
        roomAnswers(
          roomMembers: [
            {'user': ece, 'role': 'owner', 'joined_at': '2026-09-02T10:00:00Z'},
          ],
        ),
      );

      await tapOn(tester, byId('M-CHAT-07.leave'));
      expect(find.text('The room will be closed.'), findsOneWidget);
    });

    testWidgets('a hidden room is Not found', (tester) async {
      await openChat(tester, Paths.roomInfo('r-gone'), roomAnswers());

      expect(byId(ScreenIds.notFound), findsOneWidget);
    });
  });

  group('M-CHAT-08 members', () {
    testWidgets('lists members by role', (tester) async {
      await openChat(tester, Paths.roomMembers('r-club'), roomAnswers());

      expect(byId(ScreenIds.members), findsOneWidget);
      expect(byId('M-CHAT-08.member.u-deniz'), findsOneWidget);
      expect(findText('Room moderators'), findsOneWidget);
      expect(find.text('selin'), findsOneWidget);
    });

    testWidgets('the owner removes a member after confirming', (tester) async {
      final app = await openChat(tester, Paths.roomMembers('r-club'), {
        ...roomAnswers(),
        'DELETE /api/rooms/r-club/members/u-selin': noContent(),
      });

      await tapOn(tester, byId('M-CHAT-08.member.u-selin.more'));
      await tapOn(tester, byId('M-CHAT-08.menu.remove'));
      expect(findText('Remove selin from Slow Cinema Club?'), findsOneWidget);
      expect(
        find.text("They can't rejoin until a moderator allows it."),
        findsOneWidget,
      );
      await tapOn(tester, byId('M-CHAT-08.remove.confirm'));

      expect(app.to('/api/rooms/r-club/members/u-selin'), hasLength(1));
      expect(byId('M-CHAT-08.member.u-selin'), findsNothing);
    });

    testWidgets('the owner appoints a room moderator', (tester) async {
      final app = await openChat(tester, Paths.roomMembers('r-club'), {
        ...roomAnswers(),
        'PUT /api/rooms/r-club/members/u-selin/role': noContent(),
      });

      await tapOn(tester, byId('M-CHAT-08.member.u-selin.more'));
      await tapOn(tester, byId('M-CHAT-08.menu.appoint'));

      expect(
        TestApp.body(app.to('/api/rooms/r-club/members/u-selin/role').single),
        {'role': 'moderator'},
      );
      expect(find.text('selin is now a room moderator'), findsOneWidget);
    });

    testWidgets(
      'Message opens the conversation, also when it is new (201, UI-028)',
      (tester) async {
        await openChat(tester, Paths.roomMembers('r-club'), {
          ...roomAnswers(),
          'GET /api/matches': {
            'matches': [
              {'user': selin, 'matched_at': '2026-11-03T10:00:00Z'},
            ],
          },
          'POST /api/conversations': json(200, {
            'room': 'r-selin',
            'kind': 'direct',
            'role': 'member',
            'created': true,
          }),
          'GET /api/rooms/r-selin': details(
            myRoom(
              id: 'r-selin',
              kind: 'direct',
              name: null,
              role: 'member',
              members: 2,
            ),
          ),
          'GET /api/rooms/r-selin/messages': <Object?>[],
          'GET /api/rooms/r-selin/members': [
            {
              'user': ece,
              'role': 'member',
              'joined_at': '2026-09-02T10:00:00Z',
            },
            {
              'user': selin,
              'role': 'member',
              'joined_at': '2026-09-02T10:00:00Z',
            },
          ],
          'POST /api/rooms/r-selin/read': noContent(),
        });

        await tapOn(tester, byId('M-CHAT-08.member.u-selin.more'));
        await tapOn(tester, byId('M-CHAT-08.menu.message'));
        expect(byId(ScreenIds.conversation), findsOneWidget);
      },
    );
  });

  group('M-CHAT-08 removed users', () {
    testWidgets('Allow to rejoin takes one off the list', (tester) async {
      final app = await openChat(tester, Paths.removedUsers('r-club'), {
        ...roomAnswers(),
        'GET /api/rooms/r-club/removals': [removal(chatUser('u-x', 'xavier'))],
        'DELETE /api/rooms/r-club/removals/u-x': noContent(),
      });

      expect(byId(ScreenIds.removedUsers), findsOneWidget);
      expect(find.text('xavier'), findsOneWidget);
      await tapOn(tester, byId('M-CHAT-08.removed-users.allow.u-x'));
      expect(app.to('/api/rooms/r-club/removals/u-x'), hasLength(1));
      expect(find.text('xavier'), findsNothing);
    });
  });

  group('M-CHAT-05 invite codes', () {
    testWidgets('shows the active code; Copy copies it; New code adds one', (
      tester,
    ) async {
      final copied = <String>[];
      tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
        SystemChannels.platform,
        (call) async {
          if (call.method == 'Clipboard.setData') {
            copied.add((call.arguments as Map)['text'] as String);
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
      final app = await openChat(tester, Paths.roomInvites('r-club'), {
        ...roomAnswers(),
        'GET /api/rooms/r-club/invites': [invite('K7QM2X9P')],
        'POST /api/rooms/r-club/invites': json(201, invite('ZZZZ1111')),
      });

      expect(byId(ScreenIds.invites), findsOneWidget);
      expect(find.text('K7QM-2X9P'), findsOneWidget);
      expect(find.text('Valid for 7 more days'), findsOneWidget);
      await tapOn(tester, byId('M-CHAT-05.code.k7qm2x9p.copy'));
      expect(copied, ['K7QM2X9P']);
      expect(find.text('Code copied'), findsOneWidget);

      await tapOn(tester, byId('M-CHAT-05.new-code'));
      expect(
        app.to('/api/rooms/r-club/invites').where((r) => r.method == 'POST'),
        hasLength(1),
      );
      expect(find.text('ZZZZ-1111'), findsOneWidget);
    });

    testWidgets('revoking asks first', (tester) async {
      final app = await openChat(tester, Paths.roomInvites('r-club'), {
        ...roomAnswers(),
        'GET /api/rooms/r-club/invites': [invite('K7QM2X9P')],
        'DELETE /api/rooms/r-club/invites/K7QM2X9P': noContent(),
      });

      await tapOn(tester, byId('M-CHAT-05.code.k7qm2x9p.revoke'));
      expect(
        find.text("People who haven't joined yet can't use it."),
        findsOneWidget,
      );
      await tapOn(tester, byId('M-CHAT-05.revoke.confirm'));
      expect(app.to('/api/rooms/r-club/invites/K7QM2X9P'), hasLength(1));
      expect(find.text('K7QM-2X9P'), findsNothing);
    });
  });
}
