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
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/features/profile/add_to_list.dart';
import 'package:solaris/features/profile/data.dart';
import 'package:solaris/features/profile/routes.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../../visual/visual_harness.dart';
import 'fixtures.dart';

/// The profile area's screens at the two phone sizes, for the comparison with the design frames
/// (`.rebuild/frames/M-PROFILE-*`, `M-LISTS-*`, `M-DIARY-*`). Output: `$VISUAL_OUT`, e.g.
/// `.rebuild/shots/profile/mobile`.

final _films = [
  film(1, 'Winter Sleep', year: 2014),
  film(2, 'Once Upon a Time in Anatolia', year: 2011),
  film(3, 'Mustang', year: 2015),
  film(4, 'The Zone of Interest', year: 2023),
  film(5, 'Burning', year: 2018),
  film(6, 'Decision to Leave', year: 2022),
];

Map<String, Answer> _routes() => {
  'GET /api/auth/me': (_) => json(200, meJson()),
  ...cinemaRoutes(
    lobbyJson: lobby(favorites: [aftersun, pastLives, _films[0], _films[2]]),
    watchlist: (_) => json(200, watchlistPage(_films)),
    shelves: (_) => json(200, shelvesPage([arrival, ..._films])),
    lists: (_) => json(
      200,
      listsPage([
        listSummary('l1', 'Turkish new wave', count: 18),
        listSummary('l2', 'Rainy Sunday', count: 24),
      ]),
    ),
  ),
  ...cinemaRoutes(
    username: 'deniz',
    lobbyJson: lobby(
      username: 'deniz',
      id: denizId,
      name: 'Deniz Aydın',
      bio: 'Kaurismäki completist. Will talk about Fallen Leaves for hours.',
      verified: true,
      favorites: [_films[1], _films[3], _films[4], _films[5]],
    ),
  ),
  'GET /api/matches/twins/$denizId': (_) => json(200, twin(percent: 91)),
  'GET /api/matches': (_) => json(200, {'matches': <Object?>[]}),
  'GET /api/matches/requests': (_) =>
      json(200, {'received': <Object?>[], 'sent': <Object?>[]}),
  'GET /api/lists/l1': (_) => json(
    200,
    listDto(
      'l1',
      'Turkish new wave',
      description:
          'Ceylan, Ergüven and the slow, wide-open films that changed how I watch '
          'landscapes.',
      films: _films,
    ),
  ),
  'GET /api/lists/l2': (_) => json(200, listDto('l2', 'Rainy Sunday')),
  'GET /api/lists/l9': (_) => json(
    200,
    listDto(
      'l9',
      'Kaurismaki completist',
      username: 'deniz',
      description: 'Every feature, in the order I would show them to a friend.',
      films: _films,
    ),
  ),
  'GET /api/profiles/ece/diary': (_) => json(
    200,
    diaryPage([
      entry(
        'e1',
        pastLives,
        watchedOn: '2026-11-13',
        rating: 4.5,
        rewatch: true,
        review: 'The bar scene does more than any dialogue could.',
      ),
      entry('e2', _films[5], watchedOn: '2026-11-08', rating: 4),
      entry(
        'e3',
        aftersun,
        watchedOn: '2026-11-03',
        rating: 4.5,
        review: 'The last dance is the whole film.',
        spoiler: true,
      ),
      entry('e4', _films[2], watchedOn: '2026-10-29', rating: 5),
    ]),
  ),
  'GET /api/films': (_) => json(200, {
    'films': [
      for (final f in [..._films, pastLives])
        catalogFilm(f['id']! as int, f['title']! as String),
    ],
    'total': _films.length + 1,
    'has_more': false,
    'page': 1,
  }),
  'GET /api/profiles/me/films/666277': (_) => json(200, {
    'logged': true,
    'on_watchlist': false,
    'rating': 4.5,
    'viewings': 1,
    'lists': <Object?>[],
  }),
};

/// The app around one location, with the fake API: AppScope above a router MaterialApp as in
/// the real app (the harness's `shoot(around:)` does this for a single screen), in the dark theme
/// at device pixel ratio 1 like the frames.
Widget _app(String location, {Map<String, Answer> more = const {}}) {
  final routes = {..._routes(), ...more};
  final dio = Dio(BaseOptions(baseUrl: 'http://api.test'))
    ..httpClientAdapter = FakeAdapter((request) {
      final answer = routes['${request.method} ${request.path}'];
      return answer == null ? apiError(404, 'not_found') : answer(request);
    });
  final router = GoRouter(
    initialLocation: location,
    routes: [
      profileTab,
      ...profileRoutes,
      GoRoute(
        path: '/host',
        builder: (context, state) => Scaffold(
          body: Builder(
            builder: (context) => Center(
              child: TextButton(
                key: const ValueKey('open-sheet'),
                onPressed: () => showAddToListSheet(
                  context,
                  filmId: 666277,
                  title: 'Past Lives',
                ),
                child: const Text('open'),
              ),
            ),
          ),
        ),
      ),
      GoRoute(
        path: '/host-log',
        builder: (context, state) => Scaffold(
          body: Center(
            child: TextButton(
              key: const ValueKey('open-log'),
              onPressed: () => context.push(
                '/log',
                extra: const FilmRef(
                  id: 666277,
                  title: 'Past Lives',
                  year: 2023,
                  director: 'Celine Song',
                ),
              ),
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
      ),
    ),
  );
}

/// Lets the reads finish, then writes the picture again.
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
    await File('$visualOut/$name.png')
        .writeAsBytes(bytes!.buffer.asUint8List());
  });
}

Future<void> _shot(
  WidgetTester tester,
  String name,
  String location, {
  Size size = const Size(390, 844),
  Map<String, Answer> more = const {},
  Future<void> Function()? then,
}) async {
  await tester.runAsync(loadAppFonts);
  tester.view.physicalSize = size;
  tester.view.devicePixelRatio = 1;
  tester.view.padding = const FakeViewPadding(top: 24, bottom: 16);
  tester.view.viewPadding = const FakeViewPadding(top: 24, bottom: 16);
  addTearDown(tester.view.reset);
  await tester.pumpWidget(_app(location, more: more));
  await _settle(tester, name);
  if (then != null) {
    await then();
    await _settle(tester, name);
  }
}

Future<void> _tap(WidgetTester tester, String id) async {
  await tester.tap(byId(id).first, warnIfMissed: false);
  for (var i = 0; i < 6; i++) {
    await tester.pump(const Duration(milliseconds: 100));
  }
}

void main() {
  setUp(() => profileClock = () => DateTime(2026, 11, 16, 21, 4));
  tearDown(() => profileClock = DateTime.now);

  for (final MapEntry(key: label, value: size) in phoneSizes.entries) {
    testWidgets('M-PROFILE-02 finished lobby at $label', (tester) async {
      await _shot(
        tester,
        'M-PROFILE-02.finished-lobby-$label',
        '/profile',
        size: size,
      );
    });

    testWidgets('M-PROFILE-02 first time at $label', (tester) async {
      await _shot(
        tester,
        'M-PROFILE-02.first-time-$label',
        '/profile',
        size: size,
        more: {
          'GET /api/profiles/ece': (_) =>
              json(200, lobby(name: null, bio: null, favorites: [])),
          'GET /api/profiles/ece/watchlist': (_) =>
              json(200, watchlistPage([])),
          'GET /api/profiles/ece/shelves': (_) => json(200, shelvesPage([])),
          'GET /api/profiles/ece/lists': (_) => json(200, listsPage([])),
        },
      );
    });

    testWidgets('M-PROFILE-02 edit mode at $label', (tester) async {
      await _shot(
        tester,
        'M-PROFILE-02.edit-mode-$label',
        '/profile',
        size: size,
        then: () => _tap(tester, 'M-PROFILE-02.edit-cinema'),
      );
    });

    testWidgets('M-PROFILE-03 photo source at $label', (tester) async {
      await _shot(
        tester,
        'M-PROFILE-03.photo-source-$label',
        '/profile',
        size: size,
        then: () => _tap(tester, 'M-PROFILE-02.change-photo'),
      );
    });

    testWidgets('M-PROFILE-01 film twin at $label', (tester) async {
      await _shot(
        tester,
        'M-PROFILE-01.film-twin-profile-$label',
        '/u/deniz',
        size: size,
      );
    });

    testWidgets('M-PROFILE-01 hidden sections at $label', (tester) async {
      await _shot(
        tester,
        'M-PROFILE-01.diary-and-stats-hidden-$label',
        '/u/deniz',
        size: size,
        more: {
          'GET /api/profiles/deniz/shelves': (_) => apiError(404, 'not_found'),
          'GET /api/profiles/deniz/watchlist': (_) =>
              apiError(404, 'not_found'),
        },
      );
    });

    testWidgets('M-PROFILE-04 at $label', (tester) async {
      await _shot(tester, 'M-PROFILE-04-$label', '/profile/edit', size: size);
    });

    testWidgets('M-PROFILE-05 at $label', (tester) async {
      await _shot(
        tester,
        'M-PROFILE-05-$label',
        '/profile/favorites',
        size: size,
        more: {
          'GET /api/profiles/ece': (_) =>
              json(200, lobby(favorites: [aftersun, pastLives])),
        },
      );
    });

    testWidgets('M-LISTS-02 at $label', (tester) async {
      await _shot(tester, 'M-LISTS-02-$label', '/u/ece/lists', size: size);
    });

    testWidgets('M-LISTS-04 mine at $label', (tester) async {
      await _shot(tester, 'M-LISTS-04.mine-$label', '/lists/l1', size: size);
    });

    testWidgets('M-LISTS-04 visited grid at $label', (tester) async {
      await _shot(
        tester,
        'M-LISTS-04.visited-list-$label',
        '/lists/l9',
        size: size,
        then: () => _tap(tester, 'M-LISTS-04.view-grid'),
      );
    });

    testWidgets('M-LISTS-03 edit at $label', (tester) async {
      await _shot(
        tester,
        'M-LISTS-03.reorder-$label',
        '/lists/l1/edit',
        size: size,
      );
    });

    testWidgets('M-LISTS-03 new list at $label', (tester) async {
      await _shot(
        tester,
        'M-LISTS-03.new-list-$label',
        '/lists/new',
        size: size,
      );
    });

    testWidgets('M-LISTS-03 add films at $label', (tester) async {
      await _shot(
        tester,
        'M-LISTS-03.add-films-multi-select-$label',
        '/lists/l1/edit',
        size: size,
        then: () async {
          await _tap(tester, 'M-LISTS-03.add-films');
          await tester.enterText(
            find.descendant(
              of: byId('M-LISTS-03.add-sheet.query'),
              matching: find.byType(EditableText),
            ),
            'a',
          );
          await _tap(tester, 'M-LISTS-03.add-sheet.search');
          await _tap(tester, 'M-LISTS-03.add-sheet.result-${pastLives['id']}');
          await _tap(tester, 'M-LISTS-03.add-sheet.result-${_films[0]['id']}');
        },
      );
    });

    testWidgets('M-LISTS-01 at $label', (tester) async {
      await _shot(
        tester,
        'M-LISTS-01-$label',
        '/host',
        size: size,
        then: () => _tap(tester, 'open-sheet'),
      );
    });

    testWidgets('M-DIARY-04 at $label', (tester) async {
      await _shot(tester, 'M-DIARY-04-$label', '/diary', size: size);
    });

    testWidgets('M-DIARY-03 edit at $label', (tester) async {
      await _shot(
        tester,
        'M-DIARY-03.edit-entry-$label',
        '/diary/entries/e1',
        size: size,
        then: () async {
          await _tap(tester, 'M-DIARY-03.more');
          await _tap(tester, 'M-DIARY-03.edit');
        },
      );
    });

    testWidgets('M-DIARY-03 at $label', (tester) async {
      await _shot(
        tester,
        'M-DIARY-03.entry-detail-$label',
        '/diary/entries/e3',
        size: size,
      );
    });

    testWidgets('M-DIARY-02 at $label', (tester) async {
      await _shot(
        tester,
        'M-DIARY-02.spoiler-on-$label',
        '/film/965150/review',
        size: size,
      );
    });

    testWidgets('M-DIARY-01 search at $label', (tester) async {
      await _shot(tester, 'M-DIARY-01.search-$label', '/log', size: size);
    });

    testWidgets('M-DIARY-01 rated at $label', (tester) async {
      await _shot(
        tester,
        'M-DIARY-01.rated-4-5-$label',
        '/host-log',
        size: size,
        then: () async {
          await _tap(tester, 'open-log');
          await _tap(tester, 'M-DIARY-01.rating.star-5');
          await _tap(tester, 'M-DIARY-01.rating.star-5');
        },
      );
    });

    testWidgets('M-DIARY-05 at $label', (tester) async {
      await _shot(tester, 'M-DIARY-05-$label', '/watchlist', size: size);
    });

    testWidgets('M-DIARY-05 empty at $label', (tester) async {
      await _shot(
        tester,
        'M-DIARY-05.empty-watchlist-$label',
        '/watchlist',
        size: size,
        more: {
          'GET /api/profiles/ece/watchlist': (_) =>
              json(200, watchlistPage([])),
        },
      );
    });
  }
}
