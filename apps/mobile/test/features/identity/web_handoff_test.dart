import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/features/identity/web_handoff.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../../support/app.dart';

const _code = 'Zm9vYmFyLWJhei1xdXV4LWNvZGUtMzItYnl0ZXM';

/// The button inside a screen, with an API answering from [handler]; opened links go to
/// [opened].
Future<FakeAdapter> _pumpButton(
  WidgetTester tester, {
  required Handler handler,
  required List<Uri> opened,
  bool opens = true,
}) async {
  final adapter = FakeAdapter(handler);
  final dio = Dio(BaseOptions(baseUrl: 'http://api.test'))
    ..httpClientAdapter = adapter;
  await tester.pumpWidget(
    AppScope(
      session: SessionController(MemoryTokenStore(storedTokens)),
      api: SolarisApi(dio),
      child: MaterialApp(
        theme: SolarisTheme.dark(),
        home: Scaffold(
          body: OpenStatsOnWebButton(
            id: 'M-PROFILE-02.stats-on-web',
            webBaseUrl: 'https://solaris.example/',
            openLink: (uri) async {
              opened.add(uri);
              return opens;
            },
          ),
        ),
      ),
    ),
  );
  return adapter;
}

void main() {
  group('statsOnWebUri (FR-01.20, identity spec §8.6)', () {
    test('puts the code in the fragment only', () {
      final uri = statsOnWebUri('https://solaris.example', _code);
      expect(uri.toString(), 'https://solaris.example/stats#code=$_code');
      expect(uri.query, isEmpty);
      expect(uri.path, '/stats');
    });

    test('ignores a trailing slash of the base and keeps its path', () {
      expect(
        statsOnWebUri('http://10.0.2.2:8080/', _code).toString(),
        'http://10.0.2.2:8080/stats#code=$_code',
      );
      expect(
        statsOnWebUri('https://example.org/solaris/', _code).toString(),
        'https://example.org/solaris/stats#code=$_code',
      );
    });
  });

  testWidgets('the button asks for one code and opens the statistics page', (
    tester,
  ) async {
    final opened = <Uri>[];
    final adapter = await _pumpButton(
      tester,
      handler: (_) => json(200, {'code': _code, 'expires_in': 60}),
      opened: opened,
    );
    expect(find.text('Open statistics on the web'), findsOneWidget);

    await tester.tap(byId('M-PROFILE-02.stats-on-web'));
    await tester.pumpAndSettle();

    final request = adapter.requests.single;
    expect(request.method, 'POST');
    expect(request.path, '/api/auth/web-handoff');
    expect(opened, [Uri.parse('https://solaris.example/stats#code=$_code')]);
  });

  testWidgets('a failed request opens nothing and says why', (tester) async {
    final opened = <Uri>[];
    await _pumpButton(tester, handler: offline, opened: opened);

    await tester.tap(byId('M-PROFILE-02.stats-on-web'));
    await tester.pumpAndSettle();

    expect(opened, isEmpty);
    expect(
      find.text("Couldn't reach Solaris. Check your connection and try again."),
      findsOneWidget,
    );
  });

  testWidgets(
    'a session the API will not hand off asks the user to log in again',
    (tester) async {
      // Since the hand-off fix (SEC-ID-05), only app sessions issue codes; an app session from
      // before that change counts as a web one and gets the missing route's `404`.
      final opened = <Uri>[];
      await _pumpButton(
        tester,
        handler: (_) => json(404, {
          'error': {'code': 'not_found', 'message': 'Not found.'},
        }),
        opened: opened,
      );

      await tester.tap(byId('M-PROFILE-02.stats-on-web'));
      await tester.pumpAndSettle();

      expect(opened, isEmpty);
      expect(
        find.text('Log in again to open statistics on the web.'),
        findsOneWidget,
      );
      expect(find.text('Not found.'), findsNothing);
    },
  );

  testWidgets('a browser that does not open is reported', (tester) async {
    final opened = <Uri>[];
    await _pumpButton(
      tester,
      handler: (_) => json(200, {'code': _code, 'expires_in': 60}),
      opened: opened,
      opens: false,
    );

    await tester.tap(byId('M-PROFILE-02.stats-on-web'));
    await tester.pumpAndSettle();

    expect(find.text("Couldn't open the browser."), findsOneWidget);
    // The code is never shown to the user or put anywhere else.
    expect(find.textContaining(_code), findsNothing);
  });
}
