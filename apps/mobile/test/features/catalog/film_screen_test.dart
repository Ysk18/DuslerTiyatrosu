import 'dart:io';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/features/catalog/film_screen.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../../core/api/fake_http.dart';

const _pastLives = {
  'film': {
    'turkish_date': false,
    'platforms': <Object?>[],
    'upcoming': false,
    'id': 666277,
    'title': 'Past Lives',
    'original_title': '패스트 라이브즈',
    'release_year': 2023,
    'runtime_minutes': 106,
    'poster_path': '/poster.jpg',
    'genres': ['Drama', 'Romance'],
    'directors': [
      {'id': 1599133, 'name': 'Celine Song'},
    ],
  },
  'details': {
    'overview':
        'Two childhood friends are separated when one family emigrates.',
    'backdrop_path': '/backdrop.jpg',
    'cast': [
      {
        'id': 1253360,
        'name': 'Greta Lee',
        'character': 'Nora',
        'profile_path': '/greta.jpg',
      },
      {
        'id': 1253361,
        'name': 'Teo Yoo',
        'character': 'Hae Sung',
        'profile_path': null,
      },
    ],
    'platforms': [
      {
        'kinds': ['stream'],
        'key': 'netflix',
        'name': 'Netflix',
        'search_url': 'https://www.netflix.com/search?q=Past%20Lives',
      },
      {
        'kinds': ['stream'],
        'key': 'prime_video',
        'name': 'Prime Video',
        'search_url': 'https://www.primevideo.com/search?phrase=Past%20Lives',
      },
    ],
  },
};

Map<String, Object?> _withDetails(Object? details) => {
  ..._pastLives,
  'details': details,
};

Finder byId(String id) => find.byKey(ValueKey(id));

/// The page's vertical scroll view (the cast row scrolls sideways inside it).
final _page = find.byType(Scrollable).first;

/// The film screen of [id] with an API that answers from [handler]; links go to [opened].
Future<FakeAdapter> pumpFilm(
  WidgetTester tester, {
  required String id,
  required Handler handler,
  List<Uri>? opened,
  SessionController? session,
}) async {
  // The diary parts of the page (film_screen_diary_test.dart) call their own routes; here
  // they get no reviews and no viewer.
  final adapter = FakeAdapter(
    (request) => switch (request.path) {
      '/api/auth/me' => apiError(401, 'unauthorized'),
      final path when path.endsWith('/reviews') => json(200, {
        'total': 0,
        'rating_distribution': <Object?>[],
        'average_rating': null,
        'rating_count': 0,
        'reviews': <Object>[],
        'page': 1,
        'has_more': false,
      }),
      '/api/profiles/me/films/666277' => json(200, {
        'viewings': 0,
        'lists': <Object?>[],
        'on_watchlist': false,
        'rating': null,
        'logged': false,
      }),
      _ => handler(request),
    },
  );
  final dio = Dio(BaseOptions(baseUrl: 'http://api.test'))
    ..httpClientAdapter = adapter;
  await tester.pumpWidget(
    AppScope(
      session: session ?? SessionController(MemoryTokenStore()),
      api: SolarisApi(dio),
      child: MaterialApp(
        theme: SolarisTheme.dark(),
        home: FilmScreen(
          id: id,
          openLink: (uri) async {
            opened?.add(uri);
            return true;
          },
        ),
      ),
    ),
  );
  await tester.pumpAndSettle();
  return adapter;
}

void main() {
  testWidgets(
    'M-FILM-01: the film, its people, facts and the TMDB attribution (FR-05.3)',
    (tester) async {
      final adapter = await pumpFilm(
        tester,
        id: '666277',
        handler: (_) => json(200, _pastLives),
      );

      expect(byId(ScreenIds.film), findsOneWidget);
      expect(adapter.requests.first.path, '/api/films/666277');
      expect(find.text('PAST LIVES'), findsOneWidget);
      expect(find.text('2023 · 1 h 46 min'), findsOneWidget);
      expect(find.text('Celine Song'), findsOneWidget);
      expect(find.text('Drama'), findsOneWidget);
      expect(find.text('Romance'), findsOneWidget);
      expect(
        find.text(
          'Two childhood friends are separated when one family emigrates.',
        ),
        findsOneWidget,
      );

      await tester.scrollUntilVisible(
        find.text('Greta Lee'),
        200,
        scrollable: _page,
      );
      expect(find.text('Nora'), findsOneWidget);
      expect(find.text('Hae Sung'), findsOneWidget);

      await tester.scrollUntilVisible(
        find.text(
          'This product uses the TMDB API but is not endorsed or certified by TMDB.',
        ),
        200,
        scrollable: _page,
      );
    },
  );

  testWidgets(
    'Where to watch lists the platforms and opens their search (FR-05.7, FR-05.9)',
    (tester) async {
      final opened = <Uri>[];
      await pumpFilm(
        tester,
        id: '666277',
        handler: (_) => json(200, _pastLives),
        opened: opened,
      );

      await tester.scrollUntilVisible(
        byId('${ScreenIds.film}.where-to-watch'),
        200,
        scrollable: _page,
      );
      expect(find.text('Turkey'), findsOneWidget);
      expect(find.text('Opens in Netflix'), findsOneWidget);
      expect(find.text('Opens in Prime Video'), findsOneWidget);
      expect(find.text('Where to watch data by JustWatch'), findsOneWidget);

      await tester.tap(byId('${ScreenIds.film}.platform.netflix'));
      await tester.pumpAndSettle();
      expect(opened, [
        Uri.parse('https://www.netflix.com/search?q=Past%20Lives'),
      ]);
    },
  );

  testWidgets(
    "Where to watch follows the account's country, also after it changes (FR-05.10)",
    (tester) async {
      Map<String, Object?> me(String country) => {
        'id': '0190e6c0-0000-7000-8000-000000000001',
        'email': 'ada@solaris.test',
        'username': 'ada',
        'role': 'user',
        'country': country,
        'created_at': '2026-11-01T00:00:00Z',
        'google_linked': false,
        'has_password': true,
        'passkey_count': 0,
      };
      final session = SessionController(
        MemoryTokenStore(const Tokens(accessToken: 'a', refreshToken: 'r')),
      );
      await session.restore();
      session.updateMe(Me.fromJson(me('DE')));
      final adapter = await pumpFilm(
        tester,
        id: '666277',
        session: session,
        handler: (_) => json(200, _pastLives),
      );
      Iterable<Object?> countries() => adapter.requests
          .where((request) => request.path == '/api/films/666277')
          .map((request) => request.queryParameters['country']);

      expect(countries(), ['DE']);
      await tester.scrollUntilVisible(
        byId('${ScreenIds.film}.change-country'),
        200,
        scrollable: _page,
      );
      expect(find.text('Germany'), findsOneWidget);

      session.updateMe(Me.fromJson(me('FR')));
      await tester.pumpAndSettle();

      expect(countries(), ['DE', 'FR']);
      await tester.scrollUntilVisible(
        byId('${ScreenIds.film}.change-country'),
        200,
        scrollable: _page,
      );
      expect(find.text('France'), findsOneWidget);
    },
  );

  testWidgets('Where to watch is hidden without platforms (FR-05.11)', (
    tester,
  ) async {
    final details = Map<String, Object?>.of(
      _pastLives['details']! as Map<String, Object?>,
    )..['platforms'] = <Object>[];
    await pumpFilm(
      tester,
      id: '666277',
      handler: (_) => json(200, _withDetails(details)),
    );

    expect(find.text('PAST LIVES'), findsOneWidget);
    expect(byId('${ScreenIds.film}.where-to-watch'), findsNothing);
  });

  testWidgets(
    'without details the basics show with a notice (FR-05.14, NFR-21)',
    (tester) async {
      await pumpFilm(
        tester,
        id: '666277',
        handler: (_) => json(200, _withDetails(null)),
      );

      expect(find.text('PAST LIVES'), findsOneWidget);
      expect(find.text('2023 · 1 h 46 min'), findsOneWidget);
      expect(
        find.text(
          "The overview, cast and where to watch can't be loaded right now. Try again later.",
        ),
        findsOneWidget,
      );
      expect(byId('${ScreenIds.film}.where-to-watch'), findsNothing);
      expect(find.text('Greta Lee'), findsNothing);
    },
  );

  testWidgets('an unknown film shows Nothing here (UC-05.1 E2)', (
    tester,
  ) async {
    await pumpFilm(tester, id: '1', handler: (_) => apiError(404, 'not_found'));

    expect(find.text('Nothing here'), findsOneWidget);
  });

  testWidgets('an id that is not a number shows Nothing here without a call', (
    tester,
  ) async {
    final adapter = await pumpFilm(
      tester,
      id: 'past-lives',
      handler: (_) => json(200, _pastLives),
    );

    expect(find.text('Nothing here'), findsOneWidget);
    expect(adapter.requests, isEmpty);
  });

  testWidgets('a failed load offers Try again, which loads the film', (
    tester,
  ) async {
    var calls = 0;
    await pumpFilm(
      tester,
      id: '666277',
      handler: (request) {
        calls++;
        if (calls == 1) {
          throw DioException.connectionError(
            requestOptions: request,
            reason: 'down',
            error: const SocketException('down'),
          );
        }
        return json(200, _pastLives);
      },
    );

    expect(find.text("Couldn't load this."), findsOneWidget);
    await tester.tap(byId('${ScreenIds.film}.try-again'));
    await tester.pumpAndSettle();
    expect(find.text('PAST LIVES'), findsOneWidget);
  });

  group('People who liked this also liked (FR-10.2)', () {
    const alsoLiked = '/api/recommendations/films/666277/also-liked';
    const shelf = '${ScreenIds.film}.also-liked';
    const attribution =
        'This product uses the TMDB API but is not endorsed or certified by TMDB.';

    testWidgets('sits after the reviews, above the TMDB attribution', (
      tester,
    ) async {
      await pumpFilm(
        tester,
        id: '666277',
        handler: (request) => request.path == alsoLiked
            ? json(200, {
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
              })
            : json(200, _pastLives),
      );

      await tester.scrollUntilVisible(
        find.text(attribution),
        200,
        scrollable: _page,
      );
      expect(byId(shelf), findsOneWidget);
      expect(byId('$shelf.965150'), findsOneWidget);
      // Full width like Home's shelves, and the attribution stays last (FR-05.3, NFR-28).
      final shelfBox = tester.getRect(byId(shelf));
      expect(shelfBox.left, 0);
      expect(
        tester.getRect(byId('${ScreenIds.film}.cast.1253360')).top,
        lessThan(shelfBox.top),
      );
      expect(
        tester.getTopLeft(find.text(attribution)).dy,
        greaterThan(shelfBox.bottom),
      );
    });

    testWidgets('the film shows without it when the call fails', (
      tester,
    ) async {
      final adapter = await pumpFilm(
        tester,
        id: '666277',
        handler: (request) => request.path == alsoLiked
            ? apiError(500, 'internal')
            : json(200, _pastLives),
      );

      expect(find.text('PAST LIVES'), findsOneWidget);
      expect(adapter.requests.map((r) => r.path), contains(alsoLiked));
      await tester.scrollUntilVisible(
        find.text(attribution),
        200,
        scrollable: _page,
      );
      expect(byId(shelf), findsNothing);
      expect(tester.takeException(), isNull);
    });
  });
}
