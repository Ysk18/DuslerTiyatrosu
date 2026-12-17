@Tags(['visual'])
library;

import 'dart:async';
import 'dart:io';
import 'dart:ui' as ui;

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/api/generated/solaris_api.dart' hide PrivacyPreview;
import 'package:solaris/app/app.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/core/api/api_client.dart';
import 'package:solaris/core/api/token_refresher.dart';
import 'package:solaris/core/session/google_auth.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/features/identity/check_inbox_screen.dart';
import 'package:solaris/features/identity/privacy_preview_screen.dart';
import 'package:solaris/features/identity/privacy_rules.dart';

import '../support/accounts.dart';
import '../support/app.dart';
import '../support/google.dart';
import 'visual_harness.dart';

/// The identity screens (M-AUTH, M-SETTINGS, M-ACCOUNT, M-PRIVACY, M-SAFETY-03) in the whole app
/// (router, session, fake API) at the two phone sizes, written to
/// `$VISUAL_OUT/../identity/mobile/<screen>-<width>.png` next to the design frames.
String get _out =>
    Platform.environment['VISUAL_OUT'] ??
    '/home/eemreyazc/DuslerTiyatrosu-worktrees/.rebuild/shots/identity/mobile';

const _longEmail =
    'cinephile.with.a.really.long.address.name@solaris-film-club.test';

Map<String, Object?> _privacy({
  String profile = 'public',
  String diary = 'public',
  String watchlist = 'public',
  String stats = 'public',
}) => {
  'profile': profile,
  'diary': diary,
  'reviews': 'public',
  'lists': 'public',
  'watchlist': watchlist,
  'stats': stats,
  'use_ratings_for_twins': true,
};

Map<String, Object?> _blocked(String username, int n, String at) => {
  'id': '0193a5d2-0000-7000-8000-00000000000$n',
  'username': username,
  'blocked_at': at,
};

/// A signed-in user's API with design-like data; [routes] answer first.
Handler _api({
  Map<String, Object?>? me,
  Map<String, Object?>? privacy,
  List<Map<String, Object?>>? blocks,
  Map<String, FutureOr<ResponseBody> Function(RequestOptions)> routes =
      const {},
}) => (request) {
  final key = '${request.method} ${request.path}';
  final answer = routes[key];
  if (answer != null) return answer(request);
  return switch (key) {
    'GET /api/auth/me' => json(
      200,
      me ??
          meJson(
            email: 'ece@itu.edu.tr',
            username: 'ecewatches',
            googleEmail: 'ece.yilmaz@gmail.com',
          ),
    ),
    'GET /api/users/me/privacy' => json(200, privacy ?? _privacy()),
    'GET /api/verification/me' => json(200, {'application': null}),
    'GET /api/users/me/blocks' => json(200, {
      'items':
          blocks ??
          [
            _blocked('mertkareler', 1, '2026-11-03T10:00:00Z'),
            _blocked('spoilerking', 2, '2026-10-21T10:00:00Z'),
            _blocked('reel_talk_99', 3, '2026-09-02T10:00:00Z'),
          ],
      'page': 1,
      'has_more': false,
    }),
    _ when request.method == 'GET' => apiError(404, 'not_found'),
    _ => accepted(),
  };
};

final _boundary = GlobalKey();

/// The app at [size] with [handler], signed in when [signedIn].
Future<SessionController> _pumpApp(
  WidgetTester tester,
  Size size, {
  required Handler handler,
  bool signedIn = true,
  GoogleAuth google = const NoGoogle(),
}) async {
  await tester.runAsync(loadAppFonts);
  tester.view.physicalSize = size;
  tester.view.devicePixelRatio = 1;
  tester.view.padding = const FakeViewPadding(top: 24, bottom: 16);
  tester.view.viewPadding = const FakeViewPadding(top: 24, bottom: 16);
  addTearDown(tester.view.reset);
  final store = MemoryTokenStore(signedIn ? storedTokens : null);
  final adapter = FakeAdapter(handler);
  const baseUrl = 'http://api.test';
  final sessionless = AuthClient(
    createBaseDio(baseUrl: baseUrl)..httpClientAdapter = adapter,
  );
  final session = SessionController(store, auth: sessionless);
  final dio = createDio(
    baseUrl: baseUrl,
    session: session,
    refresher: ApiTokenRefresher(sessionless),
  )..httpClientAdapter = adapter;
  await tester.pumpWidget(
    RepaintBoundary(
      key: _boundary,
      child: AppScope(
        session: session,
        api: SolarisApi(dio),
        google: google,
        child: SolarisApp(session: session),
      ),
    ),
  );
  await session.restore();
  await tester.pumpAndSettle();
  return session;
}

Future<void> _go(WidgetTester tester, String location, {Object? extra}) async {
  final context = tester.element(find.byType(Scaffold).first);
  GoRouter.of(context).go(location, extra: extra);
  await tester.pumpAndSettle();
}

Future<void> _push(
  WidgetTester tester,
  String location, {
  Object? extra,
}) async {
  final context = tester.element(find.byType(Scaffold).first);
  unawaited(GoRouter.of(context).push(location, extra: extra));
  await tester.pumpAndSettle();
}

Future<void> _tap(WidgetTester tester, String id) async {
  await tester.ensureVisible(byId(id));
  await tester.pumpAndSettle();
  await tester.tap(byId(id));
  await tester.pump();
  await tester.pump(const Duration(milliseconds: 400));
}

Future<void> _capture(WidgetTester tester, String name) async {
  await tester.pump(const Duration(milliseconds: 400));
  await tester.runAsync(() async {
    final render =
        _boundary.currentContext!.findRenderObject()! as RenderRepaintBoundary;
    final image = await render.toImage();
    final bytes = await image.toByteData(format: ui.ImageByteFormat.png);
    image.dispose();
    final file = File('$_out/$name.png');
    await file.parent.create(recursive: true);
    await file.writeAsBytes(bytes!.buffer.asUint8List());
  });
}

/// Ends the test with no timers left (countdowns, toasts).
Future<void> _done(WidgetTester tester) async {
  await tester.pumpWidget(const SizedBox());
  await tester.pump(const Duration(seconds: 7));
}

void main() {
  for (final MapEntry(key: width, value: size) in phoneSizes.entries) {
    group('$width dp', () {
      testWidgets('M-AUTH-01 Welcome', (tester) async {
        await _pumpApp(
          tester,
          size,
          handler: _api(),
          signedIn: false,
          google: FakeGoogle([GoogleFailure.failed]),
        );
        await _capture(tester, 'M-AUTH-01-$width');
        await _tap(tester, 'M-AUTH-01.google');
        await tester.pumpAndSettle();
        await _capture(tester, 'M-AUTH-01.google-failed-$width');
        await _done(tester);
      });

      testWidgets('M-AUTH-02 Create account', (tester) async {
        await _pumpApp(
          tester,
          size,
          handler: _api(),
          signedIn: false,
          google: FakeGoogle(),
        );
        await _push(tester, Paths.createAccount);
        await _capture(tester, 'M-AUTH-02-$width');
        await tester.enterText(byId('M-AUTH-02.email'), 'ece@itu');
        await tester.enterText(byId('M-AUTH-02.username'), 'e!');
        await tester.enterText(byId('M-AUTH-02.password'), 'short');
        await _tap(tester, 'M-AUTH-02.create-account');
        FocusManager.instance.primaryFocus?.unfocus();
        await tester.pumpAndSettle();
        await _capture(tester, 'M-AUTH-02.errors-$width');
        await _done(tester);
      });

      testWidgets('M-AUTH-03 Check your inbox', (tester) async {
        await _pumpApp(tester, size, handler: _api(), signedIn: false);
        await _go(
          tester,
          Paths.checkInbox,
          extra: const CheckInbox(email: 'ece@itu.edu.tr'),
        );
        await tester.pump(const Duration(seconds: 12));
        await _capture(tester, 'M-AUTH-03-$width');
        await _go(
          tester,
          Paths.checkInbox,
          extra: const CheckInbox(email: _longEmail, kind: InboxKind.reset),
        );
        await _capture(tester, 'M-AUTH-03.reset-long-$width');
        await _done(tester);
      });

      testWidgets('M-AUTH-04 Log in', (tester) async {
        await _pumpApp(
          tester,
          size,
          handler: (request) => request.path == '/api/auth/login'
              ? apiError(403, 'email_not_verified')
              : accepted(),
          signedIn: false,
          google: FakeGoogle(),
        );
        await _push(tester, Paths.logIn);
        await _capture(tester, 'M-AUTH-04-$width');
        await tester.enterText(byId('M-AUTH-04.email'), 'ece@itu.edu.tr');
        await tester.enterText(byId('M-AUTH-04.password'), 'popcorn-and-tea');
        await _tap(tester, 'M-AUTH-04.log-in');
        FocusManager.instance.primaryFocus?.unfocus();
        await tester.pumpAndSettle();
        await _capture(tester, 'M-AUTH-04.e-mail-not-verified-$width');
        await _done(tester);
      });

      testWidgets('M-AUTH-04 wrong password and too many', (tester) async {
        var calls = 0;
        await _pumpApp(
          tester,
          size,
          handler: (request) => request.path == '/api/auth/login'
              ? (++calls == 1 ? apiError(401, 'unauthorized') : rateLimited(42))
              : accepted(),
          signedIn: false,
        );
        await _push(tester, Paths.logIn);
        await tester.enterText(byId('M-AUTH-04.email'), 'ece@itu.edu.tr');
        await tester.enterText(byId('M-AUTH-04.password'), 'wrong-password');
        await _tap(tester, 'M-AUTH-04.log-in');
        FocusManager.instance.primaryFocus?.unfocus();
        await tester.pumpAndSettle();
        await _capture(tester, 'M-AUTH-04.wrong-e-mail-or-password-$width');
        await _tap(tester, 'M-AUTH-04.log-in');
        await _capture(tester, 'M-AUTH-04.too-many-attempts-$width');
        await _done(tester);
      });

      testWidgets('M-AUTH-06 Pick your username', (tester) async {
        await _pumpApp(
          tester,
          size,
          handler: (request) => request.path == '/api/auth/google'
              ? json(
                  200,
                  googleTokenJson(
                    created: true,
                    user: meJson(username: 'ece_yilmaz', hasPassword: false),
                  ),
                )
              : accepted(),
          signedIn: false,
          google: FakeGoogle(),
        );
        await _tap(tester, 'M-AUTH-01.google');
        await tester.pumpAndSettle();
        await _capture(tester, 'M-AUTH-06-$width');
        await _done(tester);
      });

      testWidgets('M-AUTH-07 Forgot password and M-AUTH-08', (tester) async {
        final session = await _pumpApp(
          tester,
          size,
          handler: _api(),
          signedIn: false,
        );
        await _push(tester, Paths.logIn);
        await _push(tester, Paths.forgotPassword, extra: 'ece@itu.edu.tr');
        await _capture(tester, 'M-AUTH-07-$width');
        await session.markSuspended();
        await tester.pumpAndSettle();
        await _capture(tester, 'M-AUTH-08.suspended-no-reason-$width');
        await _done(tester);
      });

      testWidgets('M-SETTINGS-01 and M-SETTINGS-02', (tester) async {
        await _pumpApp(tester, size, handler: _api());
        await _push(tester, Paths.settings);
        await _capture(tester, 'M-SETTINGS-01.settings-$width');
        await _tap(tester, 'M-SETTINGS-01.log-out');
        await tester.pumpAndSettle();
        await _capture(tester, 'M-SETTINGS-01.log-out-$width');
        await _tap(tester, 'M-SETTINGS-01.log-out-cancel');
        await tester.pumpAndSettle();
        await _push(tester, Paths.region);
        await _capture(tester, 'M-SETTINGS-02-$width');
        await _done(tester);
      });

      testWidgets('M-ACCOUNT-01 Account and security', (tester) async {
        await _pumpApp(tester, size, handler: _api(), google: FakeGoogle());
        await _push(tester, Paths.account);
        await _capture(tester, 'M-ACCOUNT-01.account-security-$width');
        await _tap(tester, 'M-ACCOUNT-01.log-out-everywhere');
        await tester.pumpAndSettle();
        await _capture(tester, 'M-ACCOUNT-01.log-out-of-all-devices-$width');
        await _tap(tester, 'M-ACCOUNT-01.log-out-everywhere-cancel');
        await tester.pumpAndSettle();
        await _tap(tester, 'M-ACCOUNT-01.delete-account');
        await tester.pumpAndSettle();
        await _capture(tester, 'M-ACCOUNT-01.delete-account-$width');
        await _done(tester);
      });

      testWidgets('M-ACCOUNT-01 Google-only, long e-mail', (tester) async {
        await _pumpApp(
          tester,
          size,
          handler: _api(
            me: meJson(
              email: _longEmail,
              username: 'a_very_long_username_that_fills_rows',
              hasPassword: false,
              googleEmail: _longEmail,
            ),
          ),
          google: FakeGoogle(),
        );
        await _push(tester, Paths.account);
        await _capture(tester, 'M-ACCOUNT-01.google-only-account-long-$width');
        await _done(tester);
      });

      testWidgets('M-ACCOUNT-02..04', (tester) async {
        await _pumpApp(tester, size, handler: _api());
        await _push(tester, Paths.account);
        await _push(tester, Paths.changeUsername);
        await _capture(tester, 'M-ACCOUNT-02-$width');
        await _go(tester, Paths.changePassword);
        await _capture(tester, 'M-ACCOUNT-03-$width');
        await _go(tester, Paths.setPassword);
        await _capture(tester, 'M-ACCOUNT-04-$width');
        await _done(tester);
      });

      testWidgets('M-PRIVACY-01 Privacy', (tester) async {
        await _pumpApp(
          tester,
          size,
          handler: _api(privacy: _privacy(diary: 'matches_only')),
        );
        await _push(tester, Paths.privacy);
        await _capture(tester, 'M-PRIVACY-01-$width');
        await tester.drag(
          find.byType(Scrollable).first,
          const Offset(0, -1400),
        );
        await tester.pumpAndSettle();
        await _capture(tester, 'M-PRIVACY-01.bottom-$width');
        await _done(tester);
      });

      testWidgets('M-PRIVACY-01 profile private, save failed', (tester) async {
        await _pumpApp(
          tester,
          size,
          handler: _api(
            privacy: _privacy(profile: 'private'),
            routes: {
              'PATCH /api/users/me/privacy': (_) => apiError(500, 'internal'),
            },
          ),
        );
        await _push(tester, Paths.privacy);
        await _tap(tester, 'M-PRIVACY-01.diary.matches-only');
        await tester.pumpAndSettle();
        await _capture(tester, 'M-PRIVACY-01.save-failed-$width');
        await _done(tester);
      });

      testWidgets('M-PRIVACY-02 Preview', (tester) async {
        await _pumpApp(tester, size, handler: _api());
        await _push(tester, Paths.privacy);
        final settings = PrivacySettings.fromJson(
          _privacy(
            diary: 'matches_only',
            watchlist: 'private',
            stats: 'matches_only',
          ),
        );
        await _push(
          tester,
          Paths.privacyPreview,
          extra: PrivacyPreview(settings: settings, viewer: Viewer.visitor),
        );
        await _capture(tester, 'M-PRIVACY-02.preview-as-visitor-$width');
        await _tap(tester, 'M-PRIVACY-02.viewer.match');
        await tester.pumpAndSettle();
        await _capture(tester, 'M-PRIVACY-02.preview-as-match-$width');
        await _go(
          tester,
          Paths.privacyPreview,
          extra: PrivacyPreview(
            settings: PrivacySettings.fromJson(_privacy(profile: 'private')),
            viewer: Viewer.visitor,
          ),
        );
        await _capture(
          tester,
          'M-PRIVACY-02.preview-as-visitor-profile-private-$width',
        );
        await _done(tester);
      });

      testWidgets('M-SAFETY-03 Blocked users', (tester) async {
        await _pumpApp(tester, size, handler: _api());
        await _push(tester, Paths.blockedUsers);
        await _capture(tester, 'M-SAFETY-03-$width');
        await _tap(
          tester,
          'M-SAFETY-03.row.0193a5d2-0000-7000-8000-000000000001.unblock',
        );
        await tester.pumpAndSettle();
        await _capture(tester, 'M-SAFETY-03.unblock-confirmation-$width');
        await _done(tester);
      });

      testWidgets('M-SAFETY-03 empty', (tester) async {
        await _pumpApp(tester, size, handler: _api(blocks: []));
        await _push(tester, Paths.blockedUsers);
        await _capture(tester, 'M-SAFETY-03.empty-$width');
        await _done(tester);
      });
    });
  }
}
