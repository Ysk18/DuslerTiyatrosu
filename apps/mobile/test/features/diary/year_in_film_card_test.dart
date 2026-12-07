import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/features/diary/year_in_film_card.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../../support/app.dart';

const _id = 'M-PROFILE-02.year-in-film';
const _code = 'Zm9vYmFyLWJhei1xdXV4LWNvZGUtMzItYnl0ZXM';

Future<FakeAdapter> _pumpCard(
  WidgetTester tester, {
  required Handler handler,
  required List<Uri> opened,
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
          body: YearInFilmCard(
            id: _id,
            today: () => DateTime(2026, 12, 4),
            webBaseUrl: 'https://solaris.example/',
            openLink: (uri) async {
              opened.add(uri);
              return true;
            },
          ),
        ),
      ),
    ),
  );
  return adapter;
}

void main() {
  testWidgets(
    'opens the web statistics with a one-time code (FR-08.9, FR-01.20)',
    (tester) async {
      final opened = <Uri>[];
      final adapter = await _pumpCard(
        tester,
        handler: (_) => json(200, {'code': _code, 'expires_in': 60}),
        opened: opened,
      );
      expect(find.text('2026'), findsOneWidget);
      expect(
        find.bySemanticsLabel('Year in film, opens in browser'),
        findsOneWidget,
      );

      await tester.tap(byId(_id));
      await tester.pumpAndSettle();

      final request = adapter.requests.single;
      expect(request.method, 'POST');
      expect(request.path, '/api/auth/web-handoff');
      expect(opened, [Uri.parse('https://solaris.example/stats#code=$_code')]);
    },
  );

  testWidgets('a failed hand-off opens nothing and says why', (tester) async {
    final opened = <Uri>[];
    await _pumpCard(tester, handler: offline, opened: opened);

    await tester.tap(byId(_id));
    await tester.pumpAndSettle();

    expect(opened, isEmpty);
    expect(
      find.text("Couldn't reach Solaris. Check your connection and try again."),
      findsOneWidget,
    );
  });
}
