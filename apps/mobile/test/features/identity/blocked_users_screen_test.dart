import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';

import '../../support/app.dart';
import '../../support/safety.dart';

const _id = ScreenIds.blockedUsers;
const _list = '/api/users/me/blocks';

Map<String, Object?> blocked(String username, String id, String at) => {
  'id': id,
  'username': username,
  'blocked_at': at,
};

final _mert = blocked(
  'mertkareler',
  '0193a5d2-0000-7000-8000-00000000000a',
  '2026-11-03T10:00:00Z',
);
final _spoiler = blocked(
  'spoilerking',
  '0193a5d2-0000-7000-8000-00000000000b',
  '2026-10-21T10:00:00Z',
);
final _reel = blocked(
  'reel_talk_99',
  '0193a5d2-0000-7000-8000-00000000000c',
  '2026-09-02T10:00:00Z',
);

Map<String, Object?> page(
  List<Map<String, Object?>> items, {
  int number = 1,
  bool more = false,
}) => {'total': 0, 'items': items, 'page': number, 'has_more': more};

void main() {
  group('M-SAFETY-03 Blocked users', () {
    testWidgets('the settings hub opens Blocked users', (tester) async {
      await signedIn(
        tester,
        safetyApi({'GET $_list': (_) => json(200, page([]))}),
        at: Paths.settings,
      );
      await tapId(tester, '${ScreenIds.settings}.blocked-users');
      expect(byId(_id), findsOneWidget);
    });

    testWidgets('lists username and blocked date, newest first', (
      tester,
    ) async {
      await signedIn(
        tester,
        safetyApi({
          'GET $_list': (_) => json(200, page([_mert, _spoiler, _reel])),
        }),
        at: Paths.blockedUsers,
      );
      expect(
        find.text(
          "People you block can't see your cinema, reviews or messages, and you won't see "
          "theirs. They aren't told.",
        ),
        findsOneWidget,
      );
      expect(find.text('@mertkareler'), findsOneWidget);
      expect(find.text('Blocked 3 Nov 2026'), findsOneWidget);
      expect(find.text('@reel_talk_99'), findsOneWidget);
      // Rows are keyed by user id: usernames like `_abc` or `a__b` make no valid test id.
      expect(byId('$_id.row.${_reel['id']}.unblock'), findsOneWidget);
      final mert = tester.getTopLeft(find.text('@mertkareler')).dy;
      final reel = tester.getTopLeft(find.text('@reel_talk_99')).dy;
      expect(mert, lessThan(reel));
    });

    testWidgets('loads the next page while there is more', (tester) async {
      // Pages hold 50 users (identity spec, "Blocks, privacy levels and suspensions"); the list asks for page 2 at its end.
      final first = [
        _mert,
        for (var i = 1; i < 50; i++)
          blocked(
            'user$i',
            '0193a5d2-0000-7000-8000-${i.toString().padLeft(12, '0')}',
            '2026-11-01T10:00:00Z',
          ),
      ];
      final app = await signedIn(
        tester,
        safetyApi({
          'GET $_list': (request) => request.queryParameters['page'] == 2
              ? json(200, page([_spoiler], number: 2))
              : json(200, page(first, more: true)),
        }),
        at: Paths.blockedUsers,
      );
      expect(find.text('@mertkareler'), findsOneWidget);
      await tester.scrollUntilVisible(
        find.text('@spoilerking'),
        500,
        scrollable: find.byType(Scrollable).last,
      );
      expect(find.text('@spoilerking'), findsOneWidget);
      expect(sent(app, 'GET', _list).map((r) => r.queryParameters['page']), [
        1,
        2,
      ]);
    });

    testWidgets(
      'after an unblock the next page does not skip anyone (review #3)',
      (tester) async {
        // 51 blocks, 50 a page: the server pages what is still blocked.
        final all = [
          for (var i = 0; i < 51; i++)
            blocked(
              'user$i',
              '0193a5d2-0000-7000-8000-${i.toString().padLeft(12, '0')}',
              '2026-11-03T10:00:00Z',
            ),
        ];
        final removed = <String>{};
        ResponseBody answer(RequestOptions request) {
          final left = all.where((u) => !removed.contains(u['id'])).toList();
          final number = request.queryParameters['page'] as int? ?? 1;
          final start = (number - 1) * 50;
          final items = left.skip(start).take(50).toList();
          return json(
            200,
            page(items, number: number, more: left.length > start + 50),
          );
        }

        final first = all.first['id']! as String;
        await signedIn(
          tester,
          safetyApi({
            'GET $_list': answer,
            'DELETE $_list/$first': (_) {
              removed.add(first);
              return noContent();
            },
          }),
          at: Paths.blockedUsers,
        );
        await tapId(tester, '$_id.row.$first.unblock');
        await tapId(tester, '$_id.unblock-confirm');

        await tester.scrollUntilVisible(
          find.text('@user50'),
          500,
          scrollable: find.byType(Scrollable).last,
        );
        expect(find.text('@user50'), findsOneWidget);
      },
    );

    testWidgets('Unblock cannot be asked twice while it runs', (tester) async {
      final answer = Completer<void>();
      final mertId = _mert['id']! as String;
      final app = await signedIn(
        tester,
        safetyApi({
          'GET $_list': (_) => json(200, page([_mert])),
          'DELETE $_list/$mertId': (_) async {
            await answer.future;
            return noContent();
          },
        }),
        at: Paths.blockedUsers,
      );
      await tapId(tester, '$_id.row.$mertId.unblock');
      await tester.tap(byId('$_id.unblock-confirm'));
      await tester.pump(const Duration(milliseconds: 500));
      await tester.tap(byId('$_id.row.$mertId.unblock'));
      await tester.pump(const Duration(milliseconds: 500));
      expect(byId('$_id.unblock-confirmation'), findsNothing);

      answer.complete();
      await tester.pumpAndSettle();
      expect(sent(app, 'DELETE', '$_list/$mertId'), hasLength(1));
    });

    testWidgets('empty: a hint where blocking lives (.empty)', (tester) async {
      await signedIn(
        tester,
        safetyApi({'GET $_list': (_) => json(200, page([]))}),
        at: Paths.blockedUsers,
      );
      expect(byId('$_id.empty'), findsOneWidget);
      // The same words as the web (W-SAFETY-01, #146).
      expect(findText("You haven't blocked anyone."), findsOneWidget);
      expect(
        find.text(
          'If someone bothers you, you can block them from their cinema or from a message.',
        ),
        findsOneWidget,
      );
    });

    testWidgets('Unblock asks, sends DELETE, the row leaves (.unblocked)', (
      tester,
    ) async {
      final mertId = _mert['id']! as String;
      final app = await signedIn(
        tester,
        safetyApi({
          'GET $_list': (_) => json(200, page([_mert, _spoiler])),
          'DELETE $_list/$mertId': (_) => noContent(),
        }),
        at: Paths.blockedUsers,
      );
      await tapId(tester, '$_id.row.${_mert['id']}.unblock');
      expect(byId('$_id.unblock-confirmation'), findsOneWidget);
      expect(findText('Unblock @mertkareler?'), findsOneWidget);
      expect(
        find.text(
          "They'll be able to find your cinema and contact you again, as your privacy "
          'settings allow.',
        ),
        findsOneWidget,
      );

      await tapId(tester, '$_id.unblock-confirm');
      expect(sent(app, 'DELETE', '$_list/$mertId'), hasLength(1));
      expect(find.text('@mertkareler'), findsNothing);
      expect(find.text('@spoilerking'), findsOneWidget);
      expect(find.text('@mertkareler is unblocked'), findsOneWidget);
    });

    testWidgets('Cancel keeps the block', (tester) async {
      final app = await signedIn(
        tester,
        safetyApi({
          'GET $_list': (_) => json(200, page([_mert])),
        }),
        at: Paths.blockedUsers,
      );
      await tapId(tester, '$_id.row.${_mert['id']}.unblock');
      await tapId(tester, '$_id.unblock-cancel');
      expect(sent(app, 'DELETE', '$_list/${_mert['id']}'), isEmpty);
      expect(find.text('@mertkareler'), findsOneWidget);
    });

    testWidgets('a failed unblock keeps the row, worded as on the web', (
      tester,
    ) async {
      await signedIn(
        tester,
        safetyApi({
          'GET $_list': (_) => json(200, page([_mert])),
          'DELETE $_list/${_mert['id']}': offline,
        }),
        at: Paths.blockedUsers,
      );
      await tapId(tester, '$_id.row.${_mert['id']}.unblock');
      await tapId(tester, '$_id.unblock-confirm');
      expect(find.text('@mertkareler'), findsOneWidget);
      expect(find.text("Couldn't send. Try again."), findsOneWidget);
    });

    testWidgets('a failed load offers to try again', (tester) async {
      var fail = true;
      await signedIn(
        tester,
        safetyApi({
          'GET $_list': (_) =>
              fail ? apiError(500, 'internal') : json(200, page([_mert])),
        }),
        at: Paths.blockedUsers,
      );
      // C-ERROR-STATE names its button `<id>.retry`.
      expect(byId('$_id.load-failed.retry'), findsOneWidget);
      fail = false;
      await tapId(tester, '$_id.load-failed.retry');
      expect(find.text('@mertkareler'), findsOneWidget);
    });
  });
}
