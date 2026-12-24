import 'dart:typed_data';
import 'dart:ui' show Tristate;

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/features/profile/data.dart';
import 'package:solaris/features/profile/photo.dart';
import 'package:solaris/features/profile/web_handoff.dart';

import 'fixtures.dart';

void main() {
  setUp(() {
    resetPhotoFlow();
    profileClock = () => DateTime(2026, 12, 16, 12);
  });
  tearDown(() {
    pickPhoto = pickWithImagePicker;
    cropPhoto = openCropScreen;
    openLink = openInBrowser;
    profileClock = DateTime.now;
  });

  group('M-PROFILE-02 my cinema', () {
    testWidgets(
      'the lobby: everything the acceptance suite checks is on the first '
      'screen',
      (tester) async {
        phone(tester);
        await signedIn(tester, safetyApi(cinemaRoutes()), at: '/profile');

        expect(byId('M-PROFILE-02'), findsOneWidget);
        for (final id in [
          'M-PROFILE-02.name',
          'M-PROFILE-02.username',
          'M-PROFILE-02.bio',
          'M-PROFILE-02.photo',
          'M-PROFILE-02.change-photo',
          'M-PROFILE-02.edit-about',
          'M-PROFILE-02.edit-favorites',
          'M-PROFILE-02.favorite-1',
          'M-PROFILE-02.favorite-2',
          'M-PROFILE-02.favorite-3',
          'M-PROFILE-02.favorite-4',
          'M-PROFILE-02.tab-watched',
          'M-PROFILE-02.tab-lists',
          'M-PROFILE-02.settings',
        ]) {
          expect(byId(id), findsOneWidget, reason: id);
          expect(onScreen(tester, byId(id)), isTrue, reason: '$id off screen');
        }
        expect(findText('Ece Yılmaz'), findsOneWidget);
        expect(find.text('@ece'), findsOneWidget);
        expect(find.text('Slow cinema and loud musicals.'), findsOneWidget);
      },
    );

    testWidgets('the jump row follows the sections below it (RR-079)', (
      tester,
    ) async {
      phone(tester);
      await signedIn(tester, safetyApi(cinemaRoutes()), at: '/profile');
      final order = ['watchlist', 'watched', 'lists', 'diary'];
      final lefts = [
        for (final key in order)
          tester.getTopLeft(byId('M-PROFILE-02.tab-$key')).dx,
      ];
      expect(lefts, [...lefts]..sort());
    });

    testWidgets(
      'the sections: watchlist shelf, watched shelf, lists, the year in '
      'film card and the diary row',
      (tester) async {
        phone(tester);
        await signedIn(tester, safetyApi(cinemaRoutes()), at: '/profile');

        expect(byId('M-PROFILE-02.year-in-film'), findsOneWidget);
        expect(byId('M-PROFILE-02.watchlist-329865'), findsOneWidget);
        expect(byId('M-PROFILE-02.watched-157336'), findsOneWidget);
        expect(byId('M-PROFILE-02.new-list'), findsOneWidget);
        expect(byId('M-PROFILE-02.list-l1'), findsOneWidget);
        expect(byId('M-PROFILE-02.diary'), findsOneWidget);
        expect(byId('M-PROFILE-02.watchlist'), findsOneWidget);
        // The owner has no report or block menu on their own cinema.
        expect(byId('M-PROFILE-02.more'), findsNothing);
      },
    );

    testWidgets('first time: an empty lobby invites the four favorites', (
      tester,
    ) async {
      phone(tester);
      await signedIn(
        tester,
        safetyApi(
          cinemaRoutes(
            lobbyJson: lobby(name: null, bio: null, favorites: []),
            watchlist: (_) => json(200, watchlistPage([])),
            shelves: (_) => json(200, shelvesPage([])),
            lists: (_) => json(200, listsPage([])),
          ),
        ),
        at: '/profile',
      );

      expect(
        find.text('Your lobby is empty. Pick the four films that define you.'),
        findsOneWidget,
      );
      expect(find.text('Set up my cinema'), findsOneWidget);
      expect(find.text('Add films you want to watch'), findsOneWidget);
      expect(find.text('No lists yet'), findsOneWidget);
      expect(findText('ece'), findsOneWidget);

      await tapId(tester, 'M-PROFILE-02.favorite-1');
      expect(byId('M-PROFILE-05'), findsOneWidget);
    });

    testWidgets(
      'edit mode: Edit cinema shows Cancel and Save, Save says the lobby '
      'is saved',
      (tester) async {
        phone(tester);
        await signedIn(tester, safetyApi(cinemaRoutes()), at: '/profile');

        await tapId(tester, 'M-PROFILE-02.edit-cinema');
        expect(byId('M-PROFILE-02.edit-save'), findsOneWidget);
        expect(find.text('TAP A FRAME'), findsOneWidget);
        await tapId(tester, 'M-PROFILE-02.edit-save');
        // Nothing changed, nothing was sent, nothing is said (MCA-027).
        expect(find.text('Your lobby is saved'), findsNothing);
        expect(byId('M-PROFILE-02.edit-save'), findsNothing);
      },
    );

    group('edit mode is a draft (MCA-027, MOB-024)', () {
      Future<TestApp> editing(WidgetTester tester, {Answer? about}) async {
        phone(tester);
        final app = await signedIn(
          tester,
          safetyApi({
            ...cinemaRoutes(),
            'PUT /api/profiles/me/about':
                about ??
                (_) => json(200, {'display_name': 'Ece Y', 'bio': null}),
            'PUT /api/profiles/me/favorites': (_) => noContent(),
          }),
          at: '/profile',
        );
        await tapId(tester, 'M-PROFILE-02.edit-cinema');
        return app;
      }

      Future<void> write(WidgetTester tester, String field, String text) =>
          tester.enterText(
            find.descendant(
              of: byId('M-PROFILE-04.$field'),
              matching: find.byType(EditableText),
            ),
            text,
          );

      Future<void> changeBio(WidgetTester tester, String text) async {
        await tapId(tester, 'M-PROFILE-02.edit-about');
        await write(tester, 'bio', text);
        await tapId(tester, 'M-PROFILE-04.save');
      }

      testWidgets('Cancel asks, and Discard sends nothing', (tester) async {
        final app = await editing(tester);
        await changeBio(tester, 'New bio');
        expect(findText('New bio'), findsOneWidget);
        await tapId(tester, 'M-PROFILE-02.edit-favorites');
        await tapId(tester, 'M-PROFILE-05.favorite-27205.more');
        await tapId(tester, 'M-PROFILE-05.favorite-27205.remove');
        await tapId(tester, 'M-PROFILE-05.save');

        await tapId(tester, 'M-PROFILE-02.edit-cancel');
        expect(
          findText('You changed your favorites and bio. Leave without saving?'),
          findsOneWidget,
        );
        await tapId(tester, 'M-PROFILE-02.edit-discard.cancel');
        expect(byId('M-PROFILE-02.edit-save'), findsOneWidget);

        // The system's Back asks the same.
        await tester.binding.handlePopRoute();
        await tester.pumpAndSettle();
        await tapId(tester, 'M-PROFILE-02.edit-discard.confirm');
        expect(byId('M-PROFILE-02'), findsOneWidget);
        expect(byId('M-PROFILE-02.edit-save'), findsNothing);
        expect(findText('Slow cinema and loud musicals.'), findsOneWidget);
        expect(sent(app, 'PUT', '/api/profiles/me/about'), isEmpty);
        expect(sent(app, 'PUT', '/api/profiles/me/favorites'), isEmpty);
      });

      testWidgets('Save sends the changes, then says so', (tester) async {
        final app = await editing(tester);
        await changeBio(tester, 'New bio');
        expect(sent(app, 'PUT', '/api/profiles/me/about'), isEmpty);
        await tapId(tester, 'M-PROFILE-02.edit-save');
        expect(
          TestApp.body(
            sent(app, 'PUT', '/api/profiles/me/about').single,
          )['bio'],
          'New bio',
        );
        expect(sent(app, 'PUT', '/api/profiles/me/favorites'), isEmpty);
        expect(find.text('Your lobby is saved'), findsOneWidget);
        expect(byId('M-PROFILE-02.edit-save'), findsNothing);
      });

      testWidgets('a refused bio opens again with its reason', (tester) async {
        await editing(
          tester,
          about: (_) =>
              apiError(422, 'validation', 'This text links to a blocked site.'),
        );
        await changeBio(tester, 'see evil.example');
        await tapId(tester, 'M-PROFILE-02.edit-save');
        expect(find.text('Your lobby is saved'), findsNothing);
        expect(fieldText(tester, 'M-PROFILE-04.bio'), 'see evil.example');
        expect(
          find.textContaining("This bio can't be saved yet"),
          findsOneWidget,
        );
      });
    });

    testWidgets('my cinema can be shared (MOB-022)', (tester) async {
      phone(tester);
      await signedIn(tester, safetyApi(cinemaRoutes()), at: '/profile');
      expect(byId('M-PROFILE-02.share'), findsOneWidget);
      expect(onScreen(tester, byId('M-PROFILE-02.share')), isTrue);
    });

    testWidgets('the Watched shelf loads its further pages (MCA-042)', (
      tester,
    ) async {
      phone(tester);
      await signedIn(
        tester,
        safetyApi(
          cinemaRoutes(
            shelves: (r) => json(
              200,
              '${r.queryParameters['page']}' == '2'
                  ? {
                      ...shelvesPage([aftersun]),
                      'page': 2,
                      'total': 3,
                    }
                  : {
                      ...shelvesPage([arrival, interstellar]),
                      'has_more': true,
                      'total': 3,
                    },
            ),
          ),
        ),
        at: '/profile',
      );
      final more = byId('M-PROFILE-02.watched-more');
      await tester.dragUntilVisible(
        more,
        find.byType(CustomScrollView).first,
        const Offset(0, -200),
      );
      await tester.ensureVisible(more);
      await tester.pumpAndSettle();
      await tester.tap(more);
      await tester.pumpAndSettle();
      expect(more, findsNothing);
    });

    testWidgets('without a bio the owner sees where it goes', (tester) async {
      phone(tester);
      await signedIn(
        tester,
        safetyApi(cinemaRoutes(lobbyJson: lobby(bio: null))),
        at: '/profile',
      );
      expect(byId('M-PROFILE-02.bio'), findsOneWidget);
      expect(find.text('Add a line about your taste'), findsOneWidget);
    });

    testWidgets('Settings opens from the app bar', (tester) async {
      await signedIn(tester, safetyApi(cinemaRoutes()), at: '/profile');
      await tapId(tester, 'M-PROFILE-02.settings');
      expect(byId('M-SETTINGS-01'), findsOneWidget);
    });

    testWidgets('my own /u/<me> is my cinema, not a visitor page', (
      tester,
    ) async {
      await signedIn(tester, safetyApi(cinemaRoutes()), at: '/u/ece');
      expect(byId('M-PROFILE-02'), findsOneWidget);
      expect(byId('M-PROFILE-02.edit-favorites'), findsOneWidget);
      expect(byId('C-RELATION-BUTTON.send'), findsNothing);
    });

    testWidgets(
      'the counts line names films, reviews and lists; a null count is left '
      'out (BG-PROF-01, M-PROFILE-02)',
      (tester) async {
        phone(tester);
        await signedIn(
          tester,
          safetyApi(
            cinemaRoutes(
              lobbyJson: {
                ...lobby(),
                'film_count': 412,
                'review_count': 38,
                'list_count': null,
              },
            ),
          ),
          at: '/profile',
        );
        expect(byId('M-PROFILE-02.counts'), findsOneWidget);
        expect(findText('412 films · 38 reviews'), findsOneWidget);
      },
    );

    testWidgets('no counts (the contract placeholder): no counts line', (
      tester,
    ) async {
      await signedIn(tester, safetyApi(cinemaRoutes()), at: '/profile');
      expect(byId('M-PROFILE-02.counts'), findsNothing);
    });

    testWidgets(
      'the Diary and Watchlist rows give the totals: "212 entries in 2026", '
      '"27 films" (BG-PROF-03, M-PROFILE-02.cinema-profile-additions)',
      (tester) async {
        phone(tester);
        await signedIn(
          tester,
          safetyApi({
            ...cinemaRoutes(
              watchlist: (_) => json(200, {
                ...watchlistPage([arrival, aftersun]),
                'has_more': true,
                'total': 27,
              }),
            ),
            'GET /api/profiles/ece/diary': (request) {
              expect(request.queryParameters['year'], 2026);
              return json(200, {
                ...diaryPage([entry('e1', arrival)]),
                'total': 212,
              });
            },
          }),
          at: '/profile',
        );
        expect(findText('212 entries in 2026'), findsOneWidget);
        expect(findText('27 films'), findsOneWidget);
      },
    );

    testWidgets(
      'the whole watchlist read: the Watchlist row counts the unreleased '
      'films too ("2 films · 1 unreleased")',
      (tester) async {
        phone(tester);
        await signedIn(
          tester,
          safetyApi(
            cinemaRoutes(
              watchlist: (_) => json(
                200,
                watchlistPage([
                  {...arrival, 'release_date': '2026-12-25'},
                  {...aftersun, 'release_date': '2022-10-21'},
                ]),
              ),
            ),
          ),
          at: '/profile',
        );
        expect(findText('2 films · 1 unreleased'), findsOneWidget);
      },
    );

    testWidgets(
      'a total of 0 next to films is not known yet: the rows give no number',
      (tester) async {
        phone(tester);
        await signedIn(
          tester,
          safetyApi({
            ...cinemaRoutes(
              watchlist: (_) => json(200, {
                ...watchlistPage([arrival, aftersun]),
                'has_more': true,
                'total': 0,
              }),
            ),
            'GET /api/profiles/ece/diary': (_) => json(200, {
              ...diaryPage([entry('e1', arrival)]),
              'total': 0,
            }),
          }),
          at: '/profile',
        );
        expect(find.textContaining('entries in'), findsNothing);
        expect(findText('0 films'), findsNothing);
        expect(byId('M-PROFILE-02.watchlist'), findsOneWidget);
      },
    );

    testWidgets(
      'unreleased watchlist films say "Coming soon · {date}", with "Worldwide '
      'date" when it is not the Turkish one (BG-PROF-04, UI-161)',
      (tester) async {
        phone(tester);
        await signedIn(
          tester,
          safetyApi(
            cinemaRoutes(
              watchlist: (_) => json(
                200,
                watchlistPage([
                  {
                    ...arrival,
                    'release_date': '2026-12-25',
                    'turkish_date': true,
                  },
                  {...pastLives, 'release_date': '2027-01-09'},
                  {
                    ...aftersun,
                    'release_date': '2026-12-16',
                    'turkish_date': true,
                  },
                ]),
              ),
            ),
          ),
          at: '/profile',
        );
        expect(byId('M-PROFILE-02.watchlist-329865.soon'), findsOneWidget);
        expect(findText('Coming soon · 25 Dec'), findsOneWidget);
        expect(
          findText('Coming soon · 9 Jan · Worldwide date'),
          findsOneWidget,
        );
        // Released today in Istanbul: not coming any more.
        expect(byId('M-PROFILE-02.watchlist-965150.soon'), findsNothing);
      },
    );

    testWidgets('a 40+ character word in the name and bio does not overflow', (
      tester,
    ) async {
      phone(tester, size: const Size(360, 740));
      await signedIn(
        tester,
        safetyApi(
          cinemaRoutes(
            lobbyJson: lobby(
              name: longWord,
              bio: longWord,
              favorites: [film(1, longWord)],
            ),
            lists: (_) => json(200, listsPage([listSummary('l1', longWord)])),
          ),
        ),
        at: '/profile',
      );
      expect(tester.takeException(), isNull);
      expect(byId('M-PROFILE-02.name'), findsOneWidget);
    });
  });

  group('year in film (web hand-off)', () {
    testWidgets('asks for a code and opens /stats with it in the fragment', (
      tester,
    ) async {
      final opened = <Uri>[];
      openLink = (uri) async {
        opened.add(uri);
        return true;
      };
      final app = await signedIn(
        tester,
        safetyApi({
          ...cinemaRoutes(),
          'POST /api/auth/web-handoff': (_) =>
              json(200, {'code': 'one-time', 'expires_in': 60}),
        }),
        at: '/profile',
      );
      await tapId(tester, 'M-PROFILE-02.year-in-film');

      expect(sent(app, 'POST', '/api/auth/web-handoff'), hasLength(1));
      expect(opened.single.path, endsWith('/stats'));
      expect(opened.single.fragment, 'code=one-time');
      expect(opened.single.query, isEmpty);
    });

    testWidgets('an older session (404) is asked to log in again', (
      tester,
    ) async {
      openLink = (_) async => true;
      await signedIn(tester, safetyApi(cinemaRoutes()), at: '/profile');
      await tapId(tester, 'M-PROFILE-02.year-in-film');
      expect(
        find.text('Log in again to open statistics on the web.'),
        findsOneWidget,
      );
    });

    test('the code goes in the fragment of the web address', () {
      final uri = statsOnWebUri('https://solaris.test/app', 'abc');
      expect(uri.toString(), 'https://solaris.test/app/stats#code=abc');
    });
  });

  group('M-PROFILE-01 a visited cinema', () {
    /// [relation] is what `GET /api/matches/relation/{id}` answers (`none`, `request_sent`,
    /// `request_received`, `matched`).
    Map<String, Answer> deniz({
      Answer? twinAnswer,
      String relation = 'none',
      Map<String, Answer> more = const {},
    }) => {
      ...cinemaRoutes(
        username: 'deniz',
        lobbyJson: lobby(username: 'deniz', id: denizId, name: 'Deniz Kaya'),
      ),
      'GET /api/matches/twins/$denizId': twinAnswer ?? (_) => json(200, twin()),
      'GET /api/matches/relation/$denizId': (_) =>
          json(200, {'relation': relation}),
      ...more,
    };

    testWidgets('shows the lobby, the match and the relation button', (
      tester,
    ) async {
      phone(tester);
      await signedIn(tester, safetyApi(deniz()), at: '/u/deniz');

      expect(byId('M-PROFILE-01'), findsOneWidget);
      expect(findText("Deniz's cinema"), findsOneWidget);
      expect(byId('M-PROFILE-01.name'), findsOneWidget);
      expect(byId('M-PROFILE-01.favorite-1'), findsOneWidget);
      expect(byId('M-PROFILE-01.match'), findsOneWidget);
      expect(byId('C-RELATION-BUTTON.send'), findsOneWidget);
      expect(byId('M-PROFILE-01.more'), findsOneWidget);
      // No owner controls.
      expect(byId('M-PROFILE-01.edit-favorites'), findsNothing);
      expect(byId('M-PROFILE-01.change-photo'), findsNothing);
      expect(byId('M-PROFILE-01.year-in-film'), findsNothing);
      expect(byId('M-PROFILE-01.new-list'), findsNothing);
    });

    testWidgets(
      'the relation comes from its own route, also for a match past the lists',
      (tester) async {
        // Not a twin (no badge), and `GET /api/matches` stops at 200: only the relation route
        // knows they are matched.
        final app = await signedIn(
          tester,
          safetyApi(
            deniz(
              twinAnswer: (_) => apiError(404, 'not_found'),
              relation: 'matched',
            ),
          ),
          at: '/u/deniz',
        );
        expect(byId('C-RELATION-BUTTON.message'), findsOneWidget);
        expect(byId('C-RELATION-BUTTON.send'), findsNothing);
        // The match list is not read (Home, under the cinema, reads the requests itself).
        expect(sent(app, 'GET', '/api/matches'), isEmpty);
      },
    );

    testWidgets('no match percent (404): no badge', (tester) async {
      await signedIn(
        tester,
        safetyApi(deniz(twinAnswer: (_) => apiError(404, 'not_found'))),
        at: '/u/deniz',
      );
      expect(byId('M-PROFILE-01.match'), findsNothing);
      expect(byId('C-RELATION-BUTTON.send'), findsOneWidget);
    });

    testWidgets('Send sends a match request for the cinema owner', (
      tester,
    ) async {
      final app = await signedIn(
        tester,
        safetyApi(
          deniz(
            more: {
              'POST /api/matches/requests': (_) =>
                  json(200, {'outcome': 'requested'}),
            },
          ),
        ),
        at: '/u/deniz',
      );
      await tapId(tester, 'C-RELATION-BUTTON.send');

      final request = sent(app, 'POST', '/api/matches/requests').single;
      expect(TestApp.body(request), {'user_id': denizId});
      expect(byId('C-RELATION-BUTTON.withdraw'), findsOneWidget);
    });

    testWidgets('a request they sent: accept', (tester) async {
      final app = await signedIn(
        tester,
        safetyApi(
          deniz(
            relation: 'request_received',
            more: {
              'POST /api/matches/requests/$denizId/approve': (_) => noContent(),
            },
          ),
        ),
        at: '/u/deniz',
      );
      await tapId(tester, 'C-RELATION-BUTTON.accept');
      expect(
        sent(app, 'POST', '/api/matches/requests/$denizId/approve'),
        hasLength(1),
      );
      expect(byId('C-RELATION-BUTTON.message'), findsOneWidget);
    });

    testWidgets('matched: Message opens the conversation room', (tester) async {
      final app = await signedIn(
        tester,
        safetyApi(
          deniz(
            relation: 'matched',
            more: {
              'POST /api/conversations': (_) => json(200, {
                'room': 'room-1',
                'kind': 'direct',
                'role': 'member',
                'created': false,
              }),
            },
          ),
        ),
        at: '/u/deniz',
      );
      await tapId(tester, 'C-RELATION-BUTTON.message');

      expect(TestApp.body(sent(app, 'POST', '/api/conversations').single), {
        'user_id': denizId,
      });
      expect(byId('M-CHAT-10'), findsOneWidget);
    });

    testWidgets(
      'matched: Message opens a new conversation too (created, UI-028, BG-CHAT-02)',
      (tester) async {
        await signedIn(
          tester,
          safetyApi(
            deniz(
              relation: 'matched',
              more: {
                'POST /api/conversations': (_) => json(200, {
                  'room': 'room-1',
                  'kind': 'direct',
                  'role': 'member',
                  'created': true,
                }),
              },
            ),
          ),
          at: '/u/deniz',
        );
        await tapId(tester, 'C-RELATION-BUTTON.message');

        expect(byId('C-RELATION-BUTTON.error'), findsNothing);
        expect(byId('M-CHAT-10'), findsOneWidget);
      },
    );

    testWidgets('a tap on the blue tick explains it (M-VERIFIED-05)', (
      tester,
    ) async {
      phone(tester);
      await signedIn(
        tester,
        safetyApi({
          ...deniz(),
          ...cinemaRoutes(
            username: 'deniz',
            lobbyJson: lobby(
              username: 'deniz',
              id: denizId,
              name: 'Deniz Kaya',
              verified: true,
            ),
          ),
        }),
        at: '/u/deniz',
      );
      await tapId(tester, 'M-PROFILE-01.verified');

      expect(byId('M-VERIFIED-05'), findsOneWidget);
    });

    testWidgets(
      'a verified cinema names its account type under the name, and the tick '
      'explains it by the type (BG-PROF-02, M-PROFILE-01.verified-cinema-profile)',
      (tester) async {
        phone(tester);
        await signedIn(
          tester,
          safetyApi({
            ...deniz(),
            'GET /api/profiles/deniz': (_) => json(200, {
              ...lobby(
                username: 'deniz',
                id: denizId,
                name: 'Moda Film Club',
                verified: true,
              ),
              'account_type': 'film_club',
            }),
          }),
          at: '/u/deniz',
        );
        expect(byId('M-PROFILE-01.account-type'), findsOneWidget);
        expect(findText('Film club'), findsOneWidget);
        expect(bySemantics('Verified film club'), findsOneWidget);

        await tapId(tester, 'M-PROFILE-01.verified');
        expect(byId('M-VERIFIED-05'), findsOneWidget);
        expect(findText('Verified film club'), findsOneWidget);
      },
    );

    testWidgets(
      'a tick without an account type (the contract placeholder) is a '
      '"Verified account"',
      (tester) async {
        phone(tester);
        await signedIn(
          tester,
          safetyApi({
            ...deniz(),
            'GET /api/profiles/deniz': (_) => json(
              200,
              lobby(username: 'deniz', id: denizId, verified: true),
            ),
          }),
          at: '/u/deniz',
        );
        expect(byId('M-PROFILE-01.account-type'), findsNothing);
        await tapId(tester, 'M-PROFILE-01.verified');
        expect(findText('Verified account'), findsOneWidget);
      },
    );

    testWidgets(
      'sections the lobby says are hidden are neither asked nor shown '
      '(BG-PROF-01, UI-070)',
      (tester) async {
        final app = await signedIn(
          tester,
          safetyApi({
            ...deniz(),
            'GET /api/profiles/deniz': (_) => json(
              200,
              lobby(
                username: 'deniz',
                id: denizId,
                sections: {
                  'diary': false,
                  'reviews': true,
                  'lists': false,
                  'watchlist': true,
                  'stats': false,
                },
              ),
            ),
          }),
          at: '/u/deniz',
        );
        expect(sent(app, 'GET', '/api/profiles/deniz/shelves'), isEmpty);
        expect(sent(app, 'GET', '/api/profiles/deniz/lists'), isEmpty);
        expect(sent(app, 'GET', '/api/profiles/deniz/diary'), isEmpty);
        for (final id in [
          'M-PROFILE-01.tab-watched',
          'M-PROFILE-01.tab-diary',
          'M-PROFILE-01.tab-lists',
          'M-PROFILE-01.diary',
          'M-PROFILE-01.watched-shelf',
          'M-PROFILE-01.lists-section',
        ]) {
          expect(byId(id), findsNothing, reason: id);
        }
        expect(byId('M-PROFILE-01.watchlist'), findsOneWidget);
      },
    );

    testWidgets(
      'a lobby with every section false (the contract placeholder) still '
      'asks each section',
      (tester) async {
        final app = await signedIn(
          tester,
          safetyApi({
            ...deniz(),
            'GET /api/profiles/deniz': (_) => json(
              200,
              lobby(
                username: 'deniz',
                id: denizId,
                sections: {
                  'diary': false,
                  'reviews': false,
                  'lists': false,
                  'watchlist': false,
                  'stats': false,
                },
              ),
            ),
          }),
          at: '/u/deniz',
        );
        expect(sent(app, 'GET', '/api/profiles/deniz/shelves'), isNotEmpty);
        expect(byId('M-PROFILE-01.watched-shelf'), findsOneWidget);
        expect(byId('M-PROFILE-01.diary'), findsOneWidget);
      },
    );

    testWidgets('the ⋯ menu shares, reports and blocks', (tester) async {
      await signedIn(tester, safetyApi(deniz()), at: '/u/deniz');
      await tapId(tester, 'M-PROFILE-01.more');
      expect(byId('M-PROFILE-01.more.share'), findsOneWidget);
      expect(byId('M-PROFILE-01.more.report'), findsOneWidget);
      expect(byId('M-PROFILE-01.more.block'), findsOneWidget);
    });

    testWidgets('private sections (404) are simply missing', (tester) async {
      await signedIn(
        tester,
        safetyApi({
          ...deniz(),
          'GET /api/profiles/deniz/watchlist': (_) =>
              apiError(404, 'not_found'),
          'GET /api/profiles/deniz/shelves': (_) => apiError(404, 'not_found'),
          'GET /api/profiles/deniz/lists': (_) => apiError(404, 'not_found'),
        }),
        at: '/u/deniz',
      );
      expect(byId('M-PROFILE-01.name'), findsOneWidget);
      for (final id in [
        'M-PROFILE-01.tab-watched',
        'M-PROFILE-01.tab-diary',
        'M-PROFILE-01.tab-watchlist',
        'M-PROFILE-01.tab-lists',
        'M-PROFILE-01.diary',
        'M-PROFILE-01.watchlist',
        'M-PROFILE-01.watched-shelf',
        'M-PROFILE-01.lists-section',
      ]) {
        expect(byId(id), findsNothing, reason: id);
      }
      expect(find.textContaining('private'), findsNothing);
    });

    testWidgets('a hidden cinema (404) shows "not found" and nothing of it', (
      tester,
    ) async {
      await signedIn(
        tester,
        safetyApi({
          'GET /api/profiles/deniz': (_) => apiError(404, 'not_found'),
        }),
        at: '/u/deniz',
      );
      expect(byId('M-PROFILE-01'), findsOneWidget);
      expect(byId('M-SYSTEM-01'), findsOneWidget);
      expect(byId('M-PROFILE-01.name'), findsNothing);
      expect(byId('M-PROFILE-01.more'), findsNothing);
      expect(find.textContaining('deniz'), findsNothing);
    });

    testWidgets('signed out, a cinema link goes to Welcome', (tester) async {
      final app = await TestApp.pump(tester, handler: safetyApi(deniz()));
      await app.go(tester, '/u/deniz');
      expect(byId('M-AUTH-01'), findsOneWidget);
      expect(byId('M-PROFILE-01'), findsNothing);
    });
  });

  group('M-PROFILE-03 photo', () {
    testWidgets('the sheet offers gallery, camera and (with a photo) remove', (
      tester,
    ) async {
      await signedIn(tester, safetyApi(cinemaRoutes()), at: '/profile');
      await tapId(tester, 'M-PROFILE-02.change-photo');

      expect(byId('M-PROFILE-03'), findsOneWidget);
      expect(byId('M-PROFILE-03.library'), findsOneWidget);
      expect(byId('M-PROFILE-03.camera'), findsOneWidget);
      expect(find.text('JPEG, PNG or WebP, up to 5 MB.'), findsOneWidget);
      final remove = tester.getSemantics(byId('M-PROFILE-03.remove'));
      expect(remove.flagsCollection.isEnabled, Tristate.isFalse);
    });

    testWidgets('gallery, crop, upload: the cropped photo goes up', (
      tester,
    ) async {
      pickPhoto = (_) async => pngBytes;
      final cropped = Uint8List.fromList([...pngBytes, 1]);
      cropPhoto = (_, _) async => cropped;
      final app = await signedIn(
        tester,
        safetyApi({
          ...cinemaRoutes(),
          'PUT /api/profiles/me/photo': (_) =>
              json(200, {'photo_version': 'v2'}),
        }),
        at: '/profile',
      );
      await tapId(tester, 'M-PROFILE-02.change-photo');
      await tapId(tester, 'M-PROFILE-03.library');

      final upload = sent(app, 'PUT', '/api/profiles/me/photo').single;
      expect(upload.data, cropped);
    });

    testWidgets('an unsupported file is refused before the upload', (
      tester,
    ) async {
      pickPhoto = (_) async => Uint8List.fromList('GIF89a....'.codeUnits);
      final app = await signedIn(
        tester,
        safetyApi(cinemaRoutes()),
        at: '/profile',
      );
      await tapId(tester, 'M-PROFILE-02.change-photo');
      await tapId(tester, 'M-PROFILE-03.library');

      expect(findText("We can't use this file"), findsOneWidget);
      expect(sent(app, 'PUT', '/api/profiles/me/photo'), isEmpty);
    });

    testWidgets('a file over 5 MB is refused', (tester) async {
      pickPhoto = (_) async =>
          Uint8List.fromList([...pngBytes, ...List.filled(photoMaxBytes, 0)]);
      await signedIn(tester, safetyApi(cinemaRoutes()), at: '/profile');
      await tapId(tester, 'M-PROFILE-02.change-photo');
      await tapId(tester, 'M-PROFILE-03.library');
      expect(findText('That photo is too big'), findsOneWidget);
    });

    testWidgets('the camera is explained first', (tester) async {
      var picks = 0;
      pickPhoto = (_) async {
        picks++;
        return null;
      };
      await signedIn(tester, safetyApi(cinemaRoutes()), at: '/profile');
      await tapId(tester, 'M-PROFILE-02.change-photo');
      await tapId(tester, 'M-PROFILE-03.camera');
      expect(findText('Use your camera?'), findsOneWidget);
      expect(picks, 0);
      await tapId(tester, 'M-PROFILE-03.camera-permission.continue');
      expect(picks, 1);
    });

    testWidgets('a failed upload keeps the cropped photo for Try again', (
      tester,
    ) async {
      pickPhoto = (_) async => pngBytes;
      cropPhoto = (_, _) async => pngBytes;
      var calls = 0;
      final app = await signedIn(
        tester,
        safetyApi({
          ...cinemaRoutes(),
          'PUT /api/profiles/me/photo': (request) {
            calls++;
            return calls == 1
                ? offline(request)
                : json(200, {'photo_version': 'v2'});
          },
        }),
        at: '/profile',
      );
      await tapId(tester, 'M-PROFILE-02.change-photo');
      await tapId(tester, 'M-PROFILE-03.library');

      expect(findText("Upload didn't finish"), findsOneWidget);
      expect(
        find.text(
          'Your cropped photo is kept. Check your connection and try again.',
        ),
        findsOneWidget,
      );
      await tapId(tester, 'M-PROFILE-03.upload-failed.retry');
      final uploads = sent(app, 'PUT', '/api/profiles/me/photo');
      expect(uploads, hasLength(2));
      expect(uploads.last.data, pngBytes);
    });

    testWidgets(
      'a photo the server cannot read is refused with its words, not kept for '
      'Try again (BG-PROF-07, UI-172)',
      (tester) async {
        pickPhoto = (_) async => pngBytes;
        cropPhoto = (_, _) async => pngBytes;
        final app = await signedIn(
          tester,
          safetyApi({
            ...cinemaRoutes(),
            'PUT /api/profiles/me/photo': (_) => apiError(
              422,
              'validation',
              "Couldn't read this image. Use a JPEG, PNG or WebP image.",
            ),
          }),
          at: '/profile',
        );
        await tapId(tester, 'M-PROFILE-02.change-photo');
        await tapId(tester, 'M-PROFILE-03.library');

        expect(byId('M-PROFILE-03.refused'), findsOneWidget);
        expect(findText("We can't use this file"), findsOneWidget);
        expect(
          find.text("Couldn't read this image. Use a JPEG, PNG or WebP image."),
          findsOneWidget,
        );
        expect(findText("Upload didn't finish"), findsNothing);
        expect(sent(app, 'PUT', '/api/profiles/me/photo'), hasLength(1));
      },
    );

    testWidgets('an animated image is refused with the server text', (
      tester,
    ) async {
      pickPhoto = (_) async => pngBytes;
      cropPhoto = (_, _) async => pngBytes;
      var picks = 0;
      final original = pickPhoto;
      pickPhoto = (source) {
        picks++;
        return original(source);
      };
      await signedIn(
        tester,
        safetyApi({
          ...cinemaRoutes(),
          'PUT /api/profiles/me/photo': (_) => apiError(
            422,
            'validation',
            "Animated images aren't supported. Use a still JPEG, PNG or WebP "
                'image.',
          ),
        }),
        at: '/profile',
      );
      await tapId(tester, 'M-PROFILE-02.change-photo');
      await tapId(tester, 'M-PROFILE-03.library');
      expect(
        find.text(
          "Animated images aren't supported. Use a still JPEG, PNG or WebP "
          'image.',
        ),
        findsOneWidget,
      );
      // Choose another opens the gallery again.
      await tapId(tester, 'M-PROFILE-03.refused.choose-another');
      expect(picks, 2);
    });

    testWidgets('remove: the photo goes, with Undo', (tester) async {
      final app = await signedIn(
        tester,
        safetyApi({
          ...cinemaRoutes(lobbyJson: lobby(photo: 'v1')),
          'GET /api/profiles/ece/photo': (_) =>
              ResponseBody.fromBytes(pngBytes, 200),
          'DELETE /api/profiles/me/photo': (_) => noContent(),
        }),
        at: '/profile',
      );
      await tapId(tester, 'M-PROFILE-02.change-photo');
      await tapId(tester, 'M-PROFILE-03.remove');
      expect(sent(app, 'DELETE', '/api/profiles/me/photo'), hasLength(1));
      expect(find.text('Photo removed'), findsOneWidget);
      expect(find.text('Undo'), findsOneWidget);
    });
  });

  group('M-PROFILE-04 name and bio', () {
    Future<TestApp> editor(WidgetTester tester, {Answer? save}) => signedIn(
      tester,
      safetyApi({
        ...cinemaRoutes(),
        'PUT /api/profiles/me/about':
            save ?? (_) => json(200, {'display_name': 'Ece Y', 'bio': null}),
      }),
      at: '/profile/edit',
    );

    testWidgets('prefills the saved name and bio', (tester) async {
      await editor(tester);
      expect(byId('M-PROFILE-04'), findsOneWidget);
      expect(fieldText(tester, 'M-PROFILE-04.name'), 'Ece Yılmaz');
      expect(
        fieldText(tester, 'M-PROFILE-04.bio'),
        'Slow cinema and loud musicals.',
      );
      expect(find.text('Change username in Account settings'), findsOneWidget);
    });

    testWidgets('saves the name and bio', (tester) async {
      final app = await editor(tester);
      await tester.enterText(
        find.descendant(
          of: byId('M-PROFILE-04.name'),
          matching: find.byType(EditableText),
        ),
        'Ece Y',
      );
      await tapId(tester, 'M-PROFILE-04.save');
      final body = TestApp.body(
        sent(app, 'PUT', '/api/profiles/me/about').single,
      );
      expect(body['display_name'], 'Ece Y');
      expect(body['bio'], 'Slow cinema and loud musicals.');
    });

    testWidgets(
      'an empty name is saved as no name: the cinema shows the username '
      '(BG-PROF-06, UI-173)',
      (tester) async {
        final app = await editor(tester);
        await tester.enterText(
          find.descendant(
            of: byId('M-PROFILE-04.name'),
            matching: find.byType(EditableText),
          ),
          '  ',
        );
        await tapId(tester, 'M-PROFILE-04.save');
        expect(find.text('Write a display name.'), findsNothing);
        final body = TestApp.body(
          sent(app, 'PUT', '/api/profiles/me/about').single,
        );
        expect(body['display_name'], isNull);
        expect(body['bio'], 'Slow cinema and loud musicals.');
      },
    );

    testWidgets('without a name the editor says the username shows', (
      tester,
    ) async {
      await signedIn(
        tester,
        safetyApi(cinemaRoutes(lobbyJson: lobby(name: null))),
        at: '/profile/edit',
      );
      expect(fieldText(tester, 'M-PROFILE-04.name'), '');
      expect(
        find.text('No name yet: your cinema shows your username.'),
        findsOneWidget,
      );
    });

    testWidgets('a refusal keeps the text and says why', (tester) async {
      await editor(
        tester,
        save: (_) =>
            apiError(422, 'validation', 'This text links to a blocked site.'),
      );
      await tester.enterText(
        find.descendant(
          of: byId('M-PROFILE-04.bio'),
          matching: find.byType(EditableText),
        ),
        'see evil.example',
      );
      await tapId(tester, 'M-PROFILE-04.save');
      expect(
        find.textContaining(
          "This bio can't be saved yet: it links to a blocked site.",
        ),
        findsOneWidget,
      );
      expect(fieldText(tester, 'M-PROFILE-04.bio'), 'see evil.example');
      expect(byId('M-PROFILE-04'), findsOneWidget);
    });

    testWidgets(
      'a refused change of name and bio marks the refused one (MCA-020)',
      (tester) async {
        await editor(
          tester,
          save: (r) => TestApp.body(r)['display_name'] == 'evil.example'
              ? apiError(
                  422,
                  'validation',
                  'This text links to a blocked site.',
                )
              : json(200, {'display_name': 'Ece Y', 'bio': null}),
        );
        for (final (field, text) in [
          ('name', 'evil.example'),
          ('bio', 'A new bio'),
        ]) {
          await tester.enterText(
            find.descendant(
              of: byId('M-PROFILE-04.$field'),
              matching: find.byType(EditableText),
            ),
            text,
          );
        }
        await tapId(tester, 'M-PROFILE-04.save');
        expect(
          find.textContaining("This name can't be saved yet"),
          findsOneWidget,
        );
        expect(find.textContaining("This bio can't"), findsNothing);
      },
    );

    testWidgets('closing with changes asks first; Keep editing stays', (
      tester,
    ) async {
      await editor(tester);
      await tester.enterText(
        find.descendant(
          of: byId('M-PROFILE-04.bio'),
          matching: find.byType(EditableText),
        ),
        'Changed',
      );
      await tapId(tester, 'M-PROFILE-04.close');
      expect(byId('M-PROFILE-04.discard-dialog'), findsOneWidget);
      expect(findText('Leave without saving?'), findsOneWidget);
      await tapId(tester, 'M-PROFILE-04.discard-dialog.cancel');
      expect(fieldText(tester, 'M-PROFILE-04.bio'), 'Changed');
    });
  });

  group('M-PROFILE-05 four favorites', () {
    Map<String, Answer> routes({List<Map<String, Object?>>? favorites}) => {
      ...cinemaRoutes(lobbyJson: lobby(favorites: favorites)),
      'GET /api/films': (_) => json(200, {
        'films': [
          catalogFilm(76600, 'Avatar'),
          catalogFilm(965150, 'Aftersun'),
        ],
        'total': 2,
        'has_more': false,
        'page': 1,
      }),
      'PUT /api/profiles/me/favorites': (_) => noContent(),
    };

    Future<void> search(WidgetTester tester, String query) async {
      await tester.enterText(
        find.descendant(
          of: byId('M-PROFILE-05.add-sheet.query'),
          matching: find.byType(EditableText),
        ),
        query,
      );
      await tapId(tester, 'M-PROFILE-05.add-sheet.search');
    }

    testWidgets(
      'an empty frame opens the search; a result fills it; Save sends '
      'the order',
      (tester) async {
        final app = await signedIn(
          tester,
          safetyApi(routes(favorites: [arrival])),
          at: '/profile/favorites',
        );
        expect(byId('M-PROFILE-05.favorite-329865'), findsOneWidget);
        await tapId(tester, 'M-PROFILE-05.add');
        expect(findText('Pick favorite 2'), findsOneWidget);
        await search(tester, 'aft');
        await tapId(tester, 'M-PROFILE-05.add-sheet.result-965150');

        expect(byId('M-PROFILE-05.favorite-965150'), findsOneWidget);
        await tapId(tester, 'M-PROFILE-05.favorite-965150.more');
        await tapId(tester, 'M-PROFILE-05.favorite-965150.up');
        await tapId(tester, 'M-PROFILE-05.save');
        expect(
          TestApp.body(sent(app, 'PUT', '/api/profiles/me/favorites').single),
          {
            'films': [965150, 329865],
          },
        );
      },
    );

    testWidgets('four full: picking a fifth asks which frame to swap', (
      tester,
    ) async {
      await signedIn(tester, safetyApi(routes()), at: '/profile/favorites');
      expect(byId('M-PROFILE-05.add'), findsNothing);
      await tapId(tester, 'M-PROFILE-05.favorite-27205.more');
      await tapId(tester, 'M-PROFILE-05.favorite-27205.remove');
      await tapId(tester, 'M-PROFILE-05.add');
      await search(tester, 'aft');
      await tapId(tester, 'M-PROFILE-05.add-sheet.result-965150');
      expect(byId('M-PROFILE-05.favorite-965150'), findsOneWidget);
    });

    testWidgets('a long press drags a favorite to another place (MCA-047)', (
      tester,
    ) async {
      final app = await signedIn(
        tester,
        safetyApi(routes(favorites: [arrival, aftersun])),
        at: '/profile/favorites',
      );
      final gesture = await tester.startGesture(
        tester.getCenter(byId('M-PROFILE-05.favorite-965150')),
      );
      await tester.pump(const Duration(milliseconds: 600));
      await gesture.moveTo(
        tester.getCenter(byId('M-PROFILE-05.favorite-329865')),
      );
      await tester.pump();
      await gesture.up();
      await tester.pumpAndSettle();
      await tapId(tester, 'M-PROFILE-05.save');
      expect(
        TestApp.body(sent(app, 'PUT', '/api/profiles/me/favorites').single),
        {
          'films': [965150, 329865],
        },
      );
    });

    testWidgets('the diary suggestions swap into a full set', (tester) async {
      await signedIn(
        tester,
        safetyApi({
          ...routes(),
          'GET /api/profiles/ece/shelves': (_) =>
              json(200, shelvesPage([aftersun])),
        }),
        at: '/profile/favorites',
      );
      await tapId(tester, 'M-PROFILE-05.suggestion-965150');
      expect(
        find.text('Your four are full. Pick a frame to swap for Aftersun.'),
        findsOneWidget,
      );
      await tapId(tester, 'M-PROFILE-05.swap.slot-2');
      expect(byId('M-PROFILE-05.favorite-965150'), findsOneWidget);
      expect(byId('M-PROFILE-05.favorite-157336'), findsNothing);
    });
  });
}
