import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/screen_ids.dart';

import '../../support/app.dart';

const _id = ScreenIds.createAccount;

Future<TestApp> _openCreateAccount(WidgetTester tester, Handler handler) async {
  final app = await TestApp.pump(tester, handler: handler);
  await tester.tap(byId('${ScreenIds.welcome}.create-account'));
  await tester.pumpAndSettle();
  expect(byId(_id), findsOneWidget);
  return app;
}

Future<void> _fill(
  WidgetTester tester, {
  String email = 'ece@solaris.test',
  String username = 'ecewatches',
  String password = 'quiet-harbour-lantern-47',
}) async {
  await tester.enterText(byId('$_id.email'), email);
  await tester.enterText(byId('$_id.username'), username);
  await tester.enterText(byId('$_id.password'), password);
}

Future<void> _submit(WidgetTester tester) async {
  await tester.ensureVisible(byId('$_id.create-account'));
  await tester.tap(byId('$_id.create-account'));
  await tester.pumpAndSettle();
}

void main() {
  testWidgets('M-AUTH-02: a new account leads to Check your inbox', (
    tester,
  ) async {
    final app = await _openCreateAccount(tester, (_) => accepted());
    expect(find.text('OPEN YOUR CINEMA'), findsOneWidget);

    await _fill(tester);
    await _submit(tester);

    expect(TestApp.body(app.to('/api/auth/register').single), {
      'email': 'ece@solaris.test',
      'username': 'ecewatches',
      'password': 'quiet-harbour-lantern-47',
    });
    expect(byId(ScreenIds.checkInbox), findsOneWidget);
    expect(find.text('ONE MORE STEP'), findsOneWidget);
    expect(
      find.text(
        "We sent a link to ece@solaris.test. It works for 24 hours. If you don't verify within "
        '7 days, the account is removed.',
      ),
      findsOneWidget,
    );
  });

  testWidgets('the username is lowercased as it is typed', (tester) async {
    await _openCreateAccount(tester, (_) => accepted());
    await tester.enterText(byId('$_id.username'), 'EceWatches');
    await tester.pump();
    expect(find.text('ecewatches'), findsOneWidget);
  });

  testWidgets(
    'M-AUTH-02.errors: client checks run on submit, nothing is sent',
    (tester) async {
      final app = await _openCreateAccount(tester, (_) => accepted());
      await _fill(tester, email: 'ece@itu', username: 'e!', password: 'short');
      await _submit(tester);

      expect(
        find.text('Enter an e-mail like name@example.com'),
        findsOneWidget,
      );
      expect(
        find.text('Use 3–30 lowercase letters, numbers or _.'),
        findsOneWidget,
      );
      expect(find.text('Use at least 10 characters.'), findsOneWidget);
      expect(app.adapter.requests, isEmpty);
    },
  );

  testWidgets('a taken username (409) is shown under the username', (
    tester,
  ) async {
    await _openCreateAccount(
      tester,
      (_) => apiError(409, 'conflict', 'that username is taken'),
    );
    await _fill(tester);
    await _submit(tester);

    expect(byId('$_id.username-error'), findsOneWidget);
    expect(find.text('That username is taken.'), findsOneWidget);
    expect(byId(_id), findsOneWidget);
  });

  testWidgets('a weak password (422) shows the estimator text', (tester) async {
    await _openCreateAccount(
      tester,
      (_) => apiError(
        422,
        'validation',
        'This is a very common password. Add another word or two.',
      ),
    );
    await _fill(tester);
    await _submit(tester);

    expect(byId('$_id.password-error'), findsOneWidget);
    expect(
      find.text('This is a very common password. Add another word or two.'),
      findsOneWidget,
    );
  });

  testWidgets('a malformed e-mail from the server goes under the e-mail', (
    tester,
  ) async {
    await _openCreateAccount(
      tester,
      (_) =>
          apiError(422, 'validation', 'enter an e-mail like name@example.com'),
    );
    await _fill(tester);
    await _submit(tester);

    expect(byId('$_id.email-error'), findsOneWidget);
  });

  testWidgets('offline, the No connection banner keeps what was typed', (
    tester,
  ) async {
    await _openCreateAccount(tester, offline);
    await _fill(tester);
    await _submit(tester);

    expect(byId('$_id.network-error'), findsOneWidget);
    expect(find.text('ecewatches'), findsOneWidget);
  });

  testWidgets('Already have an account? leads to Log in', (tester) async {
    await _openCreateAccount(tester, (_) => accepted());
    await tester.ensureVisible(byId('$_id.log-in'));
    await tester.tap(byId('$_id.log-in'));
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.logIn), findsOneWidget);
  });

  testWidgets('Google sign-in is not offered', (tester) async {
    await _openCreateAccount(tester, (_) => accepted());
    expect(find.textContaining('Google'), findsNothing);
  });
}
