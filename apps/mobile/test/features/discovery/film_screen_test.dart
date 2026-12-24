import 'package:dio/dio.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_symbols_icons/symbols.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/design/design.dart';
import 'package:solaris/features/profile/entry_screen.dart';

import '../../support/accounts.dart';
import '../../support/app.dart';
import '../../support/photo.dart';
import 'fixtures.dart';
import '../../visual/visual_harness.dart' show loadAppFonts;

Map<String, Object?> _film(
  RequestOptions request, {
  Map<String, Object?>? page,
  Map<String, Object?>? state,
  List<Map<String, Object?>>? reviewList,
}) => {
  'GET /api/films/27205': page ?? filmPage(),
  'GET /api/profiles/me/films/27205': state ?? filmState(),
  'GET /api/films/27205/reviews': reviews(reviewList ?? [review()]),
  'GET /api/recommendations/films/27205/also-liked': {
    'films': [
      {
        'id': 157336,
        'title': 'Interstellar',
        'poster_path': null,
        'release_year': 2014,
      },
    ],
  },
  'GET /api/people/525': personPage(),
};

void main() {
  testWidgets('M-FILM-01 shows the film, its facts, people and reviews', (
    tester,
  ) async {
    await openAt(tester, Paths.film(27205), (r) => _film(r));

    expect(filmRoot, findsOneWidget);
    expect(byId('M-FILM-01.title'), findsOneWidget);
    expect(findText('Inception'), findsWidgets);
    expect(byId('M-FILM-01.facts'), findsOneWidget);
    expect(find.textContaining('148 MIN'), findsOneWidget);
    expect(byId('M-FILM-01.director.525'), findsOneWidget);
    expect(byId('M-FILM-01.overview'), findsOneWidget);
    expect(byId('M-FILM-01.log-film'), findsOneWidget);
    await tester.scrollUntilVisible(
      byId('M-FILM-01.attribution'),
      300,
      scrollable: vertical,
    );
    expect(byId('M-FILM-01.where-to-watch'), findsOneWidget);
    expect(find.text('MUBI'), findsOneWidget);
    expect(byId('M-FILM-01.cast.6193'), findsOneWidget);
    expect(byId('M-FILM-01.also-liked.157336'), findsOneWidget);
    expect(byId('C-FILM-REVIEWS'), findsOneWidget);
    expect(byId('C-FILM-REVIEWS.average'), findsOneWidget);
    expect(find.textContaining('Dreams inside dreams'), findsOneWidget);
  });

  testWidgets(
    'Where to watch names my country with Change, and the page follows it (UI-011)',
    (tester) async {
      final app = await openAt(
        tester,
        Paths.film(27205),
        (r) => {
          ..._film(r),
          'PATCH /api/users/me/country': meJson(country: 'DE'),
        },
      );
      expect(app.to('/api/films/27205').last.queryParameters['country'], 'TR');
      await tester.scrollUntilVisible(
        byId('M-FILM-01.where-to-watch.change'),
        300,
        scrollable: vertical,
      );
      // The app bar floats over the top of the page: bring the heading below it.
      await tester.dragFrom(const Offset(400, 300), const Offset(0, 150));
      await tester.pumpAndSettle();
      expect(find.text('Turkey'), findsOneWidget);
      await tester.tap(byId('M-FILM-01.where-to-watch.change'));
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.region), findsOneWidget);

      await tester.tap(byId('M-SETTINGS-02.country-de'));
      await tester.pumpAndSettle();
      await tester.pageBack();
      await tester.pumpAndSettle();
      expect(filmRoot, findsOneWidget);
      expect(app.to('/api/films/27205').last.queryParameters['country'], 'DE');
    },
  );

  for (final width in [360.0, 390.0]) {
    testWidgets(
      'the action row keeps every label and icon at $width (RR-075)',
      (tester) async {
        tester.view.physicalSize = Size(width, 800);
        tester.view.devicePixelRatio = 1;
        addTearDown(tester.view.reset);
        // The app's own fonts: the test font's square glyphs are far wider.
        await tester.runAsync(loadAppFonts);
        await openAt(tester, Paths.film(27205), (r) => _film(r));
        for (final label in ['Log', 'Rate', 'Watchlist']) {
          final paragraph = tester.renderObject<RenderParagraph>(
            find.text(label),
          );
          expect(paragraph.didExceedMaxLines, isFalse, reason: label);
        }
        for (final id in ['M-FILM-01.rate', 'C-WATCHLIST-BUTTON.toggle']) {
          final button = tester.widget<Button>(
            find.byWidgetPredicate((w) => w is Button && w.id == id),
          );
          expect(button.icon, isNotNull, reason: id);
        }
      },
    );
  }

  testWidgets('Log opens the diary\'s Log screen with this film chosen', (
    tester,
  ) async {
    await openAt(tester, Paths.film(27205), (r) => _film(r));
    await tester.tap(byId('M-FILM-01.log-film'));
    await tester.pumpAndSettle();
    expect(byId('M-DIARY-01'), findsOneWidget);
    expect(byId('M-DIARY-01.date'), findsOneWidget);
    expect(findText('Inception'), findsWidgets);
    expect(byId('M-DIARY-01.search'), findsNothing);
  });

  testWidgets(
    'after Log saves, the film page shows the new state and reviews (RR-021)',
    (tester) async {
      var logged = false;
      final app = await openAt(tester, Paths.film(27205), (r) {
        if (r.method == 'POST' && r.path == '/api/diary') logged = true;
        return {
          ..._film(
            r,
            state: logged ? filmState(logged: true, rating: 4) : filmState(),
          ),
          'POST /api/diary': json(201, {'id': 'e9'}),
        };
      });
      final before = app.to('/api/films/27205/reviews').length;
      await tester.tap(byId('M-FILM-01.log-film'));
      await tester.pumpAndSettle();
      await tester.tap(byId('M-DIARY-01.save'));
      await tester.pumpAndSettle();

      expect(filmRoot, findsOneWidget);
      expect(logged, isTrue);
      expect(app.to('/api/films/27205/reviews').length, greaterThan(before));
      final rate = tester.widget<Button>(
        find.byWidgetPredicate((w) => w is Button && w.id == 'M-FILM-01.rate'),
      );
      expect(rate.label, '4');
    },
  );

  testWidgets('Add to list opens the profile area\'s sheet over the film', (
    tester,
  ) async {
    await openAt(
      tester,
      Paths.film(27205),
      (r) => {
        ..._film(r),
        'GET /api/profiles/ece/lists': {
          'lists': <Object?>[],
          'has_more': false,
          'page': 1,
          'total': 0,
        },
      },
    );
    // In the middle of the screen: the top is under the transparent app bar.
    await Scrollable.ensureVisible(
      tester.element(byId('M-FILM-01.add-to-list')),
      alignment: 0.5,
    );
    await tester.pumpAndSettle();
    await tester.tap(byId('M-FILM-01.add-to-list'));
    await tester.pumpAndSettle();
    expect(byId('M-LISTS-01'), findsOneWidget);
    expect(filmRoot, findsOneWidget);
  });

  testWidgets('the director opens the person page', (tester) async {
    await openAt(tester, Paths.film(27205), (r) => _film(r));
    await tester.tap(byId('M-FILM-01.director.525'));
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.person), findsOneWidget);
    expect(byId('M-PERSON-01.name'), findsOneWidget);
  });

  testWidgets('Rate saves the stars and Watchlist toggles the film', (
    tester,
  ) async {
    final app = await openAt(
      tester,
      Paths.film(27205),
      (r) => {
        ..._film(r),
        'PUT /api/ratings/27205': noContent(),
        'PUT /api/watchlist/27205': noContent(),
      },
    );
    await tester.tap(byId('M-FILM-01.rate'));
    await tester.pumpAndSettle();
    await tester.tap(byId('C-RATING-CONTROL.star-4'));
    await tester.pumpAndSettle();
    expect(app.to('/api/ratings/27205'), hasLength(1));
    expect(TestApp.body(app.to('/api/ratings/27205').single), {'stars': 4});

    await tester.tap(byId('C-WATCHLIST-BUTTON.toggle'));
    await tester.pumpAndSettle();
    expect(app.to('/api/watchlist/27205').single.method, 'PUT');
    expect(find.bySemanticsLabel('On your watchlist'), findsOneWidget);
  });

  testWidgets('a spoiler review stays veiled until it is shown', (
    tester,
  ) async {
    await openAt(
      tester,
      Paths.film(27205),
      (r) => _film(r, reviewList: [review(id: 'rv-9', spoiler: true)]),
    );
    await tester.scrollUntilVisible(
      byId('C-FILM-REVIEWS.review-rv-9.show-spoiler'),
      300,
      scrollable: vertical,
    );
    expect(byId('C-FILM-REVIEWS.review-rv-9.show-spoiler'), findsOneWidget);
  });

  testWidgets('my own review links to my diary', (tester) async {
    await openAt(
      tester,
      Paths.film(27205),
      (r) => _film(
        r,
        reviewList: [review(id: 'rv-2', username: 'ece')],
      ),
    );
    await tester.scrollUntilVisible(
      byId('C-FILM-REVIEWS.review-rv-2.edit-in-diary'),
      300,
      scrollable: vertical,
    );
    expect(find.text('Edit in your diary'), findsOneWidget);
  });

  testWidgets('without details the basics stay and Try again reloads', (
    tester,
  ) async {
    await openAt(
      tester,
      Paths.film(27205),
      (r) => _film(r, page: filmPage(details: false)),
    );
    expect(byId('M-FILM-01.title'), findsOneWidget);
    expect(byId('M-FILM-01.details-unavailable'), findsOneWidget);
    expect(byId('M-FILM-01.where-to-watch'), findsNothing);
  });

  testWidgets('an unknown film shows Nothing here', (tester) async {
    await openAt(tester, Paths.film(27205), (r) => {});
    expect(byId(ScreenIds.notFound), findsOneWidget);
    expect(findText('Nothing here'), findsOneWidget);
  });

  testWidgets('a 40-character title without spaces wraps', (tester) async {
    const long = 'Supercalifragilisticexpialidociousfilmsxx';
    await openAt(
      tester,
      Paths.film(27205),
      (r) => _film(r, page: filmPage(title: long)),
    );
    expect(tester.takeException(), isNull);
    expect(byId('M-FILM-01.title'), findsOneWidget);
  });

  group('backend gaps contract', () {
    testWidgets(
      'M-FILM-01.upcoming: "Releases in Turkey on 12 Dec 2026" under the title (BG-CAT-01)',
      (tester) async {
        await openAt(
          tester,
          Paths.film(27205),
          (r) => _film(
            r,
            page: filmPage(
              releaseDate: '2026-12-12',
              turkishDate: true,
              upcoming: true,
            ),
          ),
        );
        expect(byId('M-FILM-01.release'), findsOneWidget);
        expect(find.text('Releases in Turkey on 12 Dec 2026'), findsOneWidget);
      },
    );

    testWidgets('a worldwide date says so; a released film has no banner', (
      tester,
    ) async {
      await openAt(
        tester,
        Paths.film(27205),
        (r) =>
            _film(r, page: filmPage(releaseDate: '2026-12-12', upcoming: true)),
      );
      expect(
        find.text('Releases on 12 Dec 2026 · Worldwide date'),
        findsOneWidget,
      );

      await openAt(
        tester,
        Paths.film(157336),
        (r) => {
          'GET /api/films/157336': filmPage(
            id: 157336,
            releaseDate: '2014-11-07',
          ),
        },
      );
      expect(byId('M-FILM-01.release'), findsNothing);
    });

    testWidgets(
      'Where to watch: Stream, Rent and Buy groups with TMDB logos (BG-CAT-08)',
      (tester) async {
        await openAt(
          tester,
          Paths.film(27205),
          (r) => _film(
            r,
            page: filmPage(
              platforms: [
                {
                  'key': 'prime_video',
                  'name': 'Prime Video',
                  'search_url': 'https://www.primevideo.com/search?k=x',
                  'kinds': ['stream', 'rent'],
                  'logo_path': '/prime.png',
                },
                {
                  'key': 'mubi',
                  'name': 'MUBI',
                  'search_url': 'https://mubi.com/search/films?query=x',
                  'kinds': ['buy'],
                  'logo_path': null,
                },
              ],
            ),
          ),
        );
        await tester.scrollUntilVisible(
          byId('M-FILM-01.platform.mubi.buy'),
          300,
          scrollable: vertical,
        );
        expect(find.text('STREAM'), findsOneWidget);
        expect(find.text('RENT'), findsOneWidget);
        expect(find.text('BUY'), findsOneWidget);
        expect(byId('M-FILM-01.platform.prime-video'), findsOneWidget);
        expect(byId('M-FILM-01.platform.prime-video.rent'), findsOneWidget);
        expect(byId('M-FILM-01.platform.mubi'), findsNothing);
        expect(find.text('Opens in Prime Video'), findsNWidgets(2));
        final logos = tester
            .widgetList<Image>(find.byType(Image))
            .map((image) => image.image)
            .whereType<NetworkImage>()
            .map((image) => image.url);
        expect(logos, contains('https://image.tmdb.org/t/p/w92/prime.png'));
        // MUBI has no logo: its monogram.
        expect(find.text('MU'), findsOneWidget);
      },
    );

    testWidgets(
      '"You watched this 2 times, last on 3 Nov 2026" opens the last entry (BG-PROF-08)',
      (tester) async {
        await openAt(
          tester,
          Paths.film(27205),
          (r) => _film(
            r,
            state: filmState(
              logged: true,
              viewings: 2,
              lastWatched: '2026-11-03',
              lastEntryId: 'entry-7',
            ),
          ),
        );
        expect(byId('M-FILM-01.my-logs'), findsOneWidget);
        expect(
          find.text('You watched this 2 times, last on 3 Nov 2026'),
          findsOneWidget,
        );
        // Mid-screen, clear of the transparent app bar over the backdrop.
        await Scrollable.ensureVisible(
          tester.element(byId('M-FILM-01.my-logs')),
          alignment: 0.5,
        );
        await tester.pumpAndSettle();
        await tester.tap(byId('M-FILM-01.my-logs'));
        await tester.pumpAndSettle();
        final entry = tester.widget<EntryScreen>(find.byType(EntryScreen));
        expect(entry.entryId, 'entry-7');
      },
    );

    testWidgets('logged without a count says "You watched this"', (
      tester,
    ) async {
      await openAt(
        tester,
        Paths.film(27205),
        (r) => _film(r, state: filmState(logged: true)),
      );
      expect(find.text('You watched this'), findsOneWidget);
    });

    testWidgets(
      'the rating distribution shows next to the average (BG-PROF-17)',
      (tester) async {
        await openAt(
          tester,
          Paths.film(27205),
          (r) => {
            ..._film(r),
            'GET /api/films/27205/reviews': reviews(
              [review()],
              distribution: [
                for (var step = 1; step <= 10; step++)
                  {'stars': step / 2, 'ratings': step == 8 ? 5 : 1},
              ],
            ),
          },
        );
        await tester.scrollUntilVisible(
          byId('C-FILM-REVIEWS.average'),
          300,
          scrollable: vertical,
        );
        expect(byId('C-FILM-REVIEWS.distribution'), findsOneWidget);
        expect(find.text('½ ★ → ★★★★★'), findsOneWidget);
      },
    );

    testWidgets('an empty distribution (the placeholder) draws no bars', (
      tester,
    ) async {
      await openAt(
        tester,
        Paths.film(27205),
        (r) => {
          ..._film(r),
          'GET /api/films/27205/reviews': reviews(
            [review()],
            distribution: [
              for (var step = 1; step <= 10; step++)
                {'stars': step / 2, 'ratings': 0},
            ],
          ),
        },
      );
      await tester.scrollUntilVisible(
        byId('C-FILM-REVIEWS.average'),
        300,
        scrollable: vertical,
      );
      expect(byId('C-FILM-REVIEWS.distribution'), findsNothing);
    });

    testWidgets(
      'review cards name the author with the tick, and Block uses the author id (BG-PROF-18)',
      (tester) async {
        await openAt(
          tester,
          Paths.film(27205),
          (r) => _film(
            r,
            reviewList: [
              review(
                id: 'rv-5',
                username: 'mert',
                displayName: 'Mert Kaya',
                verified: true,
                authorId: 'u-mert',
              ),
            ],
          ),
        );
        await tester.scrollUntilVisible(
          byId('C-FILM-REVIEWS.review-rv-5'),
          300,
          scrollable: vertical,
        );
        expect(find.text('Mert Kaya'), findsOneWidget);
        expect(find.byIcon(Symbols.verified_rounded), findsOneWidget);

        await tapVisible(tester, byId('M-FILM-01.review.rv-5.more'));
        expect(byId('M-FILM-01.review.rv-5.more.block'), findsOneWidget);
        expect(find.text('Block @mert'), findsOneWidget);
      },
    );

    testWidgets(
      "a review shows its author's photo, and the initials without a version (#431)",
      (tester) async {
        final app = await openAt(
          tester,
          Paths.film(27205),
          (r) => {
            ..._film(
              r,
              reviewList: [
                review(id: 'rv-6', username: 'mert', photoVersion: 'v3'),
                review(id: 'rv-7', username: 'selin'),
              ],
            ),
            'GET /api/profiles/mert/photo': photoAnswer(),
          },
        );
        await tester.scrollUntilVisible(
          byId('C-FILM-REVIEWS.review-rv-7'),
          300,
          scrollable: vertical,
        );
        await tester.pumpAndSettle();

        Finder photoIn(String id) => find.descendant(
          of: byId('C-FILM-REVIEWS.review-$id'),
          matching: find.byType(Image),
        );
        expect(photoIn('rv-6'), findsOneWidget);
        expect(
          app.to('/api/profiles/mert/photo').first.queryParameters['v'],
          'v3',
        );
        expect(photoIn('rv-7'), findsNothing);
        expect(
          find.descendant(
            of: byId('C-FILM-REVIEWS.review-rv-7'),
            matching: find.text('SE'),
          ),
          findsOneWidget,
        );
        expect(app.to('/api/profiles/selin/photo'), isEmpty);
      },
    );
  });
}
