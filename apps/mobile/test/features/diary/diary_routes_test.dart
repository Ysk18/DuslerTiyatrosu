import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/app.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/app/routes.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';

import 'fake_diary_api.dart';

const _tokens = Tokens(accessToken: 'access', refreshToken: 'refresh');

void main() {
  testWidgets('a signed-in user opens Log a film above the tabs', (
    tester,
  ) async {
    final session = SessionController(MemoryTokenStore(_tokens));
    // Home's shelves read the API through AppScope, as in main.dart.
    await tester.pumpWidget(
      AppScope(
        session: session,
        api: FakeDiaryApi().api,
        child: SolarisApp(session: session),
      ),
    );
    await session.restore();
    await tester.pumpAndSettle();

    unawaited(
      SolarisApp.routerOf(tester.element(byId(ScreenIds.home)))
          .push(Routes.logFilm),
    );
    await tester.pumpAndSettle();

    expect(byId(ScreenIds.logFilm), findsOneWidget);
    expect(find.byKey(const ValueKey('C-BOTTOM-NAV')), findsNothing);
  });
}
