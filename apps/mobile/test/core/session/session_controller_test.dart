import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';

const _tokens = Tokens(accessToken: 'access', refreshToken: 'refresh');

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

  test('tokens are never printed (SEC-MOB-03)', () {
    expect('$_tokens', isNot(contains('access')));
    expect('$_tokens', isNot(contains('refresh')));
  });
}
