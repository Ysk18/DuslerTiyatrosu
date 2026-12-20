import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/features/home/home_screen.dart';
import 'package:solaris/features/screenings/screenings_parts.dart'
    show screeningsClock;
import 'package:solaris/theme/solaris_theme.dart';

import '../../core/api/fake_http.dart';
import '../screenings/harness.dart' show festivalEvent;

Finder byId(String id) => find.byKey(ValueKey(id));

const _cure = {
  'directors': <Object?>[],
  'turkish_date': false,
  'platforms': <Object?>[],
  'id': 36095,
  'title': 'Cure',
  'release_year': 1997,
  'poster_path': '/cure.jpg',
  'predicted_rating': 4.6,
};
const _yiYi = {
  'directors': <Object?>[],
  'turkish_date': false,
  'platforms': <Object?>[],
  'id': 25538,
  'title': 'Yi Yi',
  'release_year': 2000,
  'poster_path': null,
  'predicted_rating': 4.5,
};
Map<String, Object?> _popular(Map<String, Object?> film) => {
  ...film,
  'predicted_rating': null,
};

const _noLikedFilm = {'film': null, 'films': <Object?>[]};

Map<String, Object?> _forYou({
  String source = 'personal',
  String? reason,
  int ratings = 212,
  int needed = 0,
  List<Object?> films = const [_cure, _yiYi],
}) => {
  'source': source,
  'reason': reason,
  'ratings': ratings,
  'ratings_needed': needed,
  'films': films,
};

/// Shows Home with an API that answers For you with [forYou] and the liked film with [liked].
Future<FakeAdapter> pumpHome(
  WidgetTester tester,
  ResponseBody forYou, {
  ResponseBody? liked,
  ResponseBody? tickets,
}) async {
  final adapter = FakeAdapter(
    (request) => switch (request.path) {
      '/api/recommendations/for-you' => forYou,
      '/api/recommendations/because-you-liked' =>
        liked ?? json(200, _noLikedFilm),
      '/api/film-events/tickets' => tickets ?? json(200, <Object?>[]),
      _ => apiError(404, 'not_found'),
    },
  );
  final dio = Dio(BaseOptions(baseUrl: 'http://solaris.test'))
    ..httpClientAdapter = adapter;
  final router = GoRouter(
    routes: [
      GoRoute(path: '/', builder: (_, _) => const HomeScreen()),
      GoRoute(
        path: '/film/:id',
        builder: (_, state) =>
            Scaffold(body: Text('film page ${state.pathParameters['id']}')),
      ),
    ],
  );
  addTearDown(router.dispose);
  await tester.pumpWidget(
    AppScope(
      session: SessionController(MemoryTokenStore(null)),
      api: SolarisApi(dio),
      child: MaterialApp.router(
        theme: SolarisTheme.dark(),
        routerConfig: router,
      ),
    ),
  );
  await tester.pumpAndSettle();
  return adapter;
}

void main() {
  const forYou = '${ScreenIds.home}.for-you';
  const alsoLiked = '${ScreenIds.home}.also-liked';

  testWidgets('Home is titled Solaris and keeps the bell (M-HOME-01)', (
    tester,
  ) async {
    await pumpHome(tester, json(200, _forYou()));

    expect(byId(ScreenIds.home), findsOneWidget);
    expect(find.text('SOLARIS'), findsOneWidget);
    expect(byId('${ScreenIds.home}.bell'), findsOneWidget);
  });

  testWidgets('a ticket card comes first, above For you (FR-14.4, M-HOME-01)', (
    tester,
  ) async {
    screeningsClock = () => DateTime.utc(2026, 12, 1, 12);
    addTearDown(() => screeningsClock = DateTime.now);

    await pumpHome(
      tester,
      json(200, _forYou()),
      tickets: json(200, [festivalEvent()]),
    );

    final ticket = byId('C-TICKET-CARD.e-atlas');
    expect(ticket, findsOneWidget);
    expect(
      tester.getTopLeft(ticket).dy,
      lessThan(tester.getTopLeft(byId(forYou)).dy),
    );
  });

  testWidgets('enough ratings: For you, based on the count, with predictions', (
    tester,
  ) async {
    await pumpHome(tester, json(200, _forYou()));

    expect(byId(forYou), findsOneWidget);
    expect(find.text('FOR YOU'), findsOneWidget);
    expect(find.text('BASED ON 212 RATINGS'), findsOneWidget);
    expect(find.text('FOR YOU 4.6★'), findsOneWidget);
    expect(find.text('FOR YOU 4.5★'), findsOneWidget);
    // Each poster tells title, year and the prediction in words; a film without a poster too.
    expect(
      find.bySemanticsLabel('Cure (1997), your predicted rating 4.6 stars'),
      findsOneWidget,
    );
    expect(
      find.bySemanticsLabel('Yi Yi (2000), your predicted rating 4.5 stars'),
      findsOneWidget,
    );
    expect(byId('$forYou.hint'), findsNothing);
  });

  testWidgets('one rating reads in the singular', (tester) async {
    await pumpHome(tester, json(200, _forYou(ratings: 1, films: [_cure])));

    expect(find.text('BASED ON 1 RATING'), findsOneWidget);
  });

  testWidgets(
    'too few ratings: Popular on Solaris says how many more to rate',
    (tester) async {
      await pumpHome(
        tester,
        json(
          200,
          _forYou(
            source: 'popular',
            reason: 'too_few_ratings',
            ratings: 3,
            needed: 7,
            films: [_popular(_cure)],
          ),
        ),
      );

      expect(find.text('POPULAR ON SOLARIS'), findsOneWidget);
      expect(find.text('FOR YOU'), findsNothing);
      expect(find.textContaining('BASED ON'), findsNothing);
      expect(find.textContaining('★'), findsNothing);
      expect(byId('$forYou.hint'), findsOneWidget);
      expect(
        find.text('Rate 7 more films and this becomes For you.'),
        findsOneWidget,
      );
    },
  );

  testWidgets('one film to go reads in the singular', (tester) async {
    await pumpHome(
      tester,
      json(
        200,
        _forYou(
          source: 'popular',
          reason: 'too_few_ratings',
          ratings: 9,
          needed: 1,
          films: [_popular(_cure)],
        ),
      ),
    );

    expect(
      find.text('Rate 1 more film and this becomes For you.'),
      findsOneWidget,
    );
  });

  testWidgets('engine unavailable: popular films without the hint', (
    tester,
  ) async {
    await pumpHome(
      tester,
      json(
        200,
        _forYou(
          source: 'popular',
          reason: 'unavailable',
          ratings: 40,
          films: [_popular(_cure)],
        ),
      ),
    );

    expect(find.text('POPULAR ON SOLARIS'), findsOneWidget);
    expect(byId('$forYou.hint'), findsNothing);
  });

  testWidgets('an empty list shows no shelf', (tester) async {
    await pumpHome(
      tester,
      json(200, _forYou(source: 'popular', reason: 'unavailable', films: [])),
    );

    expect(byId(forYou), findsNothing);
  });

  testWidgets('a failed list says so', (tester) async {
    await pumpHome(tester, apiError(500, 'internal'));

    expect(
      find.text('Something went wrong. Please try again in a moment.'),
      findsOneWidget,
    );
  });

  testWidgets(
    'an answer the client cannot read: the same message, no also-liked',
    (tester) async {
      await pumpHome(
        tester,
        json(200, {'unexpected': true}),
        liked: json(200, {'unexpected': true}),
      );

      expect(
        find.text('Something went wrong. Please try again in a moment.'),
        findsOneWidget,
      );
      expect(byId(alsoLiked), findsNothing);
      expect(tester.takeException(), isNull);
    },
  );

  testWidgets('People who liked X also liked, under For you', (tester) async {
    await pumpHome(
      tester,
      json(200, _forYou()),
      liked: json(200, {
        'film': {
          'directors': <Object?>[],
          'turkish_date': false,
          'platforms': <Object?>[],
          'id': 666277,
          'title': 'Past Lives',
          'release_year': 2023,
          'poster_path': null,
        },
        'films': [
          {
            'directors': <Object?>[],
            'turkish_date': false,
            'platforms': <Object?>[],
            'id': 965150,
            'title': 'Aftersun',
            'release_year': 2022,
            'poster_path': null,
          },
        ],
      }),
    );

    expect(byId(alsoLiked), findsOneWidget);
    expect(find.text('PEOPLE WHO LIKED PAST LIVES ALSO LIKED'), findsOneWidget);
    expect(find.bySemanticsLabel('Aftersun (2022)'), findsOneWidget);
    // The liked film is the title, not a tile.
    expect(find.bySemanticsLabel(RegExp('^Past Lives')), findsNothing);

    // Every film opens its page, the liked one from the title (UI-002).
    for (final (tile, film) in [
      (byId('$forYou.36095'), 36095),
      (byId('$alsoLiked.965150'), 965150),
      (find.text('PEOPLE WHO LIKED PAST LIVES ALSO LIKED'), 666277),
    ]) {
      await tester.tap(tile);
      await tester.pumpAndSettle();
      expect(find.text('film page $film'), findsOneWidget);
      await tester.binding.handlePopRoute();
      await tester.pumpAndSettle();
    }
  });

  testWidgets('no liked film, or a failed request: no also-liked shelf', (
    tester,
  ) async {
    await pumpHome(tester, json(200, _forYou()));
    expect(byId(alsoLiked), findsNothing);

    await pumpHome(
      tester,
      json(200, _forYou()),
      liked: apiError(500, 'internal'),
    );
    expect(byId(alsoLiked), findsNothing);
    expect(find.textContaining('Something went wrong'), findsNothing);
  });
}
