import 'dart:convert';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/app_shell.dart';
import 'package:solaris/app/connection.dart';
import 'package:solaris/app/data_changes.dart';
import 'package:solaris/app/notification_center.dart';
import 'package:solaris/core/api/api_client.dart';
import 'package:solaris/core/api/token_refresher.dart';
import 'package:solaris/core/live/live_connection.dart';
import 'package:solaris/core/session/google_auth.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';

import '../core/api/fake_http.dart';
import '../core/live/fake_socket.dart';

export '../core/api/fake_http.dart';

const storedTokens = Tokens(accessToken: 'access', refreshToken: 'refresh');

Finder byId(String id) => find.byKey(ValueKey(id));

/// A `Text` showing [text], also display text, which shows it in capitals (`DisplayText`) and
/// keeps the words as written for screen readers.
Finder findText(String text) => find.byWidgetPredicate(
  (widget) =>
      widget is Text && (widget.data == text || widget.semanticsLabel == text),
  description: 'text "$text"',
);

/// The whole app (router, session, screens) with an API that answers from the handler. The
/// clients are the app's own (`createDio` with the auth interceptor and the token refresher,
/// `createBaseDio` for log in, log out and refresh); only the network is fake.
class TestApp {
  TestApp._(this.session, this.adapter, this.store);

  /// Pumps the app, restores the session from [stored] and settles on the first screen. Google
  /// sign-in is off unless [google] is given (`FakeGoogle` in `google.dart`), and there is no live
  /// connection unless [socket] is.
  static Future<TestApp> pump(
    WidgetTester tester, {
    required Handler handler,
    Tokens? stored,
    MemoryTokenStore? store,
    GoogleAuth google = const NoGoogle(),
    ConnectionMonitor? connection,
    bool notifications = false,
    bool badges = false,
    FakeSocket? socket,
    // `false` for a screen that moves without an end: the test pumps by itself.
    bool settle = true,
  }) async {
    // [store]: the phone's storage of an earlier start (a restart).
    store ??= MemoryTokenStore(stored);
    final adapter = FakeAdapter(handler);
    const baseUrl = 'http://api.test';
    final sessionless = AuthClient(
      createBaseDio(baseUrl: baseUrl)..httpClientAdapter = adapter,
    );
    final session = SessionController(store, auth: sessionless);
    final dio = createDio(
      baseUrl: baseUrl,
      session: session,
      refresher: ApiTokenRefresher(sessionless),
    )..httpClientAdapter = adapter;
    if (connection != null) dio.interceptors.add(connection.interceptor);
    final changes = DataChanges();
    dio.interceptors.add(changes.interceptor);
    final api = SolarisApi(dio);
    final center = notifications
        ? NotificationCenter(session: session, api: api.notification)
        : null;
    addTearDown(() => center?.dispose());
    final shellBadges = badges
        ? ShellBadges(session: session, chat: api.chat)
        : null;
    addTearDown(() => shellBadges?.dispose());
    final live = socket == null
        ? null
        : LiveConnection(
            session: session,
            baseUrl: baseUrl,
            ticket: () async => 't',
            connect: (_) async => socket,
          );
    addTearDown(() => live?.dispose());
    await tester.pumpWidget(
      AppScope(
        session: session,
        api: api,
        google: google,
        connection: connection,
        live: live,
        changes: changes,
        notifications: center,
        badges: shellBadges,
        child: SolarisApp(session: session),
      ),
    );
    await session.restore();
    if (settle) await tester.pumpAndSettle();
    return TestApp._(session, adapter, store);
  }

  final SessionController session;
  final FakeAdapter adapter;
  final MemoryTokenStore store;

  /// The requests to [path], in order.
  List<RequestOptions> to(String path) =>
      adapter.requests.where((request) => request.path == path).toList();

  /// The JSON body of a request.
  static Map<String, Object?> body(RequestOptions request) =>
      jsonDecode(request.data as String) as Map<String, Object?>;

  /// Goes to [location] through the app's router.
  Future<void> go(WidgetTester tester, String location, {Object? extra}) async {
    final context = tester.element(find.byType(Scaffold).first);
    GoRouter.of(context).go(location, extra: extra);
    await tester.pumpAndSettle();
  }
}

/// `204 No Content`.
ResponseBody noContent() => ResponseBody.fromString('', 204);

/// `202 Accepted` with no body.
ResponseBody accepted() => ResponseBody.fromString('', 202);

/// A request that never reached the API.
Never offline(RequestOptions request) => throw DioException.connectionError(
  requestOptions: request,
  reason: 'offline',
);

/// `429 rate_limited` with `Retry-After: <seconds>`.
ResponseBody rateLimited(int seconds) => ResponseBody.fromString(
  jsonEncode({
    'error': {'code': 'rate_limited', 'message': 'too many requests'},
  }),
  429,
  headers: {
    Headers.contentTypeHeader: [Headers.jsonContentType],
    'retry-after': ['$seconds'],
  },
);
