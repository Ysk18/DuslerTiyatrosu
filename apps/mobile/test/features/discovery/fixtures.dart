/// API answers for the discovery screens, shaped like the DTOs in `contracts/openapi.json`.
library;

import 'package:dio/dio.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/screen_ids.dart';

import '../../support/accounts.dart';
import '../../support/app.dart';

Map<String, Object?> filmPage({
  int id = 27205,
  String title = 'Inception',
  bool details = true,
  List<Map<String, Object?>>? platforms,
  String? releaseDate,
  bool turkishDate = false,
  bool upcoming = false,
}) => {
  'film': {
    'id': id,
    'title': title,
    'original_title': title,
    'poster_path': null,
    'release_year': 2010,
    'runtime_minutes': 148,
    'genres': ['Science Fiction', 'Action'],
    'directors': [
      {'id': 525, 'name': 'Christopher Nolan'},
    ],
    'release_date': releaseDate,
    'turkish_date': turkishDate,
    'upcoming': upcoming,
  },
  'details': details
      ? {
          'backdrop_path': null,
          'overview': 'A thief who steals corporate secrets through dreams.',
          'directors': <Object?>[],
          'cast': [
            {
              'id': 6193,
              'name': 'Leonardo DiCaprio',
              'character': 'Cobb',
              'profile_path': null,
            },
          ],
          'platforms':
              platforms ??
              [
                {
                  'key': 'mubi',
                  'name': 'MUBI',
                  'search_url': 'https://mubi.com/search?q=Inception',
                  'kinds': <Object?>[],
                },
              ],
        }
      : null,
};

Map<String, Object?> filmState({
  bool logged = false,
  bool onWatchlist = false,
  num? rating,
  int viewings = 0,
  String? lastWatched,
  String? lastEntryId,
  List<String> lists = const [],
}) => {
  'logged': logged,
  'on_watchlist': onWatchlist,
  'rating': rating,
  'viewings': viewings,
  'last_watched': lastWatched,
  'last_entry_id': lastEntryId,
  'lists': lists,
};

Map<String, Object?> review({
  String id = 'rv-1',
  String username = 'deniz',
  String text = 'Dreams inside dreams, and every one of them earns its place.',
  bool spoiler = false,
  num? rating = 4.5,
  String? authorId,
  String? displayName,
  bool verified = false,
  String? photoVersion,
}) => {
  'id': id,
  'username': username,
  'photo_version': photoVersion,
  'text': text,
  'spoiler': spoiler,
  'rating': rating,
  'rewatch': false,
  'watched_on': '2026-11-10',
  'author_id': authorId ?? 'u-$username',
  'display_name': displayName,
  'verified': verified,
};

Map<String, Object?> reviews(
  List<Map<String, Object?>> items, {
  num? average = 4.1,
  int count = 12,
  List<Map<String, Object?>>? distribution,
}) => {
  'reviews': items,
  'average_rating': average,
  'rating_count': count,
  'rating_distribution': distribution ?? <Object?>[],
  'has_more': false,
  'page': 1,
};

Map<String, Object?> card(
  int id,
  String title, {
  int? year = 2010,
  List<Map<String, Object?>> directors = const [],
}) => {
  'id': id,
  'title': title,
  'original_title': title,
  'poster_path': null,
  'release_year': year,
  'genres': ['Drama'],
  'directors': directors,
};

Map<String, Object?> personPage({
  String biography = 'British-American director.',
}) => {
  'id': 525,
  'name': 'Christopher Nolan',
  'profile_path': null,
  'biography': biography,
  'birthday': '1970-07-30',
  'deathday': null,
  'directed': [
    card(27205, 'Inception'),
    card(157336, 'Interstellar', year: 2014),
  ],
  'acted': [
    {'film': card(27205, 'Inception'), 'character': 'Himself'},
  ],
};

Map<String, Object?> upcoming(
  List<Map<String, Object?>> films, {
  bool hasMore = false,
}) => {'films': films, 'has_more': hasMore, 'page': 1};

Map<String, Object?> upcomingFilm(
  int id,
  String title,
  String date, {
  bool turkish = true,
  List<String> genres = const ['Drama'],
  String? poster = '/poster.jpg',
}) => {
  'id': id,
  'title': title,
  'original_title': title,
  'poster_path': poster,
  'release_date': date,
  'turkish_date': turkish,
  'genres': genres,
};

Map<String, Object?> forYou({
  String source = 'personal',
  int ratings = 30,
  int needed = 0,
  String? reason,
}) => {
  'films': [
    {
      'id': 27205,
      'title': 'Inception',
      'poster_path': null,
      'release_year': 2010,
      'predicted_rating': 4.2,
      'directors': <Object?>[],
    },
  ],
  'ratings': ratings,
  'ratings_needed': needed,
  'reason': reason,
  'source': source,
};

/// The signed-in app on [path], with every other call answering 404.
Future<TestApp> openAt(
  WidgetTester tester,
  String path,
  Map<String, Object?> Function(RequestOptions request) answers, {
  String username = 'ece',
}) async {
  final app = await TestApp.pump(
    tester,
    stored: storedTokens,
    handler: (request) {
      if (request.path == '/api/auth/me') {
        return json(200, meJson(username: username));
      }
      final key = '${request.method} ${request.path}';
      final answer = answers(request)[key];
      if (answer is ResponseBody) return answer;
      if (answer != null) return json(200, answer);
      return apiError(404, 'not_found');
    },
  );
  await app.go(tester, path);
  return app;
}

/// The film page's root.
final filmRoot = byId(ScreenIds.film);

/// The screen's vertical scroll view (not a shelf or a chip row).
final vertical = find
    .byWidgetPredicate(
      (widget) =>
          widget is Scrollable && widget.axisDirection == AxisDirection.down,
      description: 'vertical scrollable',
    )
    .first;

/// Scrolls [finder] into view, then taps it.
Future<void> tapVisible(WidgetTester tester, Finder finder) async {
  await tester.ensureVisible(finder);
  await tester.pumpAndSettle();
  await tester.tap(finder);
  await tester.pumpAndSettle();
}
