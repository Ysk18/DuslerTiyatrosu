import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/routes.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';

import '../../support/accounts.dart';
import '../../support/app.dart';
import '../../support/tokens.dart';

const _settings = ScreenIds.settings;
const _account = ScreenIds.account;
const _username = ScreenIds.changeUsername;
const _password = ScreenIds.changePassword;
const _setPassword = ScreenIds.setPassword;
const _region = ScreenIds.region;

/// The API of a logged-in user: `GET /api/auth/me` answers [me]; [routes] answer the rest by
/// `METHOD /path`; anything else is a 404.
Handler api({
  Map<String, Object?>? me,
  Map<String, FutureOr<ResponseBody> Function(RequestOptions)> routes =
      const {},
}) => (request) {
  final key = '${request.method} ${request.path}';
  final answer = routes[key];
  if (answer != null) return answer(request);
  if (key == 'GET /api/auth/me') return json(200, me ?? meJson());
  return apiError(404, 'not_found');
};

Future<TestApp> _signedIn(
  WidgetTester tester,
  Handler handler, {
  String at = Routes.account,
}) async {
  final app = await TestApp.pump(
    tester,
    handler: handler,
    stored: storedTokens,
  );
  await app.go(tester, at);
  return app;
}

/// Scrolls the list until [id] is built (the list is lazy), then into view.
Future<void> _reveal(WidgetTester tester, String id) async {
  if (byId(id).evaluate().isEmpty) {
    await tester.scrollUntilVisible(
      byId(id),
      200,
      scrollable: find.byType(Scrollable).first,
    );
  }
  await tester.ensureVisible(byId(id));
}

Future<void> _tap(WidgetTester tester, String id) async {
  await _reveal(tester, id);
  await tester.tap(byId(id));
  await tester.pumpAndSettle();
}

void main() {
  group('M-SETTINGS-01 Settings hub', () {
    testWidgets('the Profile tab opens Settings', (tester) async {
      // The tab shows the user's own cinema, which loads its lobby first.
      final lobby = {
        'username': 'ece',
        'photo_version': null,
        'favorites': <Object?>[],
      };
      await _signedIn(
        tester,
        api(routes: {'GET /api/profiles/ece': (_) => json(200, lobby)}),
        at: Routes.profile,
      );
      await _tap(tester, '${ScreenIds.myCinema}.settings');
      expect(byId(_settings), findsOneWidget);
    });

    testWidgets('rows: Account, Region with the country, Log out', (
      tester,
    ) async {
      await _signedIn(
        tester,
        api(me: meJson(country: 'DE')),
        at: Routes.settings,
      );
      expect(find.text('Account'), findsOneWidget);
      expect(find.text('E-mail, username, password'), findsOneWidget);
      expect(find.text('Region'), findsOneWidget);
      expect(find.text('Germany'), findsOneWidget);

      await _tap(tester, '$_settings.account');
      expect(byId(_account), findsOneWidget);
    });

    testWidgets('M-SETTINGS-01.log-out asks first, then returns to Welcome', (
      tester,
    ) async {
      final app = await _signedIn(
        tester,
        api(routes: {'POST /api/auth/logout': (_) => noContent()}),
        at: Routes.settings,
      );
      await _tap(tester, '$_settings.log-out');
      expect(find.text('Log out?'), findsOneWidget);

      await _tap(tester, '$_settings.log-out-cancel');
      expect(app.session.status, SessionStatus.signedIn);

      await _tap(tester, '$_settings.log-out');
      await _tap(tester, '$_settings.log-out-confirm');
      expect(byId(ScreenIds.welcome), findsOneWidget);
      expect(TestApp.body(app.to('/api/auth/logout').single), {
        'refresh_token': 'refresh',
      });
    });
  });

  group('M-ACCOUNT-01 Account and security', () {
    testWidgets('shows the e-mail, the username and Change password', (
      tester,
    ) async {
      await _signedIn(tester, api());
      expect(find.text('ece@solaris.test'), findsOneWidget);
      expect(
        find.text("Your e-mail can't be changed in the app."),
        findsOneWidget,
      );
      expect(find.text('@ece'), findsOneWidget);
      expect(find.text('Change password'), findsOneWidget);
      expect(find.textContaining('Google'), findsNothing);
    });

    testWidgets('M-ACCOUNT-01.google-only-account: Set a password instead', (
      tester,
    ) async {
      await _signedIn(tester, api(me: meJson(hasPassword: false)));
      expect(find.text('Not set · Set a password'), findsOneWidget);
      await _tap(tester, '$_account.password');
      expect(byId(_setPassword), findsOneWidget);
    });

    group('M-VERIFIED-01 Verified account row', () {
      Map<String, Object?> app(String status, {String? decidedAt}) => {
        'id': '0b9f7a1e-0000-4000-8000-000000000001',
        'account_type': 'film_club',
        'description': 'We run weekly screenings in Moda since 2017.',
        'link': 'https://modafilmclub.org',
        'status': status,
        'created_at': '2026-11-13T10:00:00Z',
        'decided_at': decidedAt,
        'rejection_reason': null,
      };
      Handler verification(Map<String, Object?>? application) => api(
        routes: {
          'GET /api/verification/me': (_) =>
              json(200, {'application': application}),
        },
      );
      const row = '$_account.verified-account';

      testWidgets('without an application it says who it is for', (
        tester,
      ) async {
        await _signedIn(tester, verification(null));
        await _reveal(tester, row);
        expect(
          find.text('For film clubs, cinemas, festivals and critics'),
          findsOneWidget,
        );
      });

      for (final (status, text) in [
        ('pending', 'Sent 13 Nov 2026'),
        ('approved', 'Film club · since 20 Nov 2026'),
        ('rejected', 'You can apply again'),
        ('revoked', 'You can apply again'),
      ]) {
        testWidgets('$status: "$text"', (tester) async {
          await _signedIn(
            tester,
            verification(app(status, decidedAt: '2026-11-20T09:00:00Z')),
          );
          await _reveal(tester, row);
          expect(find.text(text), findsOneWidget);
        });
      }

      testWidgets('opens the verified account screen', (tester) async {
        await _signedIn(tester, verification(null));
        await _tap(tester, row);
        expect(byId(ScreenIds.verifiedIntro), findsOneWidget);
      });

      testWidgets('a failed read leaves the row without a value', (
        tester,
      ) async {
        await _signedIn(tester, api());
        await _reveal(tester, row);
        expect(byId(row), findsOneWidget);
        expect(find.text('You can apply again'), findsNothing);
        expect(find.textContaining('For film clubs'), findsNothing);
      });
    });

    testWidgets('Log out ends this session only, without asking', (
      tester,
    ) async {
      final app = await _signedIn(
        tester,
        api(routes: {'POST /api/auth/logout': (_) => noContent()}),
      );
      await _tap(tester, '$_account.log-out');
      expect(byId(ScreenIds.welcome), findsOneWidget);
      expect(app.to('/api/auth/logout'), hasLength(1));
      expect(app.to('/api/auth/logout-all'), isEmpty);
    });

    testWidgets(
      'M-ACCOUNT-01.log-out-of-all-devices: confirm, then Log in without a banner',
      (tester) async {
        final app = await _signedIn(
          tester,
          api(routes: {'POST /api/auth/logout-all': (_) => noContent()}),
        );
        await _tap(tester, '$_account.log-out-everywhere');
        expect(find.text('Log out of all devices?'), findsOneWidget);
        // The design's state id (id-map.json), for the acceptance tests.
        expect(byId('$_account.log-out-of-all-devices'), findsOneWidget);
        expect(
          find.text("You'll need to log in again everywhere, including here."),
          findsOneWidget,
        );

        await _tap(tester, '$_account.log-out-everywhere-confirm');

        expect(app.to('/api/auth/logout-all'), hasLength(1));
        expect(byId(ScreenIds.logIn), findsOneWidget);
        expect(byId('${ScreenIds.logIn}.session-expired'), findsNothing);
        expect(await app.store.read(), isNull);
      },
    );
  });

  group('M-ACCOUNT-02 Change username', () {
    testWidgets('saves and shows the new name on the account', (tester) async {
      final app = await _signedIn(
        tester,
        api(
          routes: {
            'PATCH /api/users/me/username': (_) =>
                json(200, meJson(username: 'ece_films')),
          },
        ),
      );
      await _tap(tester, '$_account.username');
      expect(byId(_username), findsOneWidget);
      expect(
        find.text('Your old @ becomes free for others to take.'),
        findsOneWidget,
      );

      await tester.enterText(byId('$_username.username'), 'Ece_Films');
      await _tap(tester, '$_username.save');

      expect(TestApp.body(app.to('/api/users/me/username').single), {
        'username': 'ece_films',
      });
      expect(byId(_account), findsOneWidget);
      expect(find.text('@ece_films'), findsOneWidget);
      expect(app.session.me?.username, 'ece_films');
    });

    testWidgets('a taken username (409) says so', (tester) async {
      await _signedIn(
        tester,
        api(
          routes: {
            'PATCH /api/users/me/username': (_) =>
                apiError(409, 'conflict', 'that username is taken'),
          },
        ),
        at: Routes.changeUsername,
      );
      await tester.enterText(byId('$_username.username'), 'ada');
      await _tap(tester, '$_username.save');
      expect(find.text('That username is taken.'), findsOneWidget);
      expect(byId(_username), findsOneWidget);
    });
  });

  group('M-ACCOUNT-03 Change password', () {
    testWidgets('M-ACCOUNT-03.password-changed: the toast on the account', (
      tester,
    ) async {
      final app = await _signedIn(
        tester,
        api(routes: {'POST /api/auth/password/change': (_) => noContent()}),
      );
      await _tap(tester, '$_account.password');
      expect(byId(_password), findsOneWidget);

      await tester.enterText(
        byId('$_password.current-password'),
        'old-password-1',
      );
      await tester.enterText(
        byId('$_password.new-password'),
        'quiet-harbour-lantern-47',
      );
      await _tap(tester, '$_password.change-password');

      expect(TestApp.body(app.to('/api/auth/password/change').single), {
        'current_password': 'old-password-1',
        'new_password': 'quiet-harbour-lantern-47',
      });
      expect(byId(_account), findsOneWidget);
      expect(
        find.text('Password changed. Other devices were logged out.'),
        findsOneWidget,
      );
      expect(app.session.status, SessionStatus.signedIn);
    });

    testWidgets(
      'a wrong current password (401) is shown and the user stays logged in',
      (tester) async {
        final app = await _signedIn(
          tester,
          api(
            routes: {
              'POST /api/auth/password/change': (_) =>
                  apiError(401, 'unauthorized'),
            },
          ),
          at: Routes.changePassword,
        );
        await tester.enterText(
          byId('$_password.current-password'),
          'wrong-one-1',
        );
        await tester.enterText(
          byId('$_password.new-password'),
          'quiet-harbour-lantern-47',
        );
        await _tap(tester, '$_password.change-password');

        expect(byId('$_password.current-password-error'), findsOneWidget);
        expect(
          find.text('Your current password is incorrect.'),
          findsOneWidget,
        );
        expect(app.session.status, SessionStatus.signedIn);
        expect(byId(_password), findsOneWidget);
        // Sent once: a refresh and a second try would use two of the five attempts.
        expect(app.to('/api/auth/password/change'), hasLength(1));
        expect(app.to('/api/auth/refresh'), isEmpty);
      },
    );

    testWidgets(
      'a session that ended before the call goes to Log in, without a request or a wrong-password message',
      (tester) async {
        final app = await TestApp.pump(
          tester,
          handler: api(
            routes: {
              'POST /api/auth/refresh': (_) => apiError(401, 'unauthorized'),
              'POST /api/auth/password/change': (_) =>
                  apiError(401, 'unauthorized'),
            },
          ),
          stored: Tokens(
            accessToken: jwtExpiringIn(const Duration(seconds: 30)),
            refreshToken: 'refresh',
          ),
        );
        await app.go(tester, Routes.changePassword);
        await tester.enterText(
          byId('$_password.current-password'),
          'old-password-1',
        );
        await tester.enterText(
          byId('$_password.new-password'),
          'quiet-harbour-lantern-47',
        );
        await _tap(tester, '$_password.change-password');

        expect(app.to('/api/auth/password/change'), isEmpty);
        expect(find.text('Your current password is incorrect.'), findsNothing);
        expect(app.session.status, SessionStatus.signedOut);
        expect(byId(ScreenIds.logIn), findsOneWidget);
      },
    );

    testWidgets('an empty current password asks for it, without a request', (
      tester,
    ) async {
      final app = await _signedIn(tester, api(), at: Routes.changePassword);
      await tester.enterText(
        byId('$_password.new-password'),
        'quiet-harbour-lantern-47',
      );
      await _tap(tester, '$_password.change-password');
      expect(find.text('Enter your current password.'), findsOneWidget);
      expect(app.to('/api/auth/password/change'), isEmpty);
    });

    testWidgets('a short new password is caught before any request', (
      tester,
    ) async {
      final app = await _signedIn(tester, api(), at: Routes.changePassword);
      await tester.enterText(
        byId('$_password.current-password'),
        'old-password-1',
      );
      await tester.enterText(byId('$_password.new-password'), 'short');
      await _tap(tester, '$_password.change-password');
      expect(find.text('Use at least 10 characters.'), findsOneWidget);
      expect(app.to('/api/auth/password/change'), isEmpty);
    });
  });

  group('M-ACCOUNT-04 Set a password', () {
    testWidgets('e-mails a link to the account address', (tester) async {
      final app = await _signedIn(
        tester,
        api(
          me: meJson(hasPassword: false),
          routes: {'POST /api/auth/password/forgot': (_) => accepted()},
        ),
      );
      await _tap(tester, '$_account.password');
      expect(
        find.text("We'll e-mail you a link to set a password."),
        findsOneWidget,
      );

      await _tap(tester, '$_setPassword.send-link');

      expect(TestApp.body(app.to('/api/auth/password/forgot').single), {
        'email': 'ece@solaris.test',
      });
      expect(byId('$_setPassword.sent'), findsOneWidget);
      await tester.pump(const Duration(seconds: 60));
    });
  });

  group('Delete account (FR-01.19)', () {
    testWidgets('confirmed with the password, then Welcome says so', (
      tester,
    ) async {
      final app = await _signedIn(
        tester,
        api(routes: {'DELETE /api/auth/account': (_) => noContent()}),
      );
      await _tap(tester, '$_account.delete-account');
      expect(find.text('Delete your account?'), findsOneWidget);
      expect(find.text('Enter your password to confirm.'), findsOneWidget);

      await tester.enterText(
        byId('$_account.delete-confirmation'),
        'my-password-1',
      );
      await _tap(tester, '$_account.delete-confirm');

      expect(TestApp.body(app.to('/api/auth/account').single), {
        'password': 'my-password-1',
      });
      expect(byId(ScreenIds.welcome), findsOneWidget);
      expect(find.text('Your account was deleted.'), findsOneWidget);
      expect(await app.store.read(), isNull);
    });

    testWidgets('a wrong password deletes nothing and says so', (tester) async {
      final app = await _signedIn(
        tester,
        api(
          routes: {
            'DELETE /api/auth/account': (_) =>
                apiError(422, 'validation', 'wrong password'),
          },
        ),
      );
      await _tap(tester, '$_account.delete-account');
      await tester.enterText(
        byId('$_account.delete-confirmation'),
        'nope-nope-1',
      );
      await _tap(tester, '$_account.delete-confirm');

      expect(
        find.text('Your password is incorrect. Nothing was deleted.'),
        findsOneWidget,
      );
      expect(app.session.status, SessionStatus.signedIn);
    });

    testWidgets('without a password the username confirms it', (tester) async {
      final app = await _signedIn(
        tester,
        api(
          me: meJson(hasPassword: false),
          routes: {
            'DELETE /api/auth/account': (_) =>
                apiError(422, 'validation', 'the username does not match'),
          },
        ),
      );
      await _tap(tester, '$_account.delete-account');
      expect(find.text('Type your username to confirm.'), findsOneWidget);

      await tester.enterText(byId('$_account.delete-confirmation'), 'someone');
      await _tap(tester, '$_account.delete-confirm');

      expect(TestApp.body(app.to('/api/auth/account').single), {
        'username': 'someone',
      });
      expect(
        find.text("The username doesn't match. Nothing was deleted."),
        findsOneWidget,
      );
    });

    testWidgets('too many attempts (429) gives the wait in minutes', (
      tester,
    ) async {
      await _signedIn(
        tester,
        api(routes: {'DELETE /api/auth/account': (_) => rateLimited(540)}),
      );
      await _tap(tester, '$_account.delete-account');
      await tester.enterText(
        byId('$_account.delete-confirmation'),
        'my-password-1',
      );
      await _tap(tester, '$_account.delete-confirm');
      expect(
        find.text('Too many attempts. Try again in 9 minutes.'),
        findsOneWidget,
      );
    });

    testWidgets('a second tap while deleting sends nothing', (tester) async {
      final answer = Completer<void>();
      final app = await _signedIn(
        tester,
        api(
          routes: {
            'DELETE /api/auth/account': (_) async {
              await answer.future;
              return noContent();
            },
          },
        ),
      );
      await _tap(tester, '$_account.delete-account');
      await tester.enterText(
        byId('$_account.delete-confirmation'),
        'my-password-1',
      );
      await tester.tap(byId('$_account.delete-confirm'));
      await tester.pump();
      await tester.tap(byId('$_account.delete-confirm'));
      await tester.pump();

      answer.complete();
      await tester.pumpAndSettle();
      expect(app.to('/api/auth/account'), hasLength(1));
      expect(byId(ScreenIds.welcome), findsOneWidget);
    });

    testWidgets('an Admin cannot delete and is told why', (tester) async {
      final app = await _signedIn(tester, api(me: meJson(role: 'admin')));
      await _reveal(tester, '$_account.delete-account');
      expect(
        find.text(
          "You're an Admin. Another Admin has to remove your Admin role first.",
        ),
        findsOneWidget,
      );
      await tester.tap(byId('$_account.delete-account'));
      await tester.pumpAndSettle();
      expect(find.text('Delete your account?'), findsNothing);
      expect(app.to('/api/auth/account'), isEmpty);
    });
  });

  group('M-SETTINGS-02 Region', () {
    testWidgets('lists the API countries, Turkey first and Default', (
      tester,
    ) async {
      await _signedIn(tester, api(), at: Routes.region);
      expect(byId(_region), findsOneWidget);
      expect(
        find.text(
          'Your country decides what "Where to watch" shows on every film page.',
        ),
        findsOneWidget,
      );
      for (final code in ['tr', 'de', 'es', 'fr', 'gb', 'it', 'nl', 'us']) {
        expect(byId('$_region.country-$code'), findsOneWidget, reason: code);
      }
      expect(find.text('Default'), findsOneWidget);
      final turkey = tester.getTopLeft(byId('$_region.country-tr')).dy;
      final germany = tester.getTopLeft(byId('$_region.country-de')).dy;
      expect(turkey, lessThan(germany));
    });

    testWidgets('picking a country saves it (PATCH /api/users/me/country)', (
      tester,
    ) async {
      final app = await _signedIn(
        tester,
        api(
          routes: {
            'PATCH /api/users/me/country': (_) =>
                json(200, meJson(country: 'DE')),
          },
        ),
        at: Routes.region,
      );
      await _tap(tester, '$_region.country-de');

      expect(TestApp.body(app.to('/api/users/me/country').single), {
        'country': 'DE',
      });
      expect(find.text('Saved.'), findsOneWidget);
      expect(app.session.me?.country, 'DE');
    });

    testWidgets('the settings Region row opens the picker', (tester) async {
      await _signedIn(tester, api(), at: Routes.settings);
      await _tap(tester, '$_settings.region');
      expect(byId(_region), findsOneWidget);
    });
  });

  testWidgets('a guest asking for the settings goes to Welcome', (
    tester,
  ) async {
    final app = await TestApp.pump(tester, handler: api());
    await app.go(tester, Routes.account);
    expect(byId(ScreenIds.welcome), findsOneWidget);
    expect(find.byType(TextField), findsNothing);
  });

  group('review fixes', () {
    testWidgets('closing the delete sheet mid-request still ends the session', (
      tester,
    ) async {
      final answer = Completer<void>();
      final app = await _signedIn(
        tester,
        api(
          routes: {
            'DELETE /api/auth/account': (_) async {
              await answer.future;
              return noContent();
            },
          },
        ),
      );
      await _tap(tester, '$_account.delete-account');
      await tester.enterText(
        byId('$_account.delete-confirmation'),
        'my-password-1',
      );
      await tester.tap(byId('$_account.delete-confirm'));
      await tester.pump();
      // Tap the barrier above the sheet, then the system back.
      await tester.tapAt(const Offset(20, 20));
      await tester.pump(const Duration(milliseconds: 500));
      await tester.binding.handlePopRoute();
      await tester.pump(const Duration(milliseconds: 500));

      answer.complete();
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.welcome), findsOneWidget);
      expect(find.text('Your account was deleted.'), findsOneWidget);
      expect(await app.store.read(), isNull);
    });

    testWidgets('a typed @ before the username is not part of it', (
      tester,
    ) async {
      final app = await _signedIn(
        tester,
        api(
          me: meJson(hasPassword: false),
          routes: {'DELETE /api/auth/account': (_) => noContent()},
        ),
      );
      await _tap(tester, '$_account.delete-account');
      await tester.enterText(byId('$_account.delete-confirmation'), '@ece ');
      await _tap(tester, '$_account.delete-confirm');
      expect(TestApp.body(app.to('/api/auth/account').single), {
        'username': 'ece',
      });
    });

    testWidgets('a 409 on delete (made Admin elsewhere) gives the Admin text', (
      tester,
    ) async {
      await _signedIn(
        tester,
        api(
          routes: {
            'DELETE /api/auth/account': (_) =>
                apiError(409, 'conflict', 'admins cannot delete their account'),
          },
        ),
      );
      await _tap(tester, '$_account.delete-account');
      await tester.enterText(
        byId('$_account.delete-confirmation'),
        'my-password-1',
      );
      await _tap(tester, '$_account.delete-confirm');
      expect(
        find.text(
          "You're an Admin. Another Admin has to remove your Admin role first.",
        ),
        findsOneWidget,
      );
    });

    testWidgets('a wait of hours is shown with hours', (tester) async {
      await _signedIn(
        tester,
        api(
          routes: {
            'PATCH /api/users/me/username': (_) => rateLimited(4 * 3600),
          },
        ),
        at: Routes.changeUsername,
      );
      await tester.enterText(byId('$_username.username'), 'ece_films');
      await tester.tap(byId('$_username.save'));
      // Short pumps let the request finish before the countdown's first tick.
      for (var i = 0; i < 3; i++) {
        await tester.pump(const Duration(milliseconds: 100));
      }
      expect(find.text('Try again in 4:00:00'), findsOneWidget);
    });
  });
}
