import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/design/design.dart';
import 'package:solaris/features/identity/parts.dart';

import '../../support/google.dart';
import '../profile/fixtures.dart';
import 'privacy_screen_test.dart' show previewJson, privacyJson;

/// The account screens after something changed: a corrected field, a wait that passed while the
/// app was away, an answer that came late, a page that ran empty.
void main() {
  /// The API: [answer] first, else the account, else 404.
  FutureOr<ResponseBody> Function(RequestOptions) api(
    FutureOr<ResponseBody?> Function(String key, RequestOptions r) answer,
  ) => (r) async {
    final found = await answer('${r.method} ${r.path}', r);
    if (found != null) return found;
    return r.path == '/api/auth/me'
        ? json(200, meJson())
        : apiError(404, 'not_found');
  };

  Future<TestApp> open(
    WidgetTester tester,
    String path,
    FutureOr<ResponseBody?> Function(String key, RequestOptions r) answer,
  ) async {
    final app = await TestApp.pump(
      tester,
      stored: storedTokens,
      handler: api(answer),
    );
    await app.go(tester, path);
    return app;
  }

  Future<void> tap(WidgetTester tester, String id) async {
    await tester.ensureVisible(byId(id));
    await tester.pumpAndSettle();
    await tester.tap(byId(id));
    await tester.pumpAndSettle();
  }

  group('M-AUTH-06 (MCA-021)', () {
    const id = ScreenIds.chooseUsername;
    Future<TestApp> firstSignIn(WidgetTester tester) async {
      final app = await TestApp.pump(
        tester,
        google: FakeGoogle(),
        handler: api(
          (key, r) => switch (key) {
            'POST /api/auth/google' => json(
              200,
              googleTokenJson(
                created: true,
                user: meJson(username: 'ece_yilmaz', hasPassword: false),
              ),
            ),
            'GET /api/users/username-available' => () {
              final name = r.queryParameters['username']! as String;
              return json(200, {
                'available': name != 'ece' && name != 'ece_films',
                'reason': name == 'ece' || name == 'ece_films' ? 'taken' : null,
              });
            }(),
            _ => null,
          },
        ),
      );
      await tap(tester, '${ScreenIds.welcome}.google');
      return app;
    }

    Future<void> type(WidgetTester tester, String name) async {
      await tester.enterText(byId('$id.username'), name);
      await tester.pump(const Duration(milliseconds: 500));
      await tester.pumpAndSettle();
    }

    testWidgets('our own suggestion is free without asking', (tester) async {
      final app = await firstSignIn(tester);
      expect(find.text('Suggested for you · available'), findsOneWidget);
      expect(find.text('NOW OPEN'), findsOneWidget);
      expect(app.to('/api/users/username-available'), isEmpty);
    });

    testWidgets('a taken name says so while typing, is not NOW OPEN, and free '
        'names are offered', (tester) async {
      await firstSignIn(tester);
      await type(tester, 'ece');
      expect(find.text('That username is taken.'), findsOneWidget);
      expect(find.text('NOW OPEN'), findsNothing);
      expect(find.text("YOUR CINEMA'S MARQUEE"), findsNothing);
      expect(find.text('@ece_films'), findsNothing, reason: 'taken too');
      await tap(tester, '$id.free-1');
      await tester.pump(const Duration(milliseconds: 500));
      await tester.pumpAndSettle();
      expect(find.text('ece_cinema'), findsOneWidget);
      expect(find.text('That username is taken.'), findsNothing);
      expect(find.text('NOW OPEN'), findsOneWidget);
    });
  });

  group('M-AUTH-04', () {
    const id = ScreenIds.logIn;
    Future<TestApp> logIn(
      WidgetTester tester,
      ResponseBody Function() answer,
    ) async {
      final app = await TestApp.pump(
        tester,
        google: FakeGoogle(),
        handler: (_) => answer(),
      );
      await tap(tester, '${ScreenIds.welcome}.log-in');
      return app;
    }

    Future<void> submit(WidgetTester tester, String email) async {
      await tester.enterText(byId('$id.email'), email);
      await tester.enterText(byId('$id.password'), 'popcorn-and-tea');
      await tester.pump();
      await tap(tester, '$id.log-in');
    }

    testWidgets('too many attempts stop that e-mail only, and the banner goes '
        'with the wait (MCA-028)', (tester) async {
      final app = await logIn(tester, () => rateLimited(42));
      await submit(tester, 'ece@solaris.test');
      expect(byId('$id.too-many-attempts'), findsOneWidget);
      // Another account is not limited.
      await tester.enterText(byId('$id.email'), 'mert@solaris.test');
      await tester.pumpAndSettle();
      expect(byId('$id.too-many-attempts'), findsNothing);
      await tap(tester, '$id.log-in');
      expect(app.to('/api/auth/login'), hasLength(2));
      expect(byId('$id.too-many-attempts'), findsOneWidget);
      await tester.pump(const Duration(seconds: 43));
      await tester.pumpAndSettle();
      expect(byId('$id.too-many-attempts'), findsNothing);
    });

    testWidgets('a corrected field loses its error (MOB-002)', (tester) async {
      await logIn(tester, () => apiError(401, 'unauthorized'));
      await submit(tester, 'ece@solaris.test');
      expect(byId('$id.password.error'), findsOneWidget);
      await tester.enterText(byId('$id.password'), 'popcorn-and-tea-2');
      await tester.pump();
      expect(byId('$id.password.error'), findsNothing);
    });

    testWidgets('the keyboard takes the place of Google (MOB-003)', (
      tester,
    ) async {
      await logIn(tester, () => apiError(401, 'unauthorized'));
      expect(find.text('or with e-mail'), findsOneWidget);
      tester.view.viewInsets = const FakeViewPadding(bottom: 600);
      addTearDown(tester.view.resetViewInsets);
      await tester.pumpAndSettle();
      expect(find.text('or with e-mail'), findsNothing);
      expect(byId('$id.email'), findsOneWidget);
    });
  });

  testWidgets('a wait goes on while the app is away (MCA-031)', (tester) async {
    var now = DateTime(2026, 12, 23, 20);
    final wait = WaitCountdown(now: () => now)
      ..start(const Duration(seconds: 60));
    addTearDown(wait.dispose);
    for (final state in [
      AppLifecycleState.inactive,
      AppLifecycleState.hidden,
      AppLifecycleState.paused,
    ]) {
      tester.binding.handleAppLifecycleStateChanged(state);
    }
    now = now.add(const Duration(seconds: 90));
    for (final state in [
      AppLifecycleState.hidden,
      AppLifecycleState.inactive,
      AppLifecycleState.resumed,
    ]) {
      tester.binding.handleAppLifecycleStateChanged(state);
    }
    expect(wait.running, isFalse);
  });

  group('M-ACCOUNT-03 (MCB-039)', () {
    const id = ScreenIds.changePassword;
    Future<void> submit(WidgetTester tester, ResponseBody Function() answer) =>
        open(
          tester,
          Paths.changePassword,
          (key, _) => key == 'POST /api/auth/password/change' ? answer() : null,
        ).then((_) async {
          await tester.enterText(byId('$id.current-password'), 'old-password');
          await tester.enterText(
            byId('$id.new-password'),
            'quiet-harbour-lantern-47',
          );
          await tap(tester, '$id.change-password');
        });

    testWidgets('no connection is not the new password\'s fault', (
      tester,
    ) async {
      await submit(tester, () => offline(RequestOptions()));
      expect(byId('$id.new-password.error'), findsNothing);
      expect(find.byType(NetworkErrorNotice), findsOneWidget);
    });

    testWidgets('neither is a server error', (tester) async {
      await submit(tester, () => apiError(500, 'internal'));
      expect(byId('$id.new-password.error'), findsNothing);
      expect(find.byType(FormErrorNotice), findsOneWidget);
    });
  });

  testWidgets('M-SETTINGS-02 a search without a match says so (MCB-040)', (
    tester,
  ) async {
    await open(tester, Paths.region, (_, _) => null);
    await tester.enterText(find.byType(TextField), 'atlantis');
    await tester.pumpAndSettle();
    expect(byId('${ScreenIds.region}.no-match'), findsOneWidget);
  });

  testWidgets('M-SAFETY-03 the next page comes when the first is all '
      'unblocked (MCB-041)', (tester) async {
    Map<String, Object?> user(String name, String id) => {
      'id': id,
      'username': name,
      'blocked_at': '2026-11-01T10:00:00Z',
    };
    const first = '0193a5d2-0000-7000-8000-000000000001';
    const second = '0193a5d2-0000-7000-8000-000000000002';
    await open(
      tester,
      Paths.blockedUsers,
      (key, r) => switch (key) {
        'GET /api/users/me/blocks' => json(200, {
          'items': r.queryParameters['page'] == 2
              ? [user('second', second)]
              : [user('first', first)],
          'page': r.queryParameters['page'] ?? 1,
          'has_more': r.queryParameters['page'] != 2,
        }),
        'DELETE /api/users/me/blocks/$first' => noContent(),
        _ => null,
      },
    );
    const id = ScreenIds.blockedUsers;
    if (byId('$id.row.$second.unblock').evaluate().isEmpty) {
      await tap(tester, '$id.row.$first.unblock');
      await tap(tester, '$id.unblock-confirm');
    }
    expect(find.text('@second'), findsOneWidget);
  });

  group('M-PRIVACY-02', () {
    const id = ScreenIds.privacyPreview;
    const privacy = ScreenIds.privacy;

    testWidgets('it is my cinema with my films, not a list of names '
        '(MCB-015)', (tester) async {
      await open(
        tester,
        Paths.privacy,
        (key, r) => switch (key) {
          'GET /api/users/me/privacy' => json(200, privacyJson()),
          'GET /api/users/me/privacy/preview' => json(
            200,
            previewJson('visitor', diary: false),
          ),
          'GET /api/profiles/ece' => json(200, lobby()),
          _ when key.endsWith('/shelves') => json(
            200,
            shelvesPage([film(1, 'Whiplash')]),
          ),
          _ when key.endsWith('/watchlist') => json(
            200,
            watchlistPage([film(2, 'Alien')]),
          ),
          _ => null,
        },
      );
      await tap(tester, '$privacy.preview-visitor');
      expect(findText('Ece Yılmaz'), findsOneWidget);
      await tester.scrollUntilVisible(
        byId('$id.section.watchlist'),
        200,
        scrollable: find.byType(Scrollable).first,
      );
      expect(
        find.descendant(
          of: byId('$id.section.watchlist'),
          matching: find.byWidgetPredicate(
            (w) => w is PosterCard && w.title == 'Alien',
          ),
        ),
        findsOneWidget,
      );
      // The visitor does not get my diary.
      expect(byId('$id.section.diary'), findsNothing);
      expect(
        find.byWidgetPredicate((w) => w is PosterCard && w.title == 'Whiplash'),
        findsNothing,
      );
    });

    testWidgets('the server is asked after the change is saved (MCB-045)', (
      tester,
    ) async {
      final saving = Completer<void>();
      final log = <String>[];
      await open(tester, Paths.privacy, (key, r) async {
        if (key == 'PATCH /api/users/me/privacy') {
          await saving.future;
          log.add('saved');
          return json(200, privacyJson(diary: 'private'));
        }
        if (key == 'GET /api/users/me/privacy/preview') {
          log.add('preview');
          return json(200, previewJson('visitor', diary: false));
        }
        return key == 'GET /api/users/me/privacy'
            ? json(200, privacyJson())
            : null;
      });
      await tester.ensureVisible(byId('$privacy.diary.private'));
      await tester.tap(byId('$privacy.diary.private'));
      await tester.pump(const Duration(milliseconds: 300));
      await tester.ensureVisible(byId('$privacy.preview-visitor'));
      await tester.tap(byId('$privacy.preview-visitor'));
      await tester.pump(const Duration(seconds: 1));
      saving.complete();
      await tester.pumpAndSettle();
      expect(log, ['saved', 'preview']);
    });
  });
}
