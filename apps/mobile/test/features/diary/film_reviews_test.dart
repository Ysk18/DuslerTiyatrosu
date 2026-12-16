import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/features/diary/film_reviews.dart';

import '../../core/api/fake_http.dart';
import 'fake_diary_api.dart';

const _id = FilmReviews.id;

Widget _page({ValueChanged<String>? onOpenCinema}) => Scaffold(
  body: SingleChildScrollView(
    child: FilmReviews(filmId: 603, onOpenCinema: onOpenCinema),
  ),
);

FakeDiaryApi _api(FakeRoute reviews, {String user = 'ada'}) => FakeDiaryApi({
  'GET /api/auth/me': (request) => me(user),
  'GET /api/films/603/reviews': reviews,
});

void main() {
  testWidgets('shows the Solaris average and the reviews', (tester) async {
    final api = _api(
      (request) => reviewsPage(
        [
          filmReview(
            'r1',
            'deniz',
            text: 'Still holds up.',
            rating: 4.5,
            watchedOn: '2026-11-05',
            rewatch: true,
          ),
          // A hidden diary: no date, rating or rewatch mark.
          filmReview('r2', 'mert', text: 'Bullet time!'),
        ],
        average: 4.25,
        count: 1234,
      ),
    );
    await api.pump(tester, _page());

    expect(byId(_id), findsOneWidget);
    expect(find.text('Solaris average'.toUpperCase()), findsOneWidget);
    expect(find.text('4.25'), findsOneWidget);
    expect(byId('$_id.average'), findsOneWidget);
    expect(find.text('1,234 ratings'), findsOneWidget);
    expect(find.text('deniz'), findsOneWidget);
    expect(find.text('★★★★½'), findsOneWidget);
    expect(find.text('Watched 5 Nov 2026'), findsOneWidget);
    expect(find.text('Rewatch'), findsOneWidget);
    expect(find.text('Still holds up.'), findsOneWidget);
    expect(find.text('mert'), findsOneWidget);
    expect(find.text('Bullet time!'), findsOneWidget);
    expect(find.textContaining('Watched'), findsOneWidget);
    expect(find.text('Your review'), findsNothing);
  });

  testWidgets('says when there are no ratings or reviews yet', (tester) async {
    final api = _api((request) => reviewsPage([]));
    await api.pump(tester, _page());

    expect(find.text('No ratings yet'), findsOneWidget);
    expect(byId('$_id.average'), findsNothing);
    expect(find.text('No reviews yet'), findsOneWidget);
    expect(find.text('Log the film and write the first one.'), findsOneWidget);
  });

  testWidgets('a single rating reads in the singular', (tester) async {
    final api = _api((request) => reviewsPage([], average: 3, count: 1));
    await api.pump(tester, _page());

    expect(find.text('3'), findsOneWidget);
    expect(find.text('1 rating'), findsOneWidget);
  });

  testWidgets('veils a spoiler review until shown', (tester) async {
    final api = _api(
      (request) => reviewsPage([
        filmReview('r1', 'deniz', text: 'Neo is the One.', spoiler: true),
      ]),
    );
    await api.pump(tester, _page());

    expect(find.text('Neo is the One.'), findsNothing);
    await tester.tap(byId('$_id.review-r1.show-spoiler'));
    await tester.pumpAndSettle();
    expect(find.text('Neo is the One.'), findsOneWidget);
  });

  testWidgets("marks the viewer's own review and links to the diary", (
    tester,
  ) async {
    final api = _api(
      (request) => request.path.contains('diary')
          ? null
          : reviewsPage([filmReview('r1', 'Ada', watchedOn: '2026-11-05')]),
    );
    api.routes['GET /api/profiles/ada/diary'] = (request) => diaryPage([]);
    await api.pump(tester, _page());

    expect(find.text('Your review'), findsOneWidget);
    await tester.tap(byId('$_id.review-r1.edit-in-diary'));
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.diary), findsOneWidget);
  });

  testWidgets(
    "another user's review has a ⋯ with Report review (M-FILM-01.review-menu)",
    (tester) async {
      final api = _api(
        (request) => reviewsPage([
          filmReview('r1', 'Ada', text: 'Mine.'),
          filmReview('r2', 'mert', text: 'Bullet time!'),
        ]),
      );
      await api.pump(tester, _page());

      // Never on my own review (design E6).
      expect(byId('$_id.review-r1.more'), findsNothing);
      await tester.tap(byId('$_id.review-r2.more'));
      await tester.pumpAndSettle();
      expect(byId('$_id.review-r2.more.report'), findsOneWidget);
      expect(find.text('Report review'), findsOneWidget);

      await tester.tap(byId('$_id.review-r2.more.report'));
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.reportSheet), findsOneWidget);
      expect(find.text('Review by @mert'), findsOneWidget);
    },
  );

  testWidgets('no review gets a ⋯ while the viewer is unknown', (tester) async {
    final api = _api(
      (request) =>
          reviewsPage([filmReview('r2', 'mert', text: 'Bullet time!')]),
    );
    api.routes.remove('GET /api/auth/me');
    await api.pump(tester, _page());

    expect(find.text('Bullet time!'), findsOneWidget);
    expect(byId('$_id.review-r2.more'), findsNothing);
  });

  testWidgets("opens the author's cinema", (tester) async {
    String? opened;
    final api = _api((request) => reviewsPage([filmReview('r1', 'deniz')]));
    await api.pump(tester, _page(onOpenCinema: (name) => opened = name));

    await tester.tap(byId('$_id.review-r1.author'));
    expect(opened, 'deniz');
  });

  testWidgets('loads more reviews', (tester) async {
    final api = _api(
      (request) => request.queryParameters['page'] == 2
          ? reviewsPage([filmReview('r2', 'mert')], page: 2)
          : reviewsPage([filmReview('r1', 'deniz')], hasMore: true),
    );
    await api.pump(tester, _page());

    await tester.tap(byId('$_id.load-more'));
    await tester.pumpAndSettle();

    expect(find.text('deniz'), findsOneWidget);
    expect(find.text('mert'), findsOneWidget);
    expect(byId('$_id.load-more'), findsNothing);
  });

  testWidgets('a hidden film has no reviews to show', (tester) async {
    final api = FakeDiaryApi({'GET /api/auth/me': (request) => me('ada')});
    await api.pump(tester, _page());

    expect(
      find.text('Reviews are not available for this film.'),
      findsOneWidget,
    );
  });

  testWidgets('offers Try again when the reviews do not load', (tester) async {
    var fail = true;
    final api = _api(
      (request) => fail
          ? apiError(500, 'internal', 'Boom.')
          : reviewsPage([filmReview('r1', 'deniz')]),
    );
    await api.pump(tester, _page());

    expect(
      find.text("Couldn't load this. Check your connection."),
      findsOneWidget,
    );
    fail = false;
    await tester.tap(byId('$_id.retry'));
    await tester.pumpAndSettle();
    expect(find.text('deniz'), findsOneWidget);
  });

  testWidgets('fits a small phone with large text', (tester) async {
    final api = _api(
      (request) => reviewsPage(
        [
          filmReview(
            'r1',
            'a_very_long_username_indeed',
            text: 'word ' * 200,
            rating: 4.5,
            watchedOn: '2026-11-05',
            rewatch: true,
          ),
        ],
        average: 4.5,
        count: 1234567,
      ),
      user: 'a_very_long_username_indeed',
    );
    await api.pump(tester, _page(), textScale: 1.3);

    expect(tester.takeException(), isNull);
  });
}
