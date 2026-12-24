/// API answers for the social screens (twins, verified account, notifications), shaped like
/// the DTOs in `contracts/openapi.json`.
library;

import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/accounts.dart';
import '../../support/app.dart';

const deniz = '0190e6c0-0000-7000-8000-0000000000d1';
const mert = '0190e6c0-0000-7000-8000-0000000000d2';
const selin = '0190e6c0-0000-7000-8000-0000000000d3';
const club = '0190e6c0-0000-7000-8000-0000000000d4';

Map<String, Object?> user(
  String id,
  String username, {
  bool verified = false,
}) => {'id': id, 'username': username, 'verified': verified};

Map<String, Object?> film(int id, String title) => {
  'id': id,
  'title': title,
  'poster_path': null,
  'release_year': 2023,
};

Map<String, Object?> twin({
  String id = deniz,
  String username = 'deniz',
  bool verified = false,
  int percent = 87,
  String relation = 'none',
  int shared = 4,
}) => {
  'user': user(id, username, verified: verified),
  'match_percent': percent,
  'relation': relation,
  'shared_favorites': [
    film(666277, 'Past Lives'),
    film(976893, 'Perfect Days'),
  ],
  'shared_favorites_count': shared,
};

Map<String, Object?> twinList([List<Map<String, Object?>>? twins]) => {
  'status': 'ready',
  'ratings_needed': 0,
  'twins':
      twins ??
      [
        twin(),
        twin(
          id: club,
          username: 'kadikoyfilmclub',
          verified: true,
          percent: 81,
          relation: 'matched',
          shared: 2,
        ),
        twin(
          id: mert,
          username: 'mert',
          percent: 79,
          relation: 'request_received',
        ),
      ],
};

Map<String, Object?> twinDetail({
  bool hidden = false,
  String relation = 'none',
}) => {
  'user': user(deniz, 'deniz'),
  'match_percent': 87,
  'relation': relation,
  'shared_favorites': hidden ? [] : [film(666277, 'Past Lives')],
  'loved_unseen': hidden ? [] : [film(1001, 'Cure')],
  'films_hidden': hidden,
};

String hoursAgo(int hours) =>
    DateTime.now().toUtc().subtract(Duration(hours: hours)).toIso8601String();

Map<String, Object?> requests({bool empty = false}) => {
  'received': empty
      ? []
      : [
          {'user': user(mert, 'mert'), 'sent_at': hoursAgo(2)},
        ],
  'sent': empty
      ? []
      : [
          {'user': user(selin, 'selin'), 'sent_at': hoursAgo(72)},
        ],
};

Map<String, Object?> matches() => {
  'matches': [
    {
      'user': user(club, 'kadikoyfilmclub', verified: true),
      'matched_at': hoursAgo(30),
    },
  ],
};

Map<String, Object?> forYou({int ratings = 3}) => {
  'source': 'popular',
  'reason': 'too_few_ratings',
  'ratings': ratings,
  'ratings_needed': 10 - ratings,
  'films': [
    {
      'id': 496243,
      'title': 'Parasite',
      'poster_path': null,
      'release_year': 2019,
    },
    {'id': 194, 'title': 'Amélie', 'poster_path': null, 'release_year': 2001},
  ],
};

/// The three lists the twins screen reads.
Map<String, Object?> twinsAnswers({Object? twins, Object? requestsAnswer}) => {
  'GET /api/matches/twins': twins ?? twinList(),
  'GET /api/matches/requests': requestsAnswer ?? requests(),
  'GET /api/matches': matches(),
};

Map<String, Object?> application({
  String status = 'pending',
  String? rejection,
  String? revocation,
}) => {
  'id': '0190e6c0-0000-7000-8000-0000000000a1',
  'account_type': 'film_club',
  'description':
      'We run weekly screenings and discussions in Kadıköy since 2017.',
  'link': 'https://kadikoyfilmclub.org',
  'status': status,
  'created_at': '2026-11-13T10:00:00Z',
  'decided_at': status == 'pending' ? null : '2026-11-15T09:00:00Z',
  'rejection_reason': rejection,
  'revocation_reason': revocation,
  'revoked_at': revocation == null ? null : '2026-12-01T09:00:00Z',
};

Map<String, Object?> notice({
  required String id,
  required String kind,
  required String text,
  Map<String, Object?>? actor,
  String targetKind = 'user',
  String targetId = 'target-1',
  String? room,
  int? film,
  bool read = false,
  Duration ago = const Duration(minutes: 5),
  List<Map<String, Object?>>? parts,
  String? poster,
}) => {
  'id': id,
  'kind': kind,
  'text': text,
  'parts':
      parts ??
      [
        {'text': text, 'strong': false},
      ],
  'poster_path': poster,
  'actor': actor,
  'target_kind': targetKind,
  'target_id': targetId,
  'room': room,
  'count': 1,
  'read': read,
  'time': DateTime.now().toUtc().subtract(ago).toIso8601String(),
  // ignore: use_null_aware_elements
  if (film != null) 'film': film,
};

Map<String, Object?> page(
  List<Map<String, Object?>> items, {
  int unread = 0,
  int page = 1,
  bool more = false,
}) => {'items': items, 'page': page, 'has_more': more, 'unread': unread};

/// The signed-in app on [path]; [answers] by `"METHOD /path"`, anything else 404.
Future<TestApp> openSocial(
  WidgetTester tester,
  String path,
  Map<String, Object?> Function(RequestOptions request) answers, {
  bool notifications = false,
}) async {
  final app = await TestApp.pump(
    tester,
    stored: storedTokens,
    notifications: notifications,
    handler: (request) {
      if (request.path == '/api/auth/me') return json(200, meJson());
      final query = request.queryParameters.isEmpty
          ? ''
          : '?${Uri(queryParameters: request.queryParameters.map((k, v) => MapEntry(k, '$v'))).query}';
      final routes = answers(request);
      final key = '${request.method} ${request.path}';
      final answer = routes['$key$query'] ?? routes[key];
      if (answer is ResponseBody) return answer;
      if (answer is FutureOr<ResponseBody> Function(RequestOptions)) {
        return answer(request);
      }
      if (answer != null) return json(200, answer);
      return apiError(404, 'not_found');
    },
  );
  await app.go(tester, path);
  return app;
}

/// Scrolls [finder] into view, then taps it.
Future<void> tapOn(WidgetTester tester, Finder finder) async {
  await tester.ensureVisible(finder);
  await tester.pumpAndSettle();
  await tester.tap(finder);
  await tester.pumpAndSettle();
}
