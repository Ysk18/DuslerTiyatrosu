import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/app.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';

import 'fake_matches_api.dart';

Finder byId(String id) => find.byKey(ValueKey(id));

void main() {
  testWidgets('Home leads to Film twins until Home itself is built', (
    tester,
  ) async {
    final session = SessionController(
      MemoryTokenStore(
        const Tokens(accessToken: 'access', refreshToken: 'refresh'),
      ),
    );
    final api = FakeMatchesApi(lists());
    await tester.pumpWidget(
      AppScope(
        session: session,
        api: api.api,
        child: SolarisApp(session: session),
      ),
    );
    await session.restore();
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.home), findsOneWidget);

    await tester.tap(byId('${ScreenIds.home}.film-twins'));
    await tester.pumpAndSettle();

    expect(byId(ScreenIds.twins), findsOneWidget);
    expect(api.calls, contains('GET /api/matches/twins'));
  });
}
