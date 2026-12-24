@Tags(['visual'])
library;

import 'dart:io';
import 'dart:ui' as ui;

import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/design/brand.dart';
import 'package:solaris/theme/solaris_theme.dart';

/// Renders the launcher icon and splash images from the logo painter and the tokens into
/// `assets/brand/` (the sources of `flutter_launcher_icons` and `flutter_native_splash` in
/// pubspec.yaml). Run with `flutter test --tags visual test/visual/brand_assets_test.dart`, then
/// `dart run flutter_launcher_icons` and `dart run flutter_native_splash:create`.
void main() {
  const palette = SolarisPalette.dark;

  Future<void> render(
    WidgetTester tester,
    String name,
    double size,
    Widget child,
  ) async {
    tester.view.physicalSize = Size.square(size);
    tester.view.devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    final key = GlobalKey();
    await tester.pumpWidget(
      Directionality(
        textDirection: TextDirection.ltr,
        child: RepaintBoundary(
          key: key,
          child: SizedBox.square(dimension: size, child: child),
        ),
      ),
    );
    await tester.runAsync(() async {
      final boundary =
          key.currentContext!.findRenderObject()! as RenderRepaintBoundary;
      final image = await boundary.toImage();
      final bytes = await image.toByteData(format: ui.ImageByteFormat.png);
      image.dispose();
      await File('assets/brand/$name.png')
          .writeAsBytes(bytes!.buffer.asUint8List());
    });
  }

  Widget logo(
    double size, {
    bool ring = false,
    Color? disc,
    bool cutOut = false,
  }) => Center(
    child: SizedBox.square(
      dimension: size,
      child: CustomPaint(
        painter: SolarisLogoPainter(
          disc: disc ?? palette.accentFill,
          sun: palette.accentOnFill,
          strip: palette.surface0,
          ring: ring ? palette.accentContainer : null,
          cutOut: cutOut,
        ),
      ),
    ),
  );

  testWidgets('iOS and legacy icon: the disc on a dark radial field', (
    tester,
  ) async {
    await render(
      tester,
      'icon',
      1024,
      DecoratedBox(
        decoration: BoxDecoration(
          gradient: RadialGradient(
            center: const Alignment(0, -0.2),
            radius: 0.85,
            colors: [palette.surface3, palette.surface0],
          ),
        ),
        child: logo(560),
      ),
    );
  });

  testWidgets('Android adaptive foreground: the disc in the safe zone', (
    tester,
  ) async {
    // 108 dp at 4x. flutter_launcher_icons insets the layer by 16 % on each side, so a 300 px
    // disc shows as about 51 dp, inside the 66 dp safe circle.
    await render(tester, 'icon-foreground', 432, logo(300));
  });

  testWidgets('Android 13 themed icon: one colour, the strips cut out', (
    tester,
  ) async {
    await render(
      tester,
      'icon-monochrome',
      432,
      logo(300, disc: Colors.white, cutOut: true),
    );
  });

  testWidgets('native splash: the disc with its ring', (tester) async {
    // 96 dp at 4x, with room for the ring.
    await render(tester, 'splash', 432, logo(384 * 96 / 108, ring: true));
  });

  testWidgets('Android 12 splash icon: the disc inside the 160 dp mask', (
    tester,
  ) async {
    // 288 dp at 4x (1152 px); only the middle 192 dp circle is visible.
    await render(tester, 'splash-android12', 1152, logo(420, ring: true));
  });
}
