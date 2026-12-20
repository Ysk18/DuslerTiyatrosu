import 'dart:io';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/features/catalog/film_screen.dart';
import 'package:solaris/features/catalog/person_screen.dart';
import 'package:solaris/features/catalog/search_screen.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../../core/api/fake_http.dart';

Map<String, Object?> _card(int id, String title, int year) => {
  'directors': <Object?>[],
  'turkish_date': false,
  'platforms': <Object?>[],
  'id': id,
  'title': title,
  'original_title': title,
  'release_year': year,
  'poster_path': null,
  'genres': <String>[],
};

final _ceylan = <String, Object?>{
  'id': 1203,
  'name': 'Nuri Bilge Ceylan',
  'profile_path': '/ceylan.jpg',
  'birthday': '1959-01-26',
  'deathday': null,
  'biography': 'Turkish director, screenwriter and photographer, born in Istanbul in 1959.',
  'directed': [
    _card(1, 'About Dry Grasses', 2023),
    _card(2, 'Winter Sleep', 2014),
    _card(3, 'Climates', 2006),
  ],
  'acted': [
    {'film': _card(3, 'Climates', 2006), 'character': 'Isa'},
  ],
};

Finder byId(String id) => find.byKey(ValueKey(id));

final _page = find.byType(Scrollable).first;

/// The app's catalogue screens behind a router that starts at [location].
Future<FakeAdapter> pumpAt(
  WidgetTester tester,
  String location,
  Handler handler,
) async {
  final adapter = FakeAdapter(handler);
  final dio = Dio(BaseOptions(baseUrl: 'http://api.test'))
    ..httpClientAdapter = adapter;
  final router = GoRouter(
    initialLocation: location,
    routes: [
      GoRoute(path: '/search', builder: (_, _) => const SearchScreen()),
      GoRoute(
        path: '/film/:id',
        builder: (_, state) => FilmScreen(id: state.pathParameters['id']!),
      ),
      GoRoute(
        path: '/person/:id',
        builder: (_, state) => PersonScreen(id: state.pathParameters['id']!),
      ),
    ],
  );
  addTearDown(router.dispose);
  await tester.pumpWidget(
    AppScope(
      session: SessionController(MemoryTokenStore()),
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

Handler _answers(Map<String, Object?> answers) => (request) {
  final query = request.queryParameters.entries
      .map((e) => '${e.key}=${e.value}')
      .join('&');
  final key = query.isEmpty ? request.path : '${request.path}?$query';
  return answers.containsKey(key)
      ? json(200, answers[key]!)
      : apiError(404, 'not_found');
};

void main() {
  testWidgets(
    'M-PERSON-01: the person, roles, dates, biography and filmography (FR-05.4)',
    (tester) async {
      final adapter = await pumpAt(
        tester,
        '/person/1203',
        _answers({'/api/people/1203': _ceylan}),
      );

      expect(byId(ScreenIds.person), findsOneWidget);
      expect(adapter.requests.first.path, '/api/people/1203');
      expect(find.text('NURI BILGE CEYLAN'), findsOneWidget);
      expect(find.text('DIRECTOR'), findsOneWidget);
      expect(find.text('ACTOR'), findsOneWidget);
      expect(find.text('Born 26 Jan 1959'), findsOneWidget);
      expect(find.textContaining('Turkish director'), findsOneWidget);

      expect(find.text('DIRECTED'), findsOneWidget);
      expect(find.text('3 FILMS'), findsOneWidget);
      expect(find.text('About Dry Grasses'), findsOneWidget);
      expect(find.text('2014 · Director'), findsOneWidget);

      await tester.scrollUntilVisible(
        find.text('2006 · Isa'),
        200,
        scrollable: _page,
      );
      expect(find.text('ACTED IN'), findsOneWidget);
      expect(find.text('1 FILM'), findsOneWidget);
      await tester.scrollUntilVisible(
        find.text(
          'This product uses the TMDB API but is not endorsed or certified by TMDB.',
        ),
        200,
        scrollable: _page,
      );
    },
  );

  testWidgets('a film in the filmography opens its page', (tester) async {
    await pumpAt(
      tester,
      '/person/1203',
      _answers({
        '/api/people/1203': _ceylan,
        '/api/films/2': {
          'film': {
            ..._card(2, 'Winter Sleep', 2014),
            'directors': <Object>[],
            'upcoming': false,
          },
          'details': null,
        },
      }),
    );

    await tester.tap(find.text('Winter Sleep'));
    await tester.pumpAndSettle();

    expect(byId(ScreenIds.film), findsOneWidget);
    expect(find.text('WINTER SLEEP'), findsOneWidget);
  });

  testWidgets('a long biography opens with Read more', (tester) async {
    await pumpAt(
      tester,
      '/person/1203',
      _answers({
        '/api/people/1203': {..._ceylan, 'biography': '${'A ' * 400}END'},
      }),
    );

    await tester.tap(byId('${ScreenIds.person}.read-more'));
    await tester.pumpAndSettle();
    expect(find.text('Show less'), findsOneWidget);
  });

  testWidgets('a person who died shows both dates', (tester) async {
    await pumpAt(
      tester,
      '/person/1203',
      _answers({
        '/api/people/1203': {
          ..._ceylan,
          'birthday': '1931-09-09',
          'deathday': '2019-10-15',
        },
      }),
    );

    expect(find.text('9 Sep 1931 – 15 Oct 2019'), findsOneWidget);
  });

  testWidgets('an unknown person shows Nothing here', (tester) async {
    await pumpAt(tester, '/person/1', _answers({}));

    expect(find.text('Nothing here'), findsOneWidget);
  });

  testWidgets('an id that is not a number shows Nothing here without a call', (
    tester,
  ) async {
    final adapter = await pumpAt(tester, '/person/ceylan', _answers({}));

    expect(find.text('Nothing here'), findsOneWidget);
    expect(adapter.requests, isEmpty);
  });

  testWidgets('a failed load offers Try again', (tester) async {
    var fail = true;
    await pumpAt(tester, '/person/1203', (request) {
      if (fail) {
        throw DioException.connectionError(
          requestOptions: request,
          reason: 'down',
          error: const SocketException('down'),
        );
      }
      return _answers({'/api/people/1203': _ceylan})(request);
    });

    expect(find.text("Couldn't load this."), findsOneWidget);
    fail = false;
    await tester.tap(byId('${ScreenIds.person}.try-again'));
    await tester.pumpAndSettle();
    expect(find.text('NURI BILGE CEYLAN'), findsOneWidget);
  });

  testWidgets('the director and the cast on a film page open their pages', (
    tester,
  ) async {
    await pumpAt(
      tester,
      '/film/666277',
      _answers({
        '/api/films/666277': {
          'film': {
            ..._card(666277, 'Past Lives', 2023),
            'directors': [
              {'id': 1203, 'name': 'Nuri Bilge Ceylan'},
            ],
            'upcoming': false,
          },
          'details': {
            'overview': '',
            'cast': [
              {'id': 1203, 'name': 'Greta Lee', 'character': 'Nora'},
            ],
            'platforms': <Object>[],
          },
        },
        '/api/people/1203': _ceylan,
      }),
    );

    await tester.tap(byId('${ScreenIds.film}.director.1203'));
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.person), findsOneWidget);

    await tester.pageBack();
    await tester.pumpAndSettle();
    // The cast is already built below the fold, so bring it into view.
    await tester.ensureVisible(find.text('Greta Lee'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Greta Lee'));
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.person), findsOneWidget);
  });

  testWidgets('people in the search results open their pages', (tester) async {
    await pumpAt(
      tester,
      '/search',
      _answers({
        '/api/people?q=ceylan': [
          {
            'id': 1203,
            'name': 'Nuri Bilge Ceylan',
            'known_for_department': 'Directing',
            'profile_path': null,
          },
        ],
        '/api/films?q=ceylan': {
          'total': 0,
          'films': <Object>[],
          'page': 1,
          'has_more': false,
        },
        '/api/people/1203': _ceylan,
      }),
    );

    await tester.enterText(byId('${ScreenIds.search}.field'), 'ceylan');
    await tester.pump(const Duration(milliseconds: 400));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Nuri Bilge Ceylan'));
    await tester.pumpAndSettle();

    expect(byId(ScreenIds.person), findsOneWidget);
  });

  testWidgets('M-PERSON-01: the films the user watched are marked', (
    tester,
  ) async {
    await pumpAt(
      tester,
      '/person/1203',
      _answers({
        '/api/people/1203': _ceylan,
        '/api/profiles/me/watched?films=1,2,3': {
          'films': [2],
        },
      }),
    );

    expect(find.text("You've watched 1 of their 3 films"), findsOneWidget);
    Finder mark(int id) => find.descendant(
      of: byId('${ScreenIds.person}.directed.$id'),
      matching: find.text('Watched'),
    );
    expect(mark(2), findsOneWidget);
    expect(mark(1), findsNothing);
  });

  testWidgets('a person without stored films says so', (tester) async {
    await pumpAt(
      tester,
      '/person/1203',
      _answers({
        '/api/people/1203': {
          ..._ceylan,
          'directed': <Object>[],
          'acted': <Object>[],
        },
      }),
    );

    expect(
      find.text('No films listed for Nuri Bilge Ceylan yet.'),
      findsOneWidget,
    );
  });
}
