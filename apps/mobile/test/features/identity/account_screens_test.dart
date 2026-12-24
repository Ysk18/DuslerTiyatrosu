import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/session/google_auth.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/design/design.dart';

import '../../support/accounts.dart';
import '../../support/app.dart';
import '../../support/google.dart';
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
  String at = Paths.account,
  GoogleAuth google = const NoGoogle(),
}) async {
  final app = await TestApp.pump(
    tester,
    handler: handler,
    stored: storedTokens,
    google: google,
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
  // The list's length is an estimate until the rows near the end are built, so the first
  // scroll can stop short of the last rows; a second one, after the layout, reaches them.
  await tester.pumpAndSettle();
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
        'id': '0190e6c0-0000-7000-8000-00000000000e',
        'username': 'ece',
        'photo_version': null,
        'favorites': <Object?>[],
        'verified': false,
        'sections': {
          'diary': true,
          'reviews': true,
          'lists': true,
          'watchlist': true,
          'stats': true,
        },
      };
      await _signedIn(
        tester,
        api(routes: {'GET /api/profiles/ece': (_) => json(200, lobby)}),
        at: Paths.profile,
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
        at: Paths.settings,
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
        at: Paths.settings,
      );
      await _tap(tester, '$_settings.log-out');
      expect(findText('Log out?'), findsOneWidget);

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

    // The design puts Verified account on the settings hub (M-SETTINGS-01, ACCOUNT group).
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
      const row = '$_settings.verified-account';

      testWidgets('without an application it says Not verified (RR-080)', (
        tester,
      ) async {
        await _signedIn(tester, verification(null), at: Paths.settings);
        await _reveal(tester, row);
        expect(find.text('Not verified'), findsOneWidget);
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
            at: Paths.settings,
          );
          await _reveal(tester, row);
          expect(find.text(text), findsOneWidget);
        });
      }

      testWidgets('opens the verified account screen', (tester) async {
        await _signedIn(tester, verification(null), at: Paths.settings);
        await _tap(tester, row);
        expect(byId(ScreenIds.verifiedIntro), findsOneWidget);
      });

      // #453: the status used to open with `go`, alone, so neither it nor Settings had a way back.
      testWidgets(
        'after applying, Back leads from the status to Settings and on to Profile',
        (tester) async {
          var sent = false;
          await _signedIn(
            tester,
            api(
              routes: {
                'GET /api/verification/me': (_) =>
                    json(200, {'application': sent ? app('pending') : null}),
                'POST /api/verification/applications': (_) {
                  sent = true;
                  return json(201, app('pending'));
                },
                'GET /api/profiles/ece': (_) => json(200, {
                  'id': '0190e6c0-0000-7000-8000-00000000000e',
                  'username': 'ece',
                  'photo_version': null,
                  'favorites': <Object?>[],
                  'verified': false,
                  'sections': {
                    'diary': true,
                    'reviews': true,
                    'lists': true,
                    'watchlist': true,
                    'stats': true,
                  },
                }),
              },
            ),
            at: Paths.settings,
          );
          await _tap(tester, row);
          await _tap(tester, '${ScreenIds.verifiedIntro}.apply');
          const form = ScreenIds.verifiedForm;
          await _tap(tester, '$form.type.film-club');
          await tester.enterText(
            byId('$form.description'),
            'We run weekly screenings in Moda since 2017.',
          );
          await tester.enterText(byId('$form.link'), 'modafilmclub.org');
          await tester.pumpAndSettle();
          await _tap(tester, '$form.send');
          expect(byId('${ScreenIds.verifiedStatus}.pending'), findsOneWidget);

          await tester.tap(find.byIcon(Symbols.arrow_back_rounded));
          await tester.pumpAndSettle();
          expect(byId(_settings), findsOneWidget);

          // Settings was opened alone (`go`): its Back opens Profile instead of doing nothing.
          await tester.tap(find.byIcon(Symbols.arrow_back_rounded));
          await tester.pumpAndSettle();
          expect(byId(ScreenIds.myCinema), findsOneWidget);
        },
      );

      // #455 review: a screen opened on top while sending (a notification banner) stays open.
      testWidgets(
        'a send that answers under another screen leaves that screen open',
        (tester) async {
          var sent = false;
          final answer = Completer<ResponseBody>();
          await _signedIn(
            tester,
            api(
              routes: {
                'GET /api/verification/me': (_) =>
                    json(200, {'application': sent ? app('pending') : null}),
                'POST /api/verification/applications': (_) => answer.future,
              },
            ),
            at: Paths.settings,
          );
          await _tap(tester, row);
          await _tap(tester, '${ScreenIds.verifiedIntro}.apply');
          const form = ScreenIds.verifiedForm;
          await _tap(tester, '$form.type.film-club');
          await tester.enterText(
            byId('$form.description'),
            'We run weekly screenings in Moda since 2017.',
          );
          await tester.enterText(byId('$form.link'), 'modafilmclub.org');
          await tester.pumpAndSettle();
          await tester.ensureVisible(byId('$form.send'));
          await tester.tap(byId('$form.send'));
          await tester.pump();

          // Another screen opens on top while the answer is on its way. The form shows Sending
          // meanwhile, so the screen never settles: step time instead of pumpAndSettle.
          Future<void> step() async {
            for (var i = 0; i < 10; i++) {
              await tester.pump(const Duration(milliseconds: 100));
            }
          }

          unawaited(
            GoRouter.of(tester.element(byId(form))).push(Paths.account),
          );
          await step();
          expect(byId(_account), findsOneWidget);
          sent = true;
          answer.complete(json(201, app('pending')));
          await step();
          expect(byId(_account), findsOneWidget);

          // Below it the form's page now shows the status, and so does the page below that.
          await tester.tap(find.byIcon(Symbols.arrow_back_rounded).last);
          await step();
          expect(byId('${ScreenIds.verifiedStatus}.pending'), findsOneWidget);
          await tester.tap(find.byIcon(Symbols.arrow_back_rounded).last);
          await step();
          expect(byId('${ScreenIds.verifiedStatus}.pending'), findsOneWidget);
          expect(byId('${ScreenIds.verifiedIntro}.apply'), findsNothing);
          await tester.tap(find.byIcon(Symbols.arrow_back_rounded).last);
          await step();
          expect(byId(_settings), findsOneWidget);
        },
      );

      testWidgets('a failed read leaves the row without a value', (
        tester,
      ) async {
        await _signedIn(tester, api(), at: Paths.settings);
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
        expect(findText('Log out of all devices?'), findsOneWidget);
        // The design's state id (id-map.json), for the acceptance tests.
        expect(byId('$_account.log-out-of-all-devices'), findsOneWidget);
        expect(
          find.text(
            "You'll be logged out everywhere, including this phone. Log back "
            'in with your password.',
          ),
          findsOneWidget,
        );

        await _tap(tester, '$_account.log-out-everywhere-confirm');

        expect(app.to('/api/auth/logout-all'), hasLength(1));
        expect(byId(ScreenIds.logIn), findsOneWidget);
        expect(byId('${ScreenIds.logIn}.session-expired'), findsNothing);
        expect(await app.store.read(), isNull);
      },
    );

    // The API closes the live connection (4001) as soon as the sessions are revoked, often
    // before its answer to logout-all arrives: that is still the user's own logout, so Log in
    // shows no "You've been logged out" banner (found in the Android acceptance run).
    testWidgets(
      'M-ACCOUNT-01.log-out-of-all-devices: an end announced first shows no banner',
      (tester) async {
        late TestApp app;
        app = await _signedIn(
          tester,
          api(
            routes: {
              'POST /api/auth/logout-all': (_) async {
                await app.session.expire();
                // The answer arrives a few frames later, as on a phone.
                await Future<void>.delayed(const Duration(milliseconds: 250));
                return noContent();
              },
            },
          ),
        );
        await _tap(tester, '$_account.log-out-everywhere');
        await _tap(tester, '$_account.log-out-everywhere-confirm');

        expect(byId(ScreenIds.logIn), findsOneWidget);
        expect(byId('${ScreenIds.logIn}.session-expired'), findsNothing);
        expect(app.session.ended, SessionEnd.loggedOutEverywhere);
      },
    );
  });

  group('long texts', () {
    // 40+ characters without a space must not overflow a row on a small phone.
    const longEmail =
        'cinephile.with.a.really.long.address.name@solaris-film-club.test';
    const longName = 'a_very_long_username_that_fills_rows';

    void smallPhone(WidgetTester tester) {
      tester.view.physicalSize = const Size(360, 740);
      tester.view.devicePixelRatio = 1;
      addTearDown(tester.view.reset);
    }

    testWidgets(
      'M-ACCOUNT-01 keeps a long e-mail and Google address on one line',
      (tester) async {
        smallPhone(tester);
        await _signedIn(
          tester,
          api(
            me: meJson(
              email: longEmail,
              username: longName,
              googleEmail: longEmail,
            ),
          ),
          google: FakeGoogle(),
        );
        expect(tester.takeException(), isNull);
        expect(find.text(longEmail), findsOneWidget);
        expect(find.text('Connected · $longEmail'), findsOneWidget);
        expect(find.text('@$longName'), findsOneWidget);
      },
    );

    testWidgets('M-ACCOUNT-04 and M-AUTH-03 wrap a long e-mail', (
      tester,
    ) async {
      smallPhone(tester);
      await _signedIn(
        tester,
        api(me: meJson(email: longEmail, hasPassword: false)),
        at: Paths.setPassword,
      );
      expect(tester.takeException(), isNull);
      expect(find.textContaining(longEmail), findsOneWidget);
    });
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
      expect(find.text('Username saved.'), findsOneWidget);
    });

    testWidgets('Save waits for a new name (UI-058)', (tester) async {
      await _signedIn(tester, api(), at: Paths.changeUsername);
      Button save() => tester.widget<Button>(
        find.byWidgetPredicate((w) => w is Button && w.id == '$_username.save'),
      );
      expect(save().onPressed, isNull);
      await tester.enterText(byId('$_username.username'), 'ece_films');
      await tester.pump();
      expect(save().onPressed, isNotNull);
    });

    testWidgets('an unexpected server error is a banner (UI-130)', (
      tester,
    ) async {
      await _signedIn(
        tester,
        api(
          routes: {
            'PATCH /api/users/me/username': (_) =>
                apiError(500, 'internal', 'Something went wrong. Try again.'),
          },
        ),
        at: Paths.changeUsername,
      );
      await tester.enterText(byId('$_username.username'), 'ece_films');
      await _tap(tester, '$_username.save');
      expect(byId('$_username.error'), findsOneWidget);
      expect(find.text('Lowercase a–z, 0–9 and _'), findsOneWidget);
    });

    testWidgets('a verified account (403 forbidden) is told why it keeps its '
        'name (SR-34, #407)', (tester) async {
      const keeps =
          'A verified account keeps its username. Ask an admin if it needs to change.';
      await _signedIn(
        tester,
        api(
          routes: {
            // Its own code; the screen reads the code, not the message.
            'PATCH /api/users/me/username': (_) =>
                apiError(403, 'forbidden', 'forbidden'),
          },
        ),
        at: Paths.changeUsername,
      );
      await tester.enterText(byId('$_username.username'), 'festival');
      await _tap(tester, '$_username.save');
      expect(find.text(keeps), findsOneWidget);
      expect(find.text('That username is taken.'), findsNothing);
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
        at: Paths.changeUsername,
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
          at: Paths.changePassword,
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

        expect(byId('$_password.current-password.error'), findsOneWidget);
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
        await app.go(tester, Paths.changePassword);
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
      final app = await _signedIn(tester, api(), at: Paths.changePassword);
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
      final app = await _signedIn(tester, api(), at: Paths.changePassword);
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
      expect(findText('Delete your account?'), findsOneWidget);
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

    // Deleting the account also ends its sessions in the API before the answer arrives.
    testWidgets(
      'an end announced before the answer still says it was deleted',
      (tester) async {
        late TestApp app;
        app = await _signedIn(
          tester,
          api(
            routes: {
              'DELETE /api/auth/account': (_) async {
                await app.session.expire();
                await Future<void>.delayed(const Duration(milliseconds: 250));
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
        await _tap(tester, '$_account.delete-confirm');

        expect(byId(ScreenIds.welcome), findsOneWidget);
        expect(find.text('Your account was deleted.'), findsOneWidget);
        expect(app.session.ended, isNot(SessionEnd.expired));
      },
    );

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

    testWidgets('without a password, Google confirms it (never the username)', (
      tester,
    ) async {
      final google = FakeGoogle(['confirm-1']);
      final app = await _signedIn(
        tester,
        api(
          me: meJson(hasPassword: false, googleEmail: 'ece@gmail.test'),
          routes: {
            'DELETE /api/auth/account': (_) =>
                apiError(422, 'validation', "couldn't confirm with Google"),
          },
        ),
        google: google,
      );
      await _tap(tester, '$_account.delete-account');
      expect(
        find.text('Sign in with Google again to confirm.'),
        findsOneWidget,
      );
      expect(byId('$_account.delete-confirmation'), findsNothing);

      // Delete waits for the Google confirmation.
      await _tap(tester, '$_account.delete-confirm');
      expect(app.to('/api/auth/account'), isEmpty);

      await _tap(tester, '$_account.delete-google');
      expect(find.text('Confirmed with Google.'), findsOneWidget);
      await _tap(tester, '$_account.delete-confirm');

      expect(TestApp.body(app.to('/api/auth/account').single), {
        'google_id_token': 'confirm-1',
      });
      expect(
        find.text(
          "Couldn't confirm with Google. Use the Google account connected to "
          'Solaris. Nothing was deleted.',
        ),
        findsOneWidget,
      );
      expect(app.session.status, SessionStatus.signedIn);
    });

    testWidgets('without a password, a confirmed Google deletes the account', (
      tester,
    ) async {
      final app = await _signedIn(
        tester,
        api(
          me: meJson(hasPassword: false, googleEmail: 'ece@gmail.test'),
          routes: {'DELETE /api/auth/account': (_) => noContent()},
        ),
        google: FakeGoogle(),
      );
      await _tap(tester, '$_account.delete-account');
      await _tap(tester, '$_account.delete-google');
      await _tap(tester, '$_account.delete-confirm');

      expect(byId(ScreenIds.welcome), findsOneWidget);
      expect(find.text('Your account was deleted.'), findsOneWidget);
      expect(await app.store.read(), isNull);
    });

    testWidgets('a cancelled Google confirmation deletes nothing', (
      tester,
    ) async {
      final app = await _signedIn(
        tester,
        api(me: meJson(hasPassword: false, googleEmail: 'ece@gmail.test')),
        google: FakeGoogle([GoogleFailure.cancelled]),
      );
      await _tap(tester, '$_account.delete-account');
      await _tap(tester, '$_account.delete-google');

      expect(
        find.text('Sign in with Google again to confirm.'),
        findsOneWidget,
      );
      expect(app.to('/api/auth/account'), isEmpty);
    });

    testWidgets('without Google on this phone, set a password first', (
      tester,
    ) async {
      final app = await _signedIn(
        tester,
        api(me: meJson(hasPassword: false, googleEmail: 'ece@gmail.test')),
      );
      await _tap(tester, '$_account.delete-account');
      expect(
        find.text(
          'Google sign-in is not available here. Set a password first, then '
          'confirm with it.',
        ),
        findsOneWidget,
      );
      await _tap(tester, '$_account.delete-confirm');
      expect(app.to('/api/auth/account'), isEmpty);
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

    testWidgets('a short 429 wait is not "1 minutes" (UI-122)', (tester) async {
      await _signedIn(
        tester,
        api(routes: {'DELETE /api/auth/account': (_) => rateLimited(30)}),
      );
      await _tap(tester, '$_account.delete-account');
      await tester.enterText(
        byId('$_account.delete-confirmation'),
        'my-password-1',
      );
      await _tap(tester, '$_account.delete-confirm');
      expect(
        find.text('Too many attempts. Try again in 30 seconds.'),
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
      expect(findText('Delete your account?'), findsNothing);
      expect(app.to('/api/auth/account'), isEmpty);
    });
  });

  group('M-SETTINGS-02 Region', () {
    testWidgets('lists the API countries, Turkey first and Default', (
      tester,
    ) async {
      await _signedIn(tester, api(), at: Paths.region);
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
      expect(findText('Default'), findsOneWidget);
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
        at: Paths.region,
      );
      await _tap(tester, '$_region.country-de');

      expect(TestApp.body(app.to('/api/users/me/country').single), {
        'country': 'DE',
      });
      expect(find.text('Saved.'), findsOneWidget);
      expect(app.session.me?.country, 'DE');
    });

    testWidgets(
      "lists the server's countries and searches them by name (BG-ID-07)",
      (tester) async {
        await _signedIn(
          tester,
          api(
            routes: {
              'GET /api/users/countries': (_) => json(200, [
                {'code': 'AR', 'name': 'Argentina'},
                {'code': 'AU', 'name': 'Australia'},
                {'code': 'TR', 'name': 'Turkey'},
              ]),
            },
          ),
          at: Paths.region,
        );
        expect(byId('$_region.country-ar'), findsOneWidget);
        expect(byId('$_region.country-au'), findsOneWidget);
        expect(byId('$_region.country-de'), findsNothing);
        final turkey = tester.getTopLeft(byId('$_region.country-tr')).dy;
        final argentina = tester.getTopLeft(byId('$_region.country-ar')).dy;
        expect(turkey, lessThan(argentina));

        await tester.enterText(byId('$_region.search'), 'arg');
        await tester.pump();
        expect(byId('$_region.country-ar'), findsOneWidget);
        expect(byId('$_region.country-au'), findsNothing);
      },
    );

    testWidgets("the Region row names the server's country", (tester) async {
      await _signedIn(
        tester,
        api(
          me: meJson(country: 'AR'),
          routes: {
            'GET /api/users/countries': (_) => json(200, [
              {'code': 'AR', 'name': 'Argentina'},
            ]),
          },
        ),
        at: Paths.settings,
      );
      await _reveal(tester, '$_settings.region');
      expect(find.text('Argentina'), findsOneWidget);
    });

    testWidgets('the settings Region row opens the picker', (tester) async {
      await _signedIn(tester, api(), at: Paths.settings);
      await _tap(tester, '$_settings.region');
      expect(byId(_region), findsOneWidget);
    });
  });

  testWidgets('a guest asking for the settings goes to Welcome', (
    tester,
  ) async {
    final app = await TestApp.pump(tester, handler: api());
    await app.go(tester, Paths.account);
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
        at: Paths.changeUsername,
      );
      await tester.enterText(byId('$_username.username'), 'ece_films');
      await tester.pump();
      await tester.tap(byId('$_username.save'));
      // Short pumps let the request finish before the countdown's first tick.
      for (var i = 0; i < 3; i++) {
        await tester.pump(const Duration(milliseconds: 100));
      }
      expect(find.text('Try again in 4:00:00'), findsOneWidget);
    });
  });

  group('M-ACCOUNT-01 Connected accounts (Google)', () {
    testWidgets('shows the connected address; Disconnect removes it', (
      tester,
    ) async {
      var linked = true;
      final app = await _signedIn(tester, (request) {
        final key = '${request.method} ${request.path}';
        if (key == 'DELETE /api/auth/google/link') {
          linked = false;
          return noContent();
        }
        if (key == 'GET /api/auth/me') {
          return json(
            200,
            meJson(googleEmail: linked ? 'ece.films@gmail.test' : null),
          );
        }
        return apiError(404, 'not_found');
      }, google: FakeGoogle());
      expect(find.text('CONNECTED ACCOUNTS'), findsOneWidget);
      expect(find.text('Connected · ece.films@gmail.test'), findsOneWidget);

      await _tap(tester, '$_account.disconnect-google');

      expect(app.to('/api/auth/google/link').single.method, 'DELETE');
      expect(
        find.text('Google disconnected. Other devices were logged out.'),
        findsOneWidget,
      );
      expect(find.text('Not connected'), findsOneWidget);
      expect(app.session.me?.googleLinked, isFalse);
    });

    testWidgets('M-ACCOUNT-01.google-only-account: Disconnect is disabled with '
        'the reason', (tester) async {
      final app = await _signedIn(
        tester,
        api(me: meJson(hasPassword: false, googleEmail: 'ece@gmail.test')),
      );
      expect(
        find.text(
          'Set a password first, so you can still log in after disconnecting '
          'Google.',
        ),
        findsOneWidget,
      );
      await _tap(tester, '$_account.disconnect-google');
      expect(app.to('/api/auth/google/link'), isEmpty);
    });

    /// Connect is one step (ADR 0027): it opens Google's picker at once, no password and no
    /// sheet.
    Future<void> connect(WidgetTester tester) =>
        _tap(tester, '$_account.connect-google');

    void expectNoPasswordAsked() {
      expect(
        find.byWidgetPredicate((w) => w is TextField && w.obscureText),
        findsNothing,
      );
      expect(find.byType(BottomSheet), findsNothing);
      expect(find.textContaining('Enter your password'), findsNothing);
    }

    testWidgets('Connect asks for no password and links the Google account', (
      tester,
    ) async {
      var linked = false;
      final google = FakeGoogle(['link-1']);
      final app = await _signedIn(tester, (request) {
        final key = '${request.method} ${request.path}';
        if (key == 'POST /api/auth/google/link') {
          linked = true;
          return noContent();
        }
        if (key == 'GET /api/auth/me') {
          return json(
            200,
            meJson(googleEmail: linked ? 'ece@gmail.test' : null),
          );
        }
        return apiError(404, 'not_found');
      }, google: google);
      expect(find.text('Not connected'), findsOneWidget);

      await connect(tester);

      expect(google.calls, 1);
      expect(TestApp.body(app.to('/api/auth/google/link').single), {
        'id_token': 'link-1',
      });
      expectNoPasswordAsked();
      expect(find.text('Google connected.'), findsOneWidget);
      expect(find.text('Connected · ece@gmail.test'), findsOneWidget);
    });

    testWidgets("someone else's Google account is refused", (tester) async {
      final app = await _signedIn(
        tester,
        api(
          routes: {
            'POST /api/auth/google/link': (_) => apiError(409, 'conflict'),
          },
        ),
        google: FakeGoogle(),
      );
      await connect(tester);
      expectNoPasswordAsked();
      expect(
        find.text(
          'That Google account is connected to another Solaris account.',
        ),
        findsOneWidget,
      );
      expect(app.session.status, SessionStatus.signedIn);
    });

    testWidgets('a cancelled picker says so and links nothing', (tester) async {
      final app = await _signedIn(
        tester,
        api(),
        google: FakeGoogle([GoogleFailure.cancelled]),
      );
      await connect(tester);
      expect(find.text('Google sign-in was cancelled.'), findsOneWidget);
      expect(app.to('/api/auth/google/link'), isEmpty);
    });

    testWidgets('an unexpected Google error says so and Connect works again', (
      tester,
    ) async {
      await _signedIn(
        tester,
        api(),
        google: FakeGoogle([Exception('PlatformException')]),
      );
      await connect(tester);
      expect(find.text("Couldn't connect Google. Try again."), findsOneWidget);
      // C-BUTTON (the foundation's `Button`) carries the test id inside it.
      final button = tester.widget<Button>(
        find.ancestor(
          of: byId('$_account.connect-google'),
          matching: find.byType(Button),
        ),
      );
      expect(button.onPressed, isNotNull);
    });

    testWidgets('a refused Disconnect says to set a password, whatever the '
        'server wording', (tester) async {
      await _signedIn(
        tester,
        api(
          me: meJson(googleEmail: 'ece@gmail.test'),
          routes: {
            'DELETE /api/auth/google/link': (_) =>
                apiError(409, 'conflict', 'no'),
          },
        ),
        google: FakeGoogle(),
      );
      await _tap(tester, '$_account.disconnect-google');
      expect(
        find.text(
          'Set a password first, so you can still log in after disconnecting '
          'Google.',
        ),
        findsOneWidget,
      );
    });

    testWidgets('without Google and nothing linked there is no section', (
      tester,
    ) async {
      await _signedIn(tester, api());
      expect(find.text('CONNECTED ACCOUNTS'), findsNothing);
    });

    testWidgets('Log out of all devices names Google when it is connected', (
      tester,
    ) async {
      await _signedIn(tester, api(me: meJson(googleEmail: 'ece@gmail.test')));
      await _tap(tester, '$_account.log-out-everywhere');
      expect(
        find.text(
          "You'll be logged out everywhere, including this phone. Log back in "
          'with your password or Google.',
        ),
        findsOneWidget,
      );
    });
  });

  // After a session ended on one of these screens, logging in reopens it alone (UI-171).
  group('A settings screen with nothing below it', () {
    for (final (path, id, parent) in [
      (Paths.account, _account, _settings),
      (Paths.region, _region, _settings),
      (Paths.privacy, ScreenIds.privacy, _settings),
      (Paths.blockedUsers, ScreenIds.blockedUsers, _settings),
      (Paths.changeUsername, _username, _account),
      (Paths.changePassword, _password, _account),
      (Paths.setPassword, _setPassword, _account),
    ]) {
      testWidgets('$id: Back opens $parent', (tester) async {
        await _signedIn(tester, api(), at: path);
        expect(byId(id), findsOneWidget);
        await _tap(tester, '$id.back');
        expect(byId(id), findsNothing);
        expect(byId(parent), findsOneWidget);
      });
    }

    testWidgets('a saved username opens the account', (tester) async {
      await _signedIn(
        tester,
        api(
          routes: {
            'PATCH /api/users/me/username': (_) =>
                json(200, meJson(username: 'ece_films')),
          },
        ),
        at: Paths.changeUsername,
      );
      await tester.enterText(byId('$_username.username'), 'ece_films');
      await _tap(tester, '$_username.save');
      expect(byId(_account), findsOneWidget);
    });

    testWidgets('a changed password opens the account', (tester) async {
      await _signedIn(
        tester,
        api(routes: {'POST /api/auth/password/change': (_) => noContent()}),
        at: Paths.changePassword,
      );
      await tester.enterText(
        byId('$_password.current-password'),
        'old password here',
      );
      await tester.enterText(
        byId('$_password.new-password'),
        'a new long password',
      );
      await _tap(tester, '$_password.change-password');
      expect(byId(_account), findsOneWidget);
    });
  });
}
