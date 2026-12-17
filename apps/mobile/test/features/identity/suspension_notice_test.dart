import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';

import '../../support/accounts.dart';
import '../../support/app.dart';
import '../../support/google.dart';

// BG-ID-04, UI-014: M-AUTH-08 asks `POST /api/auth/suspension` once with what proved the account
// and shows the reason and the end (M-AUTH-08.suspended-with-reason); without a notice it stays
// M-AUTH-08.suspended-no-reason.

const _id = ScreenIds.suspended;

Map<String, Object?> _notice({String? endsAt}) => {
  'reason': 'Repeated spoilers without spoiler tags in public rooms.',
  'starts_at': '2026-12-10T09:00:00Z',
  'ends_at': endsAt,
};

/// Answers by `METHOD /path`; the rest is 404.
Handler _api(Map<String, ResponseBody Function(RequestOptions)> routes) =>
    (request) {
      final answer = routes['${request.method} ${request.path}'];
      return answer == null ? apiError(404, 'not_found') : answer(request);
    };

void main() {
  testWidgets(
    'a refused log-in proves the account with its e-mail and password; reason and end show',
    (tester) async {
      final app = await TestApp.pump(
        tester,
        handler: _api({
          'POST /api/auth/login': (_) => apiError(403, 'account_suspended'),
          'POST /api/auth/suspension': (_) =>
              json(200, _notice(endsAt: '2026-12-20T12:00:00Z')),
        }),
      );
      await tester.tap(byId('${ScreenIds.welcome}.log-in'));
      await tester.pumpAndSettle();
      await tester.enterText(byId('${ScreenIds.logIn}.email'), 'ece@itu.tr');
      await tester.enterText(
        byId('${ScreenIds.logIn}.password'),
        'popcorn-and-tea',
      );
      await tester.tap(byId('${ScreenIds.logIn}.log-in'));
      await tester.pumpAndSettle();

      expect(byId(_id), findsOneWidget);
      final asked = app.to('/api/auth/suspension').single;
      expect(TestApp.body(asked), {
        'email': 'ece@itu.tr',
        'password': 'popcorn-and-tea',
      });
      expect(asked.headers['Authorization'], isNull);
      expect(byId('$_id.reason'), findsOneWidget);
      expect(find.text('REASON FROM THE SOLARIS TEAM'), findsOneWidget);
      expect(
        find.text('Repeated spoilers without spoiler tags in public rooms.'),
        findsOneWidget,
      );
      expect(find.text('Until 20 Dec 2026.'), findsOneWidget);
    },
  );

  testWidgets(
    'suspended while using the app: the stored refresh token is the proof, no end date',
    (tester) async {
      final app = await TestApp.pump(
        tester,
        handler: _api({
          'GET /api/auth/me': (_) => json(200, meJson()),
          'POST /api/auth/suspension': (_) => json(200, _notice()),
        }),
        stored: storedTokens,
      );
      await app.session.markSuspended();
      await tester.pumpAndSettle();

      expect(byId(_id), findsOneWidget);
      expect(await app.store.read(), isNull);
      expect(TestApp.body(app.to('/api/auth/suspension').single), {
        'refresh_token': 'refresh',
      });
      expect(find.text("Until it's lifted."), findsOneWidget);
      expect(byId('$_id.reason'), findsOneWidget);

      // Another refused request meanwhile asks nothing again.
      await app.session.markSuspended();
      await app.go(tester, Paths.suspended);
      expect(app.to('/api/auth/suspension'), hasLength(1));
      expect(byId('$_id.reason'), findsOneWidget);
    },
  );

  testWidgets('a refused Google sign-in proves the account with its ID token', (
    tester,
  ) async {
    final app = await TestApp.pump(
      tester,
      handler: _api({
        'POST /api/auth/google': (_) => apiError(403, 'account_suspended'),
        'POST /api/auth/suspension': (_) => json(200, _notice()),
      }),
      google: FakeGoogle(),
    );
    await tester.tap(byId('${ScreenIds.welcome}.google'));
    await tester.pumpAndSettle();

    expect(byId(_id), findsOneWidget);
    expect(TestApp.body(app.to('/api/auth/suspension').single), {
      'google_id_token': 'google-id-token',
    });
    expect(byId('$_id.reason'), findsOneWidget);
  });

  testWidgets('without a notice (404, the placeholder) no reason and no end', (
    tester,
  ) async {
    final app = await TestApp.pump(
      tester,
      handler: _api({'GET /api/auth/me': (_) => json(200, meJson())}),
      stored: storedTokens,
    );
    await app.session.markSuspended();
    await tester.pumpAndSettle();

    expect(app.to('/api/auth/suspension'), hasLength(1));
    expect(byId('$_id.reason'), findsNothing);
    expect(find.textContaining('Until'), findsNothing);
    expect(byId('$_id.log-out'), findsOneWidget);
  });

  testWidgets('after a restart there is no proof, so nothing is asked', (
    tester,
  ) async {
    // The first start's notice answers 404, so the restarted screen starts without one.
    final app = await TestApp.pump(
      tester,
      handler: _api({}),
      stored: storedTokens,
    );
    await app.session.markSuspended();
    await tester.pumpAndSettle();
    final restarted = await TestApp.pump(
      tester,
      handler: _api({'POST /api/auth/suspension': (_) => json(200, _notice())}),
      store: app.store,
    );
    expect(byId(_id), findsOneWidget);
    expect(restarted.to('/api/auth/suspension'), isEmpty);
    expect(byId('$_id.reason'), findsNothing);
  });
}
