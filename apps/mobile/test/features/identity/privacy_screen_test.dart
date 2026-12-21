import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/users/models/privacy_level.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/design/design.dart';

import '../../support/accounts.dart';
import '../../support/app.dart';

const _id = ScreenIds.privacy;
const _preview = ScreenIds.privacyPreview;
const _path = '/api/users/me/privacy';

Map<String, Object?> privacyJson({
  String profile = 'public',
  String diary = 'public',
  String reviews = 'public',
  String lists = 'public',
  String watchlist = 'public',
  String stats = 'public',
  bool twins = true,
}) => {
  'profile': profile,
  'diary': diary,
  'reviews': reviews,
  'lists': lists,
  'watchlist': watchlist,
  'stats': stats,
  'use_ratings_for_twins': twins,
};

/// `PrivacyPreview`: what [viewer] would see; every part unless said otherwise.
Map<String, Object?> previewJson(
  String viewer, {
  bool profile = true,
  bool diary = true,
}) => {
  'viewer': viewer,
  'profile': profile,
  'diary': diary,
  'reviews': true,
  'lists': true,
  'watchlist': true,
  'stats': true,
};

/// A privacy API that keeps the settings: `GET` answers them, `PATCH` applies the body, unless
/// [patch] answers first (return `null` to fall through to the default).
class _PrivacyApi {
  _PrivacyApi([Map<String, Object?>? initial])
    : settings = {...(initial ?? privacyJson())};

  Map<String, Object?> settings;
  FutureOr<ResponseBody?> Function(RequestOptions request)? patch;
  ResponseBody? load;

  /// `GET /api/users/me/privacy/preview?viewer=` (BG-ID-06) by viewer; without one, 404.
  Map<String, Map<String, Object?>> previews = {};

  FutureOr<ResponseBody> call(RequestOptions request) async {
    final key = '${request.method} ${request.path}';
    if (key == 'GET /api/auth/me') return json(200, meJson());
    if (key == 'GET $_path') return load ?? json(200, settings);
    if (key == 'GET $_path/preview') {
      final answer = previews[request.queryParameters['viewer']];
      return answer == null ? apiError(404, 'not_found') : json(200, answer);
    }
    if (key == 'PATCH $_path') {
      final answer = await patch?.call(request);
      if (answer != null) return answer;
      settings = {...settings, ...TestApp.body(request)};
      return json(200, settings);
    }
    return apiError(404, 'not_found');
  }
}

Future<TestApp> _open(
  WidgetTester tester,
  _PrivacyApi api, {
  String at = Paths.privacy,
}) async {
  final app = await TestApp.pump(
    tester,
    handler: api.call,
    stored: storedTokens,
  );
  await app.go(tester, at);
  return app;
}

Future<void> _tap(WidgetTester tester, String id) async {
  await tester.ensureVisible(byId(id));
  await tester.pumpAndSettle();
  await tester.tap(byId(id));
  await tester.pumpAndSettle();
}

/// The level control (C-SEGMENTED, the foundation's `Segmented`), which carries the test id
/// inside it.
Segmented<PrivacyLevel> _control(WidgetTester tester, String id) =>
    tester.widget<Segmented<PrivacyLevel>>(
      find.ancestor(
        of: byId(id),
        matching: find.byType(Segmented<PrivacyLevel>),
      ),
    );

PrivacyLevel _selected(WidgetTester tester, String id) =>
    _control(tester, id).value!;

/// `Segmented` opens or locks all its options together.
bool _enabled(WidgetTester tester, String id, PrivacyLevel level) {
  final control = _control(tester, id);
  return control.onChanged != null &&
      control.options.any((option) => option.value == level);
}

List<Map<String, Object?>> _patches(TestApp app) =>
    app.to(_path).where((r) => r.method == 'PATCH').map(TestApp.body).toList();

void main() {
  group('M-PRIVACY-01 Privacy settings', () {
    testWidgets('the settings hub opens Privacy', (tester) async {
      await _open(tester, _PrivacyApi(), at: Paths.settings);
      await _tap(tester, '${ScreenIds.settings}.privacy');
      expect(byId(_id), findsOneWidget);
    });

    testWidgets('shows the stored levels and the defaults text', (
      tester,
    ) async {
      await _open(
        tester,
        _PrivacyApi(privacyJson(diary: 'matches_only', watchlist: 'private')),
      );
      expect(
        find.text(
          'Choose who can see your cinema. Changes save automatically.',
        ),
        findsOneWidget,
      );
      expect(_selected(tester, '$_id.profile'), PrivacyLevel.public);
      expect(_selected(tester, '$_id.diary'), PrivacyLevel.matchesOnly);
      expect(_selected(tester, '$_id.watchlist'), PrivacyLevel.private);
      expect(_selected(tester, '$_id.statistics'), PrivacyLevel.public);
      expect(
        find.text('Everyone can see your cinema, even without logging in.'),
        findsOneWidget,
      );
    });

    testWidgets('a change sends only its own field and says it saved', (
      tester,
    ) async {
      final app = await _open(tester, _PrivacyApi());
      await _tap(tester, '$_id.diary.matches-only');

      expect(_patches(app), [
        {'diary': 'matches_only'},
      ]);
      expect(_selected(tester, '$_id.diary'), PrivacyLevel.matchesOnly);
      expect(find.text('Privacy settings saved'), findsOneWidget);
    });

    testWidgets('"Saving" shows while the change is on its way', (
      tester,
    ) async {
      final api = _PrivacyApi();
      final gate = Completer<void>();
      api.patch = (request) async {
        await gate.future;
        return null;
      };
      await _open(tester, api);
      await tester.ensureVisible(byId('$_id.reviews.private'));
      await tester.tap(byId('$_id.reviews.private'));
      await tester.pump();

      expect(byId('$_id.saving'), findsOneWidget);
      // The control applies at once.
      expect(_selected(tester, '$_id.reviews'), PrivacyLevel.private);

      gate.complete();
      await tester.pumpAndSettle();
      expect(byId('$_id.saving'), findsNothing);
    });

    testWidgets('two quick changes are sent one after another and both stay', (
      tester,
    ) async {
      final api = _PrivacyApi();
      final first = Completer<void>();
      var calls = 0;
      api.patch = (request) async {
        calls++;
        if (calls == 1) await first.future;
        return null;
      };
      final app = await _open(tester, api);

      await tester.ensureVisible(byId('$_id.diary.private'));
      await tester.tap(byId('$_id.diary.private'));
      await tester.pump();
      await tester.ensureVisible(byId('$_id.statistics.matches-only'));
      await tester.tap(byId('$_id.statistics.matches-only'));
      // Let the first request through the app's interceptors (the spinner never settles).
      for (var i = 0; i < 5; i++) {
        await tester.pump(const Duration(milliseconds: 20));
      }

      // The second waits for the first answer.
      expect(_patches(app), hasLength(1));
      expect(_selected(tester, '$_id.statistics'), PrivacyLevel.matchesOnly);

      first.complete();
      await tester.pumpAndSettle();
      expect(_patches(app), [
        {'diary': 'private'},
        {'stats': 'matches_only'},
      ]);
      expect(_selected(tester, '$_id.diary'), PrivacyLevel.private);
      expect(_selected(tester, '$_id.statistics'), PrivacyLevel.matchesOnly);
    });

    testWidgets(
      'a failed change goes back and "Try again" resends it (.save-failed)',
      (tester) async {
        final api = _PrivacyApi();
        var fail = true;
        api.patch = (request) =>
            fail ? apiError(500, 'internal', 'Something went wrong.') : null;
        final app = await _open(tester, api);

        await _tap(tester, '$_id.lists.private');
        expect(_selected(tester, '$_id.lists'), PrivacyLevel.public);
        expect(byId('$_id.save-failed'), findsOneWidget);
        expect(
          find.text("Couldn't save. Your previous levels are kept."),
          findsOneWidget,
        );

        fail = false;
        await _tap(tester, '$_id.save-failed.try-again');
        expect(_patches(app), [
          {'lists': 'private'},
          {'lists': 'private'},
        ]);
        expect(_selected(tester, '$_id.lists'), PrivacyLevel.private);
        expect(byId('$_id.save-failed'), findsNothing);
      },
    );

    testWidgets('429 counts down on "Try again"', (tester) async {
      final api = _PrivacyApi();
      api.patch = (request) => rateLimited(30);
      await _open(tester, api);

      await _tap(tester, '$_id.diary.private');
      expect(find.text('Try again in 0:30'), findsOneWidget);
      final button = tester.widget<TextButton>(
        find.descendant(
          of: byId('$_id.save-failed.try-again'),
          matching: find.byType(TextButton),
        ),
      );
      expect(button.onPressed, isNull);

      // While it counts down, nothing else can be changed (review #6).
      expect(_control(tester, '$_id.reviews').onChanged, isNull);
      final twins = tester.widget<SwitchListTile>(
        find.descendant(
          of: byId('$_id.use-ratings-for-twins'),
          matching: find.byType(SwitchListTile),
        ),
      );
      expect(twins.onChanged, isNull);
    });

    testWidgets(
      'a stricter profile limits the sections; every option stays open',
      (tester) async {
        await _open(tester, _PrivacyApi(privacyJson(profile: 'matches_only')));
        expect(
          find.text(
            'Limited by profile: Matches only. Only your film twins (mutual matches) can see it.',
          ),
          findsNWidgets(5),
        );
        // The section keeps its own choice, and every level can still be chosen, so a section
        // can be set before the profile opens up.
        expect(_selected(tester, '$_id.diary'), PrivacyLevel.public);
        for (final level in PrivacyLevel.values) {
          expect(
            _enabled(tester, '$_id.diary', level),
            isTrue,
            reason: '$level',
          );
        }
      },
    );

    testWidgets(
      'under a private profile a section can be set to matches only in advance',
      (tester) async {
        final app = await _open(
          tester,
          _PrivacyApi(privacyJson(profile: 'private')),
        );
        await _tap(tester, '$_id.diary.matches-only');

        expect(_patches(app), [
          {'diary': 'matches_only'},
        ]);
        expect(_selected(tester, '$_id.diary'), PrivacyLevel.matchesOnly);
        // Still limited: the profile's level applies until it opens up.
        expect(
          find.text('Limited by profile: Private. Only you can see it.'),
          findsNWidgets(5),
        );
      },
    );

    testWidgets(
      'a failure with a second change queued: both go back, one retry',
      (tester) async {
        final api = _PrivacyApi();
        final first = Completer<void>();
        var fail = true;
        api.patch = (request) async {
          if (!fail) return null;
          await first.future;
          return apiError(500, 'internal');
        };
        final app = await _open(tester, api);

        await tester.ensureVisible(byId('$_id.diary.private'));
        await tester.tap(byId('$_id.diary.private'));
        await tester.pump();
        await tester.ensureVisible(byId('$_id.statistics.matches-only'));
        await tester.tap(byId('$_id.statistics.matches-only'));
        await tester.pump();
        first.complete();
        await tester.pumpAndSettle();

        expect(_selected(tester, '$_id.diary'), PrivacyLevel.public);
        expect(_selected(tester, '$_id.statistics'), PrivacyLevel.public);
        fail = false;
        await _tap(tester, '$_id.save-failed.try-again');
        expect(_patches(app).last, {
          'diary': 'private',
          'stats': 'matches_only',
        });
        expect(_selected(tester, '$_id.diary'), PrivacyLevel.private);
        expect(_selected(tester, '$_id.statistics'), PrivacyLevel.matchesOnly);
      },
    );

    testWidgets('changes still save after leaving the screen (review #1)', (
      tester,
    ) async {
      final api = _PrivacyApi();
      final first = Completer<void>();
      var calls = 0;
      api.patch = (request) async {
        calls++;
        if (calls == 1) await first.future;
        return null;
      };
      final app = await _open(tester, api, at: Paths.settings);
      await _tap(tester, '${ScreenIds.settings}.privacy');

      await tester.ensureVisible(byId('$_id.profile.private'));
      await tester.tap(byId('$_id.profile.private'));
      await tester.pump();
      await tester.ensureVisible(byId('$_id.diary.private'));
      await tester.tap(byId('$_id.diary.private'));
      await tester.pump();
      await tester.pageBack();
      await tester.pump();
      first.complete();
      await tester.pumpAndSettle();

      expect(byId(_id), findsNothing);
      expect(_patches(app), [
        {'profile': 'private'},
        {'diary': 'private'},
      ]);
      expect(api.settings['diary'], 'private');
    });

    // SR-64: a change queued by one account is never sent for the next one.
    testWidgets('the queue stops when the session changes', (tester) async {
      final api = _PrivacyApi();
      final first = Completer<void>();
      var calls = 0;
      api.patch = (request) async {
        calls++;
        if (calls == 1) await first.future;
        return null;
      };
      final app = await _open(tester, api);

      await tester.ensureVisible(byId('$_id.diary.private'));
      await tester.tap(byId('$_id.diary.private'));
      await tester.pump();
      await tester.ensureVisible(byId('$_id.statistics.matches-only'));
      await tester.tap(byId('$_id.statistics.matches-only'));
      for (var i = 0; i < 5; i++) {
        await tester.pump(const Duration(milliseconds: 20));
      }
      expect(_patches(app), hasLength(1));

      // The user logs out and another account signs in while the first change is on its way.
      await app.session.end(SessionEnd.loggedOut);
      await app.session.signIn(
        const Tokens(accessToken: 'b-access', refreshToken: 'b-refresh'),
      );
      first.complete();
      await tester.pumpAndSettle();

      expect(_patches(app), [
        {'diary': 'private'},
      ]);
      expect(api.settings['stats'], 'public');
    });

    testWidgets('a change that fails after leaving still says so', (
      tester,
    ) async {
      final api = _PrivacyApi();
      final first = Completer<void>();
      api.patch = (request) async {
        await first.future;
        return apiError(500, 'internal');
      };
      await _open(tester, api, at: Paths.settings);
      await _tap(tester, '${ScreenIds.settings}.privacy');

      await tester.ensureVisible(byId('$_id.diary.private'));
      await tester.tap(byId('$_id.diary.private'));
      await tester.pump();
      await tester.pageBack();
      await tester.pump();
      first.complete();
      await tester.pumpAndSettle();

      expect(byId(ScreenIds.settings), findsOneWidget);
      expect(
        find.text("Couldn't save. Your previous levels are kept."),
        findsOneWidget,
      );
    });

    testWidgets('the profile set to Private limits every section', (
      tester,
    ) async {
      await _open(tester, _PrivacyApi());
      await _tap(tester, '$_id.profile.private');
      expect(
        find.text(
          'Only you can see your cinema. Everyone else gets "not found".',
        ),
        findsOneWidget,
      );
      expect(
        find.text('Limited by profile: Private. Only you can see it.'),
        findsNWidgets(5),
      );
    });

    testWidgets(
      'with the Diary public it never says nobody can see my ratings (UI-187)',
      (tester) async {
        await _open(tester, _PrivacyApi());
        expect(find.textContaining('obody else can see'), findsNothing);
        expect(
          find.text(
            'Your ratings follow your Diary: everyone can see them, even '
            'without logging in.',
          ),
          findsOneWidget,
        );
        await _tap(tester, '$_id.diary.private');
        expect(
          find.text('Your ratings follow your Diary: only you can see them.'),
          findsOneWidget,
        );
      },
    );

    testWidgets('"Use my ratings for film twins" turns off', (tester) async {
      final app = await _open(tester, _PrivacyApi());
      expect(find.text('Use my ratings for film twins'), findsOneWidget);
      expect(
        find.text(
          'Your ratings help find your film twins. Who can see them follows '
          'your Diary.',
        ),
        findsOneWidget,
      );

      await _tap(tester, '$_id.use-ratings-for-twins');
      expect(_patches(app), [
        {'use_ratings_for_twins': false},
      ]);
      expect(
        find.text(
          "You won't appear in other people's film twins, match suggestions or shared "
          'favorites. You still see your own film twins.',
        ),
        findsOneWidget,
      );
    });

    testWidgets('a failed load offers to try again', (tester) async {
      final api = _PrivacyApi()..load = apiError(500, 'internal');
      await _open(tester, api);
      // C-ERROR-STATE names its button `<id>.retry`.
      expect(byId('$_id.load-failed.retry'), findsOneWidget);

      api.load = null;
      await _tap(tester, '$_id.load-failed.retry');
      expect(byId('$_id.profile'), findsOneWidget);
    });
  });

  group('M-PRIVACY-02 Profile preview', () {
    testWidgets('preview as a visitor lists only what visitors see', (
      tester,
    ) async {
      await _open(
        tester,
        _PrivacyApi(
          privacyJson(
            diary: 'matches_only',
            watchlist: 'private',
            stats: 'matches_only',
          ),
        ),
      );
      await _tap(tester, '$_id.preview-visitor');

      expect(byId(_preview), findsOneWidget);
      expect(find.text('PREVIEW AS: VISITOR'), findsOneWidget);
      expect(
        find.text(
          "Diary and Statistics are for matches and Watchlist is private, so visitors don't see them.",
        ),
        findsOneWidget,
      );
      expect(byId('$_preview.section.reviews'), findsOneWidget);
      expect(byId('$_preview.section.lists'), findsOneWidget);
      expect(byId('$_preview.section.diary'), findsNothing);
      expect(byId('$_preview.section.watchlist'), findsNothing);
    });

    testWidgets('switch the viewer inside the banner, then exit', (
      tester,
    ) async {
      await _open(tester, _PrivacyApi(privacyJson(watchlist: 'private')));
      await _tap(tester, '$_id.preview-logged-in');
      expect(find.text('PREVIEW AS: LOGGED-IN USER'), findsOneWidget);

      await _tap(tester, '$_preview.viewer.match');
      expect(find.text('PREVIEW AS: MATCH'), findsOneWidget);
      expect(
        find.text('Film twins see everything except your private Watchlist.'),
        findsOneWidget,
      );
      expect(byId('$_preview.section.diary'), findsOneWidget);

      await _tap(tester, '$_preview.exit');
      expect(byId(_id), findsOneWidget);
    });

    testWidgets('a private profile previews as "not found"', (tester) async {
      await _open(tester, _PrivacyApi(privacyJson(profile: 'private')));
      await _tap(tester, '$_id.preview-visitor');
      expect(
        find.text('Your profile is Private, so visitors get this screen.'),
        findsOneWidget,
      );
      expect(byId('$_preview.not-found'), findsOneWidget);
      expect(findText('Nothing here'), findsOneWidget);
    });

    testWidgets('after a failed change the preview shows what is in place', (
      tester,
    ) async {
      final api = _PrivacyApi();
      api.patch = (request) => apiError(500, 'internal');
      await _open(tester, api);
      // The change failed, so the preview shows what is in place: everything public.
      await _tap(tester, '$_id.diary.private');
      await _tap(tester, '$_id.preview-visitor');
      expect(find.text('Visitors see everything.'), findsOneWidget);
    });

    testWidgets(
      "the server's answer decides what the viewer sees (BG-ID-06, UI-015)",
      (tester) async {
        // The levels would show every section; the server hides Diary from visitors.
        final api = _PrivacyApi()
          ..previews = {
            'visitor': previewJson('visitor', diary: false),
            'match': previewJson('match', profile: false),
          };
        final app = await _open(tester, api);
        await _tap(tester, '$_id.preview-visitor');

        expect(
          app.to('$_path/preview').single.queryParameters['viewer'],
          'visitor',
        );
        expect(byId('$_preview.section.diary'), findsNothing);
        expect(byId('$_preview.section.reviews'), findsOneWidget);

        // Each viewer is asked when chosen; a hidden profile is "not found".
        await _tap(tester, '$_preview.viewer.match');
        expect(
          app.to('$_path/preview').map((r) => r.queryParameters['viewer']),
          ['visitor', 'match'],
        );
        expect(byId('$_preview.not-found'), findsOneWidget);
      },
    );

    testWidgets('an extra that is not a preview goes back to Privacy', (
      tester,
    ) async {
      final app = await _open(tester, _PrivacyApi(), at: Paths.settings);
      await app.go(tester, Paths.privacyPreview, extra: 'visitor');
      expect(byId(_preview), findsNothing);
      expect(byId(_id), findsOneWidget);
    });

    testWidgets('without settings the route goes back to Privacy', (
      tester,
    ) async {
      await _open(tester, _PrivacyApi(), at: Paths.privacyPreview);
      expect(byId(_id), findsOneWidget);
    });
  });
}
