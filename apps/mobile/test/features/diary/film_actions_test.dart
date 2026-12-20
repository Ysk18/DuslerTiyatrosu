import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/features/diary/film_actions.dart';

import '../../core/api/fake_http.dart';
import 'fake_diary_api.dart';

Widget _page(Widget child) => Scaffold(body: Center(child: child));

void main() {
  group('WatchlistButton', () {
    testWidgets('adds the film and takes it off again', (tester) async {
      final api = FakeDiaryApi({
        'PUT /api/watchlist/7': (request) => null,
        'DELETE /api/watchlist/7': (request) => null,
      });
      await api.pump(
        tester,
        _page(const WatchlistButton(filmId: 7, onWatchlist: false)),
      );

      expect(find.text('Add to watchlist'), findsOneWidget);
      await tester.tap(byId('${WatchlistButton.id}.toggle'));
      await tester.pumpAndSettle();
      expect(api.calls, ['PUT /api/watchlist/7']);
      expect(find.text('On your watchlist'), findsOneWidget);

      await tester.tap(byId('${WatchlistButton.id}.toggle'));
      await tester.pumpAndSettle();
      expect(api.calls.last, 'DELETE /api/watchlist/7');
      expect(find.text('Add to watchlist'), findsOneWidget);
    });

    testWidgets('goes back and tells why when the change fails', (
      tester,
    ) async {
      final api = FakeDiaryApi({
        'PUT /api/watchlist/7': (request) =>
            apiError(429, 'rate_limited', 'Slow down.'),
      });
      await api.pump(
        tester,
        _page(const WatchlistButton(filmId: 7, onWatchlist: false)),
      );

      await tester.tap(byId('${WatchlistButton.id}.toggle'));
      await tester.pumpAndSettle();

      expect(find.text('Add to watchlist'), findsOneWidget);
      expect(
        find.text('Too many changes at once. Wait a moment and try again.'),
        findsOneWidget,
      );
    });
  });

  group('RatingControl', () {
    testWidgets('sets the rating in half stars and removes it', (tester) async {
      final api = FakeDiaryApi({
        'PUT /api/ratings/7': (request) => null,
        'DELETE /api/ratings/7': (request) => null,
      });
      await api.pump(tester, _page(const RatingControl(filmId: 7)));

      expect(find.text('Not rated'), findsOneWidget);
      expect(byId('${RatingControl.id}.value.not-rated'), findsOneWidget);
      await tester.tap(byId('${RatingControl.id}.stars-4-5'));
      await tester.pumpAndSettle();
      expect(api.calls, ['PUT /api/ratings/7']);
      expect(jsonDecode(api.bodies['PUT /api/ratings/7']! as String), {
        'stars': 4.5,
      });
      expect(find.text('Your rating: 4.5'), findsOneWidget);
      expect(byId('${RatingControl.id}.value.stars-4-5'), findsOneWidget);
      expect(byId('${RatingControl.id}.value.not-rated'), findsNothing);

      await tester.tap(byId('${RatingControl.id}.clear'));
      await tester.pumpAndSettle();
      expect(api.calls.last, 'DELETE /api/ratings/7');
      expect(find.text('Not rated'), findsOneWidget);
    });

    testWidgets('keeps the old rating when saving fails', (tester) async {
      final api = FakeDiaryApi({
        'PUT /api/ratings/7': (request) => apiError(500, 'internal', 'Boom.'),
      });
      await api.pump(tester, _page(const RatingControl(filmId: 7, rating: 2)));

      await tester.tap(byId('${RatingControl.id}.stars-5'));
      await tester.pumpAndSettle();

      expect(find.text('Your rating: 2'), findsOneWidget);
      expect(
        find.text("Couldn't save your rating. Try again."),
        findsOneWidget,
      );
    });
  });

  group('FilmActions', () {
    testWidgets("loads the caller's rating and watchlist state", (
      tester,
    ) async {
      final api = FakeDiaryApi({
        'GET /api/profiles/me/films/7': (request) => {
          'viewings': 0,
          'lists': <Object?>[],
          'on_watchlist': true,
          'rating': 3,
          'logged': true,
        },
      });
      await api.pump(tester, _page(const FilmActions(filmId: 7)));

      expect(find.text('On your watchlist'), findsOneWidget);
      expect(find.text('Your rating: 3'), findsOneWidget);
    });

    testWidgets('offers Try again when the state does not load', (
      tester,
    ) async {
      var fail = true;
      final api = FakeDiaryApi({
        'GET /api/profiles/me/films/7': (request) => fail
            ? apiError(500, 'internal', 'Boom.')
            : {
                'viewings': 0,
                'lists': <Object?>[],
                'on_watchlist': false,
                'logged': false,
              },
      });
      await api.pump(tester, _page(const FilmActions(filmId: 7)));

      expect(find.text('Try again'), findsOneWidget);
      fail = false;
      await tester.tap(byId('${FilmActions.id}.retry'));
      await tester.pumpAndSettle();
      expect(find.text('Add to watchlist'), findsOneWidget);
      expect(find.text('Not rated'), findsOneWidget);
    });
  });
}
