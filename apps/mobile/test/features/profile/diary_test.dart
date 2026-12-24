import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/features/profile/data.dart';

import 'fixtures.dart';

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

  final arrivalEntry = entry(
    'e1',
    arrival,
    watchedOn: '2026-12-13',
    rating: 4,
    review: 'Language shapes time.',
  );
  final spoilerEntry = entry(
    'e2',
    interstellar,
    watchedOn: '2026-11-08',
    rating: 3.5,
    rewatch: true,
    review: 'Cooper is the ghost.',
    spoiler: true,
  );

  group('M-DIARY-04 diary', () {
    Map<String, Answer> diary(List<Map<String, Object?>> entries) => {
      'GET /api/profiles/ece/diary': (_) => json(200, diaryPage(entries)),
      'DELETE /api/diary/e1': (_) => noContent(),
      'POST /api/diary': (_) => json(201, {'id': 'e9'}),
      'PUT /api/diary/e9/review': (_) => noContent(),
    };

    testWidgets(
      'my entries newest first, grouped by month, with their actions',
      (tester) async {
        await signedIn(
          tester,
          safetyApi(diary([arrivalEntry, spoilerEntry])),
          at: '/diary',
        );
        expect(byId('M-DIARY-04'), findsOneWidget);
        expect(findText('December 2026'), findsOneWidget);
        expect(findText('November 2026'), findsOneWidget);
        expect(bySemantics('Arrival, watched 13 Dec 2026'), findsOneWidget);
        expect(bySemantics('Edit entry: Arrival'), findsNothing);
        // UI-071: the actions sit in one ⋯ menu per row (M-DIARY-04).
        expect(bySemantics('Edit review: Arrival'), findsNothing);
        expect(bySemantics('Delete entry: Arrival'), findsNothing);
        expect(byId('M-DIARY-04.entry-e1.more'), findsOneWidget);
        expect(bySemantics('4 stars'), findsOneWidget);
        expect(bySemantics('3.5 stars'), findsOneWidget);
        expect(byId('M-DIARY-04.entry-e2.rewatch'), findsOneWidget);
        expect(byId('M-DIARY-04.entry-e1.text'), findsOneWidget);
        expect(byId('M-DIARY-04.log'), findsOneWidget);

        await tapId(tester, 'M-DIARY-04.entry-e1.more');
        expect(bySemantics('Edit entry: Arrival'), findsOneWidget);
        expect(bySemantics('Edit review: Arrival'), findsOneWidget);
        expect(bySemantics('Delete entry: Arrival'), findsOneWidget);
        await tester.tap(bySemantics('Edit review: Arrival'));
        await tester.pumpAndSettle();
        expect(byId('M-DIARY-02'), findsOneWidget);
      },
    );

    testWidgets(
      'my own spoiler review is open, with a Spoiler label (UI-074)',
      (tester) async {
        await signedIn(tester, safetyApi(diary([spoilerEntry])), at: '/diary');
        // M-DIARY-03.entry-detail: the owner reads it unblurred, labelled.
        expect(byId('M-DIARY-04.entry-e2.show-spoiler'), findsNothing);
        expect(byId('M-DIARY-04.entry-e2.spoiler'), findsOneWidget);
        expect(bySemantics('Cooper is the ghost.'), findsOneWidget);
      },
    );

    testWidgets('month chips: newest first; a month with nothing says so', (
      tester,
    ) async {
      final app = await signedIn(
        tester,
        safetyApi({
          'GET /api/profiles/ece/diary': (request) => json(
            200,
            diaryPage(
              request.queryParameters['month'] == null ? [arrivalEntry] : [],
            ),
          ),
        }),
        at: '/diary',
      );
      final first = tester.getTopLeft(byId('M-DIARY-04.month-2026-12'));
      final second = tester.getTopLeft(byId('M-DIARY-04.month-2026-11'));
      expect(first.dx, lessThan(second.dx));

      await tapId(tester, 'M-DIARY-04.month-2026-11');
      final last = app.to('/api/profiles/ece/diary').last;
      expect(last.queryParameters['year'], 2026);
      expect(last.queryParameters['month'], 11);
      expect(findText('Nothing in November'), findsOneWidget);
      expect(find.text('No films logged in November 2026.'), findsOneWidget);
      await tapId(tester, 'M-DIARY-04.empty.action');
      expect(byId('M-DIARY-04.entry-e1.text'), findsOneWidget);
    });

    testWidgets('first time: "Your first reel" invites a log', (tester) async {
      await signedIn(tester, safetyApi(diary([])), at: '/diary');
      expect(findText('Your first reel'), findsOneWidget);
      await tapId(tester, 'M-DIARY-04.empty.action');
      expect(byId('M-DIARY-01'), findsOneWidget);
    });

    testWidgets(
      'delete asks with what the server deletes; Undo restores the same entry '
      '(UI-071, BG-PROF-14, M-DIARY-04.deleted-undo)',
      (tester) async {
        var deleted = false;
        final app = await signedIn(
          tester,
          safetyApi({
            ...diary([arrivalEntry]),
            'GET /api/profiles/ece/diary': (_) =>
                json(200, diaryPage(deleted ? [] : [arrivalEntry])),
            'DELETE /api/diary/e1': (_) {
              deleted = true;
              return noContent();
            },
            'POST /api/diary/e1/restore': (_) {
              deleted = false;
              return noContent();
            },
          }),
          at: '/diary',
        );
        await tapId(tester, 'M-DIARY-04.entry-e1.more');
        await tester.tap(bySemantics('Delete entry: Arrival'));
        await tester.pumpAndSettle();
        expect(findText('Delete this entry?'), findsOneWidget);
        expect(
          find.text(
            'Arrival, watched 13 Dec 2026, and its review will be deleted. '
            'Your current rating for this film stays.',
          ),
          findsOneWidget,
        );
        await tapId(tester, 'M-DIARY-04.delete-dialog.confirm');
        expect(sent(app, 'DELETE', '/api/diary/e1'), hasLength(1));
        expect(find.text('Entry deleted'), findsOneWidget);
        expect(byId('M-DIARY-04.entry-e1.text'), findsNothing);

        await tester.tap(find.text('Undo'));
        await tester.pumpAndSettle();
        expect(sent(app, 'POST', '/api/diary/e1/restore'), hasLength(1));
        // Never logged again: Undo is the same entry, with its id and review.
        expect(sent(app, 'POST', '/api/diary'), isEmpty);
        expect(byId('M-DIARY-04.entry-e1.text'), findsOneWidget);
      },
    );

    testWidgets('Undo too late (404) says the entry cannot come back', (
      tester,
    ) async {
      await signedIn(
        tester,
        safetyApi({
          ...diary([arrivalEntry]),
          'POST /api/diary/e1/restore': (_) => apiError(404, 'not_found'),
        }),
        at: '/diary',
      );
      await tapId(tester, 'M-DIARY-04.entry-e1.more');
      await tester.tap(bySemantics('Delete entry: Arrival'));
      await tester.pumpAndSettle();
      await tapId(tester, 'M-DIARY-04.delete-dialog.confirm');
      await tester.tap(find.text('Undo'));
      await tester.pumpAndSettle();
      expect(
        find.text("This entry can't be brought back now."),
        findsOneWidget,
      );
    });

    testWidgets(
      'month headings count the whole month from the diary month counts '
      '(BG-PROF-13)',
      (tester) async {
        final app = await signedIn(
          tester,
          safetyApi({
            ...diary([arrivalEntry, spoilerEntry]),
            'GET /api/profiles/ece/diary/months': (_) => json(200, {
              'year': 2026,
              'months': [
                for (var m = 1; m <= 12; m++)
                  {
                    'month': m,
                    'viewings': m == 12
                        ? 7
                        : m == 11
                        ? 3
                        : 0,
                  },
              ],
            }),
          }),
          at: '/diary',
        );
        final asked = sent(app, 'GET', '/api/profiles/ece/diary/months');
        expect(asked.single.queryParameters['year'], 2026);
        expect(find.text('7 ENTRIES'), findsOneWidget);
        expect(find.text('3 ENTRIES'), findsOneWidget);
      },
    );

    testWidgets(
      'month counts of all zero (the contract placeholder): the headings '
      'count the loaded entries',
      (tester) async {
        await signedIn(
          tester,
          safetyApi({
            ...diary([arrivalEntry, spoilerEntry]),
            'GET /api/profiles/ece/diary/months': (_) => json(200, {
              'year': 2026,
              'months': [
                for (var m = 1; m <= 12; m++) {'month': m, 'viewings': 0},
              ],
            }),
          }),
          at: '/diary',
        );
        expect(find.text('1 ENTRY'), findsNWidgets(2));
      },
    );

    testWidgets("someone else's diary is read only", (tester) async {
      await signedIn(
        tester,
        safetyApi({
          'GET /api/profiles/deniz/diary': (_) =>
              json(200, diaryPage([arrivalEntry])),
        }),
        at: '/diary?user=deniz',
      );
      expect(findText("deniz's diary"), findsOneWidget);
      expect(bySemantics('Delete entry: Arrival'), findsNothing);
      expect(byId('M-DIARY-04.log'), findsNothing);
    });

    testWidgets('a visited diary with nothing in it', (tester) async {
      await signedIn(
        tester,
        safetyApi({
          'GET /api/profiles/deniz/diary': (_) => json(200, diaryPage([])),
        }),
        at: '/diary?user=deniz',
      );
      expect(findText('No entries yet'), findsOneWidget);
      expect(find.text("deniz hasn't logged any films."), findsOneWidget);
    });

    testWidgets('a hidden diary (404) shows not found', (tester) async {
      await signedIn(tester, safetyApi(), at: '/diary?user=deniz');
      expect(byId('M-DIARY-04'), findsOneWidget);
      expect(byId('M-SYSTEM-01'), findsOneWidget);
    });

    testWidgets('a 40+ character word does not overflow', (tester) async {
      phone(tester, size: const Size(360, 740));
      await signedIn(
        tester,
        safetyApi(diary([entry('e5', film(5, longWord), review: longWord)])),
        at: '/diary',
      );
      expect(tester.takeException(), isNull);
    });
  });

  group('M-DIARY-03 entry', () {
    Map<String, Answer> routes() => {
      'GET /api/profiles/ece/diary': (_) =>
          json(200, diaryPage([arrivalEntry, spoilerEntry])),
      'GET /api/profiles/me/films/329865': (_) => json(200, {
        'logged': true,
        'on_watchlist': false,
        'rating': 4.5,
        'viewings': 1,
        'lists': <Object?>[],
      }),
      'PUT /api/diary/e1': (_) => noContent(),
      'DELETE /api/diary/e1': (_) => noContent(),
    };

    Future<void> openEdit(WidgetTester tester) async {
      await tapId(tester, 'M-DIARY-03.more');
      await tapId(tester, 'M-DIARY-03.edit');
    }

    testWidgets('mine: a page to read, ⋯ has Edit and Delete (MCA-046)', (
      tester,
    ) async {
      await signedIn(tester, safetyApi(routes()), at: '/diary/entries/e2');
      expect(findText('Interstellar'), findsOneWidget);
      expect(find.text('Sun 8 Nov 2026'), findsOneWidget);
      expect(find.text('Cooper is the ghost.'), findsOneWidget);
      expect(byId('M-DIARY-03.spoiler'), findsOneWidget);
      expect(
        find.text('Others see this review blurred until they tap it.'),
        findsOneWidget,
      );
      expect(byId('M-DIARY-03.save'), findsNothing);
      await tapId(tester, 'M-DIARY-03.more');
      expect(byId('M-DIARY-03.edit'), findsOneWidget);
      expect(byId('M-DIARY-03.delete'), findsOneWidget);
    });

    testWidgets('mine: edit the rating and rewatch, Save sends them', (
      tester,
    ) async {
      final app = await signedIn(
        tester,
        safetyApi(routes()),
        at: '/diary/entries/e1',
      );
      expect(byId('M-DIARY-03'), findsOneWidget);
      expect(find.text('Your current rating for this film'), findsOneWidget);
      await openEdit(tester);
      expect(byId('M-DIARY-03.date'), findsOneWidget);
      expect(
        find.text('Your current rating for this film: 4.5'),
        findsOneWidget,
      );
      await tapId(tester, 'M-DIARY-03.rating.star-4');
      await tapId(tester, 'M-DIARY-03.rewatch');
      await tapId(tester, 'M-DIARY-03.save');
      expect(TestApp.body(sent(app, 'PUT', '/api/diary/e1').single), {
        'watched_on': '2026-12-13',
        'rating': 3.5,
        'rewatch': true,
      });
    });

    testWidgets('Clear removes the rating of the log', (tester) async {
      final app = await signedIn(
        tester,
        safetyApi(routes()),
        at: '/diary/entries/e1',
      );
      await openEdit(tester);
      await tapId(tester, 'M-DIARY-03.rating.clear');
      await tapId(tester, 'M-DIARY-03.save');
      expect(
        TestApp.body(sent(app, 'PUT', '/api/diary/e1').single)['rating'],
        isNull,
      );
    });

    testWidgets(
      'a link to any entry is read on its own: someone else\'s opens read only '
      'without scanning a diary (BG-PROF-15)',
      (tester) async {
        final app = await signedIn(
          tester,
          safetyApi({
            ...routes(),
            'GET /api/diary/e7': (_) => json(200, {
              'owner_id': denizId,
              'username': 'deniz',
              'entry': entry(
                'e7',
                pastLives,
                watchedOn: '2026-11-20',
                review: 'Twenty-four years.',
              ),
            }),
          }),
          at: '/diary/entries/e7',
        );
        expect(byId('M-DIARY-03'), findsOneWidget);
        expect(byId('M-SYSTEM-01'), findsNothing);
        expect(findText('Past Lives'), findsOneWidget);
        expect(byId('M-DIARY-03.save'), findsNothing);
        expect(sent(app, 'GET', '/api/profiles/ece/diary'), isEmpty);
      },
    );

    testWidgets(
      'my entry read on its own (no scan) opens with its menu (BG-PROF-15)',
      (tester) async {
        final app = await signedIn(
          tester,
          safetyApi({
            ...routes(),
            'GET /api/diary/e1': (_) => json(200, {
              'owner_id': meId,
              'username': 'ece',
              'entry': arrivalEntry,
            }),
          }),
          at: '/diary/entries/e1',
        );
        expect(byId('M-DIARY-03.more'), findsOneWidget);
        expect(sent(app, 'GET', '/api/profiles/ece/diary'), isEmpty);
      },
    );

    testWidgets('an entry that is not mine or not there shows not found', (
      tester,
    ) async {
      await signedIn(tester, safetyApi(routes()), at: '/diary/entries/nope');
      expect(byId('M-DIARY-03'), findsOneWidget);
      expect(byId('M-SYSTEM-01'), findsOneWidget);
    });

    testWidgets('closing with changes asks first', (tester) async {
      await signedIn(tester, safetyApi(routes()), at: '/diary/entries/e1');
      await openEdit(tester);
      await tapId(tester, 'M-DIARY-03.rewatch');
      await tapId(tester, 'M-DIARY-03.close');
      expect(findText('Leave without saving?'), findsOneWidget);
    });
  });

  group('M-DIARY-02 review editor', () {
    Map<String, Answer> routes({Answer? save}) => {
      'GET /api/profiles/ece/diary': (_) =>
          json(200, diaryPage([arrivalEntry, spoilerEntry])),
      'PUT /api/diary/e1/review': save ?? (_) => noContent(),
      'PUT /api/diary/e2/review': save ?? (_) => noContent(),
      'DELETE /api/diary/e1/review': (_) => noContent(),
    };

    testWidgets('the review and its spoiler switch are saved', (tester) async {
      final app = await signedIn(
        tester,
        safetyApi(routes()),
        at: '/film/157336/review',
      );
      expect(byId('M-DIARY-02'), findsOneWidget);
      expect(fieldText(tester, 'M-DIARY-02.text'), 'Cooper is the ghost.');
      await type(tester, 'M-DIARY-02.text', 'The tesseract scene.');
      await tapId(tester, 'M-DIARY-02.spoiler');
      await tapId(tester, 'M-DIARY-02.save');
      expect(TestApp.body(sent(app, 'PUT', '/api/diary/e2/review').single), {
        'text': 'The tesseract scene.',
        'spoiler': false,
      });
    });

    testWidgets('a refusal keeps the text and says why', (tester) async {
      await signedIn(
        tester,
        safetyApi(
          routes(
            save: (_) => apiError(
              422,
              'validation',
              'This text links to a blocked site.',
            ),
          ),
        ),
        at: '/film/329865/review',
      );
      await type(tester, 'M-DIARY-02.text', 'see evil.example');
      await tapId(tester, 'M-DIARY-02.save');
      expect(
        find.text(
          "This review can't be saved yet: it links to a blocked site. Your text "
          'is still here.',
        ),
        findsOneWidget,
      );
      expect(fieldText(tester, 'M-DIARY-02.text'), 'see evil.example');
    });

    testWidgets('closing with new text asks before discarding', (tester) async {
      await signedIn(tester, safetyApi(routes()), at: '/film/329865/review');
      await type(tester, 'M-DIARY-02.text', 'Something else');
      await tapId(tester, 'M-DIARY-02.close');
      expect(findText('Discard this review?'), findsOneWidget);
      expect(find.text("You'll lose what you wrote."), findsOneWidget);
      await tapId(tester, 'M-DIARY-02.discard.keep-writing');
      expect(fieldText(tester, 'M-DIARY-02.text'), 'Something else');
    });

    testWidgets('delete asks, then removes the review', (tester) async {
      final app = await signedIn(
        tester,
        safetyApi(routes()),
        at: '/film/329865/review',
      );
      await tapId(tester, 'M-DIARY-02.delete');
      expect(findText('Delete this review?'), findsOneWidget);
      await tapId(tester, 'M-DIARY-02.delete-dialog.confirm');
      expect(sent(app, 'DELETE', '/api/diary/e1/review'), hasLength(1));
    });

    testWidgets('a film I never logged: log it first', (tester) async {
      await signedIn(tester, safetyApi(routes()), at: '/film/27205/review');
      expect(findText('Log it first'), findsOneWidget);
      expect(byId('M-DIARY-02.text'), findsNothing);
    });
  });

  group('M-DIARY-01 log a film', () {
    Map<String, Answer> routes({bool onWatchlist = false, Answer? log}) => {
      'GET /api/films': (_) => json(200, {
        'films': [catalogFilm(329865, 'Arrival')],
        'total': 1,
        'has_more': false,
        'page': 1,
      }),
      'GET /api/profiles/me/films/329865': (_) => json(200, {
        'logged': false,
        'on_watchlist': onWatchlist,
        'viewings': 0,
        'lists': <Object?>[],
        'rating': null,
      }),
      'POST /api/diary': log ?? (_) => json(201, {'id': 'e9'}),
      'PUT /api/diary/e9/review': (_) => noContent(),
    };

    Future<void> pick(WidgetTester tester) async {
      await type(tester, 'M-DIARY-01.search', 'arr');
      await tapId(tester, 'M-DIARY-01.search-go');
      await tapId(tester, 'M-DIARY-01.result-329865');
    }

    testWidgets('find the film, rate, review with a spoiler, save', (
      tester,
    ) async {
      final app = await signedIn(tester, safetyApi(routes()), at: '/log');
      expect(byId('M-DIARY-01'), findsOneWidget);
      await pick(tester);
      expect(findText('Arrival'), findsOneWidget);
      expect(find.text('Today'), findsOneWidget);
      await tapId(tester, 'M-DIARY-01.rating.star-5');
      await tapId(tester, 'M-DIARY-01.rating.star-5');
      expect(
        find.text('4.5 stars · helps your matches and recommendations'),
        findsOneWidget,
      );
      await tapId(tester, 'M-DIARY-01.add-review');
      await type(tester, 'M-DIARY-02.text', 'Heptapods.');
      await tapId(tester, 'M-DIARY-02.spoiler');
      await tapId(tester, 'M-DIARY-02.save');
      expect(sent(app, 'PUT', '/api/diary/e9/review'), isEmpty);
      await tapId(tester, 'M-DIARY-01.save');
      expect(find.text('Logged.'), findsOneWidget);

      expect(TestApp.body(sent(app, 'POST', '/api/diary').single), {
        'film_id': 329865,
        'watched_on': '2026-12-16',
        'rating': 4.5,
        'rewatch': false,
      });
      expect(TestApp.body(sent(app, 'PUT', '/api/diary/e9/review').single), {
        'text': 'Heptapods.',
        'spoiler': true,
      });
    });

    testWidgets(
      'a film on the watchlist: "Logged. Removed from your watchlist."',
      (tester) async {
        tester.view.physicalSize = const Size(390, 844);
        tester.view.devicePixelRatio = 1;
        addTearDown(tester.view.reset);
        await signedIn(
          tester,
          safetyApi(routes(onWatchlist: true)),
          at: '/log',
        );
        await pick(tester);
        await tapId(tester, 'M-DIARY-01.save');
        expect(
          find.text('Logged. Removed from your watchlist.'),
          findsOneWidget,
        );
        expect(find.text('View in diary'), findsOneWidget);
        // One row: the action beside the text (RR-078).
        final text = tester.getRect(
          find.text('Logged. Removed from your watchlist.'),
        );
        final action = tester.getRect(find.text('View in diary'));
        expect(action.top, lessThan(text.bottom));
      },
    );

    testWidgets('Save without a film asks for one', (tester) async {
      final app = await signedIn(tester, safetyApi(routes()), at: '/log');
      await tapId(tester, 'M-DIARY-01.save');
      expect(byId('M-DIARY-01.error'), findsOneWidget);
      expect(find.text('Choose the film you watched.'), findsOneWidget);
      expect(sent(app, 'POST', '/api/diary'), isEmpty);
    });

    testWidgets('a failed save keeps the log', (tester) async {
      await signedIn(tester, safetyApi(routes(log: offline)), at: '/log');
      await pick(tester);
      await tapId(tester, 'M-DIARY-01.rating.star-4');
      await tapId(tester, 'M-DIARY-01.save');
      expect(byId('M-DIARY-01.error'), findsOneWidget);
      expect(
        find.textContaining("Couldn't save. Your log is still here."),
        findsOneWidget,
      );
      expect(
        find.text('4 stars · helps your matches and recommendations'),
        findsOneWidget,
      );
    });

    testWidgets('the date picker has no future days', (tester) async {
      await signedIn(tester, safetyApi(routes()), at: '/log');
      await pick(tester);
      await tapId(tester, 'M-DIARY-01.date');
      final picker = tester.widget<CalendarDatePicker>(
        find.byType(CalendarDatePicker),
      );
      expect(picker.lastDate, DateTime(2026, 12, 16));
    });

    testWidgets('leaving with a chosen film asks first (UI-184)', (
      tester,
    ) async {
      await signedIn(tester, safetyApi(routes()), at: '/log');
      await pick(tester);
      await tapId(tester, 'M-DIARY-01.close');
      expect(findText('Leave without saving?'), findsOneWidget);
    });
  });

  group('M-DIARY-05 watchlist', () {
    Map<String, Answer> routes(List<Map<String, Object?>> films) => {
      'GET /api/profiles/ece/watchlist': (_) => json(200, watchlistPage(films)),
      'DELETE /api/watchlist/329865': (_) => noContent(),
      'PUT /api/watchlist/329865': (_) => noContent(),
    };

    testWidgets('my films with Log and Remove, Remove has Undo', (
      tester,
    ) async {
      final app = await signedIn(
        tester,
        safetyApi(routes([arrival, aftersun])),
        at: '/watchlist',
      );
      expect(byId('M-DIARY-05'), findsOneWidget);
      expect(find.text('2 FILMS'), findsOneWidget);
      expect(byId('M-DIARY-05.film-329865'), findsOneWidget);
      expect(byId('M-DIARY-05.film-329865.log'), findsOneWidget);

      await tapId(tester, 'M-DIARY-05.film-329865.menu');
      await tapId(tester, 'M-DIARY-05.film-329865.remove');
      expect(sent(app, 'DELETE', '/api/watchlist/329865'), hasLength(1));
      expect(byId('M-DIARY-05.film-329865'), findsNothing);
      expect(find.text('Removed from your watchlist'), findsOneWidget);

      await tester.tap(find.text('Undo'));
      await tester.pumpAndSettle();
      expect(sent(app, 'PUT', '/api/watchlist/329865'), hasLength(1));
    });

    testWidgets(
      'a long title stays on one line, so the actions line up (RR-077)',
      (tester) async {
        await signedIn(
          tester,
          safetyApi(
            routes([
              film(11216, 'Cinema Paradiso Extended Cut', year: 1988),
              film(389, '12 Angry Men', year: 1957),
            ]),
          ),
          at: '/watchlist',
        );
        final a = tester.getTopLeft(byId('M-DIARY-05.film-11216.log')).dy;
        final b = tester.getTopLeft(byId('M-DIARY-05.film-389.log')).dy;
        expect(a, b);
      },
    );

    testWidgets('Log opens the log with the film chosen', (tester) async {
      await signedIn(
        tester,
        safetyApi({
          ...routes([arrival]),
          'GET /api/profiles/me/films/329865': (_) => json(200, {
            'logged': false,
            'on_watchlist': true,
            'viewings': 0,
            'lists': <Object?>[],
            'rating': null,
          }),
        }),
        at: '/watchlist',
      );
      await tapId(tester, 'M-DIARY-05.film-329865.log');
      expect(byId('M-DIARY-01'), findsOneWidget);
      expect(
        find.descendant(of: byId('M-DIARY-01'), matching: findText('Arrival')),
        findsOneWidget,
      );
      expect(byId('M-DIARY-01.search'), findsNothing);
    });

    testWidgets('empty: "Nothing saved yet"', (tester) async {
      await signedIn(tester, safetyApi(routes([])), at: '/watchlist');
      expect(findText('Nothing saved yet'), findsOneWidget);
    });

    testWidgets("someone else's is read only; hidden is not found", (
      tester,
    ) async {
      await signedIn(
        tester,
        safetyApi({
          'GET /api/profiles/deniz/watchlist': (_) =>
              json(200, watchlistPage([arrival])),
        }),
        at: '/watchlist?user=deniz',
      );
      expect(byId('M-DIARY-05.film-329865'), findsOneWidget);
      expect(byId('M-DIARY-05.film-329865.log'), findsNothing);
    });

    final soon = {
      ...arrival,
      'release_date': '2026-12-25',
      'turkish_date': true,
    };
    final soonWorldwide = {...pastLives, 'release_date': '2027-01-09'};

    testWidgets(
      'the count comes from the total: "27 FILMS" while more pages wait '
      '(BG-PROF-03, UI-019)',
      (tester) async {
        await signedIn(
          tester,
          safetyApi({
            'GET /api/profiles/ece/watchlist': (_) => json(200, {
              ...watchlistPage([arrival, aftersun]),
              'has_more': true,
              'total': 27,
            }),
          }),
          at: '/watchlist',
        );
        expect(find.text('27 FILMS'), findsOneWidget);
      },
    );

    testWidgets(
      'unreleased films carry their date on the poster and under the title, '
      'and the count names them (BG-PROF-04, M-DIARY-05)',
      (tester) async {
        await signedIn(
          tester,
          safetyApi(routes([soon, soonWorldwide, aftersun])),
          at: '/watchlist',
        );
        expect(find.text('3 FILMS · 2 UNRELEASED'), findsOneWidget);
        expect(byId('M-DIARY-05.film-329865.date-tag'), findsOneWidget);
        expect(find.text('25 DEC'), findsOneWidget);
        expect(findText('25 Dec 2026'), findsOneWidget);
        expect(findText('9 Jan 2027 · Worldwide date'), findsOneWidget);
        expect(byId('M-DIARY-05.film-965150.date-tag'), findsNothing);
      },
    );

    testWidgets(
      'Release date asks the server for the release order (BG-PROF-05)',
      (tester) async {
        final app = await signedIn(
          tester,
          safetyApi(routes([soon, aftersun])),
          at: '/watchlist',
        );
        await tapId(tester, 'M-DIARY-05.sort');
        expect(findText('Release date'), findsOneWidget);
        await tapId(tester, 'M-DIARY-05.sort-sheet.release');
        final asked = sent(app, 'GET', '/api/profiles/ece/watchlist');
        expect(asked.last.queryParameters['sort'], 'release');
        expect(byId('M-DIARY-05.sort'), findsOneWidget);
      },
    );

    testWidgets(
      'Unreleased asks for the films still to come and shows only those '
      '(BG-PROF-05, UI-161)',
      (tester) async {
        final app = await signedIn(
          tester,
          // The contract placeholder ignores the filter and answers every film.
          safetyApi(routes([soon, aftersun])),
          at: '/watchlist',
        );
        await tapId(tester, 'M-DIARY-05.unreleased');
        final asked = sent(app, 'GET', '/api/profiles/ece/watchlist');
        expect(asked.last.queryParameters['unreleased'], true);
        expect(byId('M-DIARY-05.film-329865'), findsOneWidget);
        expect(byId('M-DIARY-05.film-965150'), findsNothing);
        expect(find.text('1 UNRELEASED'), findsOneWidget);
      },
    );

    testWidgets('Unreleased with nothing still to come says so', (
      tester,
    ) async {
      await signedIn(
        tester,
        safetyApi(routes([arrival, aftersun])),
        at: '/watchlist',
      );
      await tapId(tester, 'M-DIARY-05.unreleased');
      expect(findText('No unreleased films'), findsOneWidget);
      await tapText(tester, 'Show all films');
      expect(byId('M-DIARY-05.film-329865'), findsOneWidget);
    });

    testWidgets('a hidden watchlist (404) shows not found', (tester) async {
      await signedIn(tester, safetyApi(), at: '/watchlist?user=deniz');
      expect(byId('M-SYSTEM-01'), findsOneWidget);
    });
  });
}
