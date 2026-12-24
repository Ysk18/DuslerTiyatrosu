@Tags(['visual'])
library;

import 'dart:io';
import 'dart:ui' as ui;

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/notification_center.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/features/social/overlay.dart';
import 'package:solaris/features/social/routes.dart';
import 'package:solaris/design/blue_tick_sheet.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../../support/accounts.dart';
import '../../support/app.dart';
import '../../visual/visual_harness.dart';
import 'fixtures.dart';

/// The social area's screens at the two phone sizes, for the comparison with the design frames
/// (`.rebuild/frames/M-TWINS-*`, `M-VERIFIED-*`, `M-NOTIF-*`). Output: `$VISUAL_OUT`, e.g.
/// `.rebuild/shots/social/mobile`.

final _twins = twinList([
  twin(),
  twin(
    id: selin,
    username: 'selin',
    percent: 84,
    relation: 'request_sent',
    shared: 3,
  ),
  twin(
    id: club,
    username: 'kadikoyfilmclub',
    verified: true,
    percent: 81,
    relation: 'matched',
    shared: 2,
  ),
  twin(id: mert, username: 'mert', percent: 79, relation: 'request_received'),
  twin(
    id: '0190e6c0-0000-7000-8000-0000000000e1',
    username: 'zeynep',
    percent: 76,
    shared: 2,
  ),
  twin(
    id: '0190e6c0-0000-7000-8000-0000000000e2',
    username: 'can',
    percent: 72,
    shared: 1,
  ),
  // Under 10%: still listed, with the quieter Send request (UI-168).
  twin(
    id: '0190e6c0-0000-7000-8000-0000000000e3',
    username: 'deniz',
    percent: 6,
    shared: 0,
  ),
]);

final _notices = [
  notice(
    id: 'n1',
    kind: 'match_requested',
    text: 'mert wants to be film twins',
    actor: user(mert, 'mert'),
  ),
  notice(
    id: 'n2',
    kind: 'night_created',
    text: 'New Movie Night in Slow Cinema Club',
    targetKind: 'movie_night',
    ago: const Duration(hours: 1),
  ),
  notice(
    id: 'n3',
    kind: 'direct_message',
    text: '3 new messages from selin',
    actor: user(selin, 'selin'),
    targetKind: 'conversation',
    room: 'r1',
    ago: const Duration(hours: 2),
  ),
  notice(
    id: 'n4',
    kind: 'match_approved',
    text: 'deniz approved your match. You can message now.',
    actor: user(deniz, 'deniz'),
    read: true,
    ago: const Duration(days: 2),
  ),
  notice(
    id: 'n5',
    kind: 'room_moderator',
    text: 'You are now a room moderator in Slow Cinema Club',
    targetKind: 'room',
    room: 'r2',
    read: true,
    ago: const Duration(days: 3),
  ),
  notice(
    id: 'n6',
    kind: 'content_removed',
    text:
        'Your review of Past Lives was removed. It broke the community rules.',
    targetKind: 'review',
    read: true,
    ago: const Duration(days: 12),
  ),
];

Map<String, Object?> _answers() => {
  'GET /api/auth/me': meJson(),
  ...twinsAnswers(twins: _twins),
  'GET /api/matches/twins/$deniz': twinDetail(),
  'GET /api/recommendations/for-you': forYou(),
  'GET /api/verification/me': {'application': null},
  'GET /api/notifications': page(_notices, unread: 3),
};

ResponseBody _answer(RequestOptions request, Map<String, Object?> answers) {
  final answer = answers['${request.method} ${request.path}'];
  if (answer is ResponseBody) return answer;
  if (answer != null) return json(200, answer);
  return apiError(404, 'not_found');
}

Widget _app(
  String location,
  Map<String, Object?> more, {
  Widget Function(Widget child)? wrap,
}) {
  final answers = {..._answers(), ...more};
  final dio = Dio(BaseOptions(baseUrl: 'http://api.test'))
    ..httpClientAdapter = FakeAdapter((request) => _answer(request, answers));
  final router = GoRouter(
    initialLocation: location,
    routes: [
      ...socialRoutes,
      GoRoute(
        path: '/host',
        builder: (context, state) => Scaffold(
          body: Center(
            child: TextButton(
              key: const ValueKey('open-sheet'),
              onPressed: () =>
                  showBlueTickSheet(context, username: 'kadikoyfilmclub'),
              child: const Text('open'),
            ),
          ),
        ),
      ),
    ],
  );
  return RepaintBoundary(
    child: AppScope(
      session: SessionController(MemoryTokenStore(storedTokens)),
      api: SolarisApi(dio),
      child: MaterialApp.router(
        debugShowCheckedModeBanner: false,
        theme: SolarisTheme.dark(),
        routerConfig: router,
        builder: wrap == null
            ? null
            : (context, child) => wrap(child ?? const SizedBox.shrink()),
      ),
    ),
  );
}

Future<void> _settle(WidgetTester tester, String name) async {
  for (var i = 0; i < 12; i++) {
    await tester.runAsync(() => Future<void>.delayed(Duration.zero));
    await tester.pump(const Duration(milliseconds: 100));
  }
  final boundary = tester.renderObject<RenderRepaintBoundary>(
    find.byType(RepaintBoundary).first,
  );
  await tester.runAsync(() async {
    final image = await boundary.toImage();
    final bytes = await image.toByteData(format: ui.ImageByteFormat.png);
    image.dispose();
    final file = File('$visualOut/$name.png');
    await file.parent.create(recursive: true);
    await file.writeAsBytes(bytes!.buffer.asUint8List());
  });
}

Future<void> _shot(
  WidgetTester tester,
  String name,
  String location, {
  required Size size,
  Map<String, Object?> more = const {},
  Future<void> Function()? then,
}) async {
  await tester.runAsync(loadAppFonts);
  tester.view.physicalSize = size;
  tester.view.devicePixelRatio = 1;
  tester.view.padding = const FakeViewPadding(top: 24, bottom: 16);
  tester.view.viewPadding = const FakeViewPadding(top: 24, bottom: 16);
  addTearDown(tester.view.reset);
  await tester.pumpWidget(_app(location, more));
  await _settle(tester, name);
  if (then != null) {
    await then();
    await _settle(tester, name);
  }
}

Future<void> _tap(WidgetTester tester, Finder finder) async {
  await tester.tap(finder.first, warnIfMissed: false);
  for (var i = 0; i < 6; i++) {
    await tester.pump(const Duration(milliseconds: 100));
  }
}

void main() {
  for (final MapEntry(key: label, value: size) in phoneSizes.entries) {
    testWidgets('M-TWINS-02 twins at $label', (tester) async {
      await _shot(tester, 'M-TWINS-02.twins-$label', '/twins', size: size);
    });

    testWidgets('M-TWINS-02 requests at $label', (tester) async {
      await _shot(
        tester,
        'M-TWINS-02.requests-$label',
        '/twins?tab=requests',
        size: size,
      );
    });

    testWidgets('M-TWINS-02 not enough ratings at $label', (tester) async {
      await _shot(
        tester,
        'M-TWINS-02.not-enough-ratings-$label',
        '/twins',
        size: size,
        more: {
          'GET /api/matches/twins': {
            'status': 'too_few_ratings',
            'ratings_needed': 7,
            'twins': <Object>[],
          },
        },
        then: () => _tap(tester, byId('M-TWINS-02.rate.496243')),
      );
    });

    testWidgets('M-TWINS-01 sheet at $label', (tester) async {
      await _shot(
        tester,
        'M-TWINS-01.sheet-$label',
        '/twins',
        size: size,
        then: () => _tap(tester, byId('M-TWINS-02.twin')),
      );
    });

    testWidgets('M-TWINS-02 matched at $label', (tester) async {
      await _shot(
        tester,
        'M-TWINS-02.matched-$label',
        '/twins',
        size: size,
        more: {'POST /api/matches/requests/$mert/approve': noContent()},
        then: () => _tap(tester, byId('C-RELATION-BUTTON.accept')),
      );
    });

    testWidgets('M-VERIFIED-02 intro at $label', (tester) async {
      await _shot(
        tester,
        'M-VERIFIED-02.intro-$label',
        '/settings/verified',
        size: size,
      );
    });

    testWidgets('M-VERIFIED-03 form at $label', (tester) async {
      await _shot(
        tester,
        'M-VERIFIED-03.application-form-$label',
        '/settings/verified/apply',
        size: size,
      );
    });

    testWidgets('M-VERIFIED-03 required at $label', (tester) async {
      await _shot(
        tester,
        'M-VERIFIED-03.required-fields-empty-$label',
        '/settings/verified/apply',
        size: size,
        then: () => _tap(tester, byId('M-VERIFIED-03.send')),
      );
    });

    testWidgets('M-VERIFIED-03 previous answers at $label', (tester) async {
      await _shot(
        tester,
        'M-VERIFIED-03.form-previous-answers-kept-$label',
        '/settings/verified/apply',
        size: size,
        more: {
          'GET /api/verification/me': {
            'application': application(
              status: 'rejected',
              rejection: 'Please link a page that names this account.',
            ),
          },
        },
      );
    });

    for (final (state, status, extra) in [
      ('pending', 'pending', null),
      ('approved', 'approved', null),
      ('not-approved', 'rejected', 'rejection'),
      ('tick-removed', 'revoked', 'revocation'),
    ]) {
      testWidgets('M-VERIFIED-04 $state at $label', (tester) async {
        await _shot(
          tester,
          'M-VERIFIED-04.$state-$label',
          '/settings/verified',
          size: size,
          more: {
            'GET /api/verification/me': {
              'application': application(
                status: status,
                rejection: extra == 'rejection'
                    ? "We couldn't find the club on the linked page."
                    : null,
                revocation: extra == 'revocation'
                    ? 'The account no longer runs screenings.'
                    : null,
              ),
            },
          },
        );
      });
    }

    testWidgets('M-VERIFIED-05 sheet at $label', (tester) async {
      await _shot(
        tester,
        'M-VERIFIED-05.tick-explainer-sheet-$label',
        '/host',
        size: size,
        then: () => _tap(tester, find.byKey(const ValueKey('open-sheet'))),
      );
    });

    testWidgets('M-NOTIF-01 center at $label', (tester) async {
      await _shot(tester, 'M-NOTIF-01-$label', '/notifications', size: size);
    });

    testWidgets('M-NOTIF-01 all caught up at $label', (tester) async {
      await _shot(
        tester,
        'M-NOTIF-01.all-caught-up-$label',
        '/notifications',
        size: size,
        more: {'GET /api/notifications': page([])},
      );
    });

    testWidgets('M-NOTIF-02 banner at $label', (tester) async {
      final arrival = ValueNotifier<Arrival?>(null);
      await tester.runAsync(loadAppFonts);
      tester.view.physicalSize = size;
      tester.view.devicePixelRatio = 1;
      tester.view.padding = const FakeViewPadding(top: 24, bottom: 16);
      tester.view.viewPadding = const FakeViewPadding(top: 24, bottom: 16);
      addTearDown(tester.view.reset);
      await tester.pumpWidget(
        _app(
          '/notifications',
          {'GET /api/notifications': page([])},
          wrap: (child) => NotificationBanner(
            arrival: arrival,
            onOpen: (_, _) {},
            onDismiss: (_) {},
            child: child,
          ),
        ),
      );
      arrival.value = Arrival(
        NotificationView.fromJson(
          notice(
            id: 'n1',
            kind: 'match_requested',
            text: 'mert wants to be film twins',
            actor: user(mert, 'mert'),
            ago: Duration.zero,
          ),
        ),
        1,
      );
      await _settle(tester, 'M-NOTIF-02.banner-arrives-$label');
    });
  }
}
