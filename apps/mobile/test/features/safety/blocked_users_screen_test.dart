import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/routes.dart';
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
}) => {'items': items, 'page': number, 'has_more': more};

void main() {
  group('M-SAFETY-03 Blocked users', () {
    testWidgets('the settings hub opens Blocked users', (tester) async {
      await signedIn(
        tester,
        safetyApi({'GET $_list': (_) => json(200, page([]))}),
        at: Routes.settings,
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
        at: Routes.blockedUsers,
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
      expect(byId('$_id.row.reel-talk-99.unblock'), findsOneWidget);
      final mert = tester.getTopLeft(find.text('@mertkareler')).dy;
      final reel = tester.getTopLeft(find.text('@reel_talk_99')).dy;
      expect(mert, lessThan(reel));
    });

    testWidgets('loads the next page while there is more', (tester) async {
      final app = await signedIn(
        tester,
        safetyApi({
          'GET $_list': (request) => request.queryParameters['page'] == 2
              ? json(200, page([_spoiler], number: 2))
              : json(200, page([_mert], more: true)),
        }),
        at: Routes.blockedUsers,
      );
      expect(find.text('@mertkareler'), findsOneWidget);
      expect(find.text('@spoilerking'), findsOneWidget);
      expect(sent(app, 'GET', _list), hasLength(2));
    });

    testWidgets('empty: a hint where blocking lives (.empty)', (tester) async {
      await signedIn(
        tester,
        safetyApi({'GET $_list': (_) => json(200, page([]))}),
        at: Routes.blockedUsers,
      );
      expect(byId('$_id.empty'), findsOneWidget);
      expect(find.text('No one blocked'), findsOneWidget);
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
        at: Routes.blockedUsers,
      );
      await tapId(tester, '$_id.row.mertkareler.unblock');
      expect(byId('$_id.unblock-confirmation'), findsOneWidget);
      expect(find.text('Unblock @mertkareler?'), findsOneWidget);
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
        at: Routes.blockedUsers,
      );
      await tapId(tester, '$_id.row.mertkareler.unblock');
      await tapId(tester, '$_id.unblock-cancel');
      expect(sent(app, 'DELETE', '$_list/${_mert['id']}'), isEmpty);
      expect(find.text('@mertkareler'), findsOneWidget);
    });

    testWidgets('a failed unblock keeps the row and says why', (tester) async {
      await signedIn(
        tester,
        safetyApi({
          'GET $_list': (_) => json(200, page([_mert])),
          'DELETE $_list/${_mert['id']}': offline,
        }),
        at: Routes.blockedUsers,
      );
      await tapId(tester, '$_id.row.mertkareler.unblock');
      await tapId(tester, '$_id.unblock-confirm');
      expect(find.text('@mertkareler'), findsOneWidget);
      expect(
        find.text(
          "Couldn't reach Solaris. Check your connection and try again.",
        ),
        findsOneWidget,
      );
    });

    testWidgets('a failed load offers to try again', (tester) async {
      var fail = true;
      await signedIn(
        tester,
        safetyApi({
          'GET $_list': (_) =>
              fail ? apiError(500, 'internal') : json(200, page([_mert])),
        }),
        at: Routes.blockedUsers,
      );
      expect(byId('$_id.try-again'), findsOneWidget);
      fail = false;
      await tapId(tester, '$_id.try-again');
      expect(find.text('@mertkareler'), findsOneWidget);
    });
  });
}
