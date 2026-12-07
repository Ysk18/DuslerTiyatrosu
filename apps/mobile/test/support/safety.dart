import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'accounts.dart';
import 'app.dart';

/// A logged-in user's API: `GET /api/auth/me` answers the account, [routes] answer the rest by
/// `METHOD /path`; anything else is a 404.
Handler safetyApi([
  Map<String, FutureOr<ResponseBody> Function(RequestOptions)> routes =
      const {},
]) => (request) {
  final answer = routes['${request.method} ${request.path}'];
  if (answer != null) return answer(request);
  if (request.method == 'GET' && request.path == '/api/auth/me') {
    return json(200, meJson());
  }
  return apiError(404, 'not_found');
};

/// The app, logged in, on [at].
Future<TestApp> signedIn(
  WidgetTester tester,
  Handler handler, {
  String at = '/home',
}) async {
  final app = await TestApp.pump(
    tester,
    handler: handler,
    stored: storedTokens,
  );
  await app.go(tester, at);
  return app;
}

/// A context inside the current screen, for opening a sheet as a screen would.
BuildContext screenContext(WidgetTester tester) =>
    tester.element(find.byType(Scaffold).last);

Future<void> tapId(WidgetTester tester, String id) async {
  await tester.ensureVisible(byId(id));
  await tester.pumpAndSettle();
  await tester.tap(byId(id));
  await tester.pumpAndSettle();
}

/// The requests with [method] to [path].
List<RequestOptions> sent(TestApp app, String method, String path) =>
    app.to(path).where((request) => request.method == method).toList();
