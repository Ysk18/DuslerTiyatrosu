import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/connection.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/core/live/live_connection.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';

import '../support/accounts.dart';
import '../support/app.dart';

/// A request through [monitor]'s interceptor that [fail]s or gets an answer.
Future<void> _request(ConnectionMonitor monitor, {required bool fail}) async {
  final dio = Dio(BaseOptions(baseUrl: 'http://api.test'))
    ..interceptors.add(monitor.interceptor)
    ..httpClientAdapter = FakeAdapter(
      (request) => fail ? offline(request) : json(200, {'ok': true}),
    );
  try {
    await dio.get<Object?>('/api/x');
  } on DioException {
    // The monitor saw it.
  }
}

/// Lets [call] finish inside the widget test's fake clock; its failure is expected.
Future<void> _settle(WidgetTester tester, Future<Object?> call) async {
  var done = false;
  unawaited(call.then((_) => done = true, onError: (Object _) => done = true));
  for (var i = 0; i < 20 && !done; i++) {
    await tester.pump(const Duration(milliseconds: 10));
  }
  expect(done, isTrue);
}

void main() {
  group('ConnectionMonitor (UI-178)', () {
    test(
      'a request that cannot connect is offline; an answer is back online',
      () async {
        final monitor = ConnectionMonitor(
          backOnlineFor: const Duration(seconds: 3),
        );
        addTearDown(monitor.dispose);
        var reconnects = 0;
        monitor.addReconnectListener(() => reconnects++);

        await _request(monitor, fail: true);
        expect(monitor.value, ConnectionStatus.offline);
        expect(monitor.isOnline, isFalse);

        await _request(monitor, fail: false);
        expect(monitor.value, ConnectionStatus.backOnline);
        expect(reconnects, 1);
      },
    );

    test('an error answer from the server still means online', () async {
      final monitor = ConnectionMonitor();
      addTearDown(monitor.dispose);
      monitor.reportOffline();
      final dio = Dio(BaseOptions(baseUrl: 'http://api.test'))
        ..interceptors.add(monitor.interceptor)
        ..httpClientAdapter = FakeAdapter((_) => apiError(404, 'not_found'));
      await expectLater(
        dio.get<Object?>('/api/x'),
        throwsA(isA<DioException>()),
      );
      expect(monitor.isOnline, isTrue);
    });

    test('the live connection dropping is "reconnecting" until it opens', () {
      final live = ValueNotifier(LiveState.open);
      final monitor = ConnectionMonitor(live: live);
      addTearDown(monitor.dispose);
      var reconnects = 0;
      monitor.addReconnectListener(() => reconnects++);

      live.value = LiveState.waiting;
      expect(monitor.value, ConnectionStatus.reconnecting);
      live.value = LiveState.connecting;
      expect(monitor.value, ConnectionStatus.reconnecting);
      live.value = LiveState.open;
      expect(monitor.value, ConnectionStatus.backOnline);
      expect(reconnects, 1);
    });

    // MCA-033: one slow answer is not a lost connection.
    test(
      'a slow request is offline only without the live connection',
      () async {
        for (final (state, expected) in [
          (LiveState.open, ConnectionStatus.online),
          (LiveState.idle, ConnectionStatus.offline),
        ]) {
          final monitor = ConnectionMonitor(live: ValueNotifier(state));
          addTearDown(monitor.dispose);
          final dio = Dio(BaseOptions(baseUrl: 'http://api.test'))
            ..interceptors.add(monitor.interceptor)
            ..httpClientAdapter = FakeAdapter(
              (request) => throw DioException.receiveTimeout(
                timeout: const Duration(seconds: 20),
                requestOptions: request,
              ),
            );
          await expectLater(
            dio.get<Object?>('/api/x'),
            throwsA(isA<DioException>()),
          );
          expect(monitor.value, expected, reason: '$state');
        }
      },
    );

    test('stopping on purpose (signed out, background) is not offline', () {
      final live = ValueNotifier(LiveState.open);
      final monitor = ConnectionMonitor(live: live);
      addTearDown(monitor.dispose);
      live.value = LiveState.idle;
      expect(monitor.value, ConnectionStatus.online);
    });

    test('the socket opening clears an offline request too', () async {
      final live = ValueNotifier(LiveState.waiting);
      final monitor = ConnectionMonitor(live: live);
      addTearDown(monitor.dispose);
      await _request(monitor, fail: true);
      expect(monitor.value, ConnectionStatus.offline);
      live.value = LiveState.open;
      expect(monitor.isOnline, isTrue);
    });
  });

  group('the offline banner on every screen', () {
    testWidgets('shows when a request fails, says Back online, then goes', (
      tester,
    ) async {
      var down = true;
      final monitor = ConnectionMonitor();
      addTearDown(monitor.dispose);
      final app = await TestApp.pump(
        tester,
        handler: (request) {
          if (request.path == '/api/auth/me') return json(200, meJson());
          if (down) return offline(request);
          return apiError(404, 'not_found');
        },
        stored: storedTokens,
        connection: monitor,
      );
      expect(byId(ScreenIds.home), findsOneWidget);
      final api = AppScope.of(tester.element(byId(ScreenIds.home))).api;
      await _settle(tester, api.notification.unread());
      expect(monitor.value, ConnectionStatus.offline);
      await tester.pump();
      expect(byId('C-BANNER.offline'), findsOneWidget);
      expect(
        findText("You're offline. Some things may not load."),
        findsOneWidget,
      );

      down = false;
      await _settle(tester, api.notification.unread());
      await tester.pump();
      expect(byId('C-BANNER.back-online'), findsOneWidget);
      await tester.pump(const Duration(seconds: 4));
      expect(byId('C-BANNER.back-online'), findsNothing);
      expect(byId('C-BANNER.offline'), findsNothing);
      expect(app.session.status, SessionStatus.signedIn);
    });

    testWidgets('a screen can say what came back ("Back online · 3 new")', (
      tester,
    ) async {
      final monitor = ConnectionMonitor();
      addTearDown(monitor.dispose);
      await tester.pumpWidget(
        AppScope(
          session: SessionController(MemoryTokenStore()),
          api: SolarisApi(Dio()),
          connection: monitor,
          child: const MaterialApp(
            home: Scaffold(
              body: ConnectionBanner(backOnlineText: 'Back online · 3 new'),
            ),
          ),
        ),
      );
      monitor.reportOffline();
      monitor.reportOnline();
      await tester.pump();
      expect(byId('C-BANNER.back-online'), findsOneWidget);
      expect(findText('Back online · 3 new'), findsOneWidget);
      await tester.pump(const Duration(seconds: 4));
    });

    testWidgets('a screen with OnReconnect loads again when back', (
      tester,
    ) async {
      final monitor = ConnectionMonitor();
      addTearDown(monitor.dispose);
      var loads = 0;
      await tester.pumpWidget(
        AppScope(
          session: SessionController(MemoryTokenStore()),
          api: SolarisApi(Dio()),
          connection: monitor,
          child: MaterialApp(home: _Reloading(onLoad: () => loads++)),
        ),
      );
      expect(loads, 1);
      monitor.reportOffline();
      monitor.reportOnline();
      await tester.pump();
      expect(loads, 2);
      await tester.pump(const Duration(seconds: 4));
    });
  });
}

class _Reloading extends StatefulWidget {
  const _Reloading({required this.onLoad});

  final VoidCallback onLoad;

  @override
  State<_Reloading> createState() => _ReloadingState();
}

class _ReloadingState extends State<_Reloading> with OnReconnect {
  @override
  void initState() {
    super.initState();
    widget.onLoad();
  }

  @override
  void onReconnect() => widget.onLoad();

  @override
  Widget build(BuildContext context) => const SizedBox.shrink();
}
