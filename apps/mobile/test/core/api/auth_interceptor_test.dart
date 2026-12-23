import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/core/api/api_client.dart';
import 'package:solaris/core/api/auth_interceptor.dart';
import 'package:solaris/core/api/token_refresher.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';

import '../../support/tokens.dart';
import 'fake_http.dart';

const _old = Tokens(accessToken: 'old-access', refreshToken: 'old-refresh');
const _new = Tokens(accessToken: 'new-access', refreshToken: 'new-refresh');

class FakeRefresher implements TokenRefresher {
  FakeRefresher(this.answer);

  Future<Tokens> Function(String refreshToken) answer;
  final calls = <String>[];

  @override
  Future<Tokens> refresh(String refreshToken) {
    calls.add(refreshToken);
    return answer(refreshToken);
  }
}

class Setup {
  Setup._(this.session, this.dio, this.adapter, this.refresher);

  static Future<Setup> create({
    Tokens? stored = _old,
    FakeRefresher? refresher,
    Handler? handler,
  }) async {
    final session = SessionController(MemoryTokenStore(stored));
    await session.restore();
    final refresh = refresher ?? FakeRefresher((_) async => _new);
    final adapter = FakeAdapter(handler ?? (_) => json(200, {'ok': true}));
    final dio = createDio(
      baseUrl: 'http://api.test',
      session: session,
      refresher: refresh,
    )..httpClientAdapter = adapter;
    return Setup._(session, dio, adapter, refresh);
  }

  final SessionController session;
  final Dio dio;
  final FakeAdapter adapter;
  final FakeRefresher refresher;
}

/// 401 for any request sent with the old access token; 200 otherwise.
ResponseBody rejectOldToken(RequestOptions request) =>
    bearerOf(request) == _old.accessToken
    ? apiError(401, 'unauthorized')
    : json(200, {'ok': true});

/// Sends a request the way password change does: once, never again after a `401`.
Future<Response<Object?>> sendOnce(Dio dio) => dio.post<Object?>(
  '/api/auth/password/change',
  options: Options(extra: {AuthInterceptor.sendOnce: true}),
);

void main() {
  test(
    'every request says it comes from the app and carries the access token',
    () async {
      final s = await Setup.create();
      await s.dio.get<Object?>('/api/health');
      final request = s.adapter.requests.single;
      expect(request.headers['X-Client'], 'mobile');
      expect(bearerOf(request), _old.accessToken);
    },
  );

  test('without a session no token is sent', () async {
    final s = await Setup.create(stored: null);
    await s.dio.get<Object?>('/api/health');
    expect(
      s.adapter.requests.single.headers.containsKey('Authorization'),
      isFalse,
    );
  });

  test('a 401 refreshes once, stores the new tokens and retries', () async {
    final s = await Setup.create(handler: rejectOldToken);

    final response = await s.dio.get<Object?>('/api/auth/me');

    expect(response.statusCode, 200);
    expect(s.refresher.calls, [_old.refreshToken]);
    expect(await s.session.tokens.read(), _new);
    expect(bearerOf(s.adapter.requests.last), _new.accessToken);
    expect(s.session.status, SessionStatus.signedIn);
  });

  test('parallel 401s share one refresh', () async {
    final gate = Completer<Tokens>();
    final s = await Setup.create(
      handler: rejectOldToken,
      refresher: FakeRefresher((_) => gate.future),
    );

    final requests = [
      for (var i = 0; i < 3; i++) s.dio.get<Object?>('/api/x/$i'),
    ];
    await Future<void>.delayed(Duration.zero);
    gate.complete(_new);
    final responses = await Future.wait(requests);

    expect(responses.map((r) => r.statusCode), everyElement(200));
    expect(s.refresher.calls, hasLength(1));
  });

  test(
    'a 401 for a token that was already refreshed retries without refreshing',
    () async {
      late Setup s;
      s = await Setup.create(
        handler: (request) async {
          if (bearerOf(request) == _old.accessToken) {
            // Another request refreshed while this one was on the way.
            await s.session.tokens.write(_new);
            return apiError(401, 'unauthorized');
          }
          return json(200, {'ok': true});
        },
      );

      final response = await s.dio.get<Object?>('/api/x');

      expect(response.statusCode, 200);
      expect(s.refresher.calls, isEmpty);
    },
  );

  test('a rejected refresh ends the session and keeps the 401', () async {
    final s = await Setup.create(
      handler: rejectOldToken,
      refresher: FakeRefresher((_) async => throw const RefreshRejected()),
    );

    await expectLater(
      s.dio.get<Object?>('/api/x'),
      throwsA(
        isA<DioException>().having(
          (e) => e.response?.statusCode,
          'status',
          401,
        ),
      ),
    );
    expect(s.session.status, SessionStatus.signedOut);
    // Log in shows "You've been logged out" (M-AUTH-04.session-expired).
    expect(s.session.ended, SessionEnd.expired);
    expect(await s.session.tokens.read(), isNull);
  });

  test(
    'a refresh answered with a suspension shows the suspended screen',
    () async {
      final s = await Setup.create(
        handler: rejectOldToken,
        refresher: FakeRefresher((_) async => throw const AccountSuspended()),
      );

      await expectLater(
        s.dio.get<Object?>('/api/x'),
        throwsA(isA<DioException>()),
      );
      expect(s.session.status, SessionStatus.suspended);
    },
  );

  test('any 403 account_suspended suspends the session', () async {
    final s = await Setup.create(
      handler: (_) => apiError(403, 'account_suspended'),
    );
    await expectLater(
      s.dio.get<Object?>('/api/x'),
      throwsA(isA<DioException>()),
    );
    expect(s.session.status, SessionStatus.suspended);
    expect(s.refresher.calls, isEmpty);
  });

  test(
    'a retried request that gets 401 again is not refreshed twice',
    () async {
      final s = await Setup.create(
        handler: (_) => apiError(401, 'unauthorized'),
      );
      await expectLater(
        s.dio.get<Object?>('/api/x'),
        throwsA(isA<DioException>()),
      );
      expect(s.refresher.calls, hasLength(1));
      expect(s.adapter.requests, hasLength(2));
    },
  );

  test('a network error during refresh keeps the session', () async {
    final s = await Setup.create(
      handler: rejectOldToken,
      refresher: FakeRefresher(
        (_) async => throw DioException.connectionError(
          requestOptions: RequestOptions(path: '/api/auth/refresh'),
          reason: 'offline',
        ),
      ),
    );

    await expectLater(
      s.dio.get<Object?>('/api/x'),
      throwsA(isA<DioException>()),
    );
    expect(s.session.status, SessionStatus.signedIn);
    expect(await s.session.tokens.read(), _old);
  });

  group('requests sent once (password change, SEC-MOB-06)', () {
    test('a 401 is not refreshed and sent again: one wrong password is one attempt', () async {
      final s = await Setup.create(handler: rejectOldToken);
      await expectLater(
        sendOnce(s.dio),
        throwsA(
          isA<DioException>().having(
            (e) => e.response?.statusCode,
            'status',
            401,
          ),
        ),
      );
      expect(s.adapter.requests, hasLength(1));
      expect(s.refresher.calls, isEmpty);
      expect(s.session.status, SessionStatus.signedIn);
      expect(await s.session.tokens.read(), _old);
    });

    test(
      'an access token that expires within a minute is refreshed first',
      () async {
        final soon = Tokens(
          accessToken: jwtExpiringIn(const Duration(seconds: 30)),
          refreshToken: 'old-refresh',
        );
        final s = await Setup.create(stored: soon);
        await sendOnce(s.dio);
        expect(s.refresher.calls, ['old-refresh']);
        expect(bearerOf(s.adapter.requests.single), _new.accessToken);
        expect(await s.session.tokens.read(), _new);
      },
    );

    test(
      'a rejected refresh before the call ends the session and sends nothing',
      () async {
        final soon = Tokens(
          accessToken: jwtExpiringIn(const Duration(seconds: 30)),
          refreshToken: 'old-refresh',
        );
        final s = await Setup.create(
          stored: soon,
          refresher: FakeRefresher((_) async => throw const RefreshRejected()),
        );
        await expectLater(
          sendOnce(s.dio),
          throwsA(
            isA<DioException>()
                .having((e) => e.type, 'type', DioExceptionType.cancel)
                .having((e) => e.response, 'response', isNull),
          ),
        );
        // No request without a token, so no misleading 401 on the screen.
        expect(s.adapter.requests, isEmpty);
        expect(s.session.status, SessionStatus.signedOut);
        expect(s.session.ended, SessionEnd.expired);
      },
    );

    test('a suspension found by that refresh sends nothing either', () async {
      final soon = Tokens(
        accessToken: jwtExpiringIn(const Duration(seconds: 30)),
        refreshToken: 'old-refresh',
      );
      final s = await Setup.create(
        stored: soon,
        refresher: FakeRefresher((_) async => throw const AccountSuspended()),
      );
      await expectLater(
        sendOnce(s.dio),
        throwsA(
          isA<DioException>().having(
            (e) => e.type,
            'type',
            DioExceptionType.cancel,
          ),
        ),
      );
      expect(s.adapter.requests, isEmpty);
      expect(s.session.status, SessionStatus.suspended);
    });

    test('a token with more than a minute left is sent as it is', () async {
      final later = Tokens(
        accessToken: jwtExpiringIn(const Duration(minutes: 10)),
        refreshToken: 'old-refresh',
      );
      final s = await Setup.create(stored: later);
      await sendOnce(s.dio);
      expect(s.refresher.calls, isEmpty);
      expect(bearerOf(s.adapter.requests.single), later.accessToken);
    });
  });

  // SR-64: work started for one session never acts for the next one.
  group('after the session changed', () {
    const other = Tokens(
      accessToken: 'other-access',
      refreshToken: 'other-refresh',
    );

    test(
      'a refresh that answers after logOut leaves the store empty',
      () async {
        final gate = Completer<Tokens>();
        final s = await Setup.create(
          handler: rejectOldToken,
          refresher: FakeRefresher((_) => gate.future),
        );

        final request = s.dio.get<Object?>('/api/x');
        await pumpEventQueue();
        expect(s.refresher.calls, [_old.refreshToken]);
        await s.session.logOut();
        gate.complete(_new);

        await expectLater(request, throwsA(isA<DioException>()));
        expect(await s.session.tokens.read(), isNull);
        expect(s.session.status, SessionStatus.signedOut);
        expect(s.adapter.requests, hasLength(1));
      },
    );

    test(
      "a refresh that answers after another login keeps that login's tokens",
      () async {
        final gate = Completer<Tokens>();
        final s = await Setup.create(
          handler: rejectOldToken,
          refresher: FakeRefresher((_) => gate.future),
        );

        final request = s.dio.get<Object?>('/api/x');
        await pumpEventQueue();
        await s.session.logOut();
        await s.session.signIn(other);
        gate.complete(_new);

        await expectLater(request, throwsA(isA<DioException>()));
        expect(await s.session.tokens.read(), other);
        expect(s.adapter.requests.map(bearerOf), [_old.accessToken]);
      },
    );

    test('a 401 for a request of an earlier session is not retried', () async {
      final answer = Completer<void>();
      final s = await Setup.create(
        handler: (request) async {
          if (bearerOf(request) != _old.accessToken) {
            return json(200, {'ok': true});
          }
          await answer.future;
          return apiError(401, 'unauthorized');
        },
      );

      final request = s.dio.get<Object?>('/api/x');
      await pumpEventQueue();
      await s.session.logOut();
      await s.session.signIn(other);
      answer.complete();

      await expectLater(
        request,
        throwsA(
          isA<DioException>().having(
            (e) => e.response?.statusCode,
            'status',
            401,
          ),
        ),
      );
      expect(s.adapter.requests.map(bearerOf), [_old.accessToken]);
      expect(s.refresher.calls, isEmpty);
      expect(await s.session.tokens.read(), other);
    });

    test(
      'a send-once request whose refresh answers after logOut is not sent',
      () async {
        final soon = Tokens(
          accessToken: jwtExpiringIn(const Duration(seconds: 30)),
          refreshToken: 'old-refresh',
        );
        final gate = Completer<Tokens>();
        final s = await Setup.create(
          stored: soon,
          refresher: FakeRefresher((_) => gate.future),
        );

        final request = sendOnce(s.dio);
        await pumpEventQueue();
        await s.session.logOut();
        gate.complete(_new);

        await expectLater(request, throwsA(isA<DioException>()));
        expect(s.adapter.requests, isEmpty);
        expect(await s.session.tokens.read(), isNull);
      },
    );
  });
}
