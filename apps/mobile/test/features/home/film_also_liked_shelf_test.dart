import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/features/home/film_also_liked_shelf.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../../core/api/fake_http.dart';

Finder byId(String id) => find.byKey(ValueKey(id));

const _pastLives = 666277;
const _shelf = '${ScreenIds.film}.also-liked';

const _aftersun = {
  'directors': <Object?>[],
  'turkish_date': false,
  'platforms': <Object?>[],
  'id': 965150,
  'title': 'Aftersun',
  'release_year': 2022,
  'poster_path': null,
};
const _fallenLeaves = {
  'directors': <Object?>[],
  'turkish_date': false,
  'platforms': <Object?>[],
  'id': 986280,
  'title': 'Fallen Leaves',
  'release_year': 2023,
  'poster_path': null,
};

/// The shelf of Past Lives on a page of its own, behind a router with the film page, and an
/// API that answers its list with [answer].
Future<FakeAdapter> pumpShelf(WidgetTester tester, ResponseBody answer) async {
  final adapter = FakeAdapter(
    (request) =>
        request.path == '/api/recommendations/films/$_pastLives/also-liked'
        ? answer
        : apiError(500, 'internal'),
  );
  final dio = Dio(BaseOptions(baseUrl: 'http://api.test'))
    ..httpClientAdapter = adapter;
  final router = GoRouter(
    routes: [
      GoRoute(
        path: '/',
        builder: (_, _) => const Scaffold(
          body: SingleChildScrollView(
            child: FilmAlsoLikedShelf(filmId: _pastLives),
          ),
        ),
      ),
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

void main() {
  testWidgets(
    'shows what fans of the film also liked, each opening its film page (M-FILM-01, FR-10.2)',
    (tester) async {
      final adapter = await pumpShelf(
        tester,
        json(200, {
          'films': [_aftersun, _fallenLeaves],
        }),
      );

      expect(
        adapter.requests.single.path,
        '/api/recommendations/films/$_pastLives/also-liked',
      );
      expect(byId(_shelf), findsOneWidget);
      expect(find.text('PEOPLE WHO LIKED THIS ALSO LIKED'), findsOneWidget);
      expect(find.bySemanticsLabel('Aftersun (2022)'), findsOneWidget);
      // Each tile carries the film's id, so an acceptance test can open one.
      expect(byId('$_shelf.965150'), findsOneWidget);
      expect(byId('$_shelf.986280'), findsOneWidget);

      // Without a poster the title is also on the tile: tap the one under it.
      await tester.tap(find.text('Fallen Leaves').last);
      await tester.pumpAndSettle();
      expect(find.text('film page 986280'), findsOneWidget);
    },
  );

  testWidgets('an empty list shows no shelf', (tester) async {
    await pumpShelf(tester, json(200, {'films': <Object?>[]}));

    expect(byId(_shelf), findsNothing);
    expect(find.text('PEOPLE WHO LIKED THIS ALSO LIKED'), findsNothing);
  });

  testWidgets(
    'a failed call, an unknown film or an unreadable answer shows no shelf and no error',
    (tester) async {
      for (final answer in [
        apiError(500, 'internal'),
        apiError(404, 'not_found'),
        json(200, {'unexpected': true}),
      ]) {
        await pumpShelf(tester, answer);

        expect(byId(_shelf), findsNothing);
        expect(tester.takeException(), isNull);
      }
    },
  );
}
