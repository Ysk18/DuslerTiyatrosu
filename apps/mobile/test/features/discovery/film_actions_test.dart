import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/design/design.dart';

import '../../support/accounts.dart';
import '../../support/app.dart';
import 'fixtures.dart';

/// What I do on the film page (M-FILM-01) and what the page then shows.
void main() {
  const rating = '/api/ratings/27205';
  const watchlist = '/api/watchlist/27205';
  const reviewsPath = '/api/films/27205/reviews';

  Map<String, Object?> film(
    RequestOptions request, {
    Map<String, Object?>? page,
    Map<String, Object?>? state,
    Object? reviewPage,
  }) => {
    'GET /api/films/27205': page ?? filmPage(),
    'GET /api/profiles/me/films/27205': state ?? filmState(),
    'GET $reviewsPath': reviewPage ?? reviews([review()]),
    'PUT $rating': noContent(),
    'DELETE $rating': noContent(),
    'PUT $watchlist': noContent(),
    'DELETE $watchlist': noContent(),
  };

  Button button(WidgetTester tester, String id) =>
      tester.widget(find.byWidgetPredicate((w) => w is Button && w.id == id));

  Future<void> openStars(WidgetTester tester) async {
    await tester.tap(byId('M-FILM-01.rate'));
    await tester.pumpAndSettle();
  }

  testWidgets('sliding over the stars saves once, where the finger was lifted '
      '(MCA-010)', (tester) async {
    final app = await openAt(tester, Paths.film(27205), film);
    await openStars(tester);
    final first = tester.getCenter(byId('C-RATING-CONTROL.star-1'));
    final last = tester.getRect(byId('C-RATING-CONTROL.star-5'));
    final finger = await tester.startGesture(first);
    for (var x = first.dx; x < last.right - 4; x += 6) {
      await finger.moveTo(Offset(x, first.dy));
      await tester.pump(const Duration(milliseconds: 16));
    }
    expect(app.to(rating), isEmpty);
    await finger.up();
    await tester.pumpAndSettle();
    expect(app.to(rating), hasLength(1));
    expect(TestApp.body(app.to(rating).single), {'stars': 5});
    expect(button(tester, 'M-FILM-01.rate').label, '5');
  });

  testWidgets('ratings chosen while one is on its way: the server ends on the '
      'last one (MCA-010)', (tester) async {
    final gate = Completer<ResponseBody>();
    var puts = 0;
    final app = await TestApp.pump(
      tester,
      stored: storedTokens,
      handler: (request) async {
        if (request.path == '/api/auth/me') return json(200, meJson());
        if (request.path == rating && puts++ == 0) return gate.future;
        final answer = film(request)['${request.method} ${request.path}'];
        if (answer is ResponseBody) return answer;
        return answer == null ? apiError(404, 'not_found') : json(200, answer);
      },
    );
    await app.go(tester, Paths.film(27205));
    await openStars(tester);
    for (final star in [2, 3, 4]) {
      await tester.tap(byId('C-RATING-CONTROL.star-$star'));
      await tester.pump(const Duration(milliseconds: 20));
    }
    expect(app.to(rating), hasLength(1));
    gate.complete(noContent());
    await tester.pumpAndSettle();
    expect(
      [for (final sent in app.to(rating)) TestApp.body(sent)['stars']],
      [2, 4],
    );
    expect(button(tester, 'M-FILM-01.rate').label, '4');
  });

  testWidgets(
    'a refused rating goes back to the one the server holds, with one '
    'message (MCA-010)',
    (tester) async {
      await openAt(
        tester,
        Paths.film(27205),
        (r) => {
          ...film(r, state: filmState(rating: 3)),
          'PUT $rating': apiError(500, 'internal'),
        },
      );
      await openStars(tester);
      await tester.tap(byId('C-RATING-CONTROL.star-5'));
      await tester.pumpAndSettle();
      expect(button(tester, 'M-FILM-01.rate').label, '3');
      expect(find.byType(SnackBar), findsOneWidget);
    },
  );

  testWidgets('after I rate, the average is read again (MCA-009, MOB-013)', (
    tester,
  ) async {
    var rated = false;
    await openAt(tester, Paths.film(27205), (r) {
      if (r.method == 'PUT' && r.path == rating) rated = true;
      return film(
        r,
        reviewPage: rated
            ? reviews([review()], average: 4.4, count: 13)
            : reviews([review()]),
      );
    });
    await openStars(tester);
    await tester.tap(byId('C-RATING-CONTROL.star-5'));
    await tester.pumpAndSettle();
    await tester.scrollUntilVisible(
      byId('C-FILM-REVIEWS.average'),
      300,
      scrollable: vertical,
    );
    expect(
      find.descendant(
        of: byId('C-FILM-REVIEWS.average'),
        matching: find.textContaining('4.4', findRichText: true),
      ),
      findsWidgets,
    );
  });

  testWidgets('clearing the rating of a film I reviewed says so, with Undo '
      '(MCA-049)', (tester) async {
    final app = await openAt(
      tester,
      Paths.film(27205),
      (r) => film(
        r,
        state: filmState(rating: 4, logged: true),
        reviewPage: reviews([review(username: 'ece')]),
      ),
    );
    await openStars(tester);
    await tester.tap(byId('C-RATING-CONTROL.clear'));
    await tester.pumpAndSettle();
    expect(find.text('Rating removed. Your review stays.'), findsOneWidget);
    await tester.tap(find.text('Undo'));
    await tester.pumpAndSettle();
    expect([for (final sent in app.to(rating)) sent.method], ['DELETE', 'PUT']);
    expect(TestApp.body(app.to(rating).last), {'stars': 4});
    expect(button(tester, 'M-FILM-01.rate').label, '4');
  });

  testWidgets('Load more shows the next reviews, each once (MCA-019)', (
    tester,
  ) async {
    final app = await openAt(
      tester,
      Paths.film(27205),
      (r) => film(
        r,
        reviewPage: r.queryParameters['page'] == 2
            ? {
                ...reviews([
                  review(),
                  review(
                    id: 'rv-2',
                    username: 'mert',
                    text: 'The second page.',
                  ),
                ]),
                'page': 2,
              }
            : {
                ...reviews([review()]),
                'has_more': true,
              },
      ),
    );
    await tester.scrollUntilVisible(
      byId('C-FILM-REVIEWS.load-more'),
      300,
      scrollable: vertical,
    );
    await tapVisible(tester, byId('C-FILM-REVIEWS.load-more'));
    expect(find.text('The second page.'), findsOneWidget);
    expect(byId('C-FILM-REVIEWS.review-rv-1'), findsOneWidget);
    expect(byId('C-FILM-REVIEWS.load-more'), findsNothing);
    expect(app.to(reviewsPath).last.queryParameters['page'], 2);
  });

  testWidgets('reviews and my state that fail say so, with Try again '
      '(MCA-017)', (tester) async {
    var broken = true;
    await openAt(
      tester,
      Paths.film(27205),
      (r) => {
        ...film(r),
        if (broken) ...{
          'GET $reviewsPath': apiError(500, 'internal'),
          'GET /api/profiles/me/films/27205': apiError(500, 'internal'),
        },
      },
    );
    expect(byId('M-FILM-01.my-state.error'), findsOneWidget);
    // Unknown is not "not rated, not saved".
    expect(button(tester, 'M-FILM-01.rate').onPressed, isNull);
    expect(button(tester, 'C-WATCHLIST-BUTTON.toggle').onPressed, isNull);
    broken = false;
    await tester.tap(
      find.descendant(
        of: byId('M-FILM-01.my-state.error'),
        matching: find.text('Try again'),
      ),
    );
    await tester.pumpAndSettle();
    expect(byId('M-FILM-01.my-state.error'), findsNothing);
    expect(button(tester, 'M-FILM-01.rate').onPressed, isNotNull);
    await tester.scrollUntilVisible(
      byId('C-FILM-REVIEWS.error'),
      300,
      scrollable: vertical,
    );
    await tapVisible(
      tester,
      find.descendant(
        of: byId('C-FILM-REVIEWS.error'),
        matching: find.text('Try again'),
      ),
    );
    expect(byId('C-FILM-REVIEWS'), findsOneWidget);
  });

  testWidgets(
    'a film that is not out yet offers only the watchlist (MCA-026)',
    (tester) async {
      await openAt(
        tester,
        Paths.film(27205),
        (r) => film(
          r,
          state: filmState(onWatchlist: true),
          page: {
            ...filmPage(
              releaseDate: '2027-02-12',
              turkishDate: true,
              upcoming: true,
            ),
            'upcoming': {
              'release_date': '2027-02-12',
              'released': false,
              'turkish_date': true,
            },
          },
        ),
      );
      expect(byId('M-FILM-01.log-film'), findsNothing);
      expect(byId('M-FILM-01.rate'), findsNothing);
      expect(byId('C-WATCHLIST-BUTTON.toggle'), findsOneWidget);
      // MOB-044.
      expect(
        find.text("On your watchlist · we'll remind you that day"),
        findsOneWidget,
      );
    },
  );

  testWidgets('a saved film says "On watchlist" on the button (MOB-012)', (
    tester,
  ) async {
    await openAt(
      tester,
      Paths.film(27205),
      (r) => film(r, state: filmState(onWatchlist: true)),
    );
    expect(find.text('On watchlist'), findsOneWidget);
    expect(find.bySemanticsLabel('On your watchlist'), findsOneWidget);
  });

  testWidgets('Back stands on its own background: round over the picture, the '
      'bar once scrolled (MOB-011)', (tester) async {
    await openAt(tester, Paths.film(27205), film);
    SolarisAppBar bar() => tester.widget(find.byType(SolarisAppBar));
    expect(bar().scrolled, isFalse);
    await tester.drag(vertical, const Offset(0, -400));
    await tester.pumpAndSettle();
    expect(bar().scrolled, isTrue);
  });

  testWidgets('a block made on a cinema takes the review away here (MCA-001)', (
    tester,
  ) async {
    var blocked = false;
    final app = await openAt(tester, Paths.film(27205), (r) {
      if (r.path == '/api/users/me/blocks/u-deniz') blocked = true;
      return {
        ...film(r, reviewPage: reviews(blocked ? [] : [review()])),
        'PUT /api/users/me/blocks/u-deniz': noContent(),
      };
    });
    final before = app.to(reviewsPath).length;
    final context = tester.element(filmRoot);
    unawaited(
      Navigator.of(context)
          .push(MaterialPageRoute<void>(builder: (_) => const Scaffold())),
    );
    await tester.pumpAndSettle();
    unawaited(AppScope.of(context).api.users.block(userId: 'u-deniz'));
    await tester.pumpAndSettle();
    Navigator.of(context).pop();
    await tester.pumpAndSettle();
    expect(blocked, isTrue);
    expect(app.to(reviewsPath).length, before + 1);
    expect(find.textContaining('Dreams inside dreams'), findsNothing);
  });

  testWidgets('a long name has the whole row before the stars (MOB-038)', (
    tester,
  ) async {
    tester.view.physicalSize = const Size(360, 800);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    await openAt(
      tester,
      Paths.film(27205),
      (r) => film(
        r,
        reviewPage: reviews([
          review(rating: 2, displayName: 'A very long display name indeed'),
        ]),
      ),
    );
    await tester.scrollUntilVisible(
      byId('C-FILM-REVIEWS.review-rv-1'),
      300,
      scrollable: vertical,
    );
    final name = tester.getRect(find.text('A very long display name indeed'));
    final stars = tester.getRect(
      find.descendant(
        of: byId('C-FILM-REVIEWS.review-rv-1'),
        matching: find.byType(RatingStars),
      ),
    );
    expect(stars.left - name.right, lessThan(12));
  });
}
