import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/features/profile/profile_parts.dart';
import 'package:solaris/theme/solaris_theme.dart';

import 'harness.dart';

const lobbyOfAda = 'GET /api/profiles/ada';
const shelvesOfAda = 'GET /api/profiles/ada/shelves';
const diaryOfAda = 'GET /api/profiles/ada/diary';
const watchlistOfAda = 'GET /api/profiles/ada/watchlist';
const listsOfAda = 'GET /api/profiles/ada/lists';
const myAccount = 'GET /api/auth/me';

/// Opens ada's cinema as deniz.
Future<FakeApi> visit(
  WidgetTester tester,
  Map<String, List<ResponseBody Function()>> routes,
) async {
  final api = FakeApi({
    myAccount: [ok(me('deniz'))],
    ...routes,
  });
  await pumpAt(tester, '/u/ada', api);
  return api;
}

Future<void> openTab(WidgetTester tester, String screen, String tab) async {
  await tapIn(tester, '$screen.tab-$tab');
}

void main() {
  testWidgets(
    'a visited cinema shows the name, the favorites and the watched shelf (M-PROFILE-01)',
    (tester) async {
      final api = await visit(tester, {
        lobbyOfAda: [ok(lobby())],
        shelvesOfAda: [
          ok(shelves([shelf(winterSleep, rating: 4.5)])),
        ],
      });

      expect(byId('M-PROFILE-01'), findsOneWidget);
      expect(find.text('@ada'), findsOneWidget);
      expect(find.text('My cinema'), findsNothing);
      expect(byId('M-PROFILE-01.favorite-1'), findsOneWidget);
      expect(byId('M-PROFILE-01.favorite-2'), findsOneWidget);
      expect(find.text('Empty frame'), findsNWidgets(2));
      expect(find.text('Winter Sleep'), findsWidgets);
      expect(find.text('★ 4.5'), findsOneWidget);
      expect(
        api.requests,
        contains('GET /api/profiles/ada/shelves?sort=watched&page=1'),
      );
    },
  );

  testWidgets(
    'a visited cinema has a ⋯ with Share, Report and Block (M-PROFILE-01.denizs-cinema-menu)',
    (tester) async {
      await visit(tester, {
        lobbyOfAda: [ok(lobby())],
        shelvesOfAda: [ok(shelves([]))],
      });

      await tester.tap(byId('M-PROFILE-01.more'));
      await tester.pumpAndSettle();
      expect(find.text('Share cinema'), findsOneWidget);
      expect(find.text('Report @ada'), findsOneWidget);
      expect(find.text('Block @ada'), findsOneWidget);
      final share = tester.getTopLeft(byId('M-PROFILE-01.more.share')).dy;
      final report = tester.getTopLeft(byId('M-PROFILE-01.more.report')).dy;
      final block = tester.getTopLeft(byId('M-PROFILE-01.more.block')).dy;
      expect(share, lessThan(report));
      expect(report, lessThan(block));

      await tester.tap(byId('M-PROFILE-01.more.report'));
      await tester.pumpAndSettle();
      expect(byId('M-SAFETY-02'), findsOneWidget);
    },
  );

  testWidgets('blocking from the cinema blocks by user id and leaves it', (
    tester,
  ) async {
    final api = await visit(tester, {
      lobbyOfAda: [ok(lobby())],
      shelvesOfAda: [ok(shelves([]))],
      'PUT /api/users/me/blocks/u-ada': [noContent()],
    });

    await tester.tap(byId('M-PROFILE-01.more'));
    await tester.pumpAndSettle();
    await tester.tap(byId('M-PROFILE-01.more.block'));
    await tester.pumpAndSettle();
    expect(byId('M-SAFETY-01'), findsOneWidget);
    await tester.tap(byId('M-SAFETY-01.block'));
    await settle(tester);

    expect(api.requests, contains('PUT /api/users/me/blocks/u-ada'));
    expect(byId('M-PROFILE-01'), findsNothing);
    expect(find.text('Home'), findsOneWidget);
  });

  testWidgets('no ⋯ on my own cinema', (tester) async {
    final api = FakeApi({
      myAccount: [ok(me('ada'))],
      lobbyOfAda: [ok(lobby())],
      shelvesOfAda: [ok(shelves([]))],
    });
    await pumpAt(tester, '/u/ada', api);

    expect(byId('M-PROFILE-02'), findsOneWidget);
    expect(byId('M-PROFILE-02.more'), findsNothing);
    expect(byId('M-PROFILE-01.more'), findsNothing);
  });

  testWidgets('no ⋯ while the viewer is unknown', (tester) async {
    final api = FakeApi({
      lobbyOfAda: [ok(lobby())],
      shelvesOfAda: [ok(shelves([]))],
    });
    await pumpAt(tester, '/u/ada', api);

    expect(byId('M-PROFILE-01'), findsOneWidget);
    expect(byId('M-PROFILE-01.more'), findsNothing);
  });

  testWidgets('a verified account shows the blue tick (FR-03.4)', (
    tester,
  ) async {
    await visit(tester, {
      lobbyOfAda: [ok(lobby(verified: true))],
      shelvesOfAda: [ok(shelves([]))],
    });

    final tick = tester.widget<Icon>(
      find.descendant(
        of: byId('M-PROFILE-01.verified'),
        matching: find.byType(Icon),
      ),
    );
    final context = tester.element(byId('M-PROFILE-01'));
    expect(tick.color, context.palette.verifiedTick);
    expect(find.bySemanticsLabel('Verified account'), findsOneWidget);
    // Right after the @username, in its row (Yavuz on #129).
    final usernameRow = find
        .ancestor(of: byId('M-PROFILE-01.username'), matching: find.byType(Row))
        .first;
    expect(
      find.descendant(of: usernameRow, matching: byId('M-PROFILE-01.verified')),
      findsOneWidget,
    );
  });

  testWidgets('an account that is not verified has no tick', (tester) async {
    await visit(tester, {
      lobbyOfAda: [ok(lobby())],
      shelvesOfAda: [ok(shelves([]))],
    });

    expect(byId('M-PROFILE-01'), findsOneWidget);
    expect(byId('M-PROFILE-01.verified'), findsNothing);
  });

  testWidgets('a hidden or unknown cinema is not found (M-SYSTEM-01)', (
    tester,
  ) async {
    await visit(tester, {});

    expect(byId('M-SYSTEM-01'), findsOneWidget);
    expect(find.text('@ada'), findsNothing);
  });

  testWidgets('a lobby that failed to load offers Try again', (tester) async {
    await visit(tester, {
      lobbyOfAda: [refused(500, 'internal', 'Something broke.'), ok(lobby())],
      shelvesOfAda: [ok(shelves([]))],
    });

    expect(
      find.text("Couldn't load this. Check your connection."),
      findsOneWidget,
    );
    await tester.tap(byId('M-PROFILE-01.try-again'));
    await settle(tester);

    expect(find.text('@ada'), findsOneWidget);
    expect(find.text('Nothing on this shelf yet'), findsOneWidget);
  });

  testWidgets('a private section says so and the rest of the lobby stays', (
    tester,
  ) async {
    await visit(tester, {
      lobbyOfAda: [ok(lobby())],
    });

    expect(find.text('@ada'), findsOneWidget);
    expect(find.text('ada keeps this section private.'), findsOneWidget);
    expect(byId('M-PROFILE-01.section-private'), findsOneWidget);
  });

  testWidgets('the shelf is sorted by rating on request', (tester) async {
    final api = await visit(tester, {
      lobbyOfAda: [ok(lobby())],
      shelvesOfAda: [
        ok(shelves([shelf(winterSleep, rating: 4.5)])),
      ],
    });

    await tapIn(tester, 'M-PROFILE-01.sort');
    await tester.tap(find.text('Rating').last);
    await settle(tester);

    expect(
      api.requests,
      contains('GET /api/profiles/ada/shelves?sort=rating&page=1'),
    );
  });

  testWidgets(
    'the diary lists entries with spoilers veiled and loads the next page',
    (tester) async {
      final api = await visit(tester, {
        lobbyOfAda: [ok(lobby())],
        shelvesOfAda: [ok(shelves([]))],
        diaryOfAda: [
          ok(
            diaryPage([
              entry(
                'e-1',
                winterSleep,
                rating: 4.5,
                rewatch: true,
                review: {
                  'id': 'r-1',
                  'text': 'The cave scene.',
                  'spoiler': true,
                },
              ),
            ], more: true),
          ),
          ok(diaryPage([entry('e-2', fallenLeaves)], page: 2)),
        ],
      });

      await openTab(tester, 'M-PROFILE-01', 'diary');

      expect(find.text('2 Nov 2026'), findsOneWidget);
      expect(find.text('Rewatch'), findsOneWidget);
      expect(find.text('Contains spoilers'), findsOneWidget);
      expect(find.text('The cave scene.'), findsNothing);
      expect(byId('M-PROFILE-01.entry-e-1.edit'), findsNothing);

      await tapIn(tester, 'M-PROFILE-01.entry-e-1.show-spoiler');
      expect(find.text('The cave scene.'), findsOneWidget);

      await tapIn(tester, 'M-PROFILE-01.load-more');
      expect(api.requests, contains('GET /api/profiles/ada/diary?page=2'));
      expect(byId('M-PROFILE-01.entry-e-2'), findsOneWidget);
      expect(byId('M-PROFILE-01.load-more'), findsNothing);
    },
  );

  testWidgets('every film of a cinema opens its film page (UI-004)', (
    tester,
  ) async {
    await visit(tester, {
      lobbyOfAda: [
        ok(lobby(favorites: [fallenLeaves])),
      ],
      shelvesOfAda: [
        ok(shelves([shelf(winterSleep)])),
      ],
      diaryOfAda: [
        ok(diaryPage([entry('e-1', winterSleep)])),
      ],
      watchlistOfAda: [
        ok(filmsPage([winterSleep])),
      ],
    });
    Finder posterIn(String id) =>
        find.descendant(of: byId(id), matching: find.byType(ProfilePoster));

    await expectOpensFilm(tester, posterIn('M-PROFILE-01.favorite-1'), 986280);
    await expectOpensFilm(
      tester,
      posterIn('M-PROFILE-01.shelf-265177'),
      265177,
    );
    await openTab(tester, 'M-PROFILE-01', 'diary');
    await expectOpensFilm(tester, posterIn('M-PROFILE-01.entry-e-1'), 265177);
    await openTab(tester, 'M-PROFILE-01', 'watchlist');
    await expectOpensFilm(
      tester,
      posterIn('M-PROFILE-01.watchlist-265177'),
      265177,
    );
  });

  testWidgets('an empty watchlist says what it is for', (tester) async {
    await visit(tester, {
      lobbyOfAda: [ok(lobby())],
      shelvesOfAda: [ok(shelves([]))],
      watchlistOfAda: [ok(filmsPage([]))],
    });

    await openTab(tester, 'M-PROFILE-01', 'watchlist');

    expect(find.text('Add films you want to watch'), findsOneWidget);
  });

  testWidgets('the watchlist shows its films', (tester) async {
    await visit(tester, {
      lobbyOfAda: [ok(lobby(favorites: []))],
      shelvesOfAda: [ok(shelves([]))],
      watchlistOfAda: [
        ok(filmsPage([fallenLeaves])),
      ],
    });

    await openTab(tester, 'M-PROFILE-01', 'watchlist');

    expect(find.text('Fallen Leaves'), findsWidgets);
    expect(find.text('Empty frame'), findsNWidgets(4));
  });

  testWidgets('the lists tab shows each list with its film count', (
    tester,
  ) async {
    await visit(tester, {
      lobbyOfAda: [ok(lobby())],
      shelvesOfAda: [ok(shelves([]))],
      listsOfAda: [
        ok(
          listsPage([
            {
              'id': 'l-1',
              'title': 'Winters',
              'description': 'Snow on screen.',
              'film_count': 1,
              'preview': [winterSleep],
            },
          ]),
        ),
      ],
    });

    await openTab(tester, 'M-PROFILE-01', 'lists');

    expect(byId('M-PROFILE-01.list-l-1'), findsOneWidget);
    expect(find.text('Winters'), findsOneWidget);
    expect(find.text('Snow on screen.'), findsOneWidget);
    expect(find.text('1 film'), findsOneWidget);
  });

  testWidgets('no lists yet', (tester) async {
    await visit(tester, {
      lobbyOfAda: [ok(lobby())],
      shelvesOfAda: [ok(shelves([]))],
      listsOfAda: [ok(listsPage([]))],
    });

    await openTab(tester, 'M-PROFILE-01', 'lists');

    expect(find.text('No lists yet'), findsOneWidget);
  });

  testWidgets(
    'the Profile tab opens the signed-in user’s cinema (M-PROFILE-02)',
    (tester) async {
      final api = FakeApi({
        myAccount: [ok(me('ada'))],
        lobbyOfAda: [ok(lobby())],
        shelvesOfAda: [ok(shelves([]))],
      });
      await pumpAt(tester, '/profile', api);

      expect(byId('M-PROFILE-02'), findsOneWidget);
      expect(find.text('My cinema'), findsOneWidget);
      expect(find.text('@ada'), findsOneWidget);
      expect(api.requests, contains(lobbyOfAda));
    },
  );

  testWidgets('visiting your own username is your cinema too', (tester) async {
    final api = FakeApi({
      myAccount: [ok(me('Ada'))],
      lobbyOfAda: [ok(lobby())],
      shelvesOfAda: [ok(shelves([]))],
    });
    await pumpAt(tester, '/u/ada', api);

    expect(byId('M-PROFILE-02'), findsOneWidget);
  });

  testWidgets('the photo is fetched at its version', (tester) async {
    final api = await visit(tester, {
      lobbyOfAda: [ok(lobby(photoVersion: 'v7'))],
      shelvesOfAda: [ok(shelves([]))],
      'GET /api/profiles/ada/photo': [bytes(onePixelPng, 'image/png')],
    });

    expect(api.requests, contains('GET /api/profiles/ada/photo?v=v7'));
    expect(byId('M-PROFILE-01.photo'), findsOneWidget);
  });

  testWidgets('without a photo the first letter stands in', (tester) async {
    final api = await visit(tester, {
      lobbyOfAda: [ok(lobby())],
      shelvesOfAda: [ok(shelves([]))],
    });

    expect(
      find.descendant(of: byId('M-PROFILE-01.photo'), matching: find.text('A')),
      findsOneWidget,
    );
    expect(
      api.requests.where((request) => request.contains('/photo')),
      isEmpty,
    );
  });

  testWidgets('fits a 360 × 800 phone at text scale 1.3 on every tab', (
    tester,
  ) async {
    tester.view.physicalSize = const Size(360, 800);
    tester.view.devicePixelRatio = 1;
    tester.platformDispatcher.textScaleFactorTestValue = 1.3;
    addTearDown(tester.view.reset);
    addTearDown(tester.platformDispatcher.clearTextScaleFactorTestValue);
    final long = card(
      1,
      'The Assassination of Jesse James by the Coward',
      2007,
    );

    await visit(tester, {
      lobbyOfAda: [
        ok(lobby(username: 'ada', favorites: [long, long, long, long])),
      ],
      shelvesOfAda: [
        ok(shelves([shelf(long, rating: 3.5)], more: true)),
      ],
      diaryOfAda: [
        ok(
          diaryPage([
            entry(
              'e-1',
              long,
              rating: 5,
              rewatch: true,
              review: {'id': 'r-1', 'text': 'Long. ' * 40, 'spoiler': false},
            ),
          ]),
        ),
      ],
      watchlistOfAda: [
        ok(filmsPage([long])),
      ],
      listsOfAda: [
        ok(
          listsPage([
            {
              'id': 'l-1',
              'title': 'A very long list title about westerns and outlaws',
              'description': 'Words. ' * 30,
              'film_count': 12,
              'preview': [long, long, long, long],
            },
          ]),
        ),
      ],
    });

    for (final tab in ['diary', 'watchlist', 'lists', 'watched']) {
      await openTab(tester, 'M-PROFILE-01', tab);
      expect(tester.takeException(), isNull, reason: tab);
    }
  });
}
