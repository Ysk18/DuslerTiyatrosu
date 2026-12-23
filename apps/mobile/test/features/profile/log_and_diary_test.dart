import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/features/profile/data.dart';

import 'fixtures.dart';

/// Logging a film and the diary: what the UI audit found (MCA-002, 003, 013, 014, 023, 024,
/// 026, 036, 042).
void main() {
  setUp(() => profileClock = () => DateTime(2026, 12, 16, 12));
  tearDown(() => profileClock = DateTime.now);

  Future<void> type(WidgetTester tester, String id, String text) async {
    await tester.enterText(
      find.descendant(of: byId(id), matching: find.byType(EditableText)),
      text,
    );
    await tester.pumpAndSettle();
  }

  /// Writes the review of the log: in the editor its row opens.
  Future<void> writeReview(WidgetTester tester, String text) async {
    if (!tester.any(byId('M-DIARY-01.add-review'))) {
      return type(tester, 'M-DIARY-01.review', text);
    }
    await tapId(tester, 'M-DIARY-01.add-review');
    await type(tester, 'M-DIARY-02.text', text);
    await tapId(tester, 'M-DIARY-02.save');
  }

  Map<String, Object?> filmState({num? rating, bool logged = false}) => {
    'logged': logged,
    'on_watchlist': false,
    'viewings': logged ? 1 : 0,
    'lists': <Object?>[],
    'rating': rating,
  };

  /// Arrival rated 5 and logged, Interstellar never.
  Map<String, Answer> logRoutes() => {
    'GET /api/films': (_) => json(200, {
      'films': [
        catalogFilm(329865, 'Arrival'),
        catalogFilm(157336, 'Interstellar'),
      ],
      'total': 2,
      'has_more': false,
      'page': 1,
    }),
    'GET /api/profiles/me/films/329865': (_) =>
        json(200, filmState(rating: 5, logged: true)),
    'GET /api/profiles/me/films/157336': (_) => json(200, filmState()),
    'POST /api/diary': (_) => json(201, {'id': 'e9'}),
    'PUT /api/diary/e9': (_) => noContent(),
  };

  Future<void> search(WidgetTester tester) async {
    await type(tester, 'M-DIARY-01.search', 'arr');
    await tapId(tester, 'M-DIARY-01.search-go');
  }

  group('log a film', () {
    testWidgets('Change film drops the first film\'s rating (MCA-002)', (
      tester,
    ) async {
      phone(tester);
      final app = await signedIn(tester, safetyApi(logRoutes()), at: '/log');
      await search(tester);
      await tapId(tester, 'M-DIARY-01.result-329865');
      expect(find.textContaining('5 stars'), findsOneWidget);
      await tapId(tester, 'M-DIARY-01.change-film');
      if (!tester.any(byId('M-DIARY-01.result-157336'))) await search(tester);
      await tapId(tester, 'M-DIARY-01.result-157336');
      expect(find.textContaining('5 stars'), findsNothing);
      await tapId(tester, 'M-DIARY-01.save');
      expect(TestApp.body(sent(app, 'POST', '/api/diary').single), {
        'film_id': 157336,
        'watched_on': '2026-12-16',
        'rewatch': false,
      });
    });

    testWidgets('a rating it filled in itself is no change to ask about '
        '(MCA-024)', (tester) async {
      phone(tester);
      await signedIn(
        tester,
        safetyApi({...cinemaRoutes(), ...logRoutes()}),
        at: '/watchlist',
      );
      await tapId(tester, 'M-DIARY-05.film-329865.log');
      expect(find.textContaining('5 stars'), findsOneWidget);
      await tapId(tester, 'M-DIARY-01.close');
      expect(findText('Leave without saving?'), findsNothing);
      expect(byId('M-DIARY-01'), findsNothing);
    });

    testWidgets('a changed rewatch mark is one (MCA-024)', (tester) async {
      phone(tester);
      await signedIn(
        tester,
        safetyApi({...cinemaRoutes(), ...logRoutes()}),
        at: '/watchlist',
      );
      await tapId(tester, 'M-DIARY-05.film-329865.log');
      await tapId(tester, 'M-DIARY-01.rewatch');
      await tapId(tester, 'M-DIARY-01.close');
      expect(findText('Leave without saving?'), findsOneWidget);
    });

    testWidgets('View in diary opens the year of the entry (MCA-023)', (
      tester,
    ) async {
      phone(tester);
      profileClock = () => DateTime(2027, 1, 1, 12);
      final app = await signedIn(
        tester,
        safetyApi({
          ...logRoutes(),
          'GET /api/profiles/ece/diary': (request) => json(
            200,
            diaryPage([
              if (request.queryParameters['year'] == 2026)
                entry('e9', arrival, watchedOn: '2026-12-31'),
            ]),
          ),
        }),
        at: '/diary',
      );
      await tapId(tester, 'M-DIARY-04.log');
      await search(tester);
      await tapId(tester, 'M-DIARY-01.result-329865');
      await tapId(tester, 'M-DIARY-01.date');
      await tester.tap(find.byTooltip('Previous month'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('31'));
      await tester.pumpAndSettle();
      if (tester.any(find.text('OK'))) {
        await tester.tap(find.text('OK'));
        await tester.pumpAndSettle();
      }
      await tapId(tester, 'M-DIARY-01.save');
      expect(
        TestApp.body(sent(app, 'POST', '/api/diary').single)['watched_on'],
        '2026-12-31',
      );
      await tester.tap(find.text('View in diary'));
      await tester.pumpAndSettle();
      expect(byId('M-DIARY-04.entry-e9.more'), findsOneWidget);
      expect(
        find.byKey(const ValueKey('M-DIARY-04'), skipOffstage: false),
        findsOneWidget,
      );
    });
  });

  testWidgets('logged, but not the review: the next Save sends a changed date '
      'and rating too (MCA-014)', (tester) async {
    phone(tester);
    var down = true;
    final app = await signedIn(
      tester,
      safetyApi({
        ...cinemaRoutes(),
        ...logRoutes(),
        'PUT /api/diary/e9/review': (request) =>
            down ? offline(request) : noContent(),
      }),
      at: '/watchlist',
    );
    await tapId(tester, 'M-DIARY-05.film-329865.log');
    await writeReview(tester, 'Heptapods.');
    await tapId(tester, 'M-DIARY-01.save');
    expect(find.textContaining("the review didn't save"), findsOneWidget);
    await tapId(tester, 'M-DIARY-01.rating.star-4');
    down = false;
    await tapId(tester, 'M-DIARY-01.save');
    expect(sent(app, 'POST', '/api/diary'), hasLength(1));
    expect(TestApp.body(sent(app, 'PUT', '/api/diary/e9').single)['rating'], 4);
    expect(sent(app, 'PUT', '/api/diary/e9/review'), hasLength(2));
    expect(byId('M-DIARY-01'), findsNothing);
  });

  group('the diary', () {
    testWidgets('Undo after deleting on the entry page brings the entry back '
        'into the diary (MCA-003)', (tester) async {
      phone(tester);
      var there = true;
      await signedIn(
        tester,
        safetyApi({
          'GET /api/profiles/ece/diary': (_) =>
              json(200, diaryPage([if (there) entry('e1', arrival)])),
          'DELETE /api/diary/e1': (_) {
            there = false;
            return noContent();
          },
          'POST /api/diary/e1/restore': (_) {
            there = true;
            return noContent();
          },
        }),
        at: '/diary',
      );
      await tester.tap(find.text('Arrival 2016', findRichText: true));
      await tester.pumpAndSettle();
      if (tester.any(byId('M-DIARY-03.delete'))) {
        await tapId(tester, 'M-DIARY-03.delete');
      } else {
        await tapId(tester, 'M-DIARY-03.more');
        await tapId(tester, 'M-DIARY-03.delete');
      }
      await tapId(tester, 'M-DIARY-03.delete-dialog.confirm');
      expect(byId('M-DIARY-04.entry-e1.more'), findsNothing);
      await tester.tap(find.text('Undo'));
      await tester.pumpAndSettle();
      expect(byId('M-DIARY-04.entry-e1.more'), findsOneWidget);
    });

    testWidgets('what the acceptance suite looks for has its own name', (
      tester,
    ) async {
      final handle = tester.ensureSemantics();
      await signedIn(
        tester,
        safetyApi({
          'GET /api/profiles/ece/diary': (_) => json(
            200,
            diaryPage([
              entry(
                'e1',
                arrival,
                watchedOn: '2026-12-16',
                rewatch: true,
                review: 'Acceptance check',
                spoiler: true,
              ),
            ]),
          ),
        }),
        at: '/diary',
      );
      // Appium finds a node by its exact name or id (tests/acceptance, DiaryPage).
      expect(find.semantics.byLabel('4 stars'), findsOne);
      for (final id in ['rewatch', 'spoiler', 'text']) {
        expect(
          find.semantics.byPredicate(
            (n) => n.identifier == 'M-DIARY-04.entry-e1.$id',
          ),
          findsOne,
          reason: id,
        );
      }
      expect(byId('M-DIARY-04.entry-e1.show-spoiler'), findsNothing);

      await tester.tap(find.bySemanticsLabel('More actions: Arrival'));
      await tester.pumpAndSettle();
      for (final action in ['Edit entry', 'Edit review', 'Delete entry']) {
        expect(find.semantics.byLabel('$action: Arrival'), findsOne);
      }
      await tester.tap(find.bySemanticsLabel('Edit entry: Arrival'));
      await tester.pumpAndSettle();
      expect(byId('M-DIARY-03.save'), findsOneWidget);
      handle.dispose();
    });

    testWidgets('no entry this year is not a first diary (MCA-013)', (
      tester,
    ) async {
      phone(tester);
      profileClock = () => DateTime(2027, 1, 1, 12);
      await signedIn(
        tester,
        safetyApi({
          'GET /api/profiles/ece/diary': (request) => json(
            200,
            diaryPage([
              if (request.queryParameters['year'] == null)
                entry('e1', arrival, watchedOn: '2026-12-31'),
            ]),
          ),
        }),
        at: '/diary',
      );
      expect(findText('Your first reel'), findsNothing);
      expect(findText('Nothing in 2027'), findsOneWidget);
      await tester.tap(find.text('Show all years'));
      await tester.pumpAndSettle();
      expect(byId('M-DIARY-04.entry-e1.more'), findsOneWidget);
    });

    testWidgets('nor someone else\'s (MCA-013)', (tester) async {
      phone(tester);
      profileClock = () => DateTime(2027, 1, 1, 12);
      await signedIn(
        tester,
        safetyApi({
          'GET /api/profiles/deniz/diary': (request) => json(
            200,
            diaryPage([
              if (request.queryParameters['year'] == null)
                entry('e1', arrival, watchedOn: '2026-12-31'),
            ]),
          ),
        }),
        at: '/diary?user=deniz',
      );
      expect(find.text("deniz hasn't logged any films."), findsNothing);
      expect(findText('Nothing in 2027'), findsOneWidget);
    });

    testWidgets('All years shows whole month counts (MCA-036)', (tester) async {
      phone(tester);
      await signedIn(
        tester,
        safetyApi({
          'GET /api/profiles/ece/diary': (_) => json(200, {
            ...diaryPage([entry('e1', arrival, watchedOn: '2026-12-13')]),
            'has_more': true,
            'total': 60,
          }),
          'GET /api/profiles/ece/diary/months': (request) => json(200, {
            'year': request.queryParameters['year'],
            'months': [
              for (var m = 1; m <= 12; m++)
                {'month': m, 'viewings': m == 12 ? 41 : 0},
            ],
          }),
        }),
        at: '/diary',
      );
      await tapId(tester, 'M-DIARY-04.year');
      await tapId(tester, 'M-DIARY-04.year-sheet.year-all');
      expect(find.text('41 ENTRIES'), findsOneWidget);
    });

    testWidgets('the years go back to the first entry (MCA-042)', (
      tester,
    ) async {
      phone(tester);
      await signedIn(
        tester,
        safetyApi({
          'GET /api/profiles/ece/diary': (_) => json(
            200,
            diaryPage([
              entry('e1', arrival, watchedOn: '2026-12-13'),
              entry('e2', aftersun, watchedOn: '2008-03-01'),
            ]),
          ),
        }),
        at: '/diary',
      );
      await tapId(tester, 'M-DIARY-04.year');
      expect(byId('M-DIARY-04.year-sheet.year-2008'), findsOneWidget);
      expect(byId('M-DIARY-04.year-sheet.year-2007'), findsNothing);
    });
  });

  testWidgets('an unreleased film has no Log on the watchlist (MCA-026)', (
    tester,
  ) async {
    phone(tester);
    await signedIn(
      tester,
      safetyApi(
        cinemaRoutes(
          watchlist: (_) => json(
            200,
            watchlistPage([
              arrival,
              {...aftersun, 'release_date': '2027-02-01'},
            ]),
          ),
        ),
      ),
      at: '/watchlist',
    );
    expect(byId('M-DIARY-05.film-329865.log'), findsOneWidget);
    expect(byId('M-DIARY-05.film-965150.log'), findsNothing);
    await tapId(tester, 'M-DIARY-05.film-965150.menu');
    expect(byId('M-DIARY-05.film-965150.log-film'), findsNothing);
    expect(byId('M-DIARY-05.film-965150.remove'), findsOneWidget);
  });
}
