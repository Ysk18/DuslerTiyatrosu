import 'dart:io';
import 'dart:ui' as ui;

import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/theme/solaris_theme.dart';

/// Where [shoot] writes: `$VISUAL_OUT`, or a folder under `build/` (not in git).
String get visualOut =>
    Platform.environment['VISUAL_OUT'] ?? 'build/shots/mobile';

/// The fonts the app bundles (pubspec.yaml) and the icon font, under the family names the theme
/// and `Symbols` ask for.
const _fonts = {
  SolarisFonts.display: [
    'assets/fonts/big-shoulders-display/BigShouldersDisplay-Variable.ttf',
  ],
  SolarisFonts.body: [
    'assets/fonts/instrument-sans/InstrumentSans-Variable.ttf',
  ],
  SolarisFonts.mono: [
    'assets/fonts/ibm-plex-mono/IBMPlexMono-Regular.ttf',
    'assets/fonts/ibm-plex-mono/IBMPlexMono-Medium.ttf',
  ],
  // The Google button's Roboto is the phone's own font (not bundled): the body font stands in.
  'Roboto': ['assets/fonts/instrument-sans/InstrumentSans-Variable.ttf'],
  'packages/material_symbols_icons/MaterialSymbolsRounded': [
    'packages/material_symbols_icons/lib/fonts/MaterialSymbolsRounded.ttf',
  ],
};

bool _fontsLoaded = false;

/// Loads the real fonts once per test file; without them a widget test draws boxes.
Future<void> loadAppFonts() async {
  if (_fontsLoaded) return;
  for (final MapEntry(key: family, value: assets) in _fonts.entries) {
    final loader = FontLoader(family);
    for (final asset in assets) {
      loader.addFont(rootBundle.load(asset));
    }
    await loader.load();
  }
  _fontsLoaded = true;
}

/// Renders [screen] in the app's dark theme at [size] (logical pixels, device pixel ratio 1,
/// like the design frames) and writes `$VISUAL_OUT/<name>.png`. [screen] is the whole page: give
/// a `Scaffold` (or a `SolarisScaffold`), or any widget, which then sits on `surface.0`.
///
/// Network images fail in tests and show their placeholders. Endless animations (skeletons)
/// are caught after [settle].
///
/// [around] wraps the whole MaterialApp, as the real app puts AppScope above it: a sheet or
/// dialog on the root navigator then still finds the scope. [then] acts on the page (opens a
/// sheet); the picture is taken after it settles.
Future<File> shoot(
  WidgetTester tester,
  Widget screen,
  String name, {
  Size size = const Size(390, 844),
  Duration settle = const Duration(milliseconds: 600),
  EdgeInsets padding = const EdgeInsets.only(top: 24, bottom: 16),
  Widget Function(Widget app)? around,
  Future<void> Function()? then,
}) async {
  await tester.runAsync(loadAppFonts);
  tester.view.physicalSize = size;
  tester.view.devicePixelRatio = 1;
  tester.view.padding = FakeViewPadding(
    top: padding.top,
    bottom: padding.bottom,
  );
  tester.view.viewPadding = FakeViewPadding(
    top: padding.top,
    bottom: padding.bottom,
  );
  addTearDown(tester.view.reset);
  final boundary = GlobalKey();
  final app = MaterialApp(
    debugShowCheckedModeBanner: false,
    theme: SolarisTheme.dark(),
    home: screen,
  );
  await tester.pumpWidget(
    RepaintBoundary(key: boundary, child: around?.call(app) ?? app),
  );
  await tester.pump();
  await tester.pump(settle);
  if (then != null) {
    await then();
    await tester.pump();
    await tester.pump(settle);
  }
  final file = File('$visualOut/$name.png');
  await tester.runAsync(() async {
    final render =
        boundary.currentContext!.findRenderObject()! as RenderRepaintBoundary;
    final image = await render.toImage();
    final bytes = await image.toByteData(format: ui.ImageByteFormat.png);
    image.dispose();
    await file.parent.create(recursive: true);
    await file.writeAsBytes(bytes!.buffer.asUint8List());
  });
  return file;
}

/// The two phone sizes every visual test shoots: the design's 390×844 and a small 360×740.
const phoneSizes = {'390': Size(390, 844), '360': Size(360, 740)};
