import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:google_sign_in/google_sign_in.dart';
import 'package:solaris/app/router.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/session/google_auth.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/design/design.dart';

import '../../support/accounts.dart';

import 'package:solaris/features/identity/poster_wall.dart';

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
  group('M-AUTH-01 Welcome, the house lights', () {
    double darkness(WidgetTester tester) => tester
        .widgetList<FadeTransition>(
          find.descendant(
            of: byId(_welcome),
            matching: find.byWidgetPredicate(
              (widget) =>
                  widget is FadeTransition && widget.child is ColoredBox,
            ),
          ),
        )
        .single
        .opacity
        .value;

    testWidgets('come up over the poster wall, then all is still', (
      tester,
    ) async {
      final app = await TestApp.pump(tester, handler: api());
      expect(darkness(tester), 0);

      await app.go(tester, Paths.logIn);
      GoRouter.of(tester.element(find.byType(Scaffold).first))
          .go(Paths.welcome);
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 50));
      expect(darkness(tester), greaterThan(0.3));
      await tester.pumpAndSettle();
      expect(darkness(tester), 0);
    });

    testWidgets('are up from the start under reduced motion', (tester) async {
      tester.platformDispatcher.accessibilityFeaturesTestValue =
          const FakeAccessibilityFeatures(disableAnimations: true);
      addTearDown(
        tester.platformDispatcher.clearAccessibilityFeaturesTestValue,
      );
      final app = await TestApp.pump(tester, handler: api());
      await app.go(tester, Paths.logIn);
      GoRouter.of(tester.element(find.byType(Scaffold).first))
          .go(Paths.welcome);
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 1));
      expect(darkness(tester), 0);
    });
  });

  group('M-AUTH-01 Welcome, the poster wall', () {
    FutureOr<ResponseBody> films(RequestOptions _) => json(200, {
      'films': [
        for (var id = 1; id <= 20; id++)
          {
            'id': id,
            'title': 'Film $id',
            'original_title': 'Film $id',
            'poster_path': id == 4 ? null : '/p$id.jpg',
            'genres': <String>[],
            'directors': <Object>[],
          },
      ],
      'page': 1,
      'has_more': false,
      'total': 20,
    });
    final popular = {'GET /api/films': films};

    /// The wall drifts without an end, so nothing here may wait until it settles.
    Future<void> open(WidgetTester tester) async {
      final app = await TestApp.pump(
        tester,
        handler: api(routes: popular),
        settle: false,
      );
      for (var i = 0; i < 20; i++) {
        await tester.pump(const Duration(milliseconds: 100));
      }
      expect(app.to('/api/films'), hasLength(1));
    }

    double top(WidgetTester tester) => tester
        .getTopLeft(
          find
              .descendant(
                of: find.byType(PosterWall),
                matching: find.byType(Image),
              )
              .first,
        )
        .dy;

    testWidgets('drifts up with popular films, and credits TMDB', (
      tester,
    ) async {
      await open(tester);
      final shown = {
        for (final image in tester.widgetList<Image>(
          find.descendant(
            of: find.byType(PosterWall),
            matching: find.byType(Image),
          ),
        ))
          (image.image as NetworkImage).url,
      };
      expect(shown, hasLength(19));
      expect(find.textContaining('uses the TMDB API'), findsOneWidget);

      final before = top(tester);
      await tester.pump(const Duration(seconds: 2));
      expect(before - top(tester), closeTo(16, 2));
    });

    testWidgets('stands still under reduced motion', (tester) async {
      tester.platformDispatcher.accessibilityFeaturesTestValue =
          const FakeAccessibilityFeatures(disableAnimations: true);
      addTearDown(
        tester.platformDispatcher.clearAccessibilityFeaturesTestValue,
      );
      await open(tester);
      final before = top(tester);
      await tester.pump(const Duration(seconds: 2));
      expect(top(tester), before);
    });

    testWidgets('keeps its tiles when the films cannot be read', (
      tester,
    ) async {
      await TestApp.pump(tester, handler: api());
      expect(find.byType(PosterWall), findsOneWidget);
      expect(
        find.descendant(
          of: find.byType(PosterWall),
          matching: find.byType(Image),
        ),
        findsNothing,
      );
    });
  });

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
      // C-BUTTON (the foundation's `Button`) carries the test id inside it.
      final logIn = tester.widget<Button>(
        find.ancestor(
          of: byId('$_welcome.log-in'),
          matching: find.byType(Button),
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
      // UI-192: the note sits at the top (frame), never over the buttons.
      final note = tester.getRect(byId('$_welcome.google-cancelled'));
      for (final button in ['google', 'log-in', 'create-account']) {
        final rect = tester.getRect(byId('$_welcome.$button'));
        expect(note.overlaps(rect), isFalse, reason: button);
      }
      expect(
        note.top,
        lessThan(tester.getSize(find.byType(MaterialApp)).height / 3),
      );

      await tester.pump(const Duration(seconds: 5));
      await tester.pumpAndSettle();
      expect(find.text('Google sign-in was cancelled.'), findsNothing);
    });

    testWidgets('M-AUTH-01.google-failed: a 429 names the wait (UI-122)', (
      tester,
    ) async {
      await TestApp.pump(
        tester,
        handler: api(google: (_) => rateLimited(120)),
        google: FakeGoogle(['id-token-1']),
      );

      await _tap(tester, '$_welcome.google');

      expect(byId('$_welcome.google-failed'), findsOneWidget);
      expect(find.text('Too many attempts'), findsOneWidget);
      expect(find.text('Try again in 2 minutes.'), findsOneWidget);
      expect(find.textContaining('a moment'), findsNothing);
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
          "Google can't open an account with this e-mail here. Log in or sign up "
          'with your e-mail, then connect Google in Account.',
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
      expect(findText('Pick your username'), findsOneWidget);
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
      await app.go(tester, Paths.createAccount);
      expect(find.text('or with e-mail'), findsOneWidget);

      await _tap(tester, '$_create.google');

      expect(byId(_choose), findsOneWidget);
      expect(TestApp.body(app.to('/api/auth/google').single), {
        'id_token': 'sign-up-token',
      });
    });

    testWidgets('without Google, only the e-mail form', (tester) async {
      final app = await TestApp.pump(tester, handler: api());
      await app.go(tester, Paths.createAccount);
      expect(byId('$_create.google'), findsNothing);
      expect(find.text('or with e-mail'), findsNothing);
    });

    testWidgets('M-AUTH-02.google-failed', (tester) async {
      final app = await TestApp.pump(
        tester,
        handler: api(google: (_) => apiError(500, 'internal')),
        google: FakeGoogle(),
      );
      await app.go(tester, Paths.createAccount);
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
      expect(choosing(Paths.home), Paths.chooseUsername);
      expect(choosing(Paths.welcome), Paths.chooseUsername);
      expect(choosing(Paths.chooseUsername), isNull);
      expect(
        redirectFor(SessionStatus.signedIn, Paths.chooseUsername),
        Paths.home,
      );
      expect(
        redirectFor(SessionStatus.signedOut, Paths.chooseUsername),
        Paths.welcome,
      );
    });
  });
}
