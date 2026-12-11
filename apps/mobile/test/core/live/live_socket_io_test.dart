import 'dart:async';
import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/core/live/live_connection.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';

/// The real `dart:io` socket against a local server: no fake socket, real timers.
void main() {
  test(
    'a real socket: the ticket in the URL, frames, and the close code',
    () async {
      final server = await HttpServer.bind(InternetAddress.loopbackIPv4, 0);
      addTearDown(() => server.close(force: true));
      final asked = Completer<Uri>();
      server.listen((request) async {
        asked.complete(request.uri);
        final socket = await WebSocketTransformer.upgrade(request);
        socket.add('{"type":"chat.message","data":{"id":"m1"}}');
        await Future<void>.delayed(const Duration(milliseconds: 50));
        await socket.close(4008, 'replaced');
      });

      final session = SessionController(MemoryTokenStore());
      await session.signIn(const Tokens(accessToken: 'a', refreshToken: 'r'));
      final live = LiveConnection(
        session: session,
        baseUrl: 'http://127.0.0.1:${server.port}',
        ticket: () async => 'abc',
      );
      addTearDown(live.dispose);
      final frames = <LiveFrame>[];
      final replaced = Completer<void>();
      live.state.addListener(() {
        if (live.state.value == LiveState.replaced && !replaced.isCompleted) {
          replaced.complete();
        }
      });

      live.listen(LiveListener(frame: frames.add));
      await replaced.future.timeout(const Duration(seconds: 5));

      expect((await asked.future).toString(), '/ws?ticket=abc');
      expect(frames.single.type, 'chat.message');
      expect(frames.single.object, {'id': 'm1'});
    },
  );
}
