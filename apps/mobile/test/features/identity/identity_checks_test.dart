import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';

import '../../support/accounts.dart';
import '../../support/app.dart';

// BG-ID-01 username availability and BG-ID-02 password strength while typing (M-AUTH-02,
// M-ACCOUNT-02, M-ACCOUNT-03), as the web's `checks.ts` shows them.

const _create = ScreenIds.createAccount;
const _username = ScreenIds.changeUsername;
const _password = ScreenIds.changePassword;

Map<String, Object?> _availability(bool available, [String? reason]) => {
  'available': available,
  'reason': reason,
};

Map<String, Object?> _strength(int score, {bool ok = false, String? reason}) =>
    {'score': score, 'ok': ok, 'reason': reason};

/// Answers by `METHOD /path`; `GET /api/auth/me` is the signed-in account; the rest is 404.
Handler _api(Map<String, ResponseBody Function(RequestOptions)> routes) =>
    (request) {
      final key = '${request.method} ${request.path}';
      final answer = routes[key];
      if (answer != null) return answer(request);
      if (key == 'GET /api/auth/me') return json(200, meJson());
      return apiError(404, 'not_found');
    };

Future<TestApp> _openCreateAccount(WidgetTester tester, Handler handler) async {
  final app = await TestApp.pump(tester, handler: handler);
  await tester.tap(byId('${ScreenIds.welcome}.create-account'));
  await tester.pumpAndSettle();
  return app;
}

void main() {
  group('M-AUTH-02 username availability (BG-ID-01)', () {
    testWidgets(
      'M-AUTH-02.username-checking, then Available 400 ms after typing stops',
      (tester) async {
        final app = await _openCreateAccount(
          tester,
          _api({
            'GET /api/users/username-available': (_) =>
                json(200, _availability(true)),
          }),
        );
        await tester.enterText(byId('$_create.username'), 'ece_y');
        await tester.pump();
        expect(byId('$_create.username-checking'), findsOneWidget);
        expect(find.text('Checking availability…'), findsOneWidget);
        expect(app.to('/api/users/username-available'), isEmpty);

        await tester.pump(const Duration(milliseconds: 400));
        await tester.pumpAndSettle();
        final asked = app.to('/api/users/username-available').single;
        expect(asked.queryParameters['username'], 'ece_y');
        expect(byId('$_create.username-checking'), findsNothing);
        expect(byId('$_create.username-available'), findsOneWidget);
        expect(find.text('Available'), findsOneWidget);
      },
    );

    testWidgets('a taken name says so under the field before submit', (
      tester,
    ) async {
      final app = await _openCreateAccount(
        tester,
        _api({
          'GET /api/users/username-available': (_) =>
              json(200, _availability(false, 'taken')),
        }),
      );
      await tester.enterText(byId('$_create.username'), 'ada');
      await tester.pump(const Duration(milliseconds: 400));
      await tester.pumpAndSettle();
      expect(byId('$_create.username.error'), findsOneWidget);
      expect(find.text('That username is taken.'), findsOneWidget);
      expect(app.to('/api/auth/register'), isEmpty);
    });

    testWidgets('a reserved name says it is not available', (tester) async {
      await _openCreateAccount(
        tester,
        _api({
          'GET /api/users/username-available': (_) =>
              json(200, _availability(false, 'reserved')),
        }),
      );
      await tester.enterText(byId('$_create.username'), 'admin');
      await tester.pump(const Duration(milliseconds: 400));
      await tester.pumpAndSettle();
      expect(find.text('That username is not available.'), findsOneWidget);
    });

    testWidgets(
      'a name the client rule refuses is not asked; a failed check shows nothing',
      (tester) async {
        final app = await _openCreateAccount(
          tester,
          _api({
            'GET /api/users/username-available': (_) =>
                apiError(500, 'internal'),
          }),
        );
        await tester.enterText(byId('$_create.username'), 'e!');
        await tester.pump(const Duration(milliseconds: 400));
        await tester.pumpAndSettle();
        expect(app.to('/api/users/username-available'), isEmpty);
        expect(byId('$_create.username-checking'), findsNothing);

        await tester.enterText(byId('$_create.username'), 'ecewatches');
        await tester.pump(const Duration(milliseconds: 400));
        await tester.pumpAndSettle();
        expect(app.to('/api/users/username-available'), hasLength(1));
        expect(byId('$_create.username-checking'), findsNothing);
        expect(byId('$_create.username-available'), findsNothing);
        expect(byId('$_create.username.error'), findsNothing);
      },
    );
  });

  group('M-AUTH-02 password strength (BG-ID-02)', () {
    testWidgets(
      'the meter shows the score, "STRONG · 4/4" and Strong password',
      (tester) async {
        final app = await _openCreateAccount(
          tester,
          _api({
            'POST /api/auth/password-strength': (_) =>
                json(200, _strength(4, ok: true)),
          }),
        );
        await tester.enterText(byId('$_create.email'), 'ece@solaris.test');
        await tester.enterText(byId('$_create.password'), 'quiet-harbour-47');
        await tester.pump(const Duration(milliseconds: 300));
        await tester.pumpAndSettle();

        final body = TestApp.body(app.to('/api/auth/password-strength').last);
        expect(body['password'], 'quiet-harbour-47');
        expect(body['email'], 'ece@solaris.test');
        expect(byId('$_create.password.strength'), findsOneWidget);
        expect(find.text('STRONG · 4/4'), findsOneWidget);
        expect(byId('$_create.password-ok'), findsOneWidget);
        expect(find.text('Strong password'), findsOneWidget);
      },
    );

    testWidgets(
      'a weak password shows the reason; Create account stays enabled',
      (tester) async {
        await _openCreateAccount(
          tester,
          _api({
            'POST /api/auth/password-strength': (_) => json(
              200,
              _strength(
                1,
                reason:
                    'this is a very common password. Add another word or two',
              ),
            ),
          }),
        );
        await tester.enterText(byId('$_create.password'), 'password123');
        await tester.pump(const Duration(milliseconds: 300));
        await tester.pumpAndSettle();
        expect(find.text('TOO WEAK · 1/4'), findsOneWidget);
        expect(byId('$_create.password-reason'), findsOneWidget);
        expect(
          find.text('This is a very common password. Add another word or two.'),
          findsOneWidget,
        );
        expect(
          find.text('Needs to be Good (3 of 4) or stronger'),
          findsOneWidget,
        );
      },
    );

    testWidgets(
      'an answer without a verdict (the placeholder) hides the meter and keeps the hint',
      (tester) async {
        await _openCreateAccount(
          tester,
          _api({
            'POST /api/auth/password-strength': (_) => json(200, _strength(0)),
          }),
        );
        await tester.enterText(byId('$_create.password'), 'quiet-harbour-47');
        await tester.pump(const Duration(milliseconds: 300));
        await tester.pumpAndSettle();
        expect(byId('$_create.password.strength'), findsNothing);
        expect(find.text('At least 10 characters.'), findsOneWidget);
      },
    );
  });

  group('M-ACCOUNT-02 username availability (BG-ID-01)', () {
    testWidgets('a new name is checked; the current one is not', (
      tester,
    ) async {
      final app = await TestApp.pump(
        tester,
        handler: _api({
          'GET /api/users/username-available': (_) =>
              json(200, _availability(true)),
        }),
        stored: storedTokens,
      );
      await app.go(tester, Paths.changeUsername);
      await tester.enterText(byId('$_username.username'), 'ece');
      await tester.pump(const Duration(milliseconds: 400));
      await tester.pumpAndSettle();
      expect(app.to('/api/users/username-available'), isEmpty);

      await tester.enterText(byId('$_username.username'), 'ece_films');
      await tester.pump();
      expect(byId('$_username.username-checking'), findsOneWidget);
      await tester.pump(const Duration(milliseconds: 400));
      await tester.pumpAndSettle();
      expect(byId('$_username.username-available'), findsOneWidget);
      expect(find.text('Lowercase a–z, 0–9 and _'), findsOneWidget);
    });

    testWidgets('a taken name says so before Save', (tester) async {
      final app = await TestApp.pump(
        tester,
        handler: _api({
          'GET /api/users/username-available': (_) =>
              json(200, _availability(false, 'taken')),
        }),
        stored: storedTokens,
      );
      await app.go(tester, Paths.changeUsername);
      await tester.enterText(byId('$_username.username'), 'ada');
      await tester.pump(const Duration(milliseconds: 400));
      await tester.pumpAndSettle();
      expect(byId('$_username.username.error'), findsOneWidget);
      expect(find.text('That username is taken.'), findsOneWidget);
    });
  });

  group('M-ACCOUNT-03 password strength (BG-ID-02)', () {
    testWidgets('"GOOD · 3/4" with the account as hints', (tester) async {
      final app = await TestApp.pump(
        tester,
        handler: _api({
          'POST /api/auth/password-strength': (_) =>
              json(200, _strength(3, ok: true)),
        }),
        stored: storedTokens,
      );
      await app.go(tester, Paths.account);
      await app.go(tester, Paths.changePassword);
      await tester.enterText(
        byId('$_password.new-password'),
        'quiet-harbour-47',
      );
      await tester.pump(const Duration(milliseconds: 300));
      await tester.pumpAndSettle();
      final body = TestApp.body(app.to('/api/auth/password-strength').last);
      expect(body['email'], 'ece@solaris.test');
      expect(body['username'], 'ece');
      expect(find.text('GOOD · 3/4'), findsOneWidget);
      expect(byId('$_password.password-ok'), findsOneWidget);
      expect(find.text('Good password'), findsOneWidget);
    });
  });
}
