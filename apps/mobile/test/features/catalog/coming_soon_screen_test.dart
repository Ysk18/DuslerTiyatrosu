import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/routes.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/features/catalog/coming_soon_screen.dart';
import 'package:solaris/features/catalog/search_screen.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../../core/api/fake_http.dart';

Map<String, Object?> _film(
  int id,
  String title,
  String date, {
  bool turkish = true,
  List<String> genres = const ['Drama'],
}) => {
  'directors': <Object?>[],
  'platforms': <Object?>[],
  'id': id,
  'title': title,
  'original_title': title,
  'poster_path': null,
  'genres': genres,
  'release_date': date,
  'turkish_date': turkish,
};

Map<String, Object?> _page(
  List<Object?> films, {
  bool more = false,
  int n = 1,
}) => {'total': 0, 'films': films, 'page': n, 'has_more': more};

const _genres = [
  {'id': 18, 'name': 'Drama'},
  {'id': 35, 'name': 'Comedy'},
];

final _longLight = _film(1, 'The Long Light', '2026-11-27');
final _northbound = _film(2, 'Northbound', '2026-12-04', genres: ['Thriller']);
final _glass = _film(
  3,
  'Glass Harbour',
  '2026-12-19',
  turkish: false,
  genres: ['Science Fiction', 'Drama'],
);
final _paper = _film(4, 'Paper Moons', '2027-01-08', genres: ['Comedy']);

String _key(RequestOptions r) {
  final query = r.queryParameters.entries
      .map((e) => '${e.key}=${e.value}')
      .join('&');
  return query.isEmpty ? r.path : '${r.path}?$query';
}

Handler _answers(Map<String, Object?> answers) => (request) {
  final key = _key(request);
  if (answers.containsKey(key)) return json(200, answers[key]!);
  return apiError(404, 'not_found');
};

Finder byId(String id) => find.byKey(ValueKey(id));

final _list = find.byType(Scrollable).last;

Future<FakeAdapter> pumpScreen(
  WidgetTester tester,
  Handler handler, {
  String at = Routes.comingSoon,
}) async {
  // A tall phone, so two month groups fit without scrolling.
  tester.view.physicalSize = const Size(400, 1600);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  final adapter = FakeAdapter(handler);
  final dio = Dio(BaseOptions(baseUrl: 'http://api.test'))
    ..httpClientAdapter = adapter;
  final router = GoRouter(
    initialLocation: at,
    routes: [
      GoRoute(
        path: Routes.comingSoon,
        builder: (_, _) => const ComingSoonScreen(),
      ),
      GoRoute(path: '/search', builder: (_, _) => const SearchScreen()),
      GoRoute(
        path: '/film/:id',
        builder: (_, state) => Text('film ${state.pathParameters['id']}'),
      ),
    ],
  );
  addTearDown(router.dispose);
  await tester.pumpWidget(
    AppScope(
      session: SessionController(MemoryTokenStore()),
      api: SolarisApi(dio),
      child: MaterialApp.router(
        theme: SolarisTheme.dark(),
        routerConfig: router,
      ),
    ),
  );
  await tester.pumpAndSettle();
  return adapter;
}

void main() {
  testWidgets(
    'M-SOON-01: the wall groups films by month, nearest first (FR-06.2)',
    (tester) async {
      await pumpScreen(
        tester,
        _answers({
          '/api/releases/upcoming/genres': _genres,
          '/api/releases/upcoming': _page([_longLight, _northbound, _glass]),
        }),
      );

      expect(byId(ScreenIds.comingSoon), findsOneWidget);
      expect(find.text('COMING SOON'), findsOneWidget);
      expect(find.text('NOVEMBER 2026'), findsOneWidget);
      expect(find.text('1 FILM'), findsOneWidget);
      expect(find.text('DECEMBER 2026'), findsOneWidget);
      expect(find.text('2 FILMS'), findsOneWidget);
      expect(find.text('The Long Light'), findsOneWidget);
      expect(find.text('27 Nov 2026'), findsOneWidget);
      expect(find.text('Thriller'), findsOneWidget);
      expect(
        tester.getTopLeft(find.text('Northbound')).dy,
        greaterThan(tester.getTopLeft(find.text('The Long Light')).dy),
      );
    },
  );

  testWidgets(
    'M-SOON-01: a film without a Turkish date shows the Worldwide date label (FR-06.3)',
    (tester) async {
      await pumpScreen(
        tester,
        _answers({
          '/api/releases/upcoming/genres': _genres,
          '/api/releases/upcoming': _page([_northbound, _glass]),
        }),
      );

      expect(find.text('WORLDWIDE DATE'), findsOneWidget);
      expect(byId('${ScreenIds.comingSoon}.film-3.worldwide'), findsOneWidget);
      expect(byId('${ScreenIds.comingSoon}.film-2.worldwide'), findsNothing);
      expect(find.text('19 Dec 2026'), findsOneWidget);
    },
  );

  testWidgets('M-SOON-01: a genre chip narrows the wall (FR-06.4)', (
    tester,
  ) async {
    final adapter = await pumpScreen(
      tester,
      _answers({
        '/api/releases/upcoming/genres': _genres,
        '/api/releases/upcoming': _page([_longLight, _paper]),
        '/api/releases/upcoming?genre=35': _page([_paper]),
      }),
    );

    await tester.tap(byId('${ScreenIds.comingSoon}.genre-35'));
    await tester.pumpAndSettle();

    expect(
      adapter.requests.map(_key),
      contains('/api/releases/upcoming?genre=35'),
    );
    expect(find.text('Paper Moons'), findsOneWidget);
    expect(find.text('The Long Light'), findsNothing);
    final chip = tester.widget<ChoiceChip>(
      find.descendant(
        of: byId('${ScreenIds.comingSoon}.genre-35'),
        matching: find.byType(ChoiceChip),
      ),
    );
    expect(chip.selected, isTrue);
  });

  testWidgets(
    'M-SOON-01: the next 20 load near the end, then the end of the list shows',
    (tester) async {
      final adapter = await pumpScreen(
        tester,
        _answers({
          '/api/releases/upcoming/genres': _genres,
          '/api/releases/upcoming': _page([
            _longLight,
            _northbound,
            _glass,
          ], more: true),
          '/api/releases/upcoming?page=2': _page([_paper], n: 2),
        }),
      );

      await tester.scrollUntilVisible(
        find.text('Paper Moons'),
        300,
        scrollable: _list,
      );
      await tester.pumpAndSettle();

      expect(
        adapter.requests.map(_key),
        contains('/api/releases/upcoming?page=2'),
      );
      await tester.scrollUntilVisible(
        find.text("That's everything announced so far."),
        300,
        scrollable: _list,
      );
      expect(find.text("That's everything announced so far."), findsOneWidget);
      expect(byId('${ScreenIds.comingSoon}.attribution'), findsOneWidget);
    },
  );

  testWidgets('M-SOON-01: an empty genre says so and goes back to all genres', (
    tester,
  ) async {
    await pumpScreen(
      tester,
      _answers({
        '/api/releases/upcoming/genres': _genres,
        '/api/releases/upcoming': _page([_longLight]),
        '/api/releases/upcoming?genre=35': _page([]),
      }),
    );

    await tester.tap(byId('${ScreenIds.comingSoon}.genre-35'));
    await tester.pumpAndSettle();

    expect(find.text('No comedy coming soon'), findsOneWidget);
    expect(
      find.text('Nothing in this genre is announced yet.'),
      findsOneWidget,
    );
    await tester.tap(byId('${ScreenIds.comingSoon}.show-all'));
    await tester.pumpAndSettle();

    expect(find.text('The Long Light'), findsOneWidget);
  });

  testWidgets('M-SOON-01: a failed load offers to try again', (tester) async {
    var fail = true;
    await pumpScreen(tester, (request) {
      final key = _key(request);
      if (key == '/api/releases/upcoming/genres') return json(200, _genres);
      if (fail) return apiError(500, 'internal');
      return json(200, _page([_northbound]));
    });

    expect(find.text("Couldn't load this."), findsOneWidget);
    fail = false;
    await tester.tap(byId('${ScreenIds.comingSoon}.try-again'));
    await tester.pumpAndSettle();

    expect(find.text('Northbound'), findsOneWidget);
  });

  testWidgets('tapping a film opens its page', (tester) async {
    await pumpScreen(
      tester,
      _answers({
        '/api/releases/upcoming/genres': _genres,
        '/api/releases/upcoming': _page([_northbound]),
      }),
    );

    await tester.tap(find.text('Northbound'));
    await tester.pumpAndSettle();

    expect(find.text('film 2'), findsOneWidget);
  });

  testWidgets('the Search tab opens Coming soon', (tester) async {
    await pumpScreen(
      tester,
      _answers({
        '/api/releases/upcoming/genres': _genres,
        '/api/releases/upcoming': _page([_northbound]),
      }),
      at: '/search',
    );

    await tester.tap(byId('${ScreenIds.search}.coming-soon'));
    await tester.pumpAndSettle();

    expect(byId(ScreenIds.comingSoon), findsOneWidget);
    expect(find.text('Northbound'), findsOneWidget);
  });

  group('M-SOON-01: the watchlist bookmark (FR-06.6)', () {
    Map<String, Object?> state(bool on) => {
      'viewings': 0,
      'lists': <Object?>[],
      'rating': null,
      'on_watchlist': on,
      'logged': false,
    };

    /// Answers by method and path; a change answers `204` unless `fail` names it.
    Handler answers(
      Map<String, Object?> reads, {
      Set<String> fail = const {},
    }) => (request) {
      final key = _key(request);
      if (request.method != 'GET') {
        final change = '${request.method} $key';
        if (fail.contains(change)) return apiError(500, 'internal', 'Boom.');
        return ResponseBody.fromString('', 204);
      }
      if (reads.containsKey(key)) return json(200, reads[key]!);
      return apiError(404, 'not_found');
    };

    Finder bookmark(int film) =>
        byId('${ScreenIds.comingSoon}.film-$film.watchlist');

    List<String> changes(FakeAdapter adapter) => [
      for (final r in adapter.requests)
        if (r.method != 'GET') '${r.method} ${r.path}',
    ];

    testWidgets('each film shows its state and is added and removed at once', (
      tester,
    ) async {
      final adapter = await pumpScreen(
        tester,
        answers({
          '/api/releases/upcoming/genres': _genres,
          '/api/releases/upcoming': _page([_longLight, _northbound]),
          '/api/profiles/me/films/1': state(false),
          '/api/profiles/me/films/2': state(true),
        }),
      );

      expect(bookmark(1), findsOneWidget);
      expect(
        find.bySemanticsLabel('Add The Long Light to watchlist'),
        findsOneWidget,
      );
      expect(
        find.bySemanticsLabel('Remove Northbound from watchlist'),
        findsOneWidget,
      );
      expect(tester.getSize(bookmark(1)).height, greaterThanOrEqualTo(48));
      // A screen reader can press it too.
      expect(
        tester.getSemantics(
          find.bySemanticsLabel('Add The Long Light to watchlist'),
        ),
        matchesSemantics(
          label: 'Add The Long Light to watchlist',
          isButton: true,
          hasToggledState: true,
          isEnabled: true,
          hasEnabledState: true,
          hasTapAction: true,
        ),
      );

      await tester.tap(bookmark(1));
      await tester.pumpAndSettle();

      expect(changes(adapter), ['PUT /api/watchlist/1']);
      expect(find.text('Added to your watchlist'), findsOneWidget);
      expect(
        find.bySemanticsLabel('Remove The Long Light from watchlist'),
        findsOneWidget,
      );
      expect(
        find.text('film 1'),
        findsNothing,
        reason: 'the bookmark does not open the film',
      );

      await tester.tap(bookmark(1));
      await tester.pumpAndSettle();

      expect(changes(adapter).last, 'DELETE /api/watchlist/1');
      expect(find.text('Removed from your watchlist'), findsOneWidget);
      expect(
        find.bySemanticsLabel('Add The Long Light to watchlist'),
        findsOneWidget,
      );
    });

    testWidgets('a failed change goes back and says why', (tester) async {
      await pumpScreen(
        tester,
        answers(
          {
            '/api/releases/upcoming/genres': _genres,
            '/api/releases/upcoming': _page([_longLight]),
            '/api/profiles/me/films/1': state(false),
          },
          fail: {'PUT /api/watchlist/1'},
        ),
      );

      await tester.tap(bookmark(1));
      await tester.pumpAndSettle();

      expect(
        find.text("Couldn't change your watchlist. Try again."),
        findsOneWidget,
      );
      expect(
        find.bySemanticsLabel('Add The Long Light to watchlist'),
        findsOneWidget,
      );
    });

    testWidgets('a film whose state does not load shows no bookmark', (
      tester,
    ) async {
      await pumpScreen(
        tester,
        answers({
          '/api/releases/upcoming/genres': _genres,
          '/api/releases/upcoming': _page([_longLight, _northbound]),
          '/api/profiles/me/films/2': state(false),
        }),
      );

      expect(bookmark(1), findsNothing);
      expect(bookmark(2), findsOneWidget);
      expect(find.text('The Long Light'), findsOneWidget);
    });
  });

  testWidgets('M-SOON-01: a wide screen shows more than two films in a row', (
    tester,
  ) async {
    final december = [
      for (var i = 1; i <= 4; i++) _film(i, 'Film $i', '2026-12-0$i'),
    ];
    await pumpScreen(
      tester,
      _answers({
        '/api/releases/upcoming/genres': _genres,
        '/api/releases/upcoming': _page(december),
      }),
    );
    double top(int i) => tester.getTopLeft(find.text('Film $i')).dy;
    expect(top(2), top(1));
    expect(top(3), greaterThan(top(1)));

    tester.view.physicalSize = const Size(800, 1600);
    await tester.pumpAndSettle();
    expect(top(4), top(1));
  });
}
