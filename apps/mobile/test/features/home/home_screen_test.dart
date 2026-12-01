import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/features/home/home_screen.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../../core/api/fake_http.dart';

Finder byId(String id) => find.byKey(ValueKey(id));

const _inception = {
  'id': 27205,
  'title': 'Inception',
  'release_year': 2010,
  'poster_path': '/inception.jpg',
};
const _interstellar = {
  'id': 157336,
  'title': 'Interstellar',
  'release_year': 2014,
  'poster_path': null,
};

/// Shows Home with an API that answers `GET /api/recommendations/for-you` with [answer].
Future<FakeAdapter> pumpHome(WidgetTester tester, ResponseBody answer) async {
  final adapter = FakeAdapter(
    (request) => request.path == '/api/recommendations/for-you'
        ? answer
        : apiError(404, 'not_found'),
  );
  final dio = Dio(BaseOptions(baseUrl: 'http://solaris.test'))
    ..httpClientAdapter = adapter;
  await tester.pumpWidget(
    AppScope(
      session: SessionController(MemoryTokenStore(null)),
      api: SolarisApi(dio),
      child: MaterialApp(theme: SolarisTheme.dark(), home: const HomeScreen()),
    ),
  );
  await tester.pumpAndSettle();
  return adapter;
}

void main() {
  const forYou = '${ScreenIds.home}.for-you';

  testWidgets('enough ratings: For you with the films not watched yet', (
    tester,
  ) async {
    await pumpHome(
      tester,
      json(200, {
        'source': 'personal',
        'reason': null,
        'films': [_inception, _interstellar],
      }),
    );

    expect(byId(ScreenIds.home), findsOneWidget);
    expect(byId(forYou), findsOneWidget);
    expect(find.text('For you'), findsOneWidget);
    expect(find.text('Not watched yet'), findsOneWidget);
    // Posters are labelled with title and year; a film without a poster shows its title.
    expect(find.bySemanticsLabel('Inception (2010)'), findsOneWidget);
    expect(find.bySemanticsLabel('Interstellar (2014)'), findsOneWidget);
    expect(byId('$forYou.hint'), findsNothing);
  });

  testWidgets('too few ratings: Popular on Solaris with the hint to rate', (
    tester,
  ) async {
    await pumpHome(
      tester,
      json(200, {
        'source': 'popular',
        'reason': 'too_few_ratings',
        'films': [_inception],
      }),
    );

    expect(find.text('Popular on Solaris'), findsOneWidget);
    expect(find.text('For you'), findsNothing);
    expect(
      find.text('Rate a few more films and this becomes For you.'),
      findsOneWidget,
    );
  });

  testWidgets('engine unavailable: popular films without the hint', (
    tester,
  ) async {
    await pumpHome(
      tester,
      json(200, {
        'source': 'popular',
        'reason': 'unavailable',
        'films': [_inception],
      }),
    );

    expect(find.text('Popular on Solaris'), findsOneWidget);
    expect(byId('$forYou.hint'), findsNothing);
  });

  testWidgets('an empty list shows no shelf', (tester) async {
    final adapter = await pumpHome(
      tester,
      json(200, {
        'source': 'popular',
        'reason': 'unavailable',
        'films': <Object?>[],
      }),
    );

    expect(adapter.requests, hasLength(1));
    expect(byId(forYou), findsNothing);
  });

  testWidgets('a failed list says so', (tester) async {
    await pumpHome(tester, apiError(500, 'internal'));

    expect(
      find.text('Something went wrong. Please try again in a moment.'),
      findsOneWidget,
    );
  });

  testWidgets('Home keeps the bell', (tester) async {
    await pumpHome(
      tester,
      json(200, {
        'source': 'popular',
        'reason': 'unavailable',
        'films': <Object?>[],
      }),
    );

    expect(byId('${ScreenIds.home}.bell'), findsOneWidget);
  });
}
