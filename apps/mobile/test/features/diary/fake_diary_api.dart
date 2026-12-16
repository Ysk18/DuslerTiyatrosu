import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../../core/api/fake_http.dart';

/// Answers `"<METHOD> <path>"` with a JSON body (`201` for a POST, else `200`), a
/// [ResponseBody], or `null` for `204`.
typedef FakeRoute = Object? Function(RequestOptions request);

/// A fake Solaris API for the diary screens: every call is recorded as `"<METHOD> <path>"` (with
/// the query, if any, in [queries]), and an unknown call answers `404 not_found`.
class FakeDiaryApi {
  FakeDiaryApi([Map<String, FakeRoute>? routes]) : routes = routes ?? {};

  final Map<String, FakeRoute> routes;
  final calls = <String>[];
  final queries = <Map<String, dynamic>>[];
  final bodies = <String, Object?>{};

  late final _adapter = FakeAdapter((request) {
    final key = '${request.method} ${request.path}';
    calls.add(key);
    queries.add(request.queryParameters);
    bodies[key] = request.data;
    final route = routes[key];
    if (route == null) return apiError(404, 'not_found', 'Not found.');
    final answer = route(request);
    if (answer is ResponseBody) return answer;
    if (answer == null) return ResponseBody.fromString('', 204);
    return json(request.method == 'POST' ? 201 : 200, answer);
  });

  SolarisApi get api {
    final dio = Dio(BaseOptions(baseUrl: 'http://solaris.test'));
    dio.httpClientAdapter = _adapter;
    return SolarisApi(dio);
  }

  /// Shows [screen] with this API, as the app does (theme, `AppScope`).
  Future<void> pump(
    WidgetTester tester,
    Widget screen, {
    Size size = const Size(360, 800),
    double textScale = 1,
  }) async {
    tester.view.physicalSize = size * tester.view.devicePixelRatio;
    addTearDown(tester.view.reset);
    await tester.pumpWidget(
      AppScope(
        session: SessionController(MemoryTokenStore(null)),
        api: api,
        child: MaterialApp(
          theme: SolarisTheme.dark(),
          builder: (context, child) => MediaQuery(
            data: MediaQuery.of(context)
                .copyWith(textScaler: TextScaler.linear(textScale)),
            child: child!,
          ),
          home: screen,
        ),
      ),
    );
    await tester.pumpAndSettle();
  }
}

Finder byId(String id) => find.byKey(ValueKey(id));

Map<String, Object?> film(int id, String title, [int? year]) => {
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

Map<String, Object?> filmPage(List<Map<String, Object?>> films) => {
  'total': 0,
  'films': films,
  'has_more': false,
  'page': 1,
};

Map<String, Object?> me(String username) => {
  'country': 'TR',
  'created_at': '2026-01-01T00:00:00Z',
  'email': '$username@example.com',
  'google_linked': false,
  'has_password': true,
  'id': 'u-$username',
  'passkey_count': 0,
  'role': 'user',
  'username': username,
};

Map<String, Object?> entry(
  String id, {
  int filmId = 603,
  String title = 'The Matrix',
  int? year = 1999,
  String watchedOn = '2026-12-02',
  num? rating,
  bool rewatch = false,
  String? review,
  bool spoiler = false,
}) => {
  'id': id,
  'film': {
    'directors': <Object?>[],
    'turkish_date': false,
    'platforms': <Object?>[],
    'id': filmId,
    'title': title,
    'release_year': year,
    'poster_path': null,
  },
  'watched_on': watchedOn,
  'rating': rating,
  'rewatch': rewatch,
  'review': review == null
      ? null
      : {'id': 'r-$id', 'text': review, 'spoiler': spoiler},
};

Map<String, Object?> diaryPage(
  List<Map<String, Object?>> entries, {
  int page = 1,
  bool hasMore = false,
}) => {'total': 0, 'entries': entries, 'has_more': hasMore, 'page': page};

Map<String, Object?> yearStats(
  int year, {
  int films = 0,
  int viewings = 0,
  int minutes = 0,
  int withoutRuntime = 0,
  Map<int, int> months = const {},
  Map<double, int> ratings = const {},
  int unrated = 0,
  List<(String, int)> genres = const [],
  List<(String, int)> directors = const [],
}) => {
  'year': year,
  'films': films,
  'viewings': viewings,
  'minutes_watched': minutes,
  'viewings_without_runtime': withoutRuntime,
  'per_month': [
    for (var month = 1; month <= 12; month++)
      {'month': month, 'viewings': months[month] ?? 0},
  ],
  'ratings': [
    for (var step = 1; step <= 10; step++)
      {'stars': step / 2, 'films': ratings[step / 2] ?? 0},
  ],
  'unrated_films': unrated,
  'genres': [
    for (final (name, count) in genres) {'name': name, 'films': count},
  ],
  'directors': [
    for (final (index, (name, count)) in directors.indexed)
      {'id': index + 1, 'name': name, 'films': count},
  ],
};

Map<String, Object?> filmReview(
  String id,
  String username, {
  String text = 'A fine film.',
  bool spoiler = false,
  num? rating,
  String? watchedOn,
  bool? rewatch,
}) => {
  'author_id': 'u-author',
  'verified': false,
  'id': id,
  'username': username,
  'text': text,
  'spoiler': spoiler,
  'rating': rating,
  'watched_on': watchedOn,
  'rewatch': rewatch,
};

Map<String, Object?> reviewsPage(
  List<Map<String, Object?>> reviews, {
  num? average,
  int count = 0,
  int page = 1,
  bool hasMore = false,
}) => {
  'total': 0,
  'rating_distribution': <Object?>[],
  'average_rating': average,
  'rating_count': count,
  'reviews': reviews,
  'page': page,
  'has_more': hasMore,
};
