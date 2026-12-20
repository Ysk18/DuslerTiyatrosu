import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/theme/solaris_theme.dart';

export 'app.dart' show byId, findText;

/// [child] on a screen in the app's theme, for component tests. [size] sets the screen;
/// [keyboard] opens a keyboard of that height (`viewInsets.bottom`).
Future<void> pumpDesign(
  WidgetTester tester,
  Widget child, {
  Size size = const Size(390, 844),
  double keyboard = 0,
  bool reduceMotion = false,
  bool scaffold = true,
}) async {
  tester.view.physicalSize = size;
  tester.view.devicePixelRatio = 1;
  tester.view.viewInsets = FakeViewPadding(bottom: keyboard);
  addTearDown(tester.view.reset);
  if (reduceMotion) {
    tester.platformDispatcher.accessibilityFeaturesTestValue =
        const FakeAccessibilityFeatures(disableAnimations: true);
    addTearDown(tester.platformDispatcher.clearAccessibilityFeaturesTestValue);
  }
  await tester.pumpWidget(
    MaterialApp(
      theme: SolarisTheme.dark(),
      debugShowCheckedModeBanner: false,
      home: scaffold ? Scaffold(body: child) : child,
    ),
  );
}

/// [child] at `/` of a router whose other routes show where a link went: the pushed screen is
/// a `Text` with its location ("pushed /film/603").
Future<GoRouter> pumpWithRouter(WidgetTester tester, Widget child) async {
  final router = GoRouter(
    routes: [
      GoRoute(
        path: '/',
        builder: (context, state) => Scaffold(body: Center(child: child)),
      ),
      GoRoute(
        path: '/:a',
        builder: (context, state) => _Pushed(state.uri.toString()),
        routes: [
          GoRoute(
            path: ':b',
            builder: (context, state) => _Pushed(state.uri.toString()),
            routes: [
              GoRoute(
                path: ':c',
                builder: (context, state) => _Pushed(state.uri.toString()),
              ),
            ],
          ),
        ],
      ),
    ],
  );
  addTearDown(router.dispose);
  await tester.pumpWidget(
    MaterialApp.router(theme: SolarisTheme.dark(), routerConfig: router),
  );
  await tester.pumpAndSettle();
  return router;
}

class _Pushed extends StatelessWidget {
  const _Pushed(this.location);

  final String location;

  @override
  Widget build(BuildContext context) =>
      Scaffold(body: Text('pushed $location'));
}
