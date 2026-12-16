import 'dart:convert';

import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';

import '../../support/accounts.dart';
import '../api/fake_http.dart';

const _tokens = Tokens(accessToken: 'access', refreshToken: 'refresh');

/// A session whose auth calls are answered by [handler].
({SessionController session, MemoryTokenStore store, FakeAdapter adapter})
_withApi(Handler handler, {Tokens? stored}) {
  final store = MemoryTokenStore(stored);
  final adapter = FakeAdapter(handler);
  final dio = Dio(BaseOptions(baseUrl: 'http://api.test'))
    ..httpClientAdapter = adapter;
  return (
    session: SessionController(store, auth: AuthClient(dio)),
    store: store,
    adapter: adapter,
  );
}

Map<String, Object?> _body(RequestOptions request) =>
    jsonDecode(request.data as String) as Map<String, Object?>;

void main() {
  test('starts loading until the stored tokens are read', () {
    expect(SessionController(MemoryTokenStore()).status, SessionStatus.loading);
  });

  test('restores a signed-in session from stored tokens', () async {
    final session = SessionController(MemoryTokenStore(_tokens));
    await session.restore();
    expect(session.status, SessionStatus.signedIn);
  });

  test('without stored tokens the user is signed out', () async {
    final session = SessionController(MemoryTokenStore());
    await session.restore();
    expect(session.status, SessionStatus.signedOut);
  });

  test('signing in stores the tokens and tells listeners', () async {
    final store = MemoryTokenStore();
    final session = SessionController(store);
    var calls = 0;
    session.addListener(() => calls++);

    await session.signIn(_tokens);

    expect(session.status, SessionStatus.signedIn);
    expect(await store.read(), _tokens);
    expect(calls, 1);
  });

  test('signing out forgets the tokens', () async {
    final store = MemoryTokenStore(_tokens);
    final session = SessionController(store);
    await session.restore();

    await session.signOut();

    expect(session.status, SessionStatus.signedOut);
    expect(await store.read(), isNull);
  });

  test('a suspended account forgets the tokens and stays suspended', () async {
    final store = MemoryTokenStore(_tokens);
    final session = SessionController(store);
    await session.restore();

    await session.markSuspended();

    expect(session.status, SessionStatus.suspended);
    expect(await store.read(), isNull);
  });

  test('a restart while suspended stays suspended (UI-162)', () async {
    final store = MemoryTokenStore(_tokens);
    final before = SessionController(store);
    await before.restore();
    await before.markSuspended();

    // The app starts again: no tokens, but the suspended marker.
    final after = SessionController(store);
    await after.restore();
    expect(after.status, SessionStatus.suspended);
    expect(await store.read(), isNull);

    // Log out on the suspended screen forgets the marker.
    await after.signOut();
    final third = SessionController(store);
    await third.restore();
    expect(third.status, SessionStatus.signedOut);
  });

  test('a successful login forgets the suspended marker (UI-162)', () async {
    final api = _withApi((_) => json(200, tokenJson()));
    await api.session.markSuspended();
    await api.session.logIn(email: 'ece@solaris.test', password: 'p');

    final again = SessionController(api.store);
    await again.restore();
    expect(again.status, SessionStatus.signedIn);
    await api.store.clear();
    await again.restore();
    expect(again.status, SessionStatus.signedOut);
  });

  test('tokens are never printed (SEC-MOB-03)', () {
    expect('$_tokens', isNot(contains('access')));
    expect('$_tokens', isNot(contains('refresh')));
  });

  group('log in (POST /api/auth/login)', () {
    test('stores both tokens and keeps the account', () async {
      final api = _withApi((_) => json(200, tokenJson()));
      await api.session.restore();

      final me = await api.session.logIn(
        email: 'ece@solaris.test',
        password: 'popcorn-and-tea',
      );

      expect(api.adapter.requests.single.path, '/api/auth/login');
      expect(_body(api.adapter.requests.single), {
        'email': 'ece@solaris.test',
        'password': 'popcorn-and-tea',
      });
      expect(me.username, 'ece');
      expect(api.session.me?.username, 'ece');
      expect(api.session.status, SessionStatus.signedIn);
      expect(
        await api.store.read(),
        const Tokens(accessToken: 'access-1', refreshToken: 'refresh-1'),
      );
    });

    test('an answer without a refresh token signs nobody in', () async {
      final api = _withApi((_) => json(200, tokenJson(refresh: null)));
      await api.session.restore();

      await expectLater(
        api.session.logIn(email: 'ece@solaris.test', password: 'x'),
        throwsA(anything),
      );
      expect(api.session.status, SessionStatus.signedOut);
      expect(await api.store.read(), isNull);
    });

    test('wrong credentials (401) leave the user signed out', () async {
      final api = _withApi((_) => apiError(401, 'unauthorized'));
      await api.session.restore();

      await expectLater(
        api.session.logIn(email: 'ece@solaris.test', password: 'wrong'),
        throwsA(isA<DioException>()),
      );
      expect(api.session.status, SessionStatus.signedOut);
      expect(await api.store.read(), isNull);
    });

    test('a suspended account goes to the suspended screen', () async {
      final api = _withApi((_) => apiError(403, 'account_suspended'));
      await api.session.restore();

      await expectLater(
        api.session.logIn(email: 'ece@solaris.test', password: 'right'),
        throwsA(isA<DioException>()),
      );
      expect(api.session.status, SessionStatus.suspended);
    });

    test('an unverified e-mail is reported, not a session', () async {
      final api = _withApi((_) => apiError(403, 'email_not_verified'));
      await api.session.restore();

      await expectLater(
        api.session.logIn(email: 'ece@solaris.test', password: 'right'),
        throwsA(isA<DioException>()),
      );
      expect(api.session.status, SessionStatus.signedOut);
    });

    test('a new login forgets why the last session ended', () async {
      final api = _withApi((_) => json(200, tokenJson()));
      await api.session.restore();
      await api.session.expire();

      await api.session.logIn(email: 'ece@solaris.test', password: 'p');

      expect(api.session.ended, isNull);
    });
  });

  group('log out', () {
    test(
      'sends the refresh token to POST /api/auth/logout and forgets it',
      () async {
        final api = _withApi(
          (_) => ResponseBody.fromString('', 204),
          stored: _tokens,
        );
        await api.session.restore();

        await api.session.logOut();

        final request = api.adapter.requests.single;
        expect(request.path, '/api/auth/logout');
        expect(_body(request), {'refresh_token': 'refresh'});
        expect(api.session.status, SessionStatus.signedOut);
        expect(api.session.ended, SessionEnd.loggedOut);
        expect(await api.store.read(), isNull);
      },
    );

    test('offline, the phone is still logged out', () async {
      final api = _withApi(
        (request) => throw DioException.connectionError(
          requestOptions: request,
          reason: 'offline',
        ),
        stored: _tokens,
      );
      await api.session.restore();

      await api.session.logOut();

      expect(api.session.status, SessionStatus.signedOut);
      expect(await api.store.read(), isNull);
    });
  });

  group('a session that ends', () {
    test('expire() remembers why and the e-mail used', () async {
      final api = _withApi((_) => json(200, tokenJson()));
      await api.session.restore();
      await api.session.logIn(email: 'ece@solaris.test', password: 'p');

      await api.session.expire();

      expect(api.session.status, SessionStatus.signedOut);
      expect(api.session.ended, SessionEnd.expired);
      expect(api.session.lastEmail, 'ece@solaris.test');
      expect(api.session.me, isNull);
      expect(await api.store.read(), isNull);
    });

    test('end(deleted) forgets the tokens and says why', () async {
      final session = SessionController(MemoryTokenStore(_tokens));
      await session.restore();

      await session.end(SessionEnd.deleted);

      expect(session.status, SessionStatus.signedOut);
      expect(session.ended, SessionEnd.deleted);
      expect(await session.tokens.read(), isNull);
    });

    // Log out of all devices and deleting the account end the session in the API: the live
    // connection closes with 4001 and parallel requests are refused, often before the API
    // answers the call itself. That is the user's own ending, not an expired session.
    test(
      'endWith(): an expiry while the call runs is the ending asked for',
      () async {
        final session = SessionController(MemoryTokenStore(_tokens));
        await session.restore();

        await session.endWith(SessionEnd.loggedOutEverywhere, () async {
          await session.expire();
        });

        expect(session.status, SessionStatus.signedOut);
        expect(session.ended, SessionEnd.loggedOutEverywhere);
        expect(await session.tokens.read(), isNull);
      },
    );

    test('endWith(): a failed call keeps the session', () async {
      final session = SessionController(MemoryTokenStore(_tokens));
      await session.restore();

      await expectLater(
        session.endWith(
          SessionEnd.deleted,
          () async => throw DioException(requestOptions: RequestOptions()),
        ),
        throwsA(isA<DioException>()),
      );

      expect(session.status, SessionStatus.signedIn);
      expect(session.ended, isNull);
      expect(await session.tokens.read(), _tokens);
    });

    test(
      'endWith(): a failed call after an expiry leaves the session expired',
      () async {
        final session = SessionController(MemoryTokenStore(_tokens));
        await session.restore();

        await expectLater(
          session.endWith(SessionEnd.loggedOutEverywhere, () async {
            await session.expire();
            throw DioException(requestOptions: RequestOptions());
          }),
          throwsA(isA<DioException>()),
        );

        expect(session.status, SessionStatus.signedOut);
        expect(session.ended, SessionEnd.expired);
      },
    );

    test('an expiry after the session ended keeps the reason', () async {
      final session = SessionController(MemoryTokenStore(_tokens));
      await session.restore();
      await session.end(SessionEnd.loggedOutEverywhere);

      await session.expire();

      expect(session.ended, SessionEnd.loggedOutEverywhere);
    });

    test('clearEnded() forgets the reason once it was shown', () async {
      final session = SessionController(MemoryTokenStore(_tokens));
      await session.restore();
      await session.end(SessionEnd.deleted);

      session.clearEnded();

      expect(session.ended, isNull);
    });
  });

  test('updateMe() replaces the account and tells listeners', () async {
    final session = SessionController(MemoryTokenStore(_tokens));
    await session.restore();
    var calls = 0;
    session.addListener(() => calls++);

    session.updateMe(Me.fromJson(meJson(username: 'ece_films')));

    expect(session.me?.username, 'ece_films');
    expect(calls, 1);
  });

  test('a suspension forgets why an earlier session ended', () async {
    final session = SessionController(MemoryTokenStore(_tokens));
    await session.restore();
    await session.expire();
    expect(session.ended, SessionEnd.expired);
    await session.markSuspended();
    expect(session.ended, isNull);
  });
}
