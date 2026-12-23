import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/safety/block_sheet.dart';

import '../support/app.dart';
import '../support/safety.dart';

const _id = ScreenIds.blockSheet;
const _deniz = '0193a5d2-0000-7000-8000-0000000000de';
const _path = '/api/users/me/blocks/$_deniz';

Future<BlockResult?> Function() _open(WidgetTester tester) {
  BlockResult? result;
  showBlockSheet(
    screenContext(tester),
    userId: _deniz,
    username: 'denizfilm',
  ).then((value) => result = value);
  return () async => result;
}

void main() {
  group('M-SAFETY-01 Block sheet', () {
    testWidgets('asks in plain words (.block-confirmation)', (tester) async {
      await signedIn(tester, safetyApi());
      _open(tester);
      await tester.pumpAndSettle();

      expect(byId(_id), findsOneWidget);
      expect(findText('Block @denizfilm?'), findsOneWidget);
      expect(
        findText(
          "They can't contact you or see your cinema while signed in, and you won't see "
          'theirs. In a group room, its owner and room moderators still see your messages '
          "there. They won't be told. You can unblock them later in Settings → Blocked users.",
        ),
        findsOneWidget,
      );
      expect(byId('$_id.block'), findsOneWidget);
      expect(byId('$_id.cancel'), findsOneWidget);
    });

    testWidgets('Block sends PUT, closes and says so', (tester) async {
      final app = await signedIn(
        tester,
        safetyApi({'PUT $_path': (_) => noContent()}),
      );
      final result = _open(tester);
      await tester.pumpAndSettle();
      await tapId(tester, '$_id.block');

      expect(sent(app, 'PUT', _path), hasLength(1));
      expect(byId(_id), findsNothing);
      expect(findText('@denizfilm is blocked'), findsOneWidget);
      expect(await result(), BlockResult.blocked);
    });

    testWidgets('a swipe cannot close the sheet while it blocks (review #2)', (
      tester,
    ) async {
      final answer = Completer<void>();
      await signedIn(
        tester,
        safetyApi({
          'PUT $_path': (_) async {
            await answer.future;
            return noContent();
          },
        }),
      );
      final result = _open(tester);
      await tester.pumpAndSettle();
      await tester.tap(byId('$_id.block'));
      await tester.pump();
      await tester.drag(byId(_id), const Offset(0, 600));
      await tester.pump(const Duration(milliseconds: 500));
      expect(byId(_id), findsOneWidget);

      answer.complete();
      await tester.pumpAndSettle();
      expect(await result(), BlockResult.blocked);
      expect(findText('@denizfilm is blocked'), findsOneWidget);
    });

    testWidgets('Cancel sends nothing', (tester) async {
      final app = await signedIn(tester, safetyApi());
      final result = _open(tester);
      await tester.pumpAndSettle();
      await tapId(tester, '$_id.cancel');

      expect(sent(app, 'PUT', _path), isEmpty);
      expect(byId(_id), findsNothing);
      expect(await result(), BlockResult.cancelled);
    });

    testWidgets('an account that is gone shows the one "not found" screen', (
      tester,
    ) async {
      await signedIn(
        tester,
        safetyApi({'PUT $_path': (_) => apiError(404, 'not_found')}),
      );
      final result = _open(tester);
      await tester.pumpAndSettle();
      await tapId(tester, '$_id.block');

      expect(byId(ScreenIds.notFound), findsOneWidget);
      // Never a word about blocking.
      expect(find.textContaining('blocked'), findsNothing);
      expect(await result(), BlockResult.notFound);

      await tapId(tester, '${ScreenIds.notFound}.go-back');
      expect(byId(ScreenIds.notFound), findsNothing);
    });

    testWidgets('429 counts down on the Block button', (tester) async {
      final app = await signedIn(
        tester,
        safetyApi({'PUT $_path': (_) => rateLimited(42)}),
      );
      _open(tester);
      await tester.pumpAndSettle();
      await tapId(tester, '$_id.block');

      expect(byId(_id), findsOneWidget);
      expect(findText('Try again in 0:42'), findsOneWidget);
      await tester.tap(byId('$_id.block'));
      await tester.pump();
      expect(sent(app, 'PUT', _path), hasLength(1));

      await tester.pump(const Duration(seconds: 43));
      expect(findText('Block'), findsOneWidget);
    });

    testWidgets('another failure keeps the sheet open, worded as on the web', (
      tester,
    ) async {
      await signedIn(tester, safetyApi({'PUT $_path': offline}));
      _open(tester);
      await tester.pumpAndSettle();
      await tapId(tester, '$_id.block');

      expect(byId(_id), findsOneWidget);
      expect(findText("Couldn't send. Try again."), findsOneWidget);
    });
  });
}
