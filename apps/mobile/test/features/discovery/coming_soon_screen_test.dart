import 'package:dio/dio.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';

import '../../support/app.dart';
import 'fixtures.dart';

/// [more]: the list has more pages, and a genre whose last film was just taken away.
Map<String, Object?> _soon(RequestOptions request, {bool more = false}) {
  final genre = '${request.queryParameters['genre']}';
  return {
    'GET /api/genres': [
      {'id': 18, 'name': 'Drama'},
      {'id': 27, 'name': 'Horror'},
      {'id': 37, 'name': 'Western'},
    ],
    'GET /api/releases/upcoming/genres': [
      {'id': 18, 'name': 'Drama'},
      {'id': 27, 'name': 'Horror'},
      if (more) {'id': 37, 'name': 'Western'},
    ],
    'GET /api/releases/upcoming': genre == '37'
        ? upcoming([])
        : upcoming([
            upcomingFilm(
              9100001,
              'The Lantern Keeper',
              '2026-11-27',
              genres: ['Horror', 'Drama'],
            ),
            upcomingFilm(9100002, 'Paper Comets', '2026-12-04', turkish: false),
            upcomingFilm(9100003, 'Harbour of Echoes', '2026-12-12'),
          ], hasMore: more),
    'GET /api/profiles/me/films': {
      'films': [
        for (final id in '${request.queryParameters['ids'] ?? ''}'.split(','))
          if (id.isNotEmpty)
            {
              'film_id': int.parse(id),
              'rating': null,
              'on_watchlist': id == '9100003',
              'viewings': 0,
              'watched': false,
            },
      ],
    },
  };
}

void main() {
  testWidgets('M-SOON-01 groups films by month with their dates', (
    tester,
  ) async {
    await openAt(tester, Paths.soon, _soon);
    expect(byId(ScreenIds.comingSoon), findsOneWidget);
    expect(byId('M-SOON-01.genre-all'), findsOneWidget);
    expect(findText('November 2026'), findsOneWidget);
    expect(byId('M-SOON-01.film-9100001'), findsOneWidget);
    await tester.scrollUntilVisible(
      byId('M-SOON-01.film-9100002.worldwide'),
      300,
      scrollable: vertical,
    );
    expect(byId('M-SOON-01.film-9100002.worldwide'), findsOneWidget);
  });

  // User report 2026-12-24: the films without a poster yet (sent last by the API) are a group of
  // their own after every month.
  testWidgets('M-SOON-01 puts the films without a poster in a last group', (
    tester,
  ) async {
    await openAt(tester, Paths.soon, (r) {
      return {
        ..._soon(r),
        'GET /api/releases/upcoming': upcoming([
          upcomingFilm(9100001, 'The Lantern Keeper', '2026-11-27'),
          upcomingFilm(9100004, 'No Poster Yet', '2026-11-28', poster: null),
        ]),
      };
    });
    expect(findText('November 2026'), findsOneWidget);
    await tester.scrollUntilVisible(
      byId('M-SOON-01.film-9100004'),
      300,
      scrollable: vertical,
    );
    expect(
      tester.getRect(findText('Posters to come')).top,
      lessThan(tester.getRect(byId('M-SOON-01.film-9100004')).top),
    );
  });

  testWidgets('the bookmark adds the film to the watchlist', (tester) async {
    final app = await openAt(tester, Paths.soon, (r) {
      return {..._soon(r), 'PUT /api/watchlist/9100001': noContent()};
    });
    await tapVisible(tester, byId('M-SOON-01.film-9100001.watchlist'));
    expect(app.to('/api/watchlist/9100001').single.method, 'PUT');
    expect(
      find.bySemanticsLabel(RegExp('Remove The Lantern Keeper')),
      findsOneWidget,
    );
  });

  testWidgets('the bookmark sits at the poster\'s top right (RR-088)', (
    tester,
  ) async {
    await openAt(tester, Paths.soon, _soon);
    final poster = tester.getRect(
      find
          .descendant(
            of: byId('M-SOON-01.film-9100001'),
            matching: find.byType(AspectRatio),
          )
          .first,
    );
    final bookmark = tester.getRect(byId('M-SOON-01.film-9100001.watchlist'));
    expect(bookmark.top - poster.top, inInclusiveRange(0, 12));
    expect(poster.right - bookmark.right, inInclusiveRange(0, 12));
  });

  testWidgets('a genre with nothing coming says so and Show all resets', (
    tester,
  ) async {
    final app = await openAt(tester, Paths.soon, (r) => _soon(r, more: true));
    await tester.tap(byId('M-SOON-01.genre-37'));
    await tester.pumpAndSettle();
    expect(
      '${app.to('/api/releases/upcoming').last.queryParameters['genre']}',
      '37',
    );
    expect(findText('No Western coming soon'), findsOneWidget);
    await tapVisible(tester, byId('M-SOON-01.show-all'));
    expect(byId('M-SOON-01.film-9100001'), findsOneWidget);
  });

  testWidgets('genres with nothing coming are not offered (UI-118)', (
    tester,
  ) async {
    await openAt(tester, Paths.soon, _soon);
    expect(byId('M-SOON-01.genre-18'), findsOneWidget);
    expect(byId('M-SOON-01.genre-27'), findsOneWidget);
    expect(byId('M-SOON-01.genre-37'), findsNothing);
  });

  for (final (width, columns) in [(390.0, 2), (820.0, 3)]) {
    testWidgets('$columns columns at $width dp (UI-118)', (tester) async {
      tester.view.physicalSize = Size(width, 1180);
      tester.view.devicePixelRatio = 1;
      addTearDown(tester.view.reset);
      await openAt(
        tester,
        Paths.soon,
        (r) => {
          ..._soon(r),
          'GET /api/releases/upcoming': upcoming([
            for (var i = 1; i <= 4; i++)
              upcomingFilm(9100000 + i, 'Film $i', '2026-11-2$i'),
          ]),
        },
      );
      final tops = [
        for (var i = 1; i <= 4; i++)
          tester.getTopLeft(byId('M-SOON-01.film-${9100000 + i}')).dy,
      ];
      final inFirstRow = tops.where((top) => top == tops.first).length;
      expect(inFirstRow, columns);
    });
  }

  testWidgets('the end of the reel and the TMDB credit close the list', (
    tester,
  ) async {
    await openAt(tester, Paths.soon, _soon);
    await tester.scrollUntilVisible(
      byId('M-SOON-01.attribution'),
      400,
      scrollable: vertical,
    );
    expect(find.text('— End of reel —'), findsOneWidget);
  });

  testWidgets('a failure offers Try again', (tester) async {
    await openAt(tester, Paths.soon, (r) => {});
    expect(byId('M-SOON-01.error'), findsOneWidget);
  });

  testWidgets(
    'the bookmarks come from one call for the page, not one per film (BG-PROF-09, UI-049)',
    (tester) async {
      final app = await openAt(tester, Paths.soon, _soon);
      // One for the shelf on Home, where the app opens, and one for this page.
      expect(
        [
          for (final asked in app.to('/api/profiles/me/films'))
            asked.queryParameters['ids'],
        ],
        ['9100001,9100002,9100003', '9100001,9100002,9100003'],
      );
      expect(
        app.adapter.requests.where(
          (r) => r.path.startsWith('/api/profiles/me/films/'),
        ),
        isEmpty,
      );
      await tester.scrollUntilVisible(
        byId('M-SOON-01.film-9100003.watchlist'),
        300,
        scrollable: vertical,
      );
      expect(
        find.bySemanticsLabel(RegExp('Remove Harbour of Echoes')),
        findsOneWidget,
      );
    },
  );
}
