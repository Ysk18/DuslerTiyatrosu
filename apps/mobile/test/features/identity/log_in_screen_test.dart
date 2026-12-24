import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';

import '../../support/accounts.dart';
import '../../support/app.dart';

const _id = ScreenIds.logIn;

/// Opens Log in from Welcome.
Future<TestApp> _openLogIn(WidgetTester tester, Handler handler) async {
  final app = await TestApp.pump(tester, handler: handler);
  await tester.tap(byId('${ScreenIds.welcome}.log-in'));
  await tester.pumpAndSettle();
  expect(byId(_id), findsOneWidget);
  return app;
}

Future<void> _fillAndSubmit(
  WidgetTester tester, {
  String email = 'ece@solaris.test',
  String password = 'popcorn-and-tea',
}) async {
  await tester.enterText(byId('$_id.email'), email);
  await tester.enterText(byId('$_id.password'), password);
  await tester.tap(byId('$_id.log-in'));
  await tester.pump();
}

void main() {
  testWidgets('M-AUTH-04: logging in stores the session and opens Home', (
    tester,
  ) async {
    final app = await _openLogIn(tester, (_) => json(200, tokenJson()));
    expect(find.text('Log in'), findsWidgets);
    expect(find.text('WELCOME BACK'), findsOneWidget);

    await _fillAndSubmit(tester);
    await tester.pumpAndSettle();

    final login = app.to('/api/auth/login').single;
    expect(TestApp.body(login), {
      'email': 'ece@solaris.test',
      'password': 'popcorn-and-tea',
    });
    expect(
      await app.store.read(),
      const Tokens(accessToken: 'access-1', refreshToken: 'refresh-1'),
    );
    expect(byId(ScreenIds.home), findsOneWidget);
  });

  testWidgets(
    'M-AUTH-04.wrong-e-mail-or-password: one message, the password is kept',
    (tester) async {
      final app = await _openLogIn(
        tester,
        (_) => apiError(401, 'unauthorized'),
      );
      await _fillAndSubmit(tester, password: 'wrong-password');
      await tester.pumpAndSettle();

      expect(byId('$_id.password.error'), findsOneWidget);
      // The design's state id (id-map.json), for the acceptance tests.
      expect(byId('$_id.wrong-e-mail-or-password'), findsOneWidget);
      expect(find.text('E-mail or password is incorrect.'), findsOneWidget);
      expect(find.text('wrong-password'), findsOneWidget);
      expect(app.session.status, SessionStatus.signedOut);
    },
  );

  testWidgets(
    'M-AUTH-04.e-mail-not-verified: resend leads to Check your inbox',
    (tester) async {
      final app = await _openLogIn(tester, (request) {
        if (request.path == '/api/auth/verify-email/resend') return accepted();
        return apiError(403, 'email_not_verified');
      });
      await _fillAndSubmit(tester);
      await tester.pumpAndSettle();

      expect(byId('$_id.e-mail-not-verified'), findsOneWidget);
      expect(find.text('Verify your e-mail first'), findsOneWidget);
      expect(find.text('We sent a link to ece@solaris.test.'), findsOneWidget);

      await tester.tap(byId('$_id.resend'));
      await tester.pumpAndSettle();

      expect(TestApp.body(app.to('/api/auth/verify-email/resend').single), {
        'email': 'ece@solaris.test',
      });
      expect(byId(ScreenIds.checkInbox), findsOneWidget);
      expect(find.textContaining('ece@solaris.test'), findsWidgets);
    },
  );

  testWidgets(
    'M-AUTH-04.too-many-attempts: the button counts down from Retry-After',
    (tester) async {
      final app = await _openLogIn(tester, (_) => rateLimited(42));
      await _fillAndSubmit(tester);
      await tester.pumpAndSettle();

      expect(byId('$_id.too-many-attempts'), findsOneWidget);
      expect(find.text('Too many attempts'), findsOneWidget);
      // UI-122: the banner names the same wait as the countdown.
      expect(find.text('Try again in 42 seconds.'), findsOneWidget);
      expect(find.textContaining('a moment'), findsNothing);
      expect(find.text('Try again in 0:42'), findsOneWidget);

      await tester.tap(byId('$_id.log-in'));
      await tester.pump();
      expect(app.to('/api/auth/login'), hasLength(1), reason: 'disabled');

      await tester.pump(const Duration(seconds: 2));
      expect(find.text('Try again in 0:40'), findsOneWidget);

      await tester.pump(const Duration(seconds: 40));
      expect(find.text('Log in'), findsWidgets);
      await tester.tap(byId('$_id.log-in'));
      await tester.pumpAndSettle();
      expect(app.to('/api/auth/login'), hasLength(2));
    },
  );

  testWidgets(
    'M-AUTH-04.too-many-attempts: a 15-minute lockout says 15 minutes (UI-122)',
    (tester) async {
      await _openLogIn(tester, (_) => rateLimited(897));
      await _fillAndSubmit(tester);
      await tester.pumpAndSettle();

      expect(find.text('Try again in 15 minutes.'), findsOneWidget);
      expect(find.text('Try again in 14:57'), findsOneWidget);
    },
  );

  testWidgets('M-AUTH-04.network-error: banner, typed values kept', (
    tester,
  ) async {
    await _openLogIn(tester, offline);
    await _fillAndSubmit(tester);
    await tester.pumpAndSettle();

    expect(byId('$_id.network-error'), findsOneWidget);
    expect(find.text('No connection'), findsOneWidget);
    expect(
      find.text("We couldn't reach Solaris. Check your network and try again."),
      findsOneWidget,
    );
    expect(find.text('Try again'), findsOneWidget);
    expect(find.text('ece@solaris.test'), findsOneWidget);
    expect(find.text('popcorn-and-tea'), findsOneWidget);
  });

  testWidgets(
    'M-AUTH-04.logging-in: fields are read-only and a second tap sends nothing',
    (tester) async {
      final answer = Completer<void>();
      final app = await _openLogIn(tester, (_) async {
        await answer.future;
        return json(200, tokenJson());
      });
      await _fillAndSubmit(tester);

      expect(find.text('Logging in'), findsOneWidget);
      final email = tester.widget<TextField>(
        find.descendant(
          of: byId('$_id.email'),
          matching: find.byType(TextField),
        ),
      );
      expect(email.readOnly, isTrue);

      await tester.tap(byId('$_id.log-in'));
      await tester.pump();

      answer.complete();
      await tester.pumpAndSettle();
      expect(app.to('/api/auth/login'), hasLength(1));
      expect(byId(ScreenIds.home), findsOneWidget);
    },
  );

  testWidgets('a malformed e-mail is caught before any request', (
    tester,
  ) async {
    final app = await _openLogIn(tester, (_) => json(200, tokenJson()));
    await _fillAndSubmit(tester, email: 'ece@itu');
    await tester.pumpAndSettle();

    expect(find.text('Enter an e-mail like name@example.com'), findsOneWidget);
    expect(app.to('/api/auth/login'), isEmpty);
  });

  testWidgets('the password can be shown and hidden', (tester) async {
    await _openLogIn(tester, (_) => json(200, tokenJson()));
    TextField field() => tester.widget<TextField>(
      find.descendant(
        of: byId('$_id.password'),
        matching: find.byType(TextField),
      ),
    );
    expect(field().obscureText, isTrue);
    // The foundation's password field has no test id on its toggle: find it by its label.
    await tester.tap(
      find.descendant(
        of: byId('$_id.password'),
        matching: find.byTooltip('Show password'),
      ),
    );
    await tester.pump();
    expect(field().obscureText, isFalse);
  });

  testWidgets('a suspended account is sent to M-AUTH-08', (tester) async {
    await _openLogIn(
      tester,
      (request) => request.path == '/api/auth/login'
          ? apiError(403, 'account_suspended')
          : apiError(404, 'not_found'),
    );
    await _fillAndSubmit(tester);
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.suspended), findsOneWidget);
  });

  testWidgets('Forgot password? and Create account are linked', (tester) async {
    await _openLogIn(tester, (_) => json(200, tokenJson()));
    await tester.enterText(byId('$_id.email'), 'ece@solaris.test');
    await tester.tap(byId('$_id.forgot-password'));
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.forgotPassword), findsOneWidget);
    // The e-mail typed on Log in is carried over.
    expect(find.text('ece@solaris.test'), findsOneWidget);

    await tester.pageBack();
    await tester.pumpAndSettle();
    await tester.tap(byId('$_id.create-account'));
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.createAccount), findsOneWidget);
  });

  testWidgets(
    'M-AUTH-04.session-expired: a rejected session lands here with the e-mail',
    (tester) async {
      final app = await TestApp.pump(
        tester,
        handler: (_) => json(200, tokenJson()),
      );
      await tester.tap(byId('${ScreenIds.welcome}.log-in'));
      await tester.pumpAndSettle();
      await _fillAndSubmit(tester);
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.home), findsOneWidget);

      await app.session.expire();
      await tester.pumpAndSettle();

      expect(byId(_id), findsOneWidget);
      expect(byId('$_id.session-expired'), findsOneWidget);
      expect(find.text("You've been logged out"), findsOneWidget);
      expect(
        find.text(
          'Your session ended, or you logged out on another device. '
          'Log in again to continue.',
        ),
        findsOneWidget,
      );
      expect(find.text('ece@solaris.test'), findsOneWidget);
      expect(byId('$_id.back'), findsNothing);
    },
  );

  // MCA-029: the usual case, the session ran out while the app was closed.
  testWidgets('a session that ended before the app start fills in the e-mail', (
    tester,
  ) async {
    final store = MemoryTokenStore(storedTokens);
    await store.writeEmail('ece@solaris.test');
    await TestApp.pump(
      tester,
      handler: (_) => apiError(401, 'unauthorized'),
      store: store,
    );
    expect(byId('$_id.session-expired'), findsOneWidget);
    expect(find.text('ece@solaris.test'), findsOneWidget);
  });

  testWidgets('logging out forgets the e-mail', (tester) async {
    final app = await _openLogIn(tester, (_) => json(200, tokenJson()));
    await _fillAndSubmit(tester);
    await tester.pumpAndSettle();
    expect(await app.store.readEmail(), 'ece@solaris.test');
    unawaited(app.session.logOut());
    await tester.pumpAndSettle();
    expect(await app.store.readEmail(), isNull);
    expect(app.session.lastEmail, isNull);
  });

  // MCA-030
  testWidgets('Log in opened later is the plain one, with Back', (
    tester,
  ) async {
    final app = await TestApp.pump(
      tester,
      handler: (_) => json(200, tokenJson()),
      stored: storedTokens,
    );
    await app.session.expire();
    await tester.pumpAndSettle();
    expect(byId('$_id.session-expired'), findsOneWidget);
    await tester.tap(byId('$_id.create-account'));
    await tester.pumpAndSettle();
    await tester.ensureVisible(byId('${ScreenIds.createAccount}.log-in'));
    await tester.tap(byId('${ScreenIds.createAccount}.log-in'));
    await tester.pumpAndSettle();
    expect(byId(_id), findsOneWidget);
    expect(byId('$_id.session-expired'), findsNothing);
    expect(byId('$_id.back'), findsOneWidget);
  });

  testWidgets('after logging out everywhere, Log in shows no banner', (
    tester,
  ) async {
    final app = await TestApp.pump(
      tester,
      handler: (_) => json(200, tokenJson()),
      stored: storedTokens,
    );
    await app.session.end(SessionEnd.loggedOutEverywhere);
    await tester.pumpAndSettle();

    expect(byId(_id), findsOneWidget);
    expect(byId('$_id.session-expired'), findsNothing);
    expect(Paths.public, contains(Paths.logIn));
  });

  testWidgets('an unexpected failure stops the spinner and says so', (
    tester,
  ) async {
    // An answer without a refresh token cannot start a mobile session.
    final app = await _openLogIn(
      tester,
      (_) => json(200, {'access_token': 'access-1', 'user': meJson()}),
    );
    // Bounded pumps: a spinner that never stops must fail the test, not hang it.
    Future<void> settle() async {
      for (var i = 0; i < 5; i++) {
        await tester.pump(const Duration(milliseconds: 200));
      }
    }

    await _fillAndSubmit(tester);
    await settle();

    expect(
      find.text('Something went wrong on the way. Try again.'),
      findsOneWidget,
    );
    expect(app.session.status, SessionStatus.signedOut);
    await tester.tap(byId('$_id.log-in'));
    await settle();
    expect(app.to('/api/auth/login'), hasLength(2));
  });

  testWidgets('after deleting the account Log in does not prefill its e-mail', (
    tester,
  ) async {
    final app = await _openLogIn(tester, (_) => json(200, tokenJson()));
    await _fillAndSubmit(tester);
    await tester.pumpAndSettle();
    expect(app.session.lastEmail, 'ece@solaris.test');
    await app.session.end(SessionEnd.deleted);
    await tester.pumpAndSettle();
    await app.go(tester, Paths.logIn);

    final field = tester.widget<TextField>(
      find.descendant(of: byId('$_id.email'), matching: find.byType(TextField)),
    );
    expect(field.controller!.text, isEmpty);
  });
}
