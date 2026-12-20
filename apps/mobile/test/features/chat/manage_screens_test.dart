import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/screen_ids.dart';

import '../../core/api/fake_http.dart';
import 'chat_kit.dart';

const _room = '/api/rooms/$roomId';
final mert = user('00000000-0000-4000-8000-000000000004', 'mert');

/// Ece owns the room; Deniz is a room moderator; Selin and Mert are members.
List<Map<String, Object?>> _members() => [
  member(me, 'owner'),
  member(deniz, 'moderator'),
  member(selin, 'member'),
  member(mert, 'member'),
];

Map<String, Object?> _base({
  String role = 'owner',
  String kind = 'private',
  Object? members,
  Map<String, Object?> more = const {},
}) => {
  'GET $_room': details(role: role, kind: kind, members: 4),
  'GET /api/auth/me': meAnswer(),
  'GET $_room/members': members ?? _members(),
  'GET $_room/invites': [invite('K7Q2M9XA'), invite('P3WDTN8E', days: 2)],
  'GET $_room/removals': [
    removal(user('00000000-0000-4000-8000-0000000000f1', 'reel')),
  ],
  ...more,
};

/// A removed user as `/removals` answers them.
Map<String, Object?> removal(Map<String, Object?> user) => {
  'user': user,
  'removed_at': '2026-11-20T18:00:00Z',
};

void main() {
  group('M-CHAT-07 room info', () {
    const id = ScreenIds.roomInfo;

    testWidgets('the owner sees the room, its numbers and Edit', (
      tester,
    ) async {
      await pumpChat(tester, '/rooms/$roomId/info', answers(_base()));

      expect(byId(id), findsOneWidget);
      expect(find.text('Slow Cinema Club'), findsOneWidget);
      expect(find.text('Private · 4 / 100 members'), findsOneWidget);
      expect(find.text('You own this room'), findsOneWidget);
      expect(byId('$id.edit'), findsOneWidget);
      expect(
        find.descendant(of: byId('$id.members'), matching: find.text('4')),
        findsOneWidget,
      );
      expect(find.text('2 active'), findsOneWidget);
      expect(
        find.descendant(of: byId('$id.removed'), matching: find.text('1')),
        findsOneWidget,
      );
      expect(byId('$id.leave'), findsOneWidget);
    });

    testWidgets('a member sees no Edit, invite codes or removed users', (
      tester,
    ) async {
      final adapter = await pumpChat(
        tester,
        '/rooms/$roomId/info',
        answers(_base(role: 'member')),
      );

      expect(byId('$id.edit'), findsNothing);
      expect(byId('$id.invites'), findsNothing);
      expect(byId('$id.removed'), findsNothing);
      expect(byId('$id.members'), findsOneWidget);
      expect(find.text('You own this room'), findsNothing);
      // A member's screen does not ask for lists only moderators may read.
      expect(
        adapter.requests.map((r) => r.path),
        isNot(contains('$_room/invites')),
      );
    });

    testWidgets('a public room has no invite codes row', (tester) async {
      await pumpChat(
        tester,
        '/rooms/$roomId/info',
        answers(_base(kind: 'public')),
      );

      expect(find.text('Public · 4 / 100 members'), findsOneWidget);
      expect(byId('$id.invites'), findsNothing);
      expect(byId('$id.removed'), findsOneWidget);
    });

    testWidgets('a room the viewer cannot see is not found', (tester) async {
      await pumpChat(tester, '/rooms/$roomId/info', answers({}));

      expect(byId(ScreenIds.notFound), findsOneWidget);
    });

    testWidgets(
      'the owner leaving is told who becomes the owner, then sees the rooms',
      (tester) async {
        final adapter = await pumpChat(
          tester,
          '/rooms/$roomId/info',
          answers(_base(more: {'POST $_room/leave': noContent})),
        );

        await tester.tap(byId('$id.leave'));
        await tester.pumpAndSettle();
        expect(find.text('Leave Slow Cinema Club?'), findsOneWidget);
        expect(
          find.text(
            'deniz will become the owner, as the longest-standing room moderator.',
          ),
          findsOneWidget,
        );

        await tester.tap(byId('$id.leave-confirmation.confirm'));
        await tester.pumpAndSettle();
        expect(writes(adapter), ['POST $_room/leave']);
        expect(byId(ScreenIds.rooms), findsOneWidget);
      },
    );

    testWidgets('the last member is told the room closes', (tester) async {
      await pumpChat(
        tester,
        '/rooms/$roomId/info',
        answers(
          _base(
            members: [member(me, 'owner')],
            more: {'POST $_room/leave': noContent},
          ),
        ),
      );

      await tester.tap(byId('$id.leave'));
      await tester.pumpAndSettle();
      expect(find.text('The room will be closed.'), findsOneWidget);
      expect(find.text('Leave and close'), findsOneWidget);
    });

    testWidgets('cancelling the leave sends nothing', (tester) async {
      final adapter = await pumpChat(
        tester,
        '/rooms/$roomId/info',
        answers(_base(role: 'member')),
      );

      await tester.tap(byId('$id.leave'));
      await tester.pumpAndSettle();
      expect(find.text("You'll stop getting its messages."), findsOneWidget);
      await tester.tap(byId('$id.leave-confirmation.cancel'));
      await tester.pumpAndSettle();

      expect(writes(adapter), isEmpty);
      expect(byId(id), findsOneWidget);
    });

    testWidgets('the owner renames the room', (tester) async {
      Map<String, Object?>? sent;
      await pumpChat(
        tester,
        '/rooms/$roomId/info',
        answers(
          _base(
            more: {
              'PATCH $_room': (RequestOptions request) {
                sent = bodyOf(request);
                return json(200, {
                  ...details(role: 'owner', name: 'Slower Cinema Club'),
                  'description': 'Long takes only.',
                });
              },
            },
          ),
        ),
      );

      await tester.tap(byId('$id.edit'));
      await tester.pumpAndSettle();
      await tester.enterText(byId('$id.edit-name'), '  Slower Cinema Club ');
      await tester.enterText(byId('$id.edit-description'), 'Long takes only.');
      await tester.tap(byId('$id.save'));
      await tester.pumpAndSettle();

      expect(sent, {
        'name': 'Slower Cinema Club',
        'description': 'Long takes only.',
      });
      expect(find.text('Slower Cinema Club'), findsOneWidget);
      expect(find.text('Long takes only.'), findsOneWidget);
    });

    testWidgets('a refused name stays in the form with the reason', (
      tester,
    ) async {
      await pumpChat(
        tester,
        '/rooms/$roomId/info',
        answers(
          _base(
            more: {
              'PATCH $_room': apiError(
                422,
                'validation_failed',
                'It contains a blocked word.',
              ),
            },
          ),
        ),
      );

      await tester.tap(byId('$id.edit'));
      await tester.pumpAndSettle();
      await tester.enterText(byId('$id.edit-name'), 'Bad name');
      await tester.tap(byId('$id.save'));
      await tester.pumpAndSettle();

      expect(
        find.text("This name can't be used: It contains a blocked word."),
        findsOneWidget,
      );
      expect(byId('$id.save'), findsOneWidget);
    });

    testWidgets('a name under 3 characters is not sent', (tester) async {
      final adapter = await pumpChat(
        tester,
        '/rooms/$roomId/info',
        answers(_base()),
      );

      await tester.tap(byId('$id.edit'));
      await tester.pumpAndSettle();
      await tester.enterText(byId('$id.edit-name'), 'ab');
      await tester.tap(byId('$id.save'));
      await tester.pumpAndSettle();

      expect(find.text('A room name has 3 to 50 characters.'), findsOneWidget);
      expect(writes(adapter), isEmpty);
    });

    testWidgets('Members opens the member list', (tester) async {
      await pumpChat(tester, '/rooms/$roomId/info', answers(_base()));

      await tester.tap(byId('$id.members'));
      await tester.pumpAndSettle();

      expect(byId(ScreenIds.members), findsOneWidget);
    });
  });

  group('M-CHAT-08 members', () {
    const id = ScreenIds.members;

    testWidgets('members by role, me marked, actions on the others', (
      tester,
    ) async {
      await pumpChat(tester, '/rooms/$roomId/members', answers(_base()));

      expect(find.text('Members · 4'), findsOneWidget);
      expect(find.text('OWNER'), findsOneWidget);
      expect(find.text('ROOM MODERATORS · 1'), findsOneWidget);
      expect(find.text('MEMBERS · 2'), findsOneWidget);
      expect(find.text(' (you)'), findsOneWidget);
      expect(find.text('Room moderator'), findsOneWidget);
      expect(byId('$id.member.$meId.more'), findsNothing);
      expect(byId('$id.member.${deniz['id']}.more'), findsOneWidget);
      expect(byId('$id.member.${selin['id']}.more'), findsOneWidget);
    });

    testWidgets('a room moderator has actions on members only', (tester) async {
      await pumpChat(
        tester,
        '/rooms/$roomId/members',
        answers(
          _base(
            role: 'moderator',
            members: [
              member(selin, 'owner'),
              member(me, 'moderator'),
              member(deniz, 'moderator'),
              member(mert, 'member'),
            ],
          ),
        ),
      );

      expect(byId('$id.member.${selin['id']}.more'), findsNothing);
      expect(byId('$id.member.${deniz['id']}.more'), findsNothing);
      await tester.tap(byId('$id.member.${mert['id']}.more'));
      await tester.pumpAndSettle();
      expect(byId('$id.member.${mert['id']}.remove'), findsOneWidget);
      expect(byId('$id.member.${mert['id']}.appoint'), findsNothing);
    });

    testWidgets('a member sees the list without actions', (tester) async {
      await pumpChat(
        tester,
        '/rooms/$roomId/members',
        answers(_base(role: 'member')),
      );

      expect(find.byTooltip('Actions for mert'), findsNothing);
      expect(find.byTooltip('Actions for deniz'), findsNothing);
    });

    testWidgets('the owner appoints a room moderator and can undo it', (
      tester,
    ) async {
      final roles = <Object?>[];
      final adapter = await pumpChat(
        tester,
        '/rooms/$roomId/members',
        answers(
          _base(
            more: {
              'PUT $_room/members/${mert['id']}/role':
                  (RequestOptions request) {
                    roles.add(bodyOf(request)['role']);
                    return json(204, {});
                  },
            },
          ),
        ),
      );

      await tester.tap(byId('$id.member.${mert['id']}.more'));
      await tester.pumpAndSettle();
      await tester.tap(byId('$id.member.${mert['id']}.appoint'));
      await tester.pumpAndSettle();
      expect(find.text('mert is now a room moderator'), findsOneWidget);

      await tester.tap(find.text('Undo'));
      await tester.pumpAndSettle();
      expect(roles, ['moderator', 'member']);
      expect(writes(adapter), hasLength(2));
    });

    testWidgets('the owner makes a room moderator a member again', (
      tester,
    ) async {
      Object? role;
      await pumpChat(
        tester,
        '/rooms/$roomId/members',
        answers(
          _base(
            more: {
              'PUT $_room/members/${deniz['id']}/role':
                  (RequestOptions request) {
                    role = bodyOf(request)['role'];
                    return json(204, {});
                  },
            },
          ),
        ),
      );

      await tester.tap(byId('$id.member.${deniz['id']}.more'));
      await tester.pumpAndSettle();
      await tester.tap(byId('$id.member.${deniz['id']}.demote'));
      await tester.pumpAndSettle();

      expect(role, 'member');
      expect(find.text('deniz is a member again'), findsOneWidget);
    });

    testWidgets('removing asks first, then the list is read again', (
      tester,
    ) async {
      var members = _members();
      final adapter = await pumpChat(
        tester,
        '/rooms/$roomId/members',
        answers(
          _base(
            members: (RequestOptions _) => json(200, members),
            more: {
              'DELETE $_room/members/${selin['id']}': (RequestOptions _) {
                members = [
                  for (final m in members)
                    if ((m['user'] as Map)['id'] != selin['id']) m,
                ];
                return json(204, {});
              },
            },
          ),
        ),
      );

      await tester.tap(byId('$id.member.${selin['id']}.more'));
      await tester.pumpAndSettle();
      await tester.tap(byId('$id.member.${selin['id']}.remove'));
      await tester.pumpAndSettle();
      expect(find.text('Remove selin from Slow Cinema Club?'), findsOneWidget);
      expect(
        find.text("They can't rejoin until a moderator allows it."),
        findsOneWidget,
      );

      await tester.tap(byId('$id.remove-confirmation.confirm'));
      await tester.pumpAndSettle();
      expect(writes(adapter), ['DELETE $_room/members/${selin['id']}']);
      expect(find.text('Members · 3'), findsOneWidget);
      expect(find.text('selin was removed'), findsOneWidget);
    });
  });

  group('M-CHAT-08.removed-users', () {
    const id = ScreenIds.removedUsers;
    final reel = user('00000000-0000-4000-8000-0000000000f1', 'reel');

    testWidgets('Allow to rejoin lifts the removal', (tester) async {
      final adapter = await pumpChat(
        tester,
        '/rooms/$roomId/removed',
        answers(
          _base(more: {'DELETE $_room/removals/${reel['id']}': noContent}),
        ),
      );

      expect(byId(id), findsOneWidget);
      expect(find.text('REMOVED · 1'), findsOneWidget);
      await tester.tap(byId('$id.user.${reel['id']}.allow'));
      await tester.pumpAndSettle();

      expect(writes(adapter), ['DELETE $_room/removals/${reel['id']}']);
      expect(find.text('reel can join again'), findsOneWidget);
      expect(find.text('Nobody was removed'), findsOneWidget);
    });

    testWidgets('50 at a time, Show more reads the next page', (tester) async {
      List<Map<String, Object?>> page(int from, int count) => [
        for (var n = from; n < from + count; n++)
          removal(
            user(
              '00000000-0000-4000-8000-${n.toString().padLeft(12, '0')}',
              'user$n',
            ),
          ),
      ];
      await pumpChat(
        tester,
        '/rooms/$roomId/removed',
        answers(
          _base(
            more: {
              'GET $_room/removals': page(0, 50),
              'GET $_room/removals?page=1': page(50, 3),
            },
          ),
        ),
      );

      expect(find.text('REMOVED · 50+'), findsOneWidget);
      await tester.scrollUntilVisible(byId('$id.more'), 500);
      await tester.tap(byId('$id.more'));
      await tester.pumpAndSettle();

      expect(byId('$id.more'), findsNothing);
      await tester.scrollUntilVisible(find.text('user52'), 500);
      await tester.scrollUntilVisible(find.text('REMOVED · 53'), -500);
    });

    testWidgets('a member who is not a moderator gets not found', (
      tester,
    ) async {
      await pumpChat(
        tester,
        '/rooms/$roomId/removed',
        answers({'GET $_room': details()}),
      );

      expect(byId(ScreenIds.notFound), findsOneWidget);
    });
  });

  group('M-CHAT-05 invite codes', () {
    const id = ScreenIds.invites;
    const card = '$id.code.k7q2m9xa';

    testWidgets('the active codes, newest first, with the days left', (
      tester,
    ) async {
      await pumpChat(tester, '/rooms/$roomId/invites', answers(_base()));

      expect(byId(id), findsOneWidget);
      expect(
        find.text(
          'Anyone with an active code can join Slow Cinema Club. Codes last 7 days.',
        ),
        findsOneWidget,
      );
      expect(find.text('K7Q2-M9XA'), findsOneWidget);
      expect(find.text('Valid for 6 more days'), findsOneWidget);
      expect(find.text('Valid for 1 more day'), findsOneWidget);
      expect(
        tester.getTopLeft(byId(card)).dy,
        lessThan(tester.getTopLeft(byId('$id.code.p3wdtn8e')).dy),
      );
    });

    testWidgets('Copy puts the prepared message on the clipboard', (
      tester,
    ) async {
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
      await pumpChat(tester, '/rooms/$roomId/invites', answers(_base()));

      await tester.tap(byId('$card.copy'));
      await tester.pumpAndSettle();

      expect(
        copied,
        'Join "Slow Cinema Club" on Solaris: open Rooms, choose Join with code and enter K7Q2-M9XA.',
      );
      expect(find.text('Code copied'), findsOneWidget);
    });

    testWidgets('Share opens the system share sheet with the message', (
      tester,
    ) async {
      Object? shared;
      const channel = MethodChannel('dev.fluttercommunity.plus/share');
      tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(channel, (
        call,
      ) async {
        shared = (call.arguments as Map)['text'];
        return 'dev.fluttercommunity.plus/share/unavailable';
      });
      addTearDown(
        () => tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
          channel,
          null,
        ),
      );
      await pumpChat(tester, '/rooms/$roomId/invites', answers(_base()));

      await tester.tap(byId('$card.share'));
      await tester.pumpAndSettle();

      expect(
        shared,
        'Join "Slow Cinema Club" on Solaris: open Rooms, choose Join with code and enter K7Q2-M9XA.',
      );
    });

    testWidgets('Revoke asks first, then the code is gone', (tester) async {
      final adapter = await pumpChat(
        tester,
        '/rooms/$roomId/invites',
        answers(_base(more: {'DELETE $_room/invites/K7Q2M9XA': noContent})),
      );

      await tester.tap(byId('$card.revoke'));
      await tester.pumpAndSettle();
      expect(find.text('Revoke this code?'), findsOneWidget);
      expect(
        find.text("People who haven't joined yet can't use it."),
        findsOneWidget,
      );
      await tester.tap(byId('$id.revoke-confirmation.confirm'));
      await tester.pumpAndSettle();

      expect(writes(adapter), ['DELETE $_room/invites/K7Q2M9XA']);
      expect(find.text('K7Q2-M9XA'), findsNothing);
      expect(find.text('P3WD-TN8E'), findsOneWidget);
    });

    testWidgets('New code adds a code; the API says why when it refuses', (
      tester,
    ) async {
      var calls = 0;
      await pumpChat(
        tester,
        '/rooms/$roomId/invites',
        answers(
          _base(
            more: {
              'POST $_room/invites': (RequestOptions _) => ++calls == 1
                  ? json(201, invite('X2Y3Z4W5'))
                  : apiError(
                      409,
                      'conflict',
                      'A room has at most 10 active invite codes. Revoke one first.',
                    ),
            },
          ),
        ),
      );

      await tester.ensureVisible(byId('$id.new-code'));
      await tester.pumpAndSettle();
      await tester.tap(byId('$id.new-code'));
      await tester.pumpAndSettle();
      // The newest code comes first.
      await tester.scrollUntilVisible(find.text('X2Y3-Z4W5'), -300);

      await tester.scrollUntilVisible(byId('$id.new-code'), 300);
      await tester.ensureVisible(byId('$id.new-code'));
      await tester.pumpAndSettle();
      await tester.tap(byId('$id.new-code'));
      await tester.pumpAndSettle();
      expect(
        find.text(
          'A room has at most 10 active invite codes. Revoke one first.',
        ),
        findsOneWidget,
      );
    });

    testWidgets('no active codes: New code from the empty state', (
      tester,
    ) async {
      final adapter = await pumpChat(
        tester,
        '/rooms/$roomId/invites',
        answers(
          _base(
            more: {
              'GET $_room/invites': <Object?>[],
              'POST $_room/invites': (RequestOptions _) =>
                  json(201, invite('X2Y3Z4W5')),
            },
          ),
        ),
      );

      expect(find.text('No active codes'), findsOneWidget);
      await tester.tap(byId('$id.empty-action'));
      await tester.pumpAndSettle();

      expect(writes(adapter), ['POST $_room/invites']);
      expect(find.text('X2Y3-Z4W5'), findsOneWidget);
    });

    testWidgets('ten active codes: New code waits for a revoke', (
      tester,
    ) async {
      await pumpChat(
        tester,
        '/rooms/$roomId/invites',
        answers(
          _base(
            more: {
              'GET $_room/invites': [
                for (var n = 0; n < 10; n++)
                  invite('AAAAAAA${'BCDEFGHJKL'[n]}'),
              ],
            },
          ),
        ),
      );

      await tester.scrollUntilVisible(byId('$id.new-code'), 500);
      final button = tester.widget<TextButton>(
        find.descendant(
          of: byId('$id.new-code'),
          matching: find.byWidgetPredicate((w) => w is TextButton),
        ),
      );
      expect(button.onPressed, isNull);
    });
  });
}
