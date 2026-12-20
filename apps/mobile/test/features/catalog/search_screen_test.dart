import 'dart:io';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/features/catalog/search_screen.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../../core/api/fake_http.dart';

Map<String, Object?> _card(int id, String title, int year) => {
  'directors': <Object?>[],
  'turkish_date': false,
  'platforms': <Object?>[],
  'id': id,
  'title': title,
  'original_title': title,
  'release_year': year,
  'poster_path': null,
  'genres': ['Drama'],
};

Map<String, Object?> _person(int id, String name, String department) => {
  'id': id,
  'name': name,
  'known_for_department': department,
  'profile_path': null,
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

final _parasite = _card(10, 'Parasite', 2019);
final _paris = _card(12, 'Paris, Texas', 1984);

/// A request as `path?query` with the query keys in the order they were sent.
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

Future<FakeAdapter> pumpSearch(WidgetTester tester, Handler handler) async {
  final adapter = FakeAdapter(handler);
  final dio = Dio(BaseOptions(baseUrl: 'http://api.test'))
    ..httpClientAdapter = adapter;
  final router = GoRouter(
    initialLocation: '/search',
    routes: [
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

Future<void> typeSearch(WidgetTester tester, String text) async {
  await tester.enterText(byId('${ScreenIds.search}.field'), text);
  // Searching waits for typing to pause.
  await tester.pump(const Duration(milliseconds: 400));
  await tester.pumpAndSettle();
}

void main() {
  testWidgets(
    'M-SEARCH-02: a search shows the people and the films (FR-05.5)',
    (tester) async {
      final adapter = await pumpSearch(
        tester,
        _answers({
          '/api/people?q=par': [_person(1, 'Park Chan-wook', 'Directing')],
          '/api/films?q=par': _page([_parasite, _paris]),
        }),
      );

      expect(byId(ScreenIds.search), findsOneWidget);
      await typeSearch(tester, 'par');

      expect(find.text('Park Chan-wook'), findsOneWidget);
      expect(find.text('Director'), findsOneWidget);
      expect(find.text('Parasite'), findsOneWidget);
      expect(find.text('2019 · Drama'), findsOneWidget);
      expect(find.text('Paris, Texas'), findsOneWidget);
      expect(
        adapter.requests.map(_key),
        containsAll(['/api/people?q=par', '/api/films?q=par']),
      );
    },
  );

  testWidgets('tapping a film opens its page', (tester) async {
    await pumpSearch(
      tester,
      _answers({
        '/api/people?q=par': <Object>[],
        '/api/films?q=par': _page([_parasite]),
      }),
    );

    await typeSearch(tester, 'par');
    await tester.tap(find.text('Parasite'));
    await tester.pumpAndSettle();

    expect(find.text('film 10'), findsOneWidget);
  });

  testWidgets(
    'M-SEARCH-01: several genres can be picked in the filters (FR-05.6)',
    (tester) async {
      final adapter = await pumpSearch(
        tester,
        _answers({
          '/api/genres': _genres,
          '/api/films?genre=18,35': _page([_parasite]),
        }),
      );

      await tester.tap(byId('${ScreenIds.search}.filters'));
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.searchFilters), findsOneWidget);
      expect(find.text('Genres · any of'), findsOneWidget);
      await tester.tap(find.widgetWithText(FilterChip, 'Drama'));
      await tester.tap(find.widgetWithText(FilterChip, 'Comedy'));
      await tester.pump();
      await tester.tap(byId('${ScreenIds.searchFilters}.show'));
      await tester.pumpAndSettle();

      expect(adapter.requests.map(_key), contains('/api/films?genre=18,35'));
      expect(find.text('Parasite'), findsOneWidget);
      expect(byId('${ScreenIds.search}.chip.genre-18'), findsOneWidget);
      expect(byId('${ScreenIds.search}.chip.genre-35'), findsOneWidget);
    },
  );

  testWidgets('a release year range narrows the films (FR-05.6)', (
    tester,
  ) async {
    final adapter = await pumpSearch(
      tester,
      _answers({
        '/api/genres': _genres,
        '/api/films?year_from=2000&year_to=2020': _page([_parasite]),
      }),
    );

    await tester.tap(byId('${ScreenIds.search}.filters'));
    await tester.pumpAndSettle();
    await tester.enterText(
      byId('${ScreenIds.searchFilters}.year-from'),
      '2000',
    );
    await tester.enterText(byId('${ScreenIds.searchFilters}.year-to'), '2020');
    await tester.tap(byId('${ScreenIds.searchFilters}.show'));
    await tester.pumpAndSettle();

    expect(
      adapter.requests.map(_key),
      contains('/api/films?year_from=2000&year_to=2020'),
    );
    expect(find.text('2000–2020'), findsOneWidget);
  });

  testWidgets('a director is picked by name in the filters (FR-05.6)', (
    tester,
  ) async {
    final adapter = await pumpSearch(
      tester,
      _answers({
        '/api/genres': _genres,
        '/api/people?q=celine&role=director': [
          _person(1599133, 'Celine Song', 'Directing'),
          _person(5, 'Celine Dion', 'Acting'),
        ],
        '/api/films?director=1599133': _page([
          _card(666277, 'Past Lives', 2023),
        ]),
      }),
    );

    await tester.tap(byId('${ScreenIds.search}.filters'));
    await tester.pumpAndSettle();
    await tester.enterText(
      byId('${ScreenIds.searchFilters}.director'),
      'celine',
    );
    await tester.pump(const Duration(milliseconds: 400));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Celine Song'));
    await tester.pumpAndSettle();
    await tester.tap(byId('${ScreenIds.searchFilters}.show'));
    await tester.pumpAndSettle();

    expect(adapter.requests.map(_key), contains('/api/films?director=1599133'));
    expect(find.text('Past Lives'), findsOneWidget);
    expect(byId('${ScreenIds.search}.chip.director'), findsOneWidget);

    await tester.tap(
      find.descendant(
        of: byId('${ScreenIds.search}.chip.director'),
        matching: find.byIcon(Icons.close),
      ),
    );
    await tester.pumpAndSettle();
    expect(byId('${ScreenIds.search}.chip.director'), findsNothing);
  });

  testWidgets('Load more adds the next page', (tester) async {
    final adapter = await pumpSearch(
      tester,
      _answers({
        '/api/people?q=par': <Object>[],
        '/api/films?q=par': _page([_parasite], more: true),
        '/api/films?q=par&page=2': _page([_paris], n: 2),
      }),
    );

    await typeSearch(tester, 'par');
    await tester.scrollUntilVisible(
      byId('${ScreenIds.search}.load-more'),
      200,
      scrollable: find.byType(Scrollable).last,
    );
    await tester.tap(byId('${ScreenIds.search}.load-more'));
    await tester.pumpAndSettle();

    expect(adapter.requests.map(_key), contains('/api/films?q=par&page=2'));
    expect(find.text('Paris, Texas'), findsOneWidget);
    expect(byId('${ScreenIds.search}.load-more'), findsNothing);
  });

  testWidgets('no match for a search says so', (tester) async {
    await pumpSearch(
      tester,
      _answers({
        '/api/people?q=zzz': <Object>[],
        '/api/films?q=zzz': _page([]),
      }),
    );

    await typeSearch(tester, 'zzz');

    expect(find.text('Nothing for “zzz”'), findsOneWidget);
    expect(
      find.text('Check the spelling, or search for a director or actor.'),
      findsOneWidget,
    );
  });

  testWidgets('no match with filters offers to clear them', (tester) async {
    await pumpSearch(
      tester,
      _answers({'/api/genres': _genres, '/api/films?genre=35': _page([])}),
    );

    await tester.tap(byId('${ScreenIds.search}.filters'));
    await tester.pumpAndSettle();
    await tester.tap(find.widgetWithText(FilterChip, 'Comedy'));
    await tester.pump();
    await tester.tap(byId('${ScreenIds.searchFilters}.show'));
    await tester.pumpAndSettle();

    expect(find.text('No films match'), findsOneWidget);
    await tester.tap(byId('${ScreenIds.search}.clear-filters'));
    await tester.pumpAndSettle();
    expect(byId('${ScreenIds.search}.chip.genre-35'), findsNothing);
  });

  testWidgets('a failed search offers Try again', (tester) async {
    var fail = true;
    await pumpSearch(tester, (request) {
      if (fail) {
        throw DioException.connectionError(
          requestOptions: request,
          reason: 'down',
          error: const SocketException('down'),
        );
      }
      return _answers({
        '/api/people?q=par': <Object>[],
        '/api/films?q=par': _page([_parasite]),
      })(request);
    });

    await typeSearch(tester, 'par');
    expect(find.text("Couldn't load results"), findsOneWidget);

    fail = false;
    await tester.tap(byId('${ScreenIds.search}.try-again'));
    await tester.pumpAndSettle();
    expect(find.text('Parasite'), findsOneWidget);
  });

  testWidgets(
    'M-SEARCH-02.on-open: the field is focused, genres and Coming soon show',
    (tester) async {
      final adapter = await pumpSearch(
        tester,
        _answers({
          '/api/genres': [
            ..._genres,
            {'id': 10770, 'name': 'TV Movie'},
          ],
          '/api/films?genre=18': _page([_parasite]),
        }),
      );

      final field = tester.widget<EditableText>(find.byType(EditableText));
      expect(field.focusNode.hasFocus, isTrue);
      expect(find.text('Coming soon'), findsOneWidget);
      expect(find.text('Upcoming releases in Turkey'), findsOneWidget);
      expect(find.text('TV Movie'), findsNothing);
      await tester.tap(byId('${ScreenIds.search}.genre.18'));
      await tester.pumpAndSettle();

      expect(adapter.requests.map(_key), contains('/api/films?genre=18'));
      expect(byId('${ScreenIds.search}.chip.genre-18'), findsOneWidget);
    },
  );

  testWidgets('the search says how many it found and can be cleared', (
    tester,
  ) async {
    await pumpSearch(
      tester,
      _answers({
        '/api/genres': _genres,
        '/api/people?q=par': [_person(1, 'Park Chan-wook', 'Directing')],
        '/api/films?q=par': _page([_parasite, _paris], more: true),
      }),
    );
    expect(byId('${ScreenIds.search}.clear'), findsNothing);

    await typeSearch(tester, 'par');
    expect(find.text('1 PERSON · 2+ FILMS'), findsOneWidget);
    await tester.tap(byId('${ScreenIds.search}.clear'));
    await tester.pumpAndSettle();

    expect(find.text('Parasite'), findsNothing);
    expect(byId('${ScreenIds.search}.coming-soon'), findsOneWidget);
  });

  testWidgets('a year range that cannot be keeps the sheet open and says why', (
    tester,
  ) async {
    final adapter = await pumpSearch(
      tester,
      _answers({'/api/genres': _genres}),
    );
    await tester.tap(byId('${ScreenIds.search}.filters'));
    await tester.pumpAndSettle();

    await tester.enterText(
      byId('${ScreenIds.searchFilters}.year-from'),
      '2015',
    );
    await tester.enterText(byId('${ScreenIds.searchFilters}.year-to'), '1990');
    await tester.tap(byId('${ScreenIds.searchFilters}.show'));
    await tester.pumpAndSettle();
    expect(find.text('From must not be after To.'), findsOneWidget);

    await tester.enterText(byId('${ScreenIds.searchFilters}.year-from'), '18');
    await tester.tap(byId('${ScreenIds.searchFilters}.show'));
    await tester.pumpAndSettle();
    expect(find.text('Enter years between 1870 and 2100.'), findsOneWidget);
    expect(byId(ScreenIds.searchFilters), findsOneWidget);
    expect(
      adapter.requests.where((request) => request.path == '/api/films'),
      isEmpty,
    );
  });

  testWidgets('a failed search with filters offers to clear them', (
    tester,
  ) async {
    await pumpSearch(tester, _answers({'/api/genres': _genres}));
    await tester.tap(byId('${ScreenIds.search}.genre.18'));
    await tester.pumpAndSettle();

    expect(find.text("Couldn't load results"), findsOneWidget);
    await tester.tap(byId('${ScreenIds.search}.clear-filters'));
    await tester.pumpAndSettle();
    expect(byId('${ScreenIds.search}.coming-soon'), findsOneWidget);
  });

  testWidgets('suggested people stay above the keyboard (M-SEARCH-01)', (
    tester,
  ) async {
    tester.view.physicalSize =
        const Size(360, 740) * tester.view.devicePixelRatio;
    addTearDown(tester.view.reset);
    await pumpSearch(
      tester,
      _answers({
        '/api/genres': _genres,
        '/api/people?q=nol&role=actor': [
          _person(525, 'Christopher Nolan', 'Directing'),
        ],
        '/api/people?q=zzz&role=actor': <Object>[],
      }),
    );
    await tester.tap(byId('${ScreenIds.search}.filters'));
    await tester.pumpAndSettle();

    const keyboard = 300.0;
    tester.view.viewInsets = FakeViewPadding(
      bottom: keyboard * tester.view.devicePixelRatio,
    );
    await tester.pumpAndSettle();
    final actor = byId('${ScreenIds.searchFilters}.actor');
    await tester.scrollUntilVisible(
      actor,
      100,
      scrollable: find
          .descendant(
            of: byId(ScreenIds.searchFilters),
            matching: find.byType(Scrollable),
          )
          .first,
    );
    await tester.enterText(actor, 'nol');
    await tester.pump(const Duration(milliseconds: 400));
    await tester.pumpAndSettle();

    final found = find.text('Christopher Nolan').hitTestable();
    expect(found, findsOneWidget);
    expect(
      tester.getBottomLeft(found).dy,
      lessThan(tester.getTopLeft(byId('${ScreenIds.searchFilters}.show')).dy),
    );
    expect(
      tester.getBottomLeft(byId('${ScreenIds.searchFilters}.show')).dy,
      lessThanOrEqualTo(740 - keyboard),
    );

    await tester.enterText(actor, 'zzz');
    await tester.pump(const Duration(milliseconds: 400));
    await tester.pumpAndSettle();
    expect(find.text('Nobody found for “zzz”'), findsOneWidget);
  });

  testWidgets('the filters sheet covers the bottom navigation (UI-054)', (
    tester,
  ) async {
    final dio = Dio(BaseOptions(baseUrl: 'http://api.test'))
      ..httpClientAdapter = FakeAdapter(_answers({'/api/genres': _genres}));
    await tester.pumpWidget(
      AppScope(
        session: SessionController(MemoryTokenStore()),
        api: SolarisApi(dio),
        child: MaterialApp(
          theme: SolarisTheme.dark(),
          // A tab with its own navigator above the navigation, as in AppShell.
          home: Scaffold(
            body: Navigator(
              onGenerateRoute: (_) =>
                  MaterialPageRoute<void>(builder: (_) => const SearchScreen()),
            ),
            bottomNavigationBar: const SizedBox(height: 80, child: Text('NAV')),
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
    expect(find.text('NAV').hitTestable(), findsOneWidget);

    await tester.tap(byId('${ScreenIds.search}.filters'));
    await tester.pumpAndSettle();

    expect(find.text('NAV').hitTestable(), findsNothing);
    expect(
      byId('${ScreenIds.searchFilters}.show').hitTestable(),
      findsOneWidget,
    );
  });

  testWidgets('a failed next page keeps the films and offers Try again', (
    tester,
  ) async {
    final answers = <String, Object?>{
      '/api/people?q=par': <Object>[],
      '/api/films?q=par': _page([_parasite], more: true),
    };
    await pumpSearch(tester, _answers(answers));
    await typeSearch(tester, 'par');
    await tester.tap(byId('${ScreenIds.search}.load-more'));
    await tester.pumpAndSettle();

    expect(find.text('Couldn’t load more films.'), findsOneWidget);
    expect(find.text('Parasite'), findsOneWidget);

    answers['/api/films?q=par&page=2'] = _page([_paris], n: 2);
    await tester.tap(find.text('Try again'));
    await tester.pumpAndSettle();
    expect(find.text('Paris, Texas'), findsOneWidget);
    expect(find.text('Couldn’t load more films.'), findsNothing);
  });

  testWidgets('people without matching films still offer to clear filters', (
    tester,
  ) async {
    await pumpSearch(
      tester,
      _answers({
        '/api/genres': _genres,
        '/api/films?genre=35': _page([_parasite]),
        '/api/people?q=par': [_person(1, 'Park Chan-wook', 'Directing')],
        '/api/films?q=par&genre=35': _page([]),
        '/api/films?q=par': _page([_parasite]),
      }),
    );
    await tester.tap(byId('${ScreenIds.search}.genre.35'));
    await tester.pumpAndSettle();
    await typeSearch(tester, 'par');

    expect(find.text('Park Chan-wook'), findsOneWidget);
    expect(find.text('No films match'), findsOneWidget);
    await tester.tap(byId('${ScreenIds.search}.clear-filters'));
    await tester.pumpAndSettle();
    expect(find.text('Parasite'), findsOneWidget);
  });

  testWidgets('the filter chips stay on one line that scrolls', (tester) async {
    tester.view.physicalSize = const Size(320, 800);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    await pumpSearch(
      tester,
      _answers({
        '/api/genres': _genres,
        '/api/films?genre=18,35&year_from=2000&year_to=2020': _page([
          _parasite,
        ]),
      }),
    );
    await tester.tap(byId('${ScreenIds.search}.filters'));
    await tester.pumpAndSettle();
    await tester.tap(find.widgetWithText(FilterChip, 'Drama'));
    await tester.tap(find.widgetWithText(FilterChip, 'Comedy'));
    await tester.enterText(
      byId('${ScreenIds.searchFilters}.year-from'),
      '2000',
    );
    await tester.enterText(byId('${ScreenIds.searchFilters}.year-to'), '2020');
    await tester.tap(byId('${ScreenIds.searchFilters}.show'));
    await tester.pumpAndSettle();

    final first = tester.getCenter(byId('${ScreenIds.search}.chip.genre-18'));
    final clear = find.text('Clear all');
    expect(tester.getCenter(clear).dy, closeTo(first.dy, 1));
    await tester.ensureVisible(clear);
    await tester.pumpAndSettle();
    await tester.tap(clear);
    await tester.pumpAndSettle();
    expect(byId('${ScreenIds.search}.chip.genre-18'), findsNothing);
  });
}
