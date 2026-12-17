import 'dart:async';
import 'dart:typed_data';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/accounts.dart';
import '../../support/app.dart';

export '../../support/accounts.dart';
export '../../support/app.dart';
export '../../support/safety.dart';

typedef Answer = FutureOr<ResponseBody> Function(RequestOptions request);

/// The signed-in user of these tests (`meJson`).
const me = 'ece';
const meId = '0193a5d2-0000-7000-8000-000000000001';
const denizId = '0193a5d2-0000-7000-8000-000000000002';

/// A word longer than any line (the layout must wrap or cut it, never overflow).
const longWord =
    'Supercalifragilisticexpialidociouslyunbreakablewordwithoutspaces';

Map<String, Object?> film(int id, String title, {int? year = 2016}) => {
  'id': id,
  'title': title,
  'release_year': year,
  'poster_path': null,
  'directors': <Object?>[],
  'turkish_date': false,
};

Map<String, Object?> catalogFilm(int id, String title, {int? year = 2016}) => {
  'id': id,
  'title': title,
  'original_title': title,
  'release_year': year,
  'poster_path': null,
  'genres': <Object?>[],
  'directors': <Object?>[],
};

final arrival = film(329865, 'Arrival');
final interstellar = film(157336, 'Interstellar', year: 2014);
final inception = film(27205, 'Inception', year: 2010);
final pastLives = film(666277, 'Past Lives', year: 2023);
final aftersun = film(965150, 'Aftersun', year: 2022);

Map<String, Object?> lobby({
  String username = me,
  String id = meId,
  String? name = 'Ece Yılmaz',
  String? bio = 'Slow cinema and loud musicals.',
  List<Map<String, Object?>>? favorites,
  bool verified = false,
  String? photo,
  Map<String, Object?>? sections,
}) => {
  'id': id,
  'username': username,
  'display_name': name,
  'bio': bio,
  'favorites': favorites ?? [arrival, interstellar, inception, pastLives],
  'photo_version': photo,
  'verified': verified,
  'sections': sections ?? allSections,
};

/// Every section of a cinema visible (the owner, or a visitor the levels let in).
const allSections = <String, Object?>{
  'diary': true,
  'reviews': true,
  'lists': true,
  'watchlist': true,
  'stats': true,
};

Map<String, Object?> watchlistPage(List<Map<String, Object?>> films) => {
  'films': films,
  'has_more': false,
  'page': 1,
  'total': films.length,
};

Map<String, Object?> shelvesPage(List<Map<String, Object?>> films) => {
  'films': [
    for (final f in films)
      {'film': f, 'last_watched': '2026-11-13', 'rating': 4.0},
  ],
  'has_more': false,
  'page': 1,
  'total': films.length,
};

Map<String, Object?> listSummary(
  String id,
  String title, {
  int count = 2,
  List<Map<String, Object?>>? preview,
}) => {
  'id': id,
  'title': title,
  'description': null,
  'film_count': count,
  'preview': preview ?? [arrival, interstellar],
};

Map<String, Object?> listsPage(List<Map<String, Object?>> lists) => {
  'lists': lists,
  'has_more': false,
  'page': 1,
  'total': lists.length,
};

Map<String, Object?> listDto(
  String id,
  String title, {
  String username = me,
  String? ownerId,
  String? description,
  List<Map<String, Object?>>? films,
  bool hasMore = false,
}) => {
  'id': id,
  'title': title,
  'description': description,
  'username': username,
  'owner': {
    'id': ownerId ?? (username == me ? meId : denizId),
    'username': username,
    'verified': false,
  },
  'updated_at': '2026-11-13T10:00:00Z',
  'films': films ?? [interstellar, inception],
  'has_more': hasMore,
  'page': 1,
};

Map<String, Object?> entry(
  String id,
  Map<String, Object?> film, {
  String watchedOn = '2026-11-13',
  num? rating = 4,
  bool rewatch = false,
  String? review,
  bool spoiler = false,
}) => {
  'id': id,
  'film': film,
  'watched_on': watchedOn,
  'rating': rating,
  'rewatch': rewatch,
  'review': review == null
      ? null
      : {'id': 'r-$id', 'text': review, 'spoiler': spoiler},
};

Map<String, Object?> diaryPage(List<Map<String, Object?>> entries) => {
  'entries': entries,
  'has_more': false,
  'page': 1,
  'total': entries.length,
};

Map<String, Object?> userCard(String id, String username) => {
  'id': id,
  'username': username,
  'verified': false,
};

Map<String, Object?> twin({int percent = 87, String relation = 'none'}) => {
  'user': userCard(denizId, 'deniz'),
  'match_percent': percent,
  'relation': relation,
  'films_hidden': false,
  'loved_unseen': <Object?>[],
  'shared_favorites': <Object?>[],
};

/// The routes of a cinema for [username]: lobby, watchlist, shelves and lists.
Map<String, Answer> cinemaRoutes({
  String username = me,
  Map<String, Object?>? lobbyJson,
  Answer? watchlist,
  Answer? shelves,
  Answer? lists,
}) => {
  'GET /api/profiles/$username': (_) => json(200, lobbyJson ?? lobby()),
  'GET /api/profiles/$username/watchlist':
      watchlist ?? (_) => json(200, watchlistPage([arrival, aftersun])),
  'GET /api/profiles/$username/shelves':
      shelves ?? (_) => json(200, shelvesPage([arrival, interstellar])),
  'GET /api/profiles/$username/lists':
      lists ?? (_) => json(200, listsPage([listSummary('l1', 'Rainy day')])),
};

/// A phone screen for one test (390 x 844 logical pixels).
void phone(WidgetTester tester, {Size size = const Size(390, 844)}) {
  tester.view.physicalSize = size * tester.view.devicePixelRatio;
  addTearDown(tester.view.resetPhysicalSize);
}

/// Whether [finder]'s widget is inside the screen without scrolling.
bool onScreen(WidgetTester tester, Finder finder) {
  final rect = tester.getRect(finder);
  final size = tester.view.physicalSize / tester.view.devicePixelRatio;
  return rect.top >= 0 &&
      rect.bottom <= size.height &&
      rect.left >= 0 &&
      rect.right <= size.width;
}

/// A tiny PNG's first bytes (the type check reads only the start).
final pngBytes = Uint8List.fromList([
  0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, //
  ...List.filled(64, 0),
]);

/// Finds the semantics node with [label].
Finder bySemantics(String label) => find.bySemanticsLabel(label);

/// Taps the widget with [text].
Future<void> tapText(WidgetTester tester, String text) async {
  await tester.ensureVisible(find.text(text).first);
  await tester.pumpAndSettle();
  await tester.tap(find.text(text).first);
  await tester.pumpAndSettle();
}

/// The text field's current text.
String fieldText(WidgetTester tester, String id) => tester
    .widget<EditableText>(
      find.descendant(of: byId(id), matching: find.byType(EditableText)),
    )
    .controller
    .text;

/// `GET /api/auth/me` for another account (the router's session restore).
Answer meAs(String username) =>
    (_) => json(200, meJson(username: username));
