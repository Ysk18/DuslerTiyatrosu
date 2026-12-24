import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/features/identity/check_inbox_screen.dart';
import 'package:solaris/features/identity/parts.dart' show formGutter;
import 'package:solaris/design/scaffold.dart' show contentMaxWidth;

import '../../support/app.dart';

const _inbox = ScreenIds.checkInbox;
const _forgot = ScreenIds.forgotPassword;

void main() {
  group('M-AUTH-03 Check your inbox', () {
    testWidgets(
      'the ticket shows the address as typed, in body text, breaking before the @ (RR-023)',
      (tester) async {
        tester.view.physicalSize = const Size(360, 740);
        tester.view.devicePixelRatio = 1;
        addTearDown(tester.view.reset);
        final app = await TestApp.pump(tester, handler: (_) => accepted());
        await app.go(
          tester,
          Paths.checkInbox,
          extra: const CheckInbox(email: 'rrmobilea@solaris.test'),
        );

        final address = tester.widget<Text>(
          find.descendant(
            of: byId('$_inbox.ticket.title'),
            matching: find.byType(Text),
          ),
        );
        expect(address.semanticsLabel, 'rrmobilea@solaris.test');
        expect(
          address.data!.replaceAll('\u200B', ''),
          'rrmobilea@solaris.test',
        );
        expect(find.textContaining('RRMOBILEA'), findsNothing);
        expect(address.style!.fontFamily, isNot(contains('Big Shoulders')));
      },
    );

    testWidgets('resend waits 60 seconds after each link', (tester) async {
      final app = await TestApp.pump(tester, handler: (_) => accepted());
      await app.go(
        tester,
        Paths.checkInbox,
        extra: const CheckInbox(email: 'ece@solaris.test'),
      );

      expect(byId(_inbox), findsOneWidget);
      expect(find.text('Resend in 1:00'), findsOneWidget);
      await tester.tap(byId('$_inbox.resend'));
      await tester.pump();
      expect(
        app.to('/api/auth/verify-email/resend'),
        isEmpty,
        reason: 'still cooling down',
      );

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
        Paths.checkInbox,
        extra: const CheckInbox(email: 'ece@solaris.test'),
      );
      await tester.ensureVisible(byId('$_inbox.log-in'));
      await tester.tap(byId('$_inbox.log-in'));
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.logIn), findsOneWidget);
      await tester.pump(const Duration(seconds: 60));
    });

    testWidgets('a long e-mail fits the ticket on a small phone', (
      tester,
    ) async {
      tester.view.physicalSize = const Size(360, 740);
      tester.view.devicePixelRatio = 1;
      addTearDown(tester.view.reset);
      const longEmail =
          'cinephile.with.a.really.long.address.name@solaris-film-club.test';
      final app = await TestApp.pump(tester, handler: (_) => accepted());
      await app.go(
        tester,
        Paths.checkInbox,
        extra: const CheckInbox(email: longEmail),
      );
      expect(tester.takeException(), isNull);
      expect(find.textContaining('long.address.name'), findsWidgets);
      await tester.pump(const Duration(seconds: 60));
    });

    testWidgets('an extra that is not a CheckInbox opens Welcome', (
      tester,
    ) async {
      final app = await TestApp.pump(tester, handler: (_) => accepted());
      await app.go(tester, Paths.checkInbox, extra: 'ece@solaris.test');
      expect(byId(ScreenIds.welcome), findsOneWidget);
      expect(byId(_inbox), findsNothing);
    });

    testWidgets('without an e-mail to show, Welcome opens instead', (
      tester,
    ) async {
      final app = await TestApp.pump(tester, handler: (_) => accepted());
      await app.go(tester, Paths.checkInbox);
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
      expect(findText('Forgot password?'), findsOneWidget);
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
        Paths.checkInbox,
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
          (request) =>
              request.path == '/api/auth/password/forgot' && ++calls == 1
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
      expect(findText('Your account is suspended'), findsOneWidget);
      // The API sends no end date, so the frame leaves the "Until …" line out (UI-014).
      expect(find.textContaining('Until'), findsNothing);
      expect(
        find.text("While your account is suspended, you can't use Solaris."),
        findsOneWidget,
      );

      // The support line of the frame, with the project's address (UI-014).
      expect(
        find.textContaining(
          'Think this is a mistake? Write to solaris.sinema@gmail.com.',
          findRichText: true,
        ),
        findsOneWidget,
      );
      expect(byId('${ScreenIds.suspended}.support'), findsOneWidget);
      expect(
        tester.getSemantics(byId('${ScreenIds.suspended}.support')).label,
        contains('solaris.sinema@gmail.com'),
      );

      // The docked button keeps the form's 20 dp gutters (RR-076), inside the body's column
      // (600 dp wide on this 800 dp test screen, UI-067).
      expect(
        tester.getRect(byId('${ScreenIds.suspended}.log-out')).left,
        (800 - contentMaxWidth) / 2 + formGutter,
      );

      await tester.tap(byId('${ScreenIds.suspended}.log-out'));
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.welcome), findsOneWidget);
    });
  });
}
