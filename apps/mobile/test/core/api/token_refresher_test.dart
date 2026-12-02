import 'dart:convert';

import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/auth/auth_client.dart';
import 'package:solaris/core/api/api_client.dart';
import 'package:solaris/core/api/token_refresher.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';

import 'fake_http.dart';

Map<String, Object?> tokenResponse({String? refreshToken = 'new-refresh'}) => {
  'access_token': 'new-access',
  'expires_in': 900,
  'refresh_token': ?refreshToken,
  'token_type': 'Bearer',
  'user': {
    'id': '0193a3a0-0000-7000-8000-000000000001',
    'username': 'deniz',
    'email': 'deniz@example.com',
    'role': 'user',
    'created_at': '2026-11-19T10:00:00Z',
    'google_linked': false,
    'has_password': true,
    'passkey_count': 0,
    'country': 'TR',
  },
};

({ApiTokenRefresher refresher, FakeAdapter adapter}) setup(Handler handler) {
  final adapter = FakeAdapter(handler);
  final dio = createBaseDio(baseUrl: 'http://api.test')
    ..httpClientAdapter = adapter;
  return (refresher: ApiTokenRefresher(AuthClient(dio)), adapter: adapter);
}

void main() {
  test(
    'sends the refresh token in the body and returns the new tokens',
    () async {
      final s = setup((_) => json(200, tokenResponse()));

      final tokens = await s.refresher.refresh('old-refresh');

      expect(
        tokens,
        const Tokens(accessToken: 'new-access', refreshToken: 'new-refresh'),
      );
      final request = s.adapter.requests.single;
      expect(request.method, 'POST');
      expect(request.uri.toString(), 'http://api.test/api/auth/refresh');
      expect(request.headers['X-Client'], 'mobile');
      expect(request.headers.containsKey('Authorization'), isFalse);
      expect(jsonDecode(request.data as String), {
        'refresh_token': 'old-refresh',
      });
    },
  );

  test('401 means the session is over', () async {
    final s = setup((_) => apiError(401, 'unauthorized'));

    expect(s.refresher.refresh('old-refresh'), throwsA(isA<RefreshRejected>()));
  });

  test('403 account_suspended is reported as AccountSuspended', () async {
    final s = setup((_) => apiError(403, 'account_suspended'));

    expect(
      s.refresher.refresh('old-refresh'),
      throwsA(isA<AccountSuspended>()),
    );
  });

  test('another 403 is rethrown, not taken as a suspension', () async {
    final s = setup((_) => apiError(403, 'forbidden'));

    expect(s.refresher.refresh('old-refresh'), throwsA(isA<DioException>()));
  });

  test('429 and server errors are rethrown and keep the session', () async {
    for (final answer in [
      apiError(429, 'rate_limited'),
      apiError(500, 'internal'),
    ]) {
      final s = setup((_) => answer);

      expect(s.refresher.refresh('old-refresh'), throwsA(isA<DioException>()));
    }
  });

  test('a network error is rethrown and keeps the session', () async {
    final s = setup(
      (request) => throw DioException.connectionError(
        requestOptions: request,
        reason: 'offline',
      ),
    );

    expect(s.refresher.refresh('old-refresh'), throwsA(isA<DioException>()));
  });

  test(
    'an answer without a refresh token ends the session (the old one is spent)',
    () async {
      final s = setup((_) => json(200, tokenResponse(refreshToken: null)));

      expect(
        s.refresher.refresh('old-refresh'),
        throwsA(isA<RefreshRejected>()),
      );
    },
  );

  test('with the app client: an expired token is refreshed once and the call retried', () async {
    final session = SessionController(
      MemoryTokenStore(
        const Tokens(accessToken: 'old-access', refreshToken: 'old-refresh'),
      ),
    );
    await session.restore();
    final adapter = FakeAdapter((request) {
      if (request.path == '/api/auth/refresh') {
        return json(200, tokenResponse());
      }
      return bearerOf(request) == 'new-access'
          ? json(200, {'ok': true})
          : apiError(401, 'unauthorized');
    });
    final refreshDio = createBaseDio(baseUrl: 'http://api.test')
      ..httpClientAdapter = adapter;
    final dio = createDio(
      baseUrl: 'http://api.test',
      session: session,
      refresher: ApiTokenRefresher(AuthClient(refreshDio)),
    )..httpClientAdapter = adapter;

    final response = await dio.get<Object?>('/api/me');

    expect(response.statusCode, 200);
    expect(adapter.requests.map((r) => r.path), [
      '/api/me',
      '/api/auth/refresh',
      '/api/me',
    ]);
    // The refresh call itself carries no access token.
    expect(adapter.requests[1].headers.containsKey('Authorization'), isFalse);
    expect(
      await session.tokens.read(),
      const Tokens(accessToken: 'new-access', refreshToken: 'new-refresh'),
    );
  });
}
