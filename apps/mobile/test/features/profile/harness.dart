import 'dart:convert';
import 'dart:typed_data';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/routes.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/features/profile/my_cinema_screen.dart';
import 'package:solaris/features/profile/profile_routes.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../../core/api/fake_http.dart';

export 'package:dio/dio.dart' show ResponseBody;

Finder byId(String id) => find.byKey(ValueKey(id));

/// A fake API by "METHOD /path"; each entry is a list of answers used in turn (the last one
/// repeats). Unknown routes answer `404`, as a hidden profile section does.
class FakeApi {
  FakeApi(this.routes);

  final Map<String, List<ResponseBody Function()>> routes;

  /// Every request as "METHOD /path?query", in order.
  final requests = <String>[];
  final bodies = <String, Object?>{};
  final _used = <String, int>{};

  ResponseBody answer(RequestOptions request) {
    final key = '${request.method} ${request.uri.path}';
    requests.add(request.uri.hasQuery ? '$key?${request.uri.query}' : key);
    final data = request.data;
    bodies[key] = data is String && data.isNotEmpty ? jsonDecode(data) : data;
    final answers = routes[key];
    if (answers == null) return apiError(404, 'not_found', 'Not found.');
    final index = _used[key] ?? 0;
    _used[key] = index + 1;
    return answers[index < answers.length ? index : answers.length - 1]();
  }
}

ResponseBody Function() ok(Object body, [int status = 200]) =>
    () => json(status, body);
ResponseBody Function() noContent() =>
    () => ResponseBody.fromString('', 204);
ResponseBody Function() refused(int status, String code, String message) =>
    () => apiError(status, code, message);
ResponseBody Function() bytes(List<int> data, String type) =>
    () => ResponseBody.fromBytes(
      Uint8List.fromList(data),
      200,
      headers: {
        Headers.contentTypeHeader: [type],
      },
    );

/// Shows the profile screens at [location] over [api].
Future<void> pumpAt(WidgetTester tester, String location, FakeApi api) async {
  final dio = Dio(BaseOptions(baseUrl: 'http://solaris.test'))
    ..httpClientAdapter = FakeAdapter(api.answer);
  final router = GoRouter(
    initialLocation: location,
    routes: [
      GoRoute(path: '/', builder: (context, state) => const SizedBox()),
      GoRoute(
        path: Routes.profile,
        builder: (context, state) => const MyCinemaScreen(),
      ),
      // The diary screen is the diary feature's; here it only shows whose diary opened.
      GoRoute(
        path: Routes.diary,
        builder: (context, state) => Scaffold(
          appBar: AppBar(),
          body: Text('Diary of ${state.uri.queryParameters['user']}'),
        ),
      ),
      // The film page is the catalogue's; here it only shows which film opened.
      GoRoute(
        path: Routes.film,
        builder: (context, state) =>
            Scaffold(body: Text('Film page ${state.pathParameters['id']}')),
      ),
      ...profileRoutes(),
    ],
  );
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
  await settle(tester);
}

/// Taps [film] and expects the page of film [id], then goes back.
Future<void> expectOpensFilm(WidgetTester tester, Finder film, int id) async {
  await tester.ensureVisible(film);
  await tester.pumpAndSettle();
  await tester.tap(film);
  await settle(tester);
  expect(find.text('Film page $id'), findsOneWidget);
  await tester.binding.handlePopRoute();
  await settle(tester);
}

/// Lets the API calls started by an action reach the fake API and their answers arrive.
Future<void> settle(WidgetTester tester) async {
  await tester.pumpAndSettle();
  await tester.runAsync(
    () => Future<void>.delayed(const Duration(milliseconds: 20)),
  );
  await tester.pumpAndSettle();
}

/// Scrolls the screen until the element [id] is built and visible, then taps it.
Future<void> tapIn(WidgetTester tester, String id) async {
  await tester.scrollUntilVisible(
    byId(id),
    200,
    scrollable: find.byType(Scrollable).first,
  );
  await tester.pumpAndSettle();
  await tester.tap(byId(id));
  await settle(tester);
}

Map<String, Object?> card(int id, String title, [int? year]) => {
  'directors': <Object?>[],
  'turkish_date': false,
  'platforms': <Object?>[],
  'id': id,
  'title': title,
  'poster_path': null,
  'release_year': year,
};

final winterSleep = card(265177, 'Winter Sleep', 2014);
final fallenLeaves = card(986280, 'Fallen Leaves', 2023);

Map<String, Object?> lobby({
  String username = 'ada',
  String? photoVersion,
  List<Object?>? favorites,
  bool verified = false,
}) => {
  'sections': {
    'diary': true,
    'reviews': true,
    'lists': true,
    'watchlist': true,
    'stats': true,
  },
  'id': 'u-$username',
  'username': username,
  'photo_version': photoVersion,
  'verified': verified,
  'favorites': favorites ?? [winterSleep, fallenLeaves],
};

Map<String, Object?> me(String username) => {
  'country': 'TR',
  'id': 'u-$username',
  'username': username,
  'email': '$username@example.com',
  'role': 'user',
  'created_at': '2026-11-01T00:00:00Z',
  'google_linked': false,
  'has_password': true,
  'passkey_count': 0,
};

Map<String, Object?> shelves(List<Object?> films, {bool more = false}) => {
  'total': 0,
  'films': films,
  'has_more': more,
  'page': 1,
};

Map<String, Object?> shelf(Map<String, Object?> film, {num? rating}) => {
  'film': film,
  'last_watched': '2026-11-02',
  'rating': rating,
};

Map<String, Object?> diaryPage(
  List<Object?> entries, {
  bool more = false,
  int page = 1,
}) => {'total': 0, 'entries': entries, 'has_more': more, 'page': page};

Map<String, Object?> entry(
  String id,
  Map<String, Object?> film, {
  String watchedOn = '2026-11-02',
  num? rating,
  bool rewatch = false,
  Map<String, Object?>? review,
}) => {
  'id': id,
  'film': film,
  'watched_on': watchedOn,
  'rating': rating,
  'rewatch': rewatch,
  'review': review,
};

Map<String, Object?> filmsPage(List<Object?> films, {bool more = false}) => {
  'total': 0,
  'films': films,
  'has_more': more,
  'page': 1,
};

Map<String, Object?> listsPage(List<Object?> lists) => {
  'total': 0,
  'lists': lists,
  'has_more': false,
  'page': 1,
};

/// The smallest PNG: one transparent pixel.
const onePixelPng = [
  0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, //
  0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01,
  0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4, 0x89, 0x00, 0x00, 0x00,
  0x0D, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
  0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49,
  0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
];
