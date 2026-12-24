/// API answers for the chat screens, shaped like the DTOs in `contracts/openapi.json`. The
/// signed-in user is ece (`meJson()`); she owns Slow Cinema Club, is a member of Kadıköy
/// Thursday Screenings and talks with deniz.
library;

import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/accounts.dart';
import '../../support/app.dart';

const meId = '0193a5d2-0000-7000-8000-000000000001';

Map<String, Object?> chatUser(
  String id,
  String username, {
  bool verified = false,
}) => {'id': id, 'username': username, 'verified': verified};

final ece = chatUser(meId, 'ece');
final deniz = chatUser('u-deniz', 'deniz', verified: true);
final selin = chatUser('u-selin', 'selin');

Map<String, Object?> myRoom({
  String id = 'r-club',
  String kind = 'private',
  String? name = 'Slow Cinema Club',
  String role = 'owner',
  int members = 3,
  int unread = 0,
  Map<String, Object?>? other,
}) => {
  'id': id,
  'kind': kind,
  'name': name,
  'role': role,
  'members': members,
  'unread': unread,
  'other': ?other,
  'muted': false,
};

final club = myRoom(unread: 2);
final kadikoy = myRoom(
  id: 'r-kadikoy',
  kind: 'public',
  name: 'Kadıköy Thursday Screenings',
  role: 'member',
  members: 64,
);
final withDeniz = myRoom(
  id: 'r-deniz',
  kind: 'direct',
  name: null,
  role: 'member',
  members: 2,
  unread: 1,
  other: deniz,
);

Map<String, Object?> details(
  Map<String, Object?> room, {
  Map<String, Object?>? set,
}) => {
  'id': room['id'],
  'kind': room['kind'],
  'name': room['name'],
  'description': room['kind'] == 'direct'
      ? null
      : 'Long takes, longer conversations.',
  'role': room['role'],
  'members': room['members'],
  'muted': false,
  ...?set,
};

Map<String, Object?> message(
  String id,
  Map<String, Object?> author,
  String body, {
  String room = 'r-club',
  int minute = 0,
  String kind = 'text',
  int? spoilerFilm,
  bool spoiler = false,
  bool marked = false,
  bool fromBlocked = false,
  Map<String, Object?>? card,
}) => {
  'id': id,
  'room': room,
  'author': author,
  'kind': kind,
  'body': kind == 'text' ? body : null,
  'created_at': DateTime(2026, 11, 14, 22, minute).toUtc().toIso8601String(),
  'spoiler': spoiler || spoilerFilm != null ? {'film': spoilerFilm} : null,
  'spoiler_marked': marked,
  'removed': false,
  'card': card,
  if (fromBlocked) 'from_blocked': true,
};

final members = [
  {'user': ece, 'role': 'owner', 'joined_at': '2026-09-02T10:00:00Z'},
  {'user': deniz, 'role': 'moderator', 'joined_at': '2026-09-03T10:00:00Z'},
  {'user': selin, 'role': 'member', 'joined_at': '2026-10-12T10:00:00Z'},
];

Map<String, Object?> invite(String code, {int days = 7}) => {
  'code': code,
  'room': 'r-club',
  'expires_at': DateTime.now()
      .add(Duration(days: days) - const Duration(minutes: 1))
      .toUtc()
      .toIso8601String(),
};

Map<String, Object?> publicRoom(
  String id,
  String name, {
  int members = 64,
  String? description = 'Weekly screening and talk after the credits.',
}) => {
  'id': id,
  'name': name,
  'members': members,
  'description': description,
  'owner': deniz,
};

Map<String, Object?> filmPage(int id, String title) => {
  'film': {
    'id': id,
    'title': title,
    'original_title': title,
    'genres': <String>[],
    'directors': <Object?>[],
    'poster_path': null,
    'release_year': 2023,
    'turkish_date': false,
    'upcoming': false,
  },
};

/// The answers every chat screen asks for, overridden by [extra] (keys `METHOD /path`).
Map<String, Object?> roomAnswers({
  List<Map<String, Object?>>? rooms,
  Map<String, Object?>? room,
  List<Map<String, Object?>> messages = const [],
  List<Map<String, Object?>>? roomMembers,
  Map<String, Object?> extra = const {},
}) {
  final open = room ?? club;
  final base = '/api/rooms/${open['id']}';
  return {
    'GET /api/rooms/mine': rooms ?? [club, kadikoy, withDeniz],
    'GET $base': details(open),
    'GET $base/messages': messages.reversed.toList(),
    'GET $base/members': roomMembers ?? members,
    'POST $base/read': (RequestOptions _) => noContent(),
    ...extra,
  };
}

/// Opens [path] signed in as ece; the API answers from [answers] (a value is JSON with `200`, a
/// `ResponseBody` as it is, a function gets the request), anything else `404`.
Future<TestApp> openChat(
  WidgetTester tester,
  String path,
  Map<String, Object?> answers,
) async {
  final app = await TestApp.pump(
    tester,
    stored: storedTokens,
    handler: (request) {
      if (request.path == '/api/auth/me') return json(200, meJson());
      final key = '${request.method} ${request.path}';
      final answer = answers[key];
      // A function answers each request itself, now or later (a held answer).
      if (answer is FutureOr<ResponseBody> Function(RequestOptions)) {
        return answer(request);
      }
      if (answer is ResponseBody) return answer;
      if (answer != null) return json(200, answer);
      return apiError(404, 'not_found');
    },
  );
  await app.go(tester, path);
  return app;
}

/// Scrolls [finder] into view and taps it.
Future<void> tapOn(WidgetTester tester, Finder finder) async {
  await tester.ensureVisible(finder);
  await tester.pumpAndSettle();
  await tester.tap(finder);
  await tester.pumpAndSettle();
}

Finder textOf(String id) => find.byKey(ValueKey(id));

/// A row of `GET /api/rooms/{id}/removals` (`RemovalView`).
Map<String, Object?> removal(
  Map<String, Object?> user, {
  String removedAt = '2026-11-04T10:00:00Z',
  Map<String, Object?>? by,
  String? byName,
}) => {
  'user': user,
  'removed_at': removedAt,
  'removed_by': by,
  'removed_by_name': byName ?? by?['username'],
};
