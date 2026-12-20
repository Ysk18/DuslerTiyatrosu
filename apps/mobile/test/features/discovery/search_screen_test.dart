import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';

import '../../support/app.dart';
import 'fixtures.dart';

Map<String, Object?> _search(RequestOptions request) {
  final q = request.queryParameters['q'];
  final genre = '${request.queryParameters['genre']}';
  return {
    'GET /api/genres': [
      {'id': 18, 'name': 'Drama'},
      {'id': 878, 'name': 'Science Fiction'},
    ],
    'GET /api/people': q == 'nolan' || q == 'inception'
        ? [
            {
              'id': 525,
              'name': 'Christopher Nolan',
              'profile_path': null,
              'known_for_department': 'Directing',
            },
          ]
        : <Object>[],
    'GET /api/films': {
      'films': q == 'zzzz' || genre == '18'
          ? <Object>[]
          : [
              card(27205, 'Inception'),
              card(157336, 'Interstellar', year: 2014),
            ],
      'total': q == 'zzzz' || genre == '18' ? 0 : 2,
      'has_more': false,
      'page': 1,
    },
  };
}

Future<void> _type(WidgetTester tester, String text) async {
  await tester.enterText(byId('M-SEARCH-02.field'), text);
  await tester.pump(const Duration(milliseconds: 400));
  await tester.pumpAndSettle();
}

void main() {
  testWidgets('M-SEARCH-02 opens with the field, Coming soon and genres', (
    tester,
  ) async {
    await openAt(tester, Paths.search(), _search);
    expect(byId(ScreenIds.search), findsOneWidget);
    expect(byId('M-SEARCH-02.field'), findsOneWidget);
    expect(byId('M-SEARCH-02.coming-soon'), findsOneWidget);
    expect(byId('M-SEARCH-02.bell'), findsOneWidget);
  });

  testWidgets('typing shows people and films, each opens its page', (
    tester,
  ) async {
    final app = await openAt(tester, Paths.search(), (r) {
      return {..._search(r), 'GET /api/films/27205': filmPage()};
    });
    await _type(tester, 'inception');
    expect(byId('M-SEARCH-02.person.525'), findsOneWidget);
    expect(byId('M-SEARCH-02.film.27205'), findsOneWidget);
    expect(byId('M-SEARCH-02.film.157336'), findsOneWidget);
    expect(app.to('/api/films').last.queryParameters['q'], 'inception');
    await tapVisible(tester, byId('M-SEARCH-02.film.27205'));
    expect(byId(ScreenIds.film), findsOneWidget);
  });

  testWidgets('no match says so', (tester) async {
    await openAt(tester, Paths.search(), _search);
    await _type(tester, 'zzzz');
    expect(byId('M-SEARCH-02.no-results'), findsOneWidget);
  });

  testWidgets('filters open in the sheet and show as removable chips', (
    tester,
  ) async {
    final app = await openAt(tester, Paths.search('inception'), _search);
    await tester.tap(byId('M-SEARCH-02.filters'));
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.searchFilters), findsOneWidget);
    await tapVisible(tester, byId('M-SEARCH-01.genre.18'));
    await tapVisible(tester, byId('M-SEARCH-01.show'));
    expect('${app.to('/api/films').last.queryParameters['genre']}', '18');
    expect(byId('M-SEARCH-02.chip.genre-18'), findsOneWidget);
    expect(byId('M-SEARCH-02.no-film-matches'), findsOneWidget);
    await tapVisible(tester, byId('M-SEARCH-02.clear-filters'));
    expect(byId('M-SEARCH-02.chip.genre-18'), findsNothing);
    expect(byId('M-SEARCH-02.film.27205'), findsOneWidget);
  });

  testWidgets('the search field has the focus when Search opens (UI-055)', (
    tester,
  ) async {
    await openAt(tester, Paths.search(), _search);
    final field = tester.widget<TextField>(
      find.descendant(
        of: byId('M-SEARCH-02.field'),
        matching: find.byType(TextField),
      ),
    );
    expect(field.focusNode!.hasFocus, isTrue);
  });

  testWidgets(
    'Filters: Clear all beside the title, Show films pinned, no year counters (UI-054, RR-083)',
    (tester) async {
      tester.view.physicalSize = const Size(390, 844);
      tester.view.devicePixelRatio = 1;
      addTearDown(tester.view.reset);
      // The catalogue's 19 genres make the sheet taller than the phone.
      await openAt(
        tester,
        Paths.search('inception'),
        (r) => {
          ..._search(r),
          'GET /api/genres': [
            for (var i = 1; i <= 19; i++) {'id': i, 'name': 'Genre number $i'},
          ],
        },
      );
      await tester.tap(byId('M-SEARCH-02.filters'));
      await tester.pumpAndSettle();

      final show = tester.getRect(byId('M-SEARCH-01.show'));
      expect(show.bottom, lessThanOrEqualTo(844));
      final title = tester.getRect(findText('Filters'));
      final clear = tester.getRect(byId('M-SEARCH-01.clear'));
      expect((clear.center.dy - title.center.dy).abs(), lessThan(16));

      await tester.enterText(byId('M-SEARCH-01.year-from'), '1999');
      await tester.pump();
      expect(find.text('4 / 4'), findsNothing);
      expect(find.textContaining('/ 4'), findsNothing);
    },
  );

  for (final person in ['director', 'actor']) {
    testWidgets('$person suggestions stay above the keyboard (UI-186)', (
      tester,
    ) async {
      tester.view.physicalSize = const Size(390, 844);
      tester.view.devicePixelRatio = 1;
      addTearDown(tester.view.reset);
      await openAt(
        tester,
        Paths.search('inception'),
        (r) => {
          ..._search(r),
          'GET /api/genres': [
            for (var i = 1; i <= 19; i++) {'id': i, 'name': 'Genre number $i'},
          ],
          // Five suggestions, as many as the picker shows.
          'GET /api/people': [
            for (var i = 521; i <= 525; i++)
              {
                'id': i,
                'name': 'Person $i',
                'profile_path': null,
                'known_for_department': 'Directing',
              },
          ],
        },
      );
      await tester.tap(byId('M-SEARCH-02.filters'));
      await tester.pumpAndSettle();

      final field = byId('M-SEARCH-01.$person');
      await tester.ensureVisible(field);
      await tester.pumpAndSettle();
      await tester.tap(field);
      // The soft keyboard opens.
      tester.view.viewInsets = const FakeViewPadding(bottom: 336);
      await tester.pumpAndSettle();
      await tester.enterText(field, 'nolan');
      await tester.pump(const Duration(milliseconds: 400));
      await tester.pumpAndSettle();

      final option = tester.getRect(byId('M-SEARCH-01.$person.option.525'));
      final keyboardTop = 844 - 336;
      final show = tester.getRect(byId('M-SEARCH-01.show'));
      expect(option.top, greaterThanOrEqualTo(0));
      expect(option.bottom, lessThanOrEqualTo(keyboardTop));
      expect(option.bottom, lessThanOrEqualTo(show.top));
    });
  }

  testWidgets('the Filters button says how many filters are on (UI-185)', (
    tester,
  ) async {
    final handle = tester.ensureSemantics();
    await openAt(tester, Paths.search('inception'), _search);
    await tester.tap(byId('M-SEARCH-02.filters'));
    await tester.pumpAndSettle();
    await tapVisible(tester, byId('M-SEARCH-01.genre.18'));
    await tapVisible(tester, byId('M-SEARCH-01.show'));
    final button = tester.getSemantics(
      find.descendant(
        of: byId('M-SEARCH-02.filters'),
        matching: find.byType(IconButton),
      ),
    );
    expect(button.getSemanticsData().tooltip, 'Filters, 1 on');
    // The badge's number is not read on its own.
    final all = tester.getSemantics(byId('M-SEARCH-02.filters')).toStringDeep();
    expect(all, isNot(contains('label: "1"')));
    handle.dispose();
  });

  testWidgets('a failed search offers Try again', (tester) async {
    var fail = true;
    await openAt(tester, Paths.search(), (r) {
      final answers = _search(r);
      if (fail) answers['GET /api/films'] = apiError(500, 'internal');
      return answers;
    });
    await _type(tester, 'inception');
    expect(byId('M-SEARCH-02.error'), findsOneWidget);
    fail = false;
    await tester.tap(find.text('Try again'));
    await tester.pumpAndSettle();
    expect(byId('M-SEARCH-02.film.27205'), findsOneWidget);
  });

  testWidgets('Coming soon opens from the app bar', (tester) async {
    await openAt(tester, Paths.search(), (r) {
      return {
        ..._search(r),
        'GET /api/releases/upcoming': upcoming([
          upcomingFilm(9100001, 'The Lantern Keeper', '2026-11-27'),
        ]),
      };
    });
    await tester.tap(byId('M-SEARCH-02.coming-soon'));
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.comingSoon), findsOneWidget);
  });

  group('backend gaps contract', () {
    Map<String, Object?> states(RequestOptions request) => {
      'films': [
        for (final id in '${request.queryParameters['ids'] ?? ''}'.split(','))
          if (id.isNotEmpty)
            {
              'film_id': int.parse(id),
              'rating': null,
              'on_watchlist': false,
              'viewings': id == '27205' ? 2 : 0,
              'watched': id == '27205',
            },
      ],
    };

    testWidgets(
      'list rows say "2010 · {director}", the count is the total, watched marks come in one call',
      (tester) async {
        final app = await openAt(
          tester,
          Paths.search(),
          (r) => {
            ..._search(r),
            'GET /api/films': {
              'films': [
                card(
                  27205,
                  'Inception',
                  directors: [
                    {'id': 525, 'name': 'Christopher Nolan'},
                  ],
                ),
                card(157336, 'Interstellar', year: 2014),
              ],
              'total': 1284,
              'has_more': true,
              'page': 1,
            },
            'GET /api/profiles/me/films': states(r),
          },
        );
        await _type(tester, 'inception');

        // BG-CAT-03: the server's total, with thousands separated.
        expect(byId('M-SEARCH-02.count'), findsOneWidget);
        expect(find.text('1,284 FILMS'), findsOneWidget);
        // BG-CAT-02: the first director after the year; the year alone without one.
        expect(find.text('2010 · Christopher Nolan'), findsOneWidget);
        expect(find.text('2014'), findsOneWidget);
        // BG-PROF-09: one call for the page; "Watched 2×" on the rewatched film.
        expect(
          app.to('/api/profiles/me/films').single.queryParameters['ids'],
          '27205,157336',
        );
        expect(byId('M-SEARCH-02.film.27205.watched'), findsOneWidget);
        expect(find.text('Watched 2×'), findsOneWidget);
        expect(byId('M-SEARCH-02.film.157336.watched'), findsNothing);
      },
    );

    testWidgets('a total of 0 (the placeholder) counts what is shown', (
      tester,
    ) async {
      await openAt(
        tester,
        Paths.search(),
        (r) => {
          ..._search(r),
          'GET /api/films': {
            'films': [card(27205, 'Inception')],
            'total': 0,
            'has_more': true,
            'page': 1,
          },
        },
      );
      await _type(tester, 'inception');
      expect(find.text('1+ FILMS'), findsOneWidget);
    });

    testWidgets(
      'several genres send genre_match=any and the sheet says "Show N films" (BG-CAT-03/04)',
      (tester) async {
        final app = await openAt(
          tester,
          Paths.search('inception'),
          (r) => {
            ..._search(r),
            'GET /api/films': {
              'films': [card(27205, 'Inception')],
              'total': r.queryParameters['genre'] == null ? 2 : 1284,
              'has_more': false,
              'page': 1,
            },
          },
        );
        await tester.tap(byId('M-SEARCH-02.filters'));
        await tester.pumpAndSettle();
        expect(find.text('GENRE · ANY OF'), findsOneWidget);
        await tester.pump(const Duration(milliseconds: 300));
        await tester.pumpAndSettle();
        expect(find.text('Show 2 films'), findsOneWidget);

        await tapVisible(tester, byId('M-SEARCH-01.genre.18'));
        await tapVisible(tester, byId('M-SEARCH-01.genre.878'));
        await tester.pump(const Duration(milliseconds: 300));
        await tester.pumpAndSettle();
        expect(find.text('Show 1,284 films'), findsOneWidget);

        await tapVisible(tester, byId('M-SEARCH-01.show'));
        final asked = app.to('/api/films').last.queryParameters;
        expect('${asked['genre']}', '18,878');
        expect(asked['genre_match'], 'any');
      },
    );

    for (final (person, role) in [
      ('director', 'director'),
      ('actor', 'actor'),
    ]) {
      testWidgets('the $person picker asks for role=$role (BG-CAT-05)', (
        tester,
      ) async {
        final app = await openAt(tester, Paths.search('inception'), _search);
        await tester.tap(byId('M-SEARCH-02.filters'));
        await tester.pumpAndSettle();
        final field = byId('M-SEARCH-01.$person');
        await tester.ensureVisible(field);
        await tester.pumpAndSettle();
        await tester.enterText(field, 'nolan');
        await tester.pump(const Duration(milliseconds: 400));
        await tester.pumpAndSettle();
        final asked = app.to('/api/people').last.queryParameters;
        expect(asked['q'], 'nolan');
        expect(asked['role'], role);
      });
    }
  });
}
