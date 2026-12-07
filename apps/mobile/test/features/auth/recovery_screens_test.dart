import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/routes.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/features/auth/check_inbox_screen.dart';

import '../../support/app.dart';

const _inbox = ScreenIds.checkInbox;
const _forgot = ScreenIds.forgotPassword;

void main() {
  group('M-AUTH-03 Check your inbox', () {
    testWidgets('resend waits 60 seconds after each link', (tester) async {
      final app = await TestApp.pump(tester, handler: (_) => accepted());
      await app.go(
        tester,
        Routes.checkInbox,
        extra: const CheckInbox(email: 'ece@solaris.test'),
      );

      expect(byId(_inbox), findsOneWidget);
      expect(find.text('Resend in 1:00'), findsOneWidget);
      await tester.tap(byId('$_inbox.resend'));
      await tester.pump();
      expect(app.adapter.requests, isEmpty, reason: 'still cooling down');

      await tester.pump(const Duration(seconds: 60));
      expect(find.text('Resend link'), findsOneWidget);
      await tester.tap(byId('$_inbox.resend'));
      await tester.pumpAndSettle();

      expect(TestApp.body(app.to('/api/auth/verify-email/resend').single), {
        'email': 'ece@solaris.test',
      });
      expect(find.text('Resend in 1:00'), findsOneWidget);
      await tester.pump(const Duration(seconds: 60));
    });

    testWidgets('Already verified? opens Log in', (tester) async {
      final app = await TestApp.pump(tester, handler: (_) => accepted());
      await app.go(
        tester,
        Routes.checkInbox,
        extra: const CheckInbox(email: 'ece@solaris.test'),
      );
      await tester.ensureVisible(byId('$_inbox.log-in'));
      await tester.tap(byId('$_inbox.log-in'));
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.logIn), findsOneWidget);
      await tester.pump(const Duration(seconds: 60));
    });

    testWidgets('without an e-mail to show, Welcome opens instead', (
      tester,
    ) async {
      final app = await TestApp.pump(tester, handler: (_) => accepted());
      await app.go(tester, Routes.checkInbox);
      expect(byId(ScreenIds.welcome), findsOneWidget);
    });
  });

  group('M-AUTH-07 Forgot password', () {
    Future<TestApp> openForgot(WidgetTester tester, Handler handler) async {
      final app = await TestApp.pump(tester, handler: handler);
      await tester.tap(byId('${ScreenIds.welcome}.log-in'));
      await tester.pumpAndSettle();
      await tester.tap(byId('${ScreenIds.logIn}.forgot-password'));
      await tester.pumpAndSettle();
      expect(byId(_forgot), findsOneWidget);
      return app;
    }

    testWidgets('sends the link and shows M-AUTH-03.reset', (tester) async {
      final app = await openForgot(tester, (_) => accepted());
      expect(find.text('Forgot password?'), findsOneWidget);
      expect(
        find.text(
          "Enter your e-mail and we'll send you a link to set a new one.",
        ),
        findsOneWidget,
      );

      await tester.enterText(byId('$_forgot.email'), 'ece@solaris.test');
      await tester.tap(byId('$_forgot.send-link'));
      await tester.pumpAndSettle();

      expect(TestApp.body(app.to('/api/auth/password/forgot').single), {
        'email': 'ece@solaris.test',
      });
      expect(byId(_inbox), findsOneWidget);
      expect(find.text('PASSWORD RESET'), findsOneWidget);
      expect(
        find.text(
          "If there's an account for ece@solaris.test, we sent a link. It works for 30 minutes "
          'and opens in your browser.',
        ),
        findsOneWidget,
      );

      await tester.ensureVisible(byId('$_inbox.back-to-log-in'));
      await tester.tap(byId('$_inbox.back-to-log-in'));
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.logIn), findsOneWidget);
      await tester.pump(const Duration(seconds: 60));
    });

    testWidgets('No e-mail? resends the reset link, not a verification', (
      tester,
    ) async {
      final app = await TestApp.pump(tester, handler: (_) => accepted());
      await app.go(
        tester,
        Routes.checkInbox,
        extra: const CheckInbox(
          email: 'ece@solaris.test',
          kind: InboxKind.reset,
        ),
      );
      await tester.pump(const Duration(seconds: 60));
      await tester.ensureVisible(byId('$_inbox.resend'));
      await tester.tap(byId('$_inbox.resend'));
      await tester.pumpAndSettle();
      expect(app.to('/api/auth/password/forgot'), hasLength(1));
      expect(app.to('/api/auth/verify-email/resend'), isEmpty);
      await tester.pump(const Duration(seconds: 60));
    });

    testWidgets(
      'a server failure (5xx) does not say sent; the form stays for a retry',
      (tester) async {
        var calls = 0;
        final app = await openForgot(
          tester,
          (_) => ++calls == 1
              ? apiError(500, 'internal', 'internal error')
              : accepted(),
        );
        await tester.enterText(byId('$_forgot.email'), 'ece@solaris.test');
        await tester.tap(byId('$_forgot.send-link'));
        await tester.pumpAndSettle();

        expect(byId(ScreenIds.checkInbox), findsNothing);
        expect(byId('$_forgot.error'), findsOneWidget);
        expect(
          find.text('Something went wrong on the way. Try again.'),
          findsOneWidget,
        );
        expect(find.text('ece@solaris.test'), findsOneWidget);

        await tester.tap(byId('$_forgot.send-link'));
        await tester.pumpAndSettle();
        expect(app.to('/api/auth/password/forgot'), hasLength(2));
        expect(byId(ScreenIds.checkInbox), findsOneWidget);
        await tester.pump(const Duration(seconds: 60));
      },
    );

    testWidgets('offline: the banner, and the e-mail stays', (tester) async {
      await openForgot(tester, offline);
      await tester.enterText(byId('$_forgot.email'), 'ece@solaris.test');
      await tester.tap(byId('$_forgot.send-link'));
      await tester.pumpAndSettle();
      expect(byId('$_forgot.network-error'), findsOneWidget);
      expect(byId(ScreenIds.checkInbox), findsNothing);
      expect(find.text('ece@solaris.test'), findsOneWidget);
    });
  });

  group('M-AUTH-01 Welcome and M-AUTH-08 Suspended', () {
    testWidgets('Welcome offers log in and create account, no Google', (
      tester,
    ) async {
      await TestApp.pump(tester, handler: (_) => accepted());
      expect(byId(ScreenIds.welcome), findsOneWidget);
      expect(find.text('Log in with e-mail'), findsOneWidget);
      expect(find.text('Create account'), findsOneWidget);
      expect(
        find.text(
          'Your own small cinema. Log films, find your film twin, watch together.',
        ),
        findsOneWidget,
      );
      expect(find.textContaining('Google'), findsNothing);
    });

    testWidgets('after deleting the account Welcome says so once', (
      tester,
    ) async {
      final app = await TestApp.pump(
        tester,
        handler: (_) => accepted(),
        stored: storedTokens,
      );
      await app.session.end(SessionEnd.deleted);
      await tester.pumpAndSettle();

      expect(byId(ScreenIds.welcome), findsOneWidget);
      expect(find.text('Your account was deleted.'), findsOneWidget);
      expect(app.session.ended, isNull);
    });

    testWidgets('M-AUTH-08.suspended-no-reason: Log out returns to Welcome', (
      tester,
    ) async {
      final app = await TestApp.pump(
        tester,
        handler: (_) => accepted(),
        stored: storedTokens,
      );
      await app.session.markSuspended();
      await tester.pumpAndSettle();

      expect(byId(ScreenIds.suspended), findsOneWidget);
      expect(find.text('ACCOUNT SUSPENDED'), findsOneWidget);
      expect(find.text('Your account is suspended'), findsOneWidget);
      expect(find.text("Until it's lifted."), findsOneWidget);

      await tester.tap(byId('${ScreenIds.suspended}.log-out'));
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.welcome), findsOneWidget);
    });
  });
}
