import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/live_updates.dart';
import 'package:solaris/core/live/live_connection.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';

import '../core/live/fake_socket.dart';

class _Screen extends StatefulWidget {
  const _Screen();

  @override
  State<_Screen> createState() => _ScreenState();
}

class _ScreenState extends State<_Screen> with LiveUpdates {
  final heard = <String>[];
  int resyncs = 0;

  @override
  void onLiveFrame(LiveFrame frame) => setState(() => heard.add(frame.type));

  @override
  void onLiveResync() => resyncs += 1;

  @override
  Widget build(BuildContext context) => Text(heard.join(','));
}

void main() {
  testWidgets('a screen hears frames while it is open, then stops', (
    tester,
  ) async {
    final session = SessionController(MemoryTokenStore());
    await session.signIn(const Tokens(accessToken: 'a', refreshToken: 'r'));
    final sockets = <FakeSocket>[];
    final live = LiveConnection(
      session: session,
      baseUrl: 'http://api.test',
      ticket: () async => 't',
      connect: (_) async => FakeSocket()..let(sockets.add),
    );
    addTearDown(live.dispose);
    final show = ValueNotifier(true);
    await tester.pumpWidget(
      AppScope(
        session: session,
        api: SolarisApi(Dio()),
        live: live,
        child: MaterialApp(
          home: ValueListenableBuilder(
            valueListenable: show,
            builder: (_, open, _) => open ? const _Screen() : const SizedBox(),
          ),
        ),
      ),
    );
    await tester.pump();

    final state = tester.state<_ScreenState>(find.byType(_Screen));
    expect(state.resyncs, 1);
    sockets.single.say('{"type":"chat.message","data":{}}');
    await tester.pump();
    await tester.pump();
    expect(find.text('chat.message'), findsOneWidget);

    show.value = false;
    await tester.pump();
    expect(sockets.single.closedWith, isNull, reason: 'it stays 1 s');
    await tester.pump(const Duration(seconds: 1));
    expect(sockets.single.closedWith, 1000, reason: 'nobody listens any more');
  });
}

extension<T> on T {
  T let(void Function(T) use) {
    use(this);
    return this;
  }
}
