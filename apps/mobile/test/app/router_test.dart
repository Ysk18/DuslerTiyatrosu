import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/router.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';

import '../core/api/fake_http.dart';

const _tokens = Tokens(accessToken: 'access', refreshToken: 'refresh');

Finder byId(String id) => find.byKey(ValueKey(id));

Future<SessionController> pumpApp(
  WidgetTester tester, {
  Tokens? stored,
  bool restore = true,
}) async {
  final session = SessionController(MemoryTokenStore(stored));
  // As in main.dart; Home's calls get `404` (the screens have their own tests).
  final dio = Dio(BaseOptions(baseUrl: 'http://solaris.test'))
    ..httpClientAdapter = FakeAdapter((_) => apiError(404, 'not_found'));
  await tester.pumpWidget(
    AppScope(
      session: session,
      api: SolarisApi(dio),
      child: SolarisApp(session: session),
    ),
  );
  if (restore) await session.restore();
  await tester.pumpAndSettle();
  return session;
}

void main() {
  testWidgets('shows the launch screen while the session loads', (
    tester,
  ) async {
    await pumpApp(tester, restore: false);
    expect(byId(ScreenIds.launch), findsOneWidget);
  });

  testWidgets('a signed-out user starts at Welcome and can open log in', (
    tester,
  ) async {
    await pumpApp(tester);
    expect(byId(ScreenIds.welcome), findsOneWidget);

    await tester.tap(byId('${ScreenIds.welcome}.log-in'));
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.logIn), findsOneWidget);
  });

  testWidgets('Welcome also leads to creating an account', (tester) async {
    await pumpApp(tester);
    await tester.tap(byId('${ScreenIds.welcome}.create-account'));
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.createAccount), findsOneWidget);
  });

  testWidgets('a signed-out user cannot open a signed-in screen', (
    tester,
  ) async {
    final session = await pumpApp(tester);
    final router = SolarisApp.routerOf(tester.element(byId(ScreenIds.welcome)));
    router.go('/rooms');
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.welcome), findsOneWidget);
    expect(session.status, SessionStatus.signedOut);
  });

  testWidgets('a signed-in user lands on Home with the four tabs', (
    tester,
  ) async {
    await pumpApp(tester, stored: _tokens);
    expect(byId(ScreenIds.home), findsOneWidget);
    for (final tab in ['home', 'search', 'rooms', 'profile']) {
      expect(byId('C-BOTTOM-NAV.$tab'), findsOneWidget);
    }
  });

  testWidgets('the tabs open Search, Rooms and Profile', (tester) async {
    await pumpApp(tester, stored: _tokens);
    for (final (tab, screen) in [
      ('search', ScreenIds.search),
      ('rooms', ScreenIds.rooms),
      ('profile', ScreenIds.myCinema),
      ('home', ScreenIds.home),
    ]) {
      await tester.tap(byId('C-BOTTOM-NAV.$tab'));
      await tester.pumpAndSettle();
      expect(byId(screen), findsOneWidget, reason: tab);
    }
  });

  testWidgets('the bell opens the notification center above the tabs', (
    tester,
  ) async {
    await pumpApp(tester, stored: _tokens);
    await tester.tap(byId('${ScreenIds.home}.bell'));
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.notifications), findsOneWidget);
    expect(byId('C-BOTTOM-NAV.home'), findsNothing);

    await tester.pageBack();
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.home), findsOneWidget);
  });

  testWidgets('signing in from Welcome moves to Home', (tester) async {
    final session = await pumpApp(tester);
    await session.signIn(_tokens);
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.home), findsOneWidget);
  });

  testWidgets('signing out returns to Welcome', (tester) async {
    final session = await pumpApp(tester, stored: _tokens);
    await session.signOut();
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.welcome), findsOneWidget);
  });

  testWidgets('a suspended account sees only the suspended screen', (
    tester,
  ) async {
    final session = await pumpApp(tester, stored: _tokens);
    await session.markSuspended();
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.suspended), findsOneWidget);

    SolarisApp.routerOf(tester.element(byId(ScreenIds.suspended))).go('/home');
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.suspended), findsOneWidget);
  });

  testWidgets('an unknown address shows Not found', (tester) async {
    await pumpApp(tester, stored: _tokens);
    SolarisApp.routerOf(tester.element(byId(ScreenIds.home)))
        .go('/no-such-page');
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.notFound), findsOneWidget);
    expect(find.text('Nothing here'), findsOneWidget);
  });

  group('redirectFor after a session ended', () {
    test('an expired session sends protected screens to Log in', () {
      expect(
        redirectFor(
          SessionStatus.signedOut,
          '/home',
          ended: SessionEnd.expired,
        ),
        '/login',
      );
    });

    test('logging out everywhere also returns to Log in', () {
      expect(
        redirectFor(
          SessionStatus.signedOut,
          '/home',
          ended: SessionEnd.loggedOutEverywhere,
        ),
        '/login',
      );
    });

    test('logging out on this phone returns to Welcome', () {
      expect(
        redirectFor(
          SessionStatus.signedOut,
          '/home',
          ended: SessionEnd.loggedOut,
        ),
        '/welcome',
      );
    });

    test('a deleted account returns to Welcome', () {
      expect(
        redirectFor(
          SessionStatus.signedOut,
          '/home',
          ended: SessionEnd.deleted,
        ),
        '/welcome',
      );
    });
  });

  testWidgets('an expired session lands on Log in', (tester) async {
    final session = await pumpApp(tester, stored: _tokens);
    await session.expire();
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.logIn), findsOneWidget);
  });
}
