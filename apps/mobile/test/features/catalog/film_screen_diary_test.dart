import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/routes.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/features/catalog/film_screen.dart';
import 'package:solaris/features/diary/film_actions.dart';
import 'package:solaris/features/diary/film_reviews.dart';
import 'package:solaris/features/diary/log_film_screen.dart';
import 'package:solaris/features/profile/add_to_list_sheet.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../../core/api/fake_http.dart';
import '../diary/fake_diary_api.dart';

// The diary parts of the film page (M-FILM-01, WBS-8.3): the signed-in viewer's rating,
// watchlist button and "Log this film", and everyone's Solaris average and reviews.

const _filmId = 666277;

final _film = {
  'film': {
    'id': _filmId,
    'title': 'Past Lives',
    'original_title': 'Past Lives',
    'release_year': 2023,
    'runtime_minutes': 106,
    'poster_path': null,
    'genres': ['Drama'],
    'directors': <Object>[],
  },
  'details': null,
};

/// The page's vertical scroll view.
final _page = find.byType(Scrollable).first;

FakeDiaryApi _api({
  FakeRoute? reviews,
  FakeRoute? state,
  Map<String, Object>? upcoming,
}) => FakeDiaryApi({
  'GET /api/films/$_filmId': (request) => {..._film, 'upcoming': upcoming},
  'GET /api/auth/me': (request) => me('ada'),
  'GET /api/profiles/me/films/$_filmId':
      state ??
      (request) => {'on_watchlist': true, 'rating': 4, 'logged': false},
  'GET /api/films/$_filmId/reviews':
      reviews ??
      (request) => reviewsPage(
        [filmReview('r1', 'deniz', text: 'Quietly devastating.', rating: 5)],
        average: 4.5,
        count: 12,
      ),
  'POST /api/diary': (request) => {'id': 'e1'},
});

/// The film page inside a router, as in the app: the Log screen and a cinema stand-in.
Future<void> _pump(
  WidgetTester tester,
  FakeDiaryApi api, {
  bool signedIn = true,
  double textScale = 1,
}) async {
  tester.view.physicalSize =
      const Size(360, 800) * tester.view.devicePixelRatio;
  addTearDown(tester.view.reset);
  final session = SessionController(
    MemoryTokenStore(
      signedIn ? const Tokens(accessToken: 'a', refreshToken: 'r') : null,
    ),
  );
  await session.restore();
  final router = GoRouter(
    initialLocation: Routes.filmOf(_filmId),
    routes: [
      GoRoute(
        path: Routes.film,
        builder: (context, state) =>
            FilmScreen(id: state.pathParameters['id'] ?? ''),
      ),
      GoRoute(
        path: Routes.logFilm,
        builder: (context, state) => LogFilmScreen(
          film: state.extra is FilmCardDto ? state.extra! as FilmCardDto : null,
          today: () => DateTime(2026, 12, 4),
        ),
      ),
      GoRoute(
        path: '/u/:username',
        builder: (context, state) =>
            Scaffold(body: Text('cinema ${state.pathParameters['username']}')),
      ),
    ],
  );
  addTearDown(router.dispose);
  await tester.pumpWidget(
    AppScope(
      session: session,
      api: api.api,
      child: MaterialApp.router(
        theme: SolarisTheme.dark(),
        routerConfig: router,
        builder: (context, child) => MediaQuery(
          data: MediaQuery.of(context)
              .copyWith(textScaler: TextScaler.linear(textScale)),
          child: child!,
        ),
      ),
    ),
  );
  await tester.pumpAndSettle();
}

Future<void> _scrollTo(WidgetTester tester, Finder finder) =>
    tester.scrollUntilVisible(finder, 200, scrollable: _page);

void main() {
  testWidgets(
    'without a backdrop, Log this film is on the first screen of a small phone',
    (tester) async {
      await _pump(tester, _api());

      // _pump shows 360 x 800; the smallest supported phone is 740 high.
      expect(
        tester.getBottomLeft(byId('${ScreenIds.film}.log-film')).dy,
        lessThan(740),
      );
      // No empty band above the poster either.
      expect(
        tester.getTopLeft(byId('${ScreenIds.film}.title')).dy,
        lessThan(260),
      );
    },
  );

  testWidgets(
    'a signed-in viewer sees their rating, watchlist button and Log this film',
    (tester) async {
      final api = _api();
      await _pump(tester, api, textScale: 1.3);

      expect(byId(ScreenIds.film), findsOneWidget);
      expect(byId(FilmActions.id), findsOneWidget);
      expect(find.text('On your watchlist'), findsOneWidget);
      expect(find.text('Your rating: 4'), findsOneWidget);
      expect(byId('${ScreenIds.film}.log-film'), findsOneWidget);
      expect(api.calls, contains('GET /api/profiles/me/films/$_filmId'));
      expect(tester.takeException(), isNull);
    },
  );

  testWidgets('Add to list opens the sheet of my lists (M-LISTS-01)', (
    tester,
  ) async {
    final api = _api()
      ..routes['GET /api/profiles/ada/lists'] = (request) => {
        'lists': [
          {
            'id': 'l-1',
            'title': 'Rainy Sunday',
            'description': null,
            'film_count': 24,
            'preview': <Object>[],
          },
        ],
        'page': 1,
        'has_more': false,
      };
    await _pump(tester, api);

    await _scrollTo(tester, byId(AddToListButton.id));
    await tester.tap(byId(AddToListButton.id));
    await tester.pumpAndSettle();
    await tester.runAsync(() => Future<void>.delayed(Duration.zero));
    await tester.pumpAndSettle();

    expect(byId(ScreenIds.addToList), findsOneWidget);
    expect(find.text('Rainy Sunday'), findsOneWidget);
  });

  testWidgets('rating the film from its page saves the rating', (tester) async {
    final api = _api()..routes['PUT /api/ratings/$_filmId'] = (request) => null;
    await _pump(tester, api);

    await tester.tap(byId('${RatingControl.id}.stars-3'));
    await tester.pumpAndSettle();

    expect(jsonDecode(api.bodies['PUT /api/ratings/$_filmId']! as String), {
      'stars': 3,
    });
    expect(find.text('Your rating: 3'), findsOneWidget);
  });

  testWidgets(
    'Log this film opens Log a film with the film chosen; saving refreshes the page',
    (tester) async {
      final api = _api();
      await _pump(tester, api);

      await tester.tap(byId('${ScreenIds.film}.log-film'));
      await tester.pumpAndSettle();

      expect(byId(ScreenIds.logFilm), findsOneWidget);
      expect(find.text('Past Lives · 2023'), findsOneWidget);
      expect(byId('${ScreenIds.logFilm}.search'), findsNothing);

      await tester.ensureVisible(byId('${ScreenIds.logFilm}.save'));
      await tester.tap(byId('${ScreenIds.logFilm}.save'));
      await tester.pumpAndSettle();

      expect(
        (jsonDecode(api.bodies['POST /api/diary']! as String)
            as Map)['film_id'],
        _filmId,
      );
      expect(byId(ScreenIds.logFilm), findsNothing);
      expect(byId(ScreenIds.film), findsOneWidget);
      // The rating and the reviews are loaded again, as the log may have changed them. The
      // third state read is Log a film's own, which pre-selects Rewatch for a logged film.
      expect(
        api.calls.where((c) => c == 'GET /api/profiles/me/films/$_filmId'),
        hasLength(3),
      );
      expect(
        api.calls.where((c) => c == 'GET /api/films/$_filmId/reviews'),
        hasLength(2),
      );
    },
  );

  testWidgets('closing Log a film without saving loads nothing again', (
    tester,
  ) async {
    final api = _api();
    await _pump(tester, api);

    await tester.tap(byId('${ScreenIds.film}.log-film'));
    await tester.pumpAndSettle();
    await tester.tap(byId('${ScreenIds.logFilm}.close'));
    await tester.pumpAndSettle();

    expect(byId(ScreenIds.film), findsOneWidget);
    // The page's first read and Log a film's Rewatch check; the page reads nothing again.
    expect(
      api.calls.where((c) => c == 'GET /api/profiles/me/films/$_filmId'),
      hasLength(2),
    );
  });

  testWidgets(
    'shows the Solaris average and the reviews; an author opens their cinema',
    (tester) async {
      final api = _api();
      await _pump(tester, api);

      await _scrollTo(tester, byId(FilmReviews.id));
      await _scrollTo(tester, find.text('Quietly devastating.'));
      expect(find.text('4.5'), findsOneWidget);
      expect(find.text('12 ratings'), findsOneWidget);

      await tester.ensureVisible(byId('${FilmReviews.id}.review-r1.author'));
      await tester.pumpAndSettle();
      await tester.tap(byId('${FilmReviews.id}.review-r1.author'));
      await tester.pumpAndSettle();

      expect(find.text('cinema deniz'), findsOneWidget);
    },
  );

  testWidgets('no reviews yet says so', (tester) async {
    final api = _api(reviews: (request) => reviewsPage([]));
    await _pump(tester, api);

    await _scrollTo(tester, find.text('No reviews yet'));
    expect(find.text('No ratings yet'), findsOneWidget);
  });

  testWidgets('reviews that fail to load offer Try again', (tester) async {
    var fail = true;
    final api = _api(
      reviews: (request) => fail
          ? apiError(500, 'internal', 'Boom.')
          : reviewsPage([filmReview('r1', 'deniz', text: 'Back again.')]),
    );
    await _pump(tester, api);

    await _scrollTo(tester, byId('${FilmReviews.id}.retry'));
    fail = false;
    await tester.ensureVisible(byId('${FilmReviews.id}.retry'));
    await tester.pumpAndSettle();
    await tester.tap(byId('${FilmReviews.id}.retry'));
    await tester.pumpAndSettle();
    await _scrollTo(tester, find.text('Back again.'));
  });

  testWidgets(
    'without a session the page shows the reviews but no diary actions',
    (tester) async {
      final api = _api();
      await _pump(tester, api, signedIn: false);

      expect(byId(FilmActions.id), findsNothing);
      expect(byId('${ScreenIds.film}.log-film'), findsNothing);
      expect(api.calls, isNot(contains('GET /api/profiles/me/films/$_filmId')));
      await _scrollTo(tester, find.text('Quietly devastating.'));
    },
  );

  testWidgets('a film that is not found calls no diary route', (tester) async {
    final api = FakeDiaryApi({
      'GET /api/films/$_filmId': (request) =>
          apiError(404, 'not_found', 'Not found.'),
    });
    await _pump(tester, api);

    expect(find.text('Nothing here'), findsOneWidget);
    // The account is read for its country (FR-05.10).
    expect(api.calls, ['GET /api/auth/me', 'GET /api/films/$_filmId']);
  });

  testWidgets('a film that is not out has its date and only the watchlist', (
    tester,
  ) async {
    await _pump(
      tester,
      _api(
        state: (request) => {'on_watchlist': false, 'logged': false},
        reviews: (request) => reviewsPage([]),
        upcoming: {
          'release_date': '2027-01-30',
          'turkish_date': true,
          'released': false,
        },
      ),
    );

    expect(byId('${ScreenIds.film}.release'), findsOneWidget);
    expect(find.text('Releases in Turkey on Sat 30 Jan 2027'), findsOneWidget);
    expect(byId('${ScreenIds.film}.log-film'), findsNothing);
    expect(byId('C-RATING-CONTROL'), findsNothing);
    expect(byId(AddToListButton.id), findsNothing);
    expect(
      find.ancestor(
        of: find.text('Add to watchlist'),
        matching: find.byWidgetPredicate((widget) => widget is FilledButton),
      ),
      findsOneWidget,
    );
    final empty = find.text('Reviews can be written once it is out.');
    await _scrollTo(tester, empty);
    expect(empty, findsOneWidget);
  });

  testWidgets('a film that is out abroad can be logged before Turkey', (
    tester,
  ) async {
    await _pump(
      tester,
      _api(
        upcoming: {
          'release_date': '2027-01-30',
          'turkish_date': true,
          'released': true,
        },
      ),
    );

    expect(byId('${ScreenIds.film}.release'), findsOneWidget);
    expect(byId('${ScreenIds.film}.log-film'), findsOneWidget);
    expect(byId('C-RATING-CONTROL'), findsOneWidget);
  });
}
