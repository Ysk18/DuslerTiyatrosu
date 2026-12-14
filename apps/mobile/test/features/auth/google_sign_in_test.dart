import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:google_sign_in/google_sign_in.dart';
import 'package:solaris/app/router.dart';
import 'package:solaris/app/routes.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/session/google_auth.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';

import '../../support/accounts.dart';
import '../../support/app.dart';
import '../../support/google.dart';

const _welcome = ScreenIds.welcome;
const _create = ScreenIds.createAccount;
const _choose = ScreenIds.chooseUsername;

/// The API of a signed-out phone: [google] answers `POST /api/auth/google`.
Handler api({
  FutureOr<ResponseBody> Function(RequestOptions)? google,
  Map<String, FutureOr<ResponseBody> Function(RequestOptions)> routes =
      const {},
}) => (request) {
  final key = '${request.method} ${request.path}';
  if (key == 'POST /api/auth/google' && google != null) return google(request);
  final answer = routes[key];
  if (answer != null) return answer(request);
  return apiError(404, 'not_found');
};

Future<void> _tap(WidgetTester tester, String id) async {
  await tester.ensureVisible(byId(id));
  await tester.tap(byId(id));
  await tester.pumpAndSettle();
}

void main() {
  group('M-AUTH-01 Welcome with Google', () {
    testWidgets('without Google there is no Google button', (tester) async {
      await TestApp.pump(tester, handler: api());
      expect(byId(_welcome), findsOneWidget);
      expect(byId('$_welcome.google'), findsNothing);
      expect(find.textContaining('Google'), findsNothing);
    });

    testWidgets('Continue with Google comes first and signs in to Home', (
      tester,
    ) async {
      final google = FakeGoogle(['id-token-1']);
      final app = await TestApp.pump(
        tester,
        handler: api(google: (_) => json(200, googleTokenJson())),
        google: google,
      );
      expect(find.text('Continue with Google'), findsOneWidget);

      await _tap(tester, '$_welcome.google');

      expect(byId(ScreenIds.home), findsOneWidget);
      expect(TestApp.body(app.to('/api/auth/google').single), {
        'id_token': 'id-token-1',
      });
      expect((await app.store.read())?.refreshToken, 'refresh-1');
      expect(app.session.me?.username, 'ece');
    });

    testWidgets('M-AUTH-01.google-loading: the buttons wait for Google', (
      tester,
    ) async {
      final picker = Completer<String>();
      await TestApp.pump(
        tester,
        handler: api(google: (_) => json(200, googleTokenJson())),
        google: FakeGoogle([picker]),
      );

      await tester.tap(byId('$_welcome.google'));
      await tester.pump();
      expect(find.byType(CircularProgressIndicator), findsOneWidget);
      final logIn = tester.widget<ButtonStyleButton>(
        find.descendant(
          of: byId('$_welcome.log-in'),
          matching: find.byWidgetPredicate((w) => w is ButtonStyleButton),
        ),
      );
      expect(logIn.onPressed, isNull);

      picker.complete('t');
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.home), findsOneWidget);
    });

    testWidgets('M-AUTH-01.google-cancelled: a neutral note, nothing else', (
      tester,
    ) async {
      final app = await TestApp.pump(
        tester,
        handler: api(),
        google: FakeGoogle([GoogleFailure.cancelled]),
      );

      await _tap(tester, '$_welcome.google');

      expect(find.text('Google sign-in was cancelled.'), findsOneWidget);
      expect(byId('$_welcome.google-failed'), findsNothing);
      expect(app.to('/api/auth/google'), isEmpty);
      expect(byId(_welcome), findsOneWidget);
    });

    testWidgets('M-AUTH-01.google-failed when Google gives no token', (
      tester,
    ) async {
      await TestApp.pump(
        tester,
        handler: api(),
        google: FakeGoogle([GoogleFailure.failed]),
      );

      await _tap(tester, '$_welcome.google');

      expect(byId('$_welcome.google-failed'), findsOneWidget);
      expect(find.text("Couldn't sign in with Google"), findsOneWidget);
      expect(
        find.text(
          'Something went wrong on the way. Try again, or use your e-mail.',
        ),
        findsOneWidget,
      );
    });

    testWidgets('M-AUTH-01.google-failed when the API refuses the token', (
      tester,
    ) async {
      await TestApp.pump(
        tester,
        handler: api(google: (_) => apiError(401, 'unauthorized')),
        google: FakeGoogle(),
      );

      await _tap(tester, '$_welcome.google');

      expect(byId('$_welcome.google-failed'), findsOneWidget);
      expect(byId(_welcome), findsOneWidget);
    });

    testWidgets('an existing account Google cannot open is told to use its '
        'e-mail', (tester) async {
      await TestApp.pump(
        tester,
        handler: api(google: (_) => apiError(409, 'conflict')),
        google: FakeGoogle(),
      );

      await _tap(tester, '$_welcome.google');

      expect(
        find.text(
          "An account with this e-mail exists, and this Google account isn't "
          'connected to it. Log in with your e-mail.',
        ),
        findsOneWidget,
      );
    });

    testWidgets('an unexpected Google error is google-failed, and Google can '
        'be tried again', (tester) async {
      await TestApp.pump(
        tester,
        handler: api(google: (_) => json(200, googleTokenJson())),
        google: FakeGoogle([Exception('PlatformException'), 'google-id-token']),
      );

      await _tap(tester, '$_welcome.google');
      expect(byId('$_welcome.google-failed'), findsOneWidget);

      await _tap(tester, '$_welcome.google');
      expect(byId(ScreenIds.home), findsOneWidget);
    });

    testWidgets('a suspended account goes to M-AUTH-08', (tester) async {
      await TestApp.pump(
        tester,
        handler: api(google: (_) => apiError(403, 'account_suspended')),
        google: FakeGoogle(),
      );

      await _tap(tester, '$_welcome.google');

      expect(byId(ScreenIds.suspended), findsOneWidget);
    });
  });

  group('M-AUTH-06 Pick your username', () {
    Future<TestApp> firstSignIn(
      WidgetTester tester, {
      Map<String, FutureOr<ResponseBody> Function(RequestOptions)> routes =
          const {},
    }) async {
      final app = await TestApp.pump(
        tester,
        handler: api(
          google: (_) => json(
            200,
            googleTokenJson(
              created: true,
              user: meJson(
                username: 'ece_yilmaz',
                hasPassword: false,
                googleEmail: 'ece@gmail.test',
              ),
            ),
          ),
          routes: routes,
        ),
        google: FakeGoogle(),
      );
      await _tap(tester, '$_welcome.google');
      return app;
    }

    testWidgets('a first Google sign-in suggests the generated name', (
      tester,
    ) async {
      await firstSignIn(tester);

      expect(byId(_choose), findsOneWidget);
      expect(find.text('Pick your username'), findsOneWidget);
      expect(
        find.text(
          "It's how people find your cinema. Keep our suggestion or make it "
          'yours. You can change it later.',
        ),
        findsOneWidget,
      );
      final field = tester.widget<TextField>(
        find.descendant(
          of: byId('$_choose.username'),
          matching: find.byType(TextField),
        ),
      );
      expect(field.controller?.text, 'ece_yilmaz');
      expect(byId('$_choose.back'), findsNothing);
    });

    testWidgets('a suspension or leaving drops the username step', (
      tester,
    ) async {
      final app = await firstSignIn(tester);
      expect(app.session.choosingUsername, isTrue);
      await app.session.markSuspended();
      await tester.pumpAndSettle();
      expect(app.session.choosingUsername, isFalse);
    });

    testWidgets('signing out, or in with other tokens, drops the username '
        'step', (tester) async {
      final app = await firstSignIn(tester);
      await app.session.signOut();
      expect(app.session.choosingUsername, isFalse);
      await app.session.signIn(
        const Tokens(accessToken: 'access-2', refreshToken: 'refresh-2'),
      );
      expect(app.session.choosingUsername, isFalse);
    });

    testWidgets('keeping the suggestion goes on to Home', (tester) async {
      final app = await firstSignIn(tester);

      await _tap(tester, '$_choose.continue');

      expect(byId(ScreenIds.home), findsOneWidget);
      expect(app.to('/api/users/me/username'), isEmpty);
    });

    testWidgets('a new name is saved, then Home', (tester) async {
      final app = await firstSignIn(
        tester,
        routes: {
          'PATCH /api/users/me/username': (_) =>
              json(200, meJson(username: 'ece_films', hasPassword: false)),
        },
      );

      await tester.enterText(byId('$_choose.username'), 'ece_films');
      await _tap(tester, '$_choose.continue');

      expect(byId(ScreenIds.home), findsOneWidget);
      expect(TestApp.body(app.to('/api/users/me/username').single), {
        'username': 'ece_films',
      });
      expect(app.session.me?.username, 'ece_films');
    });

    testWidgets('a taken name stays here with the reason', (tester) async {
      await firstSignIn(
        tester,
        routes: {
          'PATCH /api/users/me/username': (_) => apiError(409, 'conflict'),
        },
      );

      await tester.enterText(byId('$_choose.username'), 'ece');
      await _tap(tester, '$_choose.continue');

      expect(byId(_choose), findsOneWidget);
      expect(find.text('That username is taken.'), findsOneWidget);
    });

    testWidgets('a returning Google user goes straight to Home', (
      tester,
    ) async {
      await TestApp.pump(
        tester,
        handler: api(google: (_) => json(200, googleTokenJson())),
        google: FakeGoogle(),
      );
      await _tap(tester, '$_welcome.google');
      expect(byId(_choose), findsNothing);
      expect(byId(ScreenIds.home), findsOneWidget);
    });
  });

  group('M-AUTH-02 Create account with Google', () {
    testWidgets('Google first, then "or with e-mail"; a new account picks a '
        'username', (tester) async {
      final app = await TestApp.pump(
        tester,
        handler: api(google: (_) => json(200, googleTokenJson(created: true))),
        google: FakeGoogle(['sign-up-token']),
      );
      await app.go(tester, Routes.createAccount);
      expect(find.text('or with e-mail'), findsOneWidget);

      await _tap(tester, '$_create.google');

      expect(byId(_choose), findsOneWidget);
      expect(TestApp.body(app.to('/api/auth/google').single), {
        'id_token': 'sign-up-token',
      });
    });

    testWidgets('without Google, only the e-mail form', (tester) async {
      final app = await TestApp.pump(tester, handler: api());
      await app.go(tester, Routes.createAccount);
      expect(byId('$_create.google'), findsNothing);
      expect(find.text('or with e-mail'), findsNothing);
    });

    testWidgets('M-AUTH-02.google-failed', (tester) async {
      final app = await TestApp.pump(
        tester,
        handler: api(google: (_) => apiError(500, 'internal')),
        google: FakeGoogle(),
      );
      await app.go(tester, Routes.createAccount);
      await _tap(tester, '$_create.google');
      expect(byId('$_create.google-failed'), findsOneWidget);
    });
  });

  group('GoogleAuth', () {
    test('a closed picker is a cancel; everything else a failure', () {
      expect(
        googleFailureOf(GoogleSignInExceptionCode.canceled),
        GoogleFailure.cancelled,
      );
      for (final code in [
        GoogleSignInExceptionCode.interrupted,
        GoogleSignInExceptionCode.clientConfigurationError,
        GoogleSignInExceptionCode.providerConfigurationError,
        GoogleSignInExceptionCode.uiUnavailable,
        GoogleSignInExceptionCode.unknownError,
      ]) {
        expect(googleFailureOf(code), GoogleFailure.failed, reason: '$code');
      }
    });

    test('the server client id is the web client id', () {
      expect(
        googleServerClientId,
        '819688777968-vcsf4hi9geh2q0ub4hsiq2mhmli9c3q2.apps.googleusercontent.com',
      );
    });

    test('after a first Google sign-in the router holds M-AUTH-06 until the '
        'name is chosen', () {
      String? choosing(String path) =>
          redirectFor(SessionStatus.signedIn, path, choosingUsername: true);
      expect(choosing(Routes.home), Routes.chooseUsername);
      expect(choosing(Routes.welcome), Routes.chooseUsername);
      expect(choosing(Routes.chooseUsername), isNull);
      expect(
        redirectFor(SessionStatus.signedIn, Routes.chooseUsername),
        Routes.home,
      );
      expect(
        redirectFor(SessionStatus.signedOut, Routes.chooseUsername),
        Routes.welcome,
      );
    });
  });
}
