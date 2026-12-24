@Tags(['visual'])
library;

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/core/session/google_auth.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/features/discovery/coming_soon_screen.dart';
import 'package:solaris/features/discovery/film_screen.dart';
import 'package:solaris/features/discovery/home_screen.dart';
import 'package:solaris/features/discovery/person_screen.dart';
import 'package:solaris/features/discovery/search_screen.dart';

import '../../core/api/fake_http.dart';
import '../../support/accounts.dart';
import '../../visual/visual_harness.dart';
import 'fixtures.dart';

/// The discovery screens at the design's phone sizes, with the API answering from the
/// fixtures (no network: posters show their placeholders). Shots go to
/// `$VISUAL_OUT/discovery-<screen>-<width>.png`.
Widget _scoped(Widget screen, Map<String, Object?> answers) {
  final session = SessionController(MemoryTokenStore())
    ..updateMe(Me.fromJson(meJson()));
  final dio = Dio(BaseOptions(baseUrl: 'http://api.test'))
    ..httpClientAdapter = FakeAdapter((request) {
      final answer = answers['${request.method} ${request.path}'];
      if (answer is ResponseBody) return answer;
      if (answer != null) return json(200, answer);
      return apiError(404, 'not_found');
    });
  return AppScope(
    session: session,
    api: SolarisApi(dio),
    google: const NoGoogle(),
    child: screen,
  );
}

final _upcoming = upcoming([
  upcomingFilm(9100001, 'The Lantern Keeper', '2026-11-27'),
  upcomingFilm(9100002, 'Paper Comets', '2026-12-04', turkish: false),
  upcomingFilm(9100003, 'Harbour of Echoes', '2026-12-12'),
]);

final Map<String, Object?> _answers = {
  'GET /api/films/27205': filmPage(),
  'GET /api/profiles/me/films/27205': filmState(rating: 4.5, logged: true),
  'GET /api/films/27205/reviews': reviews([
    review(),
    review(id: 'rv-2', username: 'selin', spoiler: true),
    review(
      id: 'rv-3',
      username: 'ece',
      text:
          'Supercalifragilisticexpialidociousreviewwordx and a longer review '
          'that clamps to four lines with Read more under it, so the card stays short '
          'and the page keeps its rhythm.',
    ),
  ]),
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
  'GET /api/people/525': personPage(
    biography:
        'Christopher Nolan is a British-American filmmaker known for '
        'large-scale, cerebral films. He came up through small independent films '
        'he wrote, shot and edited himself before Memento.',
  ),
  'GET /api/genres': [
    {'id': 18, 'name': 'Drama'},
    {'id': 35, 'name': 'Comedy'},
    {'id': 53, 'name': 'Thriller'},
    {'id': 878, 'name': 'Science Fiction'},
  ],
  'GET /api/films': {
    'films': [
      card(27205, 'Inception'),
      card(157336, 'Interstellar', year: 2014),
      card(1, 'Supercalifragilisticexpialidociousfilmsxx', year: 1999),
    ],
    'total': 3,
    'has_more': false,
    'page': 1,
  },
  'GET /api/people': [
    {
      'id': 525,
      'name': 'Christopher Nolan',
      'profile_path': null,
      'known_for_department': 'Directing',
    },
  ],
  'GET /api/releases/upcoming': _upcoming,
  'GET /api/rooms/mine': <Object>[],
  'GET /api/film-events/tickets': <Object>[],
  'GET /api/matches/requests': {
    'received': [
      {
        'sent_at': '2026-11-13T10:00:00Z',
        'user': {'id': 'u-2', 'username': 'deniz', 'verified': false},
      },
    ],
    'sent': <Object>[],
  },
  'GET /api/matches/twins': {
    'status': 'too_few_ratings',
    'ratings_needed': 7,
    'twins': <Object>[],
  },
  'GET /api/recommendations/for-you': forYou(
    source: 'popular',
    ratings: 3,
    needed: 7,
    reason: 'too_few_ratings',
  ),
};

void main() {
  final screens = <String, Widget Function()>{
    'film': () => const FilmScreen(filmId: 27205),
    'person': () => const PersonScreen(personId: 525),
    'search': () => const SearchScreen(),
    'search-results': () => const SearchScreen(query: 'inception'),
    'soon': () => const ComingSoonScreen(),
    'home': () => const HomeScreen(),
  };
  for (final MapEntry(key: name, value: build) in screens.entries) {
    for (final MapEntry(key: width, value: size) in phoneSizes.entries) {
      testWidgets('discovery $name at $width', (tester) async {
        await shoot(
          tester,
          _scoped(build(), _answers),
          'discovery-$name-$width',
          size: size,
          settle: const Duration(seconds: 2),
        );
        expect(tester.takeException(), isNull);
      });
    }
  }

  // A tablet: the body is centred at 600 dp (UI-067), Coming soon has more columns (UI-118).
  for (final name in const ['soon', 'home', 'film']) {
    testWidgets('discovery $name at tablet', (tester) async {
      await shoot(
        tester,
        _scoped(screens[name]!(), _answers),
        'discovery-$name-tablet-800',
        size: const Size(800, 1280),
        settle: const Duration(seconds: 2),
      );
      expect(tester.takeException(), isNull);
    });
  }

  // M-SEARCH-01 Filters with the catalogue's 19 genres: Show films pinned (UI-054, RR-083).
  for (final MapEntry(key: width, value: size) in phoneSizes.entries) {
    testWidgets('discovery filters at $width', (tester) async {
      final answers = {
        ..._answers,
        'GET /api/genres': [
          for (final (i, name) in const [
            'Action',
            'Adventure',
            'Animation',
            'Comedy',
            'Crime',
            'Documentary',
            'Drama',
            'Family',
            'Fantasy',
            'History',
            'Horror',
            'Music',
            'Mystery',
            'Romance',
            'Science Fiction',
            'TV Movie',
            'Thriller',
            'War',
            'Western',
          ].indexed)
            {'id': i + 1, 'name': name},
        ],
      };
      await shoot(
        tester,
        const SearchScreen(query: 'inception'),
        'discovery-filters-$width',
        size: size,
        settle: const Duration(seconds: 2),
        around: (app) => _scoped(app, answers),
        then: () async {
          await tester.tap(find.byKey(const ValueKey('M-SEARCH-02.filters')));
          await tester.pumpAndSettle();
          await tester.tap(
            find.byKey(const ValueKey('M-SEARCH-01.year-mode')).first,
          );
          await tester.pumpAndSettle();
        },
      );
      expect(tester.takeException(), isNull);
    });
  }
}
