import 'dart:async';
import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/core/live/live_connection.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';

import 'fake_socket.dart';

/// Always the shortest wait, so the waits are 1 s, 2 s, 4 s … 60 s.
class _Shortest implements Random {
  @override
  double nextDouble() => 0;
  @override
  bool nextBool() => false;
  @override
  int nextInt(int max) => 0;
}

class _Rig {
  _Rig({this.baseUrl = 'http://api.test', bool signedIn = true}) {
    if (signedIn) {
      unawaited(
        session.signIn(const Tokens(accessToken: 'a', refreshToken: 'r')),
      );
    }
    live = LiveConnection(
      session: session,
      baseUrl: baseUrl,
      ticket: () async {
        tickets += 1;
        final failure = ticketFailure;
        if (failure != null) throw failure;
        return 't$tickets';
      },
      connect: (uri) async {
        uris.add(uri);
        final socket = FakeSocket();
        sockets.add(socket);
        return socket;
      },
      random: _Shortest(),
    );
  }

  final String baseUrl;
  final session = SessionController(MemoryTokenStore());
  late final LiveConnection live;
  final uris = <Uri>[];
  final sockets = <FakeSocket>[];
  final frames = <LiveFrame>[];
  int tickets = 0;
  int resyncs = 0;
  Object? ticketFailure;

  VoidCallback listen() =>
      live.listen(LiveListener(frame: frames.add, resync: () => resyncs += 1));
}

void main() {
  testWidgets('opens with a ticket when a screen listens, then resyncs', (
    tester,
  ) async {
    final rig = _Rig();
    await tester.pump();
    expect(rig.tickets, 0, reason: 'nobody listens yet');

    rig.listen();
    await tester.pump();

    expect(rig.uris.single.toString(), 'ws://api.test/ws?ticket=t1');
    expect(rig.live.state.value, LiveState.open);
    expect(rig.resyncs, 1);
    rig.live.dispose();
  });

  testWidgets('an HTTPS API gets wss:', (tester) async {
    final rig = _Rig(baseUrl: 'https://solaris.example');
    rig.listen();
    await tester.pump();

    expect(rig.uris.single.toString(), 'wss://solaris.example/ws?ticket=t1');
    rig.live.dispose();
  });

  testWidgets('frames reach every listener; other text is ignored', (
    tester,
  ) async {
    final rig = _Rig();
    final other = <LiveFrame>[];
    rig.listen();
    rig.live.listen(LiveListener(frame: other.add));
    await tester.pump();

    rig.sockets.single
      ..say('{"type":"chat.message","data":{"id":"m1"}}')
      ..say('not json')
      ..say('{"data":{}}')
      ..say('[1,2]');
    await tester.pump();

    expect(rig.frames.single.type, 'chat.message');
    expect(rig.frames.single.object, {'id': 'm1'});
    expect(other, hasLength(1));
    rig.live.dispose();
  });

  testWidgets('it stays 1 s after the last screen stops listening', (
    tester,
  ) async {
    final rig = _Rig();
    final stop = rig.listen();
    await tester.pump();

    stop();
    await tester.pump(const Duration(milliseconds: 500));
    expect(rig.sockets.single.closedWith, isNull);

    // A new screen within the second keeps the same connection.
    final stopNext = rig.listen();
    await tester.pump(const Duration(seconds: 2));
    expect(rig.sockets, hasLength(1));
    expect(rig.sockets.single.closedWith, isNull);

    stopNext();
    await tester.pump(const Duration(seconds: 1));
    expect(rig.sockets.single.closedWith, 1000);
    expect(rig.live.state.value, LiveState.idle);
    rig.live.dispose();
  });

  testWidgets('a lost connection retries after 1 s, doubling up to 60 s', (
    tester,
  ) async {
    final rig = _Rig();
    rig.listen();
    await tester.pump();

    // A deploy restarts the API: no close frame. The ticket fails while it is down.
    rig.ticketFailure = Exception('down');
    rig.sockets.last.end();
    await tester.pump();
    expect(rig.live.state.value, LiveState.waiting);

    final waits = <int>[];
    for (var n = 0; n < 8; n++) {
      final before = rig.tickets;
      var seconds = 0;
      while (rig.tickets == before) {
        await tester.pump(const Duration(seconds: 1));
        seconds += 1;
      }
      waits.add(seconds);
    }
    expect(waits, [1, 2, 4, 8, 16, 32, 60, 60]);

    // Back up: it opens and the screens reload; the next failure waits 1 s again.
    rig.ticketFailure = null;
    await tester.pump(const Duration(seconds: 60));
    expect(rig.live.state.value, LiveState.open);
    expect(rig.resyncs, 2);
    rig.sockets.last.end(1013);
    await tester.pump(const Duration(seconds: 1));
    expect(rig.live.state.value, LiveState.open);
    expect(rig.resyncs, 3);
    rig.live.dispose();
  });

  testWidgets(
    '4001: the session ended, Log in says "You\'ve been logged out"',
    (tester) async {
      final rig = _Rig();
      rig.listen();
      await tester.pump();

      rig.sockets.single.end(4001);
      await tester.pump(const Duration(seconds: 10));

      expect(rig.session.status, SessionStatus.signedOut);
      expect(rig.session.ended, SessionEnd.expired);
      expect(rig.tickets, 1, reason: 'no reconnect');
      rig.live.dispose();
    },
  );

  testWidgets('4003: suspended, the suspended screen shows', (tester) async {
    final rig = _Rig();
    rig.listen();
    await tester.pump();

    rig.sockets.single.end(4003);
    await tester.pump(const Duration(seconds: 10));

    expect(rig.session.status, SessionStatus.suspended);
    expect(rig.tickets, 1);
    rig.live.dispose();
  });

  testWidgets(
    '4008: replaced, it opens again when the app comes back from the background',
    (tester) async {
      final rig = _Rig();
      rig.listen();
      await tester.pump();

      rig.sockets.single.end(4008);
      await tester.pump(const Duration(seconds: 120));
      expect(rig.live.state.value, LiveState.replaced);
      expect(rig.tickets, 1);

      rig.live.didChangeAppLifecycleState(AppLifecycleState.resumed);
      await tester.pump();
      expect(rig.tickets, 2);
      expect(rig.live.state.value, LiveState.open);
      rig.live.dispose();
    },
  );

  testWidgets('4008: replaced, a new screen that listens opens it again', (
    tester,
  ) async {
    final rig = _Rig();
    rig.listen();
    await tester.pump();

    rig.sockets.single.end(4008);
    await tester.pump(const Duration(seconds: 120));
    expect(rig.live.state.value, LiveState.replaced);

    rig.listen();
    await tester.pump();
    expect(rig.tickets, 2);
    expect(rig.live.state.value, LiveState.open);
    rig.live.dispose();
  });

  testWidgets('the background closes it; coming back opens it and resyncs', (
    tester,
  ) async {
    final rig = _Rig();
    rig.listen();
    await tester.pump();

    rig.live.didChangeAppLifecycleState(AppLifecycleState.inactive);
    await tester.pump();
    expect(rig.sockets.single.closedWith, isNull, reason: 'only inactive');

    rig.live.didChangeAppLifecycleState(AppLifecycleState.paused);
    await tester.pump();
    expect(rig.sockets.single.closedWith, 1000);
    expect(rig.live.state.value, LiveState.idle);

    rig.live.didChangeAppLifecycleState(AppLifecycleState.resumed);
    await tester.pump();
    expect(rig.sockets, hasLength(2));
    expect(rig.resyncs, 2);
    rig.live.dispose();
  });

  testWidgets('signing out closes it; signing in opens it again', (
    tester,
  ) async {
    final rig = _Rig();
    rig.listen();
    await tester.pump();

    await rig.session.signOut();
    await tester.pump();
    expect(rig.sockets.single.closedWith, 1000);

    await rig.session.signIn(
      const Tokens(accessToken: 'a2', refreshToken: 'r2'),
    );
    await tester.pump();
    expect(rig.sockets, hasLength(2));
    rig.live.dispose();
  });

  testWidgets('signed out: no ticket is asked for', (tester) async {
    final rig = _Rig(signedIn: false);
    await tester.pump();
    rig.listen();
    await tester.pump(const Duration(seconds: 10));

    expect(rig.tickets, 0);
    expect(rig.live.state.value, LiveState.idle);
    rig.live.dispose();
  });

  testWidgets('a socket that opens after the stop is closed at once', (
    tester,
  ) async {
    final rig = _Rig();
    final gate = Completer<void>();
    final late = FakeSocket();
    final live = LiveConnection(
      session: rig.session,
      baseUrl: 'http://api.test',
      ticket: () async => 't',
      connect: (_) async {
        await gate.future;
        return late;
      },
    );
    await tester.pump();
    final stop = live.listen(const LiveListener());
    await tester.pump();

    stop();
    await tester.pump(const Duration(seconds: 1));
    gate.complete();
    await tester.pump();

    expect(late.closedWith, 1000);
    expect(live.state.value, LiveState.idle);
    live.dispose();
    rig.live.dispose();
  });
}
