import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/design/design.dart';
import 'package:solaris/features/profile/add_to_list.dart';

import 'fixtures.dart';

void main() {
  Future<void> type(WidgetTester tester, String id, String text) async {
    await tester.enterText(
      find.descendant(of: byId(id), matching: find.byType(EditableText)),
      text,
    );
    await tester.pumpAndSettle();
  }

  Map<String, Answer> search() => {
    'GET /api/films': (_) => json(200, {
      'films': [catalogFilm(76600, 'Avatar'), catalogFilm(965150, 'Aftersun')],
      'total': 2,
      'has_more': false,
      'page': 1,
    }),
  };

  group('M-LISTS-02 lists of a user', () {
    testWidgets('my lists: rows and New list', (tester) async {
      await signedIn(
        tester,
        safetyApi({
          'GET /api/profiles/ece/lists': (_) => json(
            200,
            listsPage([
              listSummary('l1', 'Rainy day', count: 18),
              listSummary('l2', 'Turkish new wave', count: 1),
            ]),
          ),
        }),
        at: '/u/ece/lists',
      );
      expect(byId('M-LISTS-02'), findsOneWidget);
      expect(byId('M-LISTS-02.list-l1'), findsOneWidget);
      expect(find.text('18 films'), findsOneWidget);
      expect(find.text('1 film'), findsOneWidget);
      expect(byId('M-LISTS-02.new-list'), findsOneWidget);
    });

    testWidgets('my lists, none yet: the invitation', (tester) async {
      await signedIn(
        tester,
        safetyApi({
          'GET /api/profiles/ece/lists': (_) => json(200, listsPage([])),
        }),
        at: '/u/ece/lists',
      );
      expect(findText('No lists yet'), findsOneWidget);
      expect(
        find.text(
          'Group films your way: a marathon plan, a rainy-day stack, a list for '
          'a friend.',
        ),
        findsOneWidget,
      );
      expect(byId('M-LISTS-02.empty.action'), findsOneWidget);
    });

    testWidgets("someone else's: no New list", (tester) async {
      await signedIn(
        tester,
        safetyApi({
          'GET /api/profiles/deniz/lists': (_) =>
              json(200, listsPage([listSummary('l9', 'Kaurismaki')])),
        }),
        at: '/u/deniz/lists',
      );
      expect(byId('M-LISTS-02.list-l9'), findsOneWidget);
      expect(byId('M-LISTS-02.new-list'), findsNothing);
    });

    testWidgets('hidden lists (404) show not found', (tester) async {
      await signedIn(tester, safetyApi(), at: '/u/deniz/lists');
      expect(byId('M-LISTS-02'), findsOneWidget);
      expect(byId('M-SYSTEM-01'), findsOneWidget);
    });
  });

  group('M-LISTS-04 a list', () {
    Map<String, Answer> mine({List<Map<String, Object?>>? films}) => {
      ...search(),
      'GET /api/lists/l1': (_) => json(
        200,
        listDto(
          'l1',
          'Turkish new wave',
          description: 'Slow, wide-open films.',
          films: films,
        ),
      ),
      'POST /api/lists/l1/films': (_) => noContent(),
      'DELETE /api/lists/l1/films/27205': (_) => noContent(),
      'PUT /api/lists/l1/order': (_) => noContent(),
      'DELETE /api/lists/l1': (_) => noContent(),
    };

    testWidgets(
      'mine: title, description, owner, count and the owner actions',
      (tester) async {
        await signedIn(tester, safetyApi(mine()), at: '/lists/l1');
        expect(byId('M-LISTS-04'), findsOneWidget);
        expect(findText('Turkish new wave'), findsOneWidget);
        expect(find.text('Slow, wide-open films.'), findsOneWidget);
        expect(byId('M-LISTS-04.owner'), findsOneWidget);
        expect(find.text(' · 2 films'), findsOneWidget);
        for (final id in [
          'M-LISTS-04.add-films',
          'M-LISTS-04.edit',
          'M-LISTS-04.delete',
          'M-LISTS-04.film-157336',
        ]) {
          expect(byId(id), findsOneWidget, reason: id);
        }
        // Order and removal are edited in Edit list and saved once (UI-075, M-LISTS-04.mine).
        expect(byId('M-LISTS-04.film-157336.up'), findsNothing);
        expect(byId('M-LISTS-04.film-27205.remove'), findsNothing);
        expect(byId('M-LISTS-04.more'), findsNothing);
      },
    );

    testWidgets('add several films in one sheet (UI-075)', (tester) async {
      final app = await signedIn(tester, safetyApi(mine()), at: '/lists/l1');
      await tapId(tester, 'M-LISTS-04.add-films');
      await type(tester, 'M-LISTS-04.add-sheet.query', 'a');
      await tapId(tester, 'M-LISTS-04.add-sheet.search');
      await tapId(tester, 'M-LISTS-04.add-sheet.result-965150');
      // The sheet stays open for more.
      expect(byId('M-LISTS-04.add-sheet'), findsOneWidget);
      await tapId(tester, 'M-LISTS-04.add-sheet.result-76600');
      expect(find.text('Add 2 films'), findsOneWidget);
      await tapId(tester, 'M-LISTS-04.add-sheet.add');

      expect(
        [
          for (final request in sent(app, 'POST', '/api/lists/l1/films'))
            TestApp.body(request),
        ],
        [
          {'film_id': 965150},
          {'film_id': 76600},
        ],
      );
      expect(byId('M-LISTS-04.film-965150'), findsOneWidget);
      expect(byId('M-LISTS-04.film-76600'), findsOneWidget);
      expect(find.text('2 films added to Turkish new wave'), findsOneWidget);
    });

    testWidgets('delete asks first, then leaves', (tester) async {
      final app = await signedIn(tester, safetyApi(mine()), at: '/lists/l1');
      await tapId(tester, 'M-LISTS-04.delete');
      expect(findText('Delete this list?'), findsOneWidget);
      expect(
        find.text(
          '"Turkish new wave" and its order will be gone. The films stay in your '
          'diary and watchlist.',
        ),
        findsOneWidget,
      );
      await tapId(tester, 'M-LISTS-04.delete-dialog.cancel');
      expect(sent(app, 'DELETE', '/api/lists/l1'), isEmpty);

      await tapId(tester, 'M-LISTS-04.delete');
      await tapId(tester, 'M-LISTS-04.delete-dialog.confirm');
      expect(sent(app, 'DELETE', '/api/lists/l1'), hasLength(1));
      expect(byId('M-LISTS-04'), findsNothing);
    });

    testWidgets('the grid view numbers the posters', (tester) async {
      await signedIn(tester, safetyApi(mine()), at: '/lists/l1');
      await tapId(tester, 'M-LISTS-04.view-grid');
      expect(byId('M-LISTS-04.film-157336'), findsOneWidget);
      expect(byId('M-LISTS-04.film-157336.up'), findsNothing);
    });

    testWidgets('an empty list of mine invites films', (tester) async {
      await signedIn(tester, safetyApi(mine(films: [])), at: '/lists/l1');
      expect(findText('This list is empty'), findsOneWidget);
      expect(find.text(' · 0 films'), findsOneWidget);
    });

    testWidgets("someone else's: bookmarks to my watchlist, share and report", (
      tester,
    ) async {
      final app = await signedIn(
        tester,
        safetyApi({
          'GET /api/lists/l9': (_) => json(
            200,
            listDto('l9', 'Kaurismaki completist', username: 'deniz'),
          ),
          'GET /api/profiles/deniz': (_) =>
              json(200, lobby(username: 'deniz', id: denizId)),
          'GET /api/profiles/ece/watchlist': (_) =>
              json(200, watchlistPage([inception])),
          'PUT /api/watchlist/157336': (_) => noContent(),
        }),
        at: '/lists/l9',
      );
      expect(byId('M-LISTS-04.edit'), findsNothing);
      expect(byId('M-LISTS-04.add-films'), findsNothing);
      expect(byId('M-LISTS-04.film-157336.up'), findsNothing);
      final onIt = tester.getSemantics(byId('M-LISTS-04.film-27205.watchlist'));
      expect(onIt.label, 'Remove Inception from my watchlist');

      await tapId(tester, 'M-LISTS-04.film-157336.watchlist');
      expect(sent(app, 'PUT', '/api/watchlist/157336'), hasLength(1));
      expect(find.text('Added to your watchlist'), findsOneWidget);

      await tapId(tester, 'M-LISTS-04.more');
      expect(byId('M-LISTS-04.more.share'), findsOneWidget);
      expect(byId('M-LISTS-04.more.report'), findsOneWidget);
    });

    testWidgets(
      'the list names its owner from the list: display name, tick and the day '
      'it last changed; Block needs no lobby read (BG-PROF-10, UI-075)',
      (tester) async {
        final app = await signedIn(
          tester,
          safetyApi({
            'GET /api/lists/l9': (_) => json(200, {
              ...listDto('l9', 'Kaurismaki completist', username: 'deniz'),
              'owner': {
                'id': denizId,
                'username': 'deniz',
                'display_name': 'Deniz Aydın',
                'photo_version': null,
                'verified': true,
              },
              'updated_at': '2026-11-03T09:00:00Z',
            }),
            'GET /api/profiles/ece/watchlist': (_) =>
                json(200, watchlistPage([])),
          }),
          at: '/lists/l9',
        );
        expect(byId('M-LISTS-04.owner'), findsOneWidget);
        expect(find.text('Deniz Aydın'), findsOneWidget);
        expect(byId('M-LISTS-04.owner-verified'), findsOneWidget);
        expect(find.text('Updated 3 Nov 2026'), findsOneWidget);
        expect(sent(app, 'GET', '/api/profiles/deniz'), isEmpty);

        await tapId(tester, 'M-LISTS-04.more');
        expect(byId('M-LISTS-04.more.block'), findsOneWidget);
        expect(find.text('Block @deniz'), findsOneWidget);
      },
    );

    testWidgets(
      'no display name and the epoch time (the contract placeholder): the '
      'username, no date',
      (tester) async {
        await signedIn(
          tester,
          safetyApi({
            'GET /api/lists/l1': (_) => json(200, {
              ...listDto('l1', 'Rainy day'),
              'updated_at': '1970-01-01T00:00:00Z',
            }),
          }),
          at: '/lists/l1',
        );
        expect(find.text('ece'), findsOneWidget);
        expect(find.textContaining('Updated'), findsNothing);
      },
    );

    testWidgets('list rows name the year and the director (BG-PROF-04)', (
      tester,
    ) async {
      await signedIn(
        tester,
        safetyApi({
          'GET /api/lists/l1': (_) => json(
            200,
            listDto(
              'l1',
              'Turkish new wave',
              films: [
                {
                  ...film(220616, 'Winter Sleep', year: 2014),
                  'directors': [
                    {'id': 56214, 'name': 'Nuri Bilge Ceylan'},
                  ],
                },
                film(1, 'No credits', year: 2011),
              ],
            ),
          ),
        }),
        at: '/lists/l1',
      );
      expect(find.text('2014 · Nuri Bilge Ceylan'), findsOneWidget);
      expect(find.text('2011'), findsOneWidget);
    });

    testWidgets('a hidden list (404) shows not found and nothing of it', (
      tester,
    ) async {
      await signedIn(tester, safetyApi(), at: '/lists/l9');
      expect(byId('M-LISTS-04'), findsOneWidget);
      expect(byId('M-SYSTEM-01'), findsOneWidget);
      expect(byId('M-LISTS-04.owner'), findsNothing);
    });

    testWidgets(
      'a 40+ character word in the title and a film does not overflow',
      (tester) async {
        phone(tester, size: const Size(360, 740));
        await signedIn(
          tester,
          safetyApi({
            'GET /api/lists/l1': (_) => json(
              200,
              listDto(
                'l1',
                longWord,
                description: longWord,
                films: [film(1, longWord)],
              ),
            ),
          }),
          at: '/lists/l1',
        );
        expect(tester.takeException(), isNull);
      },
    );
  });

  group('M-LISTS-03 list editor', () {
    testWidgets('a new list: Create makes it and opens it', (tester) async {
      final app = await signedIn(
        tester,
        safetyApi({
          'POST /api/lists': (_) => json(201, {'id': 'l7'}),
          'GET /api/lists/l7': (_) =>
              json(200, listDto('l7', 'Slow Sundays', films: [])),
        }),
        at: '/lists/new',
      );
      expect(byId('M-LISTS-03'), findsOneWidget);
      await type(tester, 'M-LISTS-03.title', 'Slow Sundays');
      await type(tester, 'M-LISTS-03.description', 'For rain.');
      await tapId(tester, 'M-LISTS-03.save');

      expect(TestApp.body(sent(app, 'POST', '/api/lists').single), {
        'title': 'Slow Sundays',
        'description': 'For rain.',
      });
      expect(byId('M-LISTS-04'), findsOneWidget);
    });

    testWidgets('an empty title is not sent', (tester) async {
      final app = await signedIn(tester, safetyApi(), at: '/lists/new');
      await tapId(tester, 'M-LISTS-03.save');
      expect(
        find.text('A list title has 1 to 100 characters.'),
        findsOneWidget,
      );
      expect(sent(app, 'POST', '/api/lists'), isEmpty);
    });

    testWidgets('a refusal keeps the title and says why', (tester) async {
      await signedIn(
        tester,
        safetyApi({
          'POST /api/lists': (_) => apiError(
            422,
            'validation',
            'This text contains a word that is not allowed.',
          ),
        }),
        at: '/lists/new',
      );
      await type(tester, 'M-LISTS-03.title', 'bad words');
      await tapId(tester, 'M-LISTS-03.save');
      expect(
        find.textContaining(
          "This title can't be saved yet: it contains a word that is not allowed.",
        ),
        findsOneWidget,
      );
      expect(fieldText(tester, 'M-LISTS-03.title'), 'bad words');
    });

    testWidgets(
      'a refused change of title and description marks the refused one '
      '(MCA-020)',
      (tester) async {
        final app = await signedIn(
          tester,
          safetyApi({
            'GET /api/lists/l1': (_) => json(200, listDto('l1', 'Rainy day')),
            'PUT /api/lists/l1': (r) =>
                TestApp.body(r)['description'] == 'bad words'
                ? apiError(
                    422,
                    'validation',
                    'This text contains a word that is not allowed.',
                  )
                : noContent(),
          }),
          at: '/lists/l1/edit',
        );
        await type(tester, 'M-LISTS-03.title', 'Rainy days');
        await type(tester, 'M-LISTS-03.description', 'bad words');
        await tapId(tester, 'M-LISTS-03.save');
        expect(
          find.textContaining("This description can't be saved yet"),
          findsOneWidget,
        );
        expect(find.textContaining("This title can't"), findsNothing);
        expect(sent(app, 'PUT', '/api/lists/l1'), hasLength(2));
      },
    );

    Map<String, Answer> editing() => {
      ...search(),
      'GET /api/lists/l1': (_) => json(200, listDto('l1', 'Rainy day')),
      'PUT /api/lists/l1': (_) => noContent(),
      'PUT /api/lists/l1/order': (_) => noContent(),
      'PUT /api/lists/l1/films': (_) => noContent(),
      'DELETE /api/lists/l1/films/157336': (_) => noContent(),
    };

    testWidgets(
      'edit: ⋯ moves a film here; Save sends the texts and the whole list in '
      'one call (UI-075, BG-PROF-11)',
      (tester) async {
        final app = await signedIn(
          tester,
          safetyApi(editing()),
          at: '/lists/l1/edit',
        );
        expect(fieldText(tester, 'M-LISTS-03.title'), 'Rainy day');
        expect(byId('M-LISTS-03.film-157336'), findsOneWidget);

        await tapId(tester, 'M-LISTS-03.film-27205.more');
        await tapId(tester, 'M-LISTS-03.film-27205.top');
        await tapId(tester, 'M-LISTS-03.film-27205.more');
        await tapId(tester, 'M-LISTS-03.film-27205.down');
        await tapId(tester, 'M-LISTS-03.film-27205.more');
        await tapId(tester, 'M-LISTS-03.film-27205.up');
        // Nothing is sent while the order is edited.
        expect(sent(app, 'PUT', '/api/lists/l1/films'), isEmpty);

        await type(tester, 'M-LISTS-03.title', 'Rainy days');
        await tapId(tester, 'M-LISTS-03.save');
        expect(TestApp.body(sent(app, 'PUT', '/api/lists/l1').single), {
          'title': 'Rainy days',
        });
        expect(TestApp.body(sent(app, 'PUT', '/api/lists/l1/films').single), {
          'films': [27205, 157336],
        });
        expect(sent(app, 'PUT', '/api/lists/l1/order'), isEmpty);
      },
    );

    testWidgets(
      'edit: a removed film goes on Save, in the same one call (UI-075, '
      'BG-PROF-11)',
      (tester) async {
        final app = await signedIn(
          tester,
          safetyApi(editing()),
          at: '/lists/l1/edit',
        );
        await tapId(tester, 'M-LISTS-03.film-157336.more');
        await tapId(tester, 'M-LISTS-03.film-157336.remove');
        expect(byId('M-LISTS-03.film-157336'), findsNothing);
        expect(sent(app, 'PUT', '/api/lists/l1/films'), isEmpty);

        await tapId(tester, 'M-LISTS-03.save');
        expect(TestApp.body(sent(app, 'PUT', '/api/lists/l1/films').single), {
          'films': [27205],
        });
        expect(sent(app, 'DELETE', '/api/lists/l1/films/157336'), isEmpty);
      },
    );

    testWidgets('edit: only the texts changed: no films call', (tester) async {
      final app = await signedIn(
        tester,
        safetyApi(editing()),
        at: '/lists/l1/edit',
      );
      await type(tester, 'M-LISTS-03.title', 'Rainy days');
      await tapId(tester, 'M-LISTS-03.save');
      expect(sent(app, 'PUT', '/api/lists/l1'), hasLength(1));
      expect(sent(app, 'PUT', '/api/lists/l1/films'), isEmpty);
    });

    testWidgets('edit: leaving with a new order asks first (UI-075)', (
      tester,
    ) async {
      final app = await signedIn(
        tester,
        safetyApi(editing()),
        at: '/lists/l1/edit',
      );
      await tapId(tester, 'M-LISTS-03.film-27205.more');
      await tapId(tester, 'M-LISTS-03.film-27205.top');
      await tapId(tester, 'M-LISTS-03.close');
      expect(findText('Leave without saving?'), findsOneWidget);
      expect(sent(app, 'PUT', '/api/lists/l1/order'), isEmpty);
    });

    testWidgets(
      'a new list: An empty list · Add films, then Create adds them (UI-075)',
      (tester) async {
        final app = await signedIn(
          tester,
          safetyApi({
            ...search(),
            'POST /api/lists': (_) => json(201, {'id': 'l7'}),
            'PUT /api/lists/l7/films': (_) => noContent(),
            'GET /api/lists/l7': (_) =>
                json(200, listDto('l7', 'Slow Sundays', films: [])),
          }),
          at: '/lists/new',
        );
        expect(findText('An empty list'), findsOneWidget);
        expect(
          find.text('Add films now or later. You can add many at once.'),
          findsOneWidget,
        );
        await type(tester, 'M-LISTS-03.title', 'Slow Sundays');
        await tapId(tester, 'M-LISTS-03.add-films');
        await type(tester, 'M-LISTS-03.add-sheet.query', 'a');
        await tapId(tester, 'M-LISTS-03.add-sheet.search');
        await tapId(tester, 'M-LISTS-03.add-sheet.result-965150');
        await tapId(tester, 'M-LISTS-03.add-sheet.result-76600');
        await tapId(tester, 'M-LISTS-03.add-sheet.add');
        expect(byId('M-LISTS-03.film-965150'), findsOneWidget);
        expect(sent(app, 'POST', '/api/lists'), isEmpty);

        await tapId(tester, 'M-LISTS-03.save');
        expect(sent(app, 'POST', '/api/lists'), hasLength(1));
        // The films in one call (BG-PROF-11).
        expect(TestApp.body(sent(app, 'PUT', '/api/lists/l7/films').single), {
          'films': [965150, 76600],
        });
        expect(sent(app, 'POST', '/api/lists/l7/films'), isEmpty);
        expect(byId('M-LISTS-04'), findsOneWidget);
      },
    );

    testWidgets("someone else's list cannot be edited", (tester) async {
      await signedIn(
        tester,
        safetyApi({
          'GET /api/lists/l9': (_) =>
              json(200, listDto('l9', 'Not mine', username: 'deniz')),
        }),
        at: '/lists/l9/edit',
      );
      expect(byId('M-SYSTEM-01'), findsOneWidget);
      expect(byId('M-LISTS-03.title'), findsNothing);
    });

    testWidgets('closing with changes asks first', (tester) async {
      await signedIn(tester, safetyApi(), at: '/lists/new');
      await type(tester, 'M-LISTS-03.title', 'Half a thought');
      await tapId(tester, 'M-LISTS-03.close');
      expect(findText('Leave without saving?'), findsOneWidget);
    });
  });

  group('M-LISTS-01 add to list', () {
    Map<String, Answer> lists({Answer? add}) => {
      'GET /api/profiles/ece/lists': (_) => json(
        200,
        listsPage([
          listSummary('l1', 'Rainy day', count: 2),
          listSummary('l2', 'Turkish new wave', count: 18),
        ]),
      ),
      // The film is far down in l2: only its state says so.
      'GET /api/profiles/me/films/329865': (_) => json(200, {
        'lists': ['l2'],
        'logged': false,
        'on_watchlist': false,
        'viewings': 0,
      }),
      'POST /api/lists/l1/films': add ?? (_) => noContent(),
      'DELETE /api/lists/l2/films/329865': (_) => noContent(),
      'POST /api/lists': (_) => json(201, {'id': 'l3'}),
      'POST /api/lists/l3/films': (_) => noContent(),
    };

    Future<TestApp> open(
      WidgetTester tester,
      Map<String, Answer> routes,
    ) async {
      final app = await signedIn(tester, safetyApi(routes), at: '/home');
      unawaited(
        showAddToListSheet(
          screenContext(tester),
          filmId: 329865,
          title: 'Arrival',
        ),
      );
      await tester.pumpAndSettle();
      return app;
    }

    bool ticked(WidgetTester tester, String id) =>
        tester.getSemantics(byId(id)).flagsCollection.isChecked.toString() ==
        'CheckedState.isTrue';

    testWidgets('ticks show where the film is; a tick saves at once', (
      tester,
    ) async {
      final app = await open(tester, lists());
      expect(byId('M-LISTS-01'), findsOneWidget);
      expect(ticked(tester, 'M-LISTS-01.list-l2'), isTrue);
      expect(ticked(tester, 'M-LISTS-01.list-l1'), isFalse);

      await tapId(tester, 'M-LISTS-01.list-l1');
      expect(TestApp.body(sent(app, 'POST', '/api/lists/l1/films').single), {
        'film_id': 329865,
      });
      expect(find.text('Added to Rainy day'), findsOneWidget);
      expect(ticked(tester, 'M-LISTS-01.list-l1'), isTrue);

      await tapId(tester, 'M-LISTS-01.list-l2');
      expect(sent(app, 'DELETE', '/api/lists/l2/films/329865'), hasLength(1));
      expect(find.text('Removed from Turkish new wave'), findsOneWidget);
    });

    testWidgets('409 on add: the film is already there', (tester) async {
      await open(
        tester,
        lists(
          add: (_) =>
              apiError(409, 'conflict', 'This film is already on the list.'),
        ),
      );
      await tapId(tester, 'M-LISTS-01.list-l1');
      expect(ticked(tester, 'M-LISTS-01.list-l1'), isTrue);
    });

    testWidgets('New list makes the list with the film on it', (tester) async {
      final app = await open(tester, lists());
      // '+ New list' is a quiet row; Done stays the only primary button (RR-081).
      expect(byId('M-LISTS-01.new-list'), findsNothing);
      final primaries = find.byWidgetPredicate(
        (w) => w is Button && w.variant == ButtonVariant.primary,
      );
      expect(primaries, findsOneWidget);
      await tapId(tester, 'M-LISTS-01.new-list-open');
      expect(primaries, findsOneWidget);
      await type(tester, 'M-LISTS-01.new-list', 'Slow Sundays');
      await tapId(tester, 'M-LISTS-01.create');
      expect(
        TestApp.body(sent(app, 'POST', '/api/lists').single)['title'],
        'Slow Sundays',
      );
      expect(sent(app, 'POST', '/api/lists/l3/films'), hasLength(1));
      expect(find.text('Added to Slow Sundays'), findsOneWidget);
      expect(byId('M-LISTS-01.list-l3'), findsOneWidget);
    });

    testWidgets(
      'a New list whose film could not be added shows unticked; its tick adds '
      'the film and makes no second list (MCA-039)',
      (tester) async {
        var fails = true;
        final app = await open(tester, {
          ...lists(),
          'POST /api/lists/l3/films': (_) =>
              fails ? apiError(500, 'internal') : noContent(),
        });
        await tapId(tester, 'M-LISTS-01.new-list-open');
        await type(tester, 'M-LISTS-01.new-list', 'Slow Sundays');
        await tapId(tester, 'M-LISTS-01.create');
        expect(ticked(tester, 'M-LISTS-01.list-l3'), isFalse);
        expect(byId('M-LISTS-01.create'), findsNothing);

        fails = false;
        await tapId(tester, 'M-LISTS-01.list-l3');
        expect(ticked(tester, 'M-LISTS-01.list-l3'), isTrue);
        expect(sent(app, 'POST', '/api/lists'), hasLength(1));
      },
    );
  });
}
