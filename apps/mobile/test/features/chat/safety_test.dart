import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/screen_ids.dart';

import '../../core/api/fake_http.dart';
import 'chat_kit.dart';

// Report and Block in chat (FR-02.11): the sheets are the safety area's (M-SAFETY-01,
// M-SAFETY-02); these tests check where the chat screens offer them and what they leave.

const _room = '/api/rooms/$roomId';
const _id = ScreenIds.room;
const _report = ScreenIds.reportSheet;
const _block = ScreenIds.blockSheet;

final _denizId = deniz['id']! as String;
final _selinId = selin['id']! as String;

Map<String, Object?> _base({
  Object? room,
  List<Object?> history = const [],
  Map<String, Object?> more = const {},
}) => {
  'GET $_room': room ?? details(role: 'member'),
  'GET /api/auth/me': meAnswer(),
  'GET $_room/messages': history,
  'POST $_room/read': json(204, {}),
  ...more,
};

Future<void> _tap(WidgetTester tester, String id) async {
  await tester.ensureVisible(byId(id));
  await tester.pumpAndSettle();
  await tester.tap(byId(id));
  await tester.pumpAndSettle();
}

Future<void> _longPress(WidgetTester tester, String text) async {
  await tester.longPress(find.text(text));
  await tester.pumpAndSettle();
}

void main() {
  group('M-CHAT-10 message long-press', () {
    testWidgets("Report and Block are on someone else's message only", (
      tester,
    ) async {
      await pumpChat(
        tester,
        '/rooms/$roomId',
        answers(
          _base(
            history: [
              message('m2', deniz, 'Voting is open.'),
              message('m1', me, 'See you at nine.'),
            ],
          ),
        ),
      );

      await _longPress(tester, 'See you at nine.');
      expect(byId('$_id.report'), findsNothing);
      expect(byId('$_id.block'), findsNothing);
      await tester.tapAt(const Offset(10, 10));
      await tester.pumpAndSettle();

      await _longPress(tester, 'Voting is open.');
      expect(byId('$_id.report'), findsOneWidget);
      expect(find.text('Block @deniz'), findsOneWidget);
    });

    testWidgets('a message is reported with the room it is in', (tester) async {
      final adapter = await pumpChat(
        tester,
        '/rooms/$roomId',
        answers(
          _base(
            history: [message('m2', deniz, 'Voting is open.')],
            more: {'POST /api/reports': noContent},
          ),
        ),
      );

      await _longPress(tester, 'Voting is open.');
      await _tap(tester, '$_id.report');
      expect(find.text('Report message'), findsOneWidget);
      expect(find.text('In Slow Cinema Club'), findsOneWidget);
      await _tap(tester, '$_report.reason.harassment');
      await _tap(tester, '$_report.send');

      final report = adapter.requests.singleWhere(
        (r) => r.method == 'POST' && r.path == '/api/reports',
      );
      expect(bodyOf(report), {
        'target': {'kind': 'message', 'id': 'm2'},
        'reason': 'harassment',
      });
      expect(find.text('Also block @deniz'), findsOneWidget);
    });

    testWidgets('blocking an author drops their messages', (tester) async {
      final adapter = await pumpChat(
        tester,
        '/rooms/$roomId',
        answers(
          _base(
            history: [
              message('m3', deniz, 'Voting is open.'),
              message('m2', selin, 'I vote Aftersun.'),
              message('m1', deniz, 'Friday at nine?'),
            ],
            more: {'PUT /api/users/me/blocks/$_denizId': noContent},
          ),
        ),
      );

      await _longPress(tester, 'Voting is open.');
      await _tap(tester, '$_id.block');
      expect(find.text('Block @deniz?'), findsOneWidget);
      await _tap(tester, '$_block.block');

      expect(writes(adapter), contains('PUT /api/users/me/blocks/$_denizId'));
      expect(find.text('@deniz is blocked'), findsOneWidget);
      expect(find.text('Voting is open.'), findsNothing);
      expect(find.text('Friday at nine?'), findsNothing);
      expect(find.text('I vote Aftersun.'), findsOneWidget);
    });

    testWidgets('"Also block" after a report drops the messages too', (
      tester,
    ) async {
      await pumpChat(
        tester,
        '/rooms/$roomId',
        answers(
          _base(
            history: [
              message('m2', selin, 'I vote Aftersun.'),
              message('m1', deniz, 'Voting is open.'),
            ],
            more: {
              'POST /api/reports': noContent,
              'PUT /api/users/me/blocks/$_selinId': noContent,
            },
          ),
        ),
      );

      await _longPress(tester, 'I vote Aftersun.');
      await _tap(tester, '$_id.report');
      await _tap(tester, '$_report.reason.spam');
      await _tap(tester, '$_report.send');
      await _tap(tester, '$_report.also-block');
      await _tap(tester, '$_block.block');

      expect(find.text('I vote Aftersun.'), findsNothing);
      expect(find.text('Voting is open.'), findsOneWidget);
    });
  });

  group('M-CHAT-09 private conversation', () {
    Map<String, Object?> conversation(Map<String, Object?> more) => _base(
      room: details(kind: 'direct'),
      history: [message('d1', selin, 'Did you finish it?')],
      more: {
        'GET $_room/members': [member(me, 'member'), member(selin, 'member')],
        ...more,
      },
    );

    testWidgets('the ⋯ reports the other person as a user', (tester) async {
      final adapter = await pumpChat(
        tester,
        '/rooms/$roomId',
        answers(conversation({'POST /api/reports': noContent})),
      );
      const more = '${ScreenIds.conversation}.more';

      await _tap(tester, more);
      expect(find.text('Report @selin'), findsOneWidget);
      expect(find.text('Block @selin'), findsOneWidget);
      await _tap(tester, '$more.report');
      await _tap(tester, '$_report.reason.spam');
      await _tap(tester, '$_report.send');

      final report = adapter.requests.singleWhere(
        (r) => r.method == 'POST' && r.path == '/api/reports',
      );
      expect(bodyOf(report)['target'], {'kind': 'user', 'id': _selinId});
    });

    testWidgets('blocking the other person closes the conversation', (
      tester,
    ) async {
      await pumpChat(
        tester,
        '/rooms/$roomId',
        answers(
          conversation({
            'PUT /api/users/me/blocks/$_selinId': noContent,
            'GET /api/rooms/mine': <Object?>[],
          }),
        ),
      );
      const more = '${ScreenIds.conversation}.more';

      await _tap(tester, more);
      await _tap(tester, '$more.block');
      await _tap(tester, '$_block.block');

      expect(byId(ScreenIds.conversation), findsNothing);
      expect(byId(ScreenIds.rooms), findsOneWidget);
    });
  });

  group('M-CHAT-07 room info', () {
    const id = ScreenIds.roomInfo;

    Map<String, Object?> info(String role) => {
      'GET $_room': details(role: role, members: 3),
      'GET /api/auth/me': meAnswer(),
      'GET $_room/members': [
        member(deniz, 'owner'),
        member(me, role),
        member(selin, 'member'),
      ],
      'GET $_room/invites': <Object?>[],
      'GET $_room/removals': <Object?>[],
      'POST /api/reports': noContent,
    };

    testWidgets('a member reports the room; rooms are never blocked', (
      tester,
    ) async {
      final adapter = await pumpChat(
        tester,
        '/rooms/$roomId/info',
        answers(info('member')),
      );

      await _tap(tester, '$id.report');
      expect(find.text('Report room'), findsWidgets);
      await _tap(tester, '$_report.reason.spam');
      await _tap(tester, '$_report.send');

      final report = adapter.requests.singleWhere(
        (r) => r.method == 'POST' && r.path == '/api/reports',
      );
      expect(bodyOf(report)['target'], {'kind': 'room', 'id': roomId});
      expect(byId('$_report.also-block'), findsNothing);
    });

    testWidgets('the owner is not offered to report their own room', (
      tester,
    ) async {
      await pumpChat(tester, '/rooms/$roomId/info', answers(info('owner')));

      expect(byId('$id.leave'), findsOneWidget);
      expect(byId('$id.report'), findsNothing);
    });
  });
}
