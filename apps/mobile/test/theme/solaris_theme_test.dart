import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/theme/font_licenses.dart';
import 'package:solaris/theme/solaris_theme.dart';

void main() {
  group('the dark theme', () {
    late final theme = SolarisTheme.dark();
    const palette = SolarisPalette.dark;

    test('is dark and uses the token colors', () {
      expect(theme.brightness, Brightness.dark);
      expect(theme.scaffoldBackgroundColor, palette.surface0);
      expect(theme.colorScheme.surface, palette.surface0);
      expect(theme.colorScheme.onSurface, palette.textPrimary);
      expect(theme.colorScheme.onSurfaceVariant, palette.textSecondary);
      expect(theme.colorScheme.primary, palette.accentFill);
      expect(theme.colorScheme.onPrimary, palette.accentOnFill);
      expect(theme.colorScheme.primaryContainer, palette.accentContainer);
      expect(theme.colorScheme.error, palette.dangerText);
      expect(theme.colorScheme.outline, palette.outlineStrong);
      expect(theme.colorScheme.outlineVariant, palette.outlineSubtle);
      expect(theme.colorScheme.surfaceContainerLow, palette.surface1);
      expect(theme.colorScheme.surfaceContainer, palette.surface2);
      expect(theme.colorScheme.surfaceContainerHigh, palette.surface3);
    });

    test('reads with the design fonts', () {
      expect(theme.textTheme.bodyLarge?.fontFamily, SolarisFonts.body);
      expect(theme.textTheme.bodyLarge?.color, palette.textPrimary);
      expect(theme.textTheme.displayLarge?.fontFamily, SolarisFonts.display);
      expect(theme.textTheme.labelSmall?.fontFamily, SolarisFonts.mono);
    });

    test('keeps touch targets and bars at the design sizes', () {
      expect(theme.navigationBarTheme.height, SolarisSize.bottomNav);
      expect(theme.appBarTheme.toolbarHeight, SolarisSize.appBar);
      expect(
        theme.filledButtonTheme.style?.minimumSize?.resolve({}),
        const Size(SolarisSize.touchMin, SolarisSize.touchMin),
      );
    });
  });

  test('the light theme uses the light palette', () {
    final theme = SolarisTheme.light();
    expect(theme.brightness, Brightness.light);
    expect(theme.colorScheme.surface, SolarisPalette.light.surface0);
  });

  testWidgets('widgets reach every colour and text style through the context', (
    tester,
  ) async {
    late SolarisColors colors;
    late SolarisType type;
    await tester.pumpWidget(
      MaterialApp(
        theme: SolarisTheme.dark(),
        home: Builder(
          builder: (context) {
            colors = context.colors;
            type = context.type;
            return const SizedBox.shrink();
          },
        ),
      ),
    );
    expect(colors.verifiedTick, SolarisPalette.dark.verifiedTick);
    expect(colors.accentFill, const Color(0xFFC0242F));
    expect(colors.spoilerVeil, SolarisPalette.dark.spoilerVeil);
    expect(type.displayS.fontFamily, SolarisFonts.display);
    expect(type.displayS.fontSize, SolarisText.displayS.fontSize);
    expect(type.bodyM.fontFamily, SolarisFonts.body);
    expect(type.monoS.fontFamily, SolarisFonts.mono);
    expect(type.bodyM.color, SolarisPalette.dark.textPrimary);
  });

  test('the colours blend for theme animations', () {
    final half = SolarisColors.dark.lerp(SolarisColors.light, 0.5);
    expect(
      half.surface0,
      Color.lerp(
        SolarisPalette.dark.surface0,
        SolarisPalette.light.surface0,
        0.5,
      ),
    );
    expect(
      SolarisTheme.light().extension<SolarisColors>()!.surface0,
      SolarisPalette.light.surface0,
    );
  });

  testWidgets('display text shows capitals and reads the words as written', (
    tester,
  ) async {
    await tester.pumpWidget(
      MaterialApp(
        theme: SolarisTheme.dark(),
        home: const Scaffold(body: DisplayText('Welcome back, Ece')),
      ),
    );
    expect(find.text('WELCOME BACK, ECE'), findsOneWidget);
    expect(find.bySemanticsLabel('Welcome back, Ece'), findsOneWidget);
  });

  testWidgets('reduced motion shortens or drops the motion tokens', (
    tester,
  ) async {
    tester.platformDispatcher.accessibilityFeaturesTestValue =
        const FakeAccessibilityFeatures(disableAnimations: true);
    addTearDown(tester.platformDispatcher.clearAccessibilityFeaturesTestValue);
    late Duration base;
    late Duration slow;
    await tester.pumpWidget(
      MaterialApp(
        home: Builder(
          builder: (context) {
            base = context.motion(SolarisMotion.base);
            slow = context.motion(SolarisMotion.slow);
            return const SizedBox.shrink();
          },
        ),
      ),
    );
    expect(base, SolarisMotion.reducedBase);
    expect(slow, Duration.zero);
  });

  testWidgets('the bundled fonts are listed with their licenses', (
    tester,
  ) async {
    registerFontLicenses();
    final packages = <String>{};
    await for (final entry in LicenseRegistry.licenses) {
      packages.addAll(entry.packages);
    }
    expect(
      packages,
      containsAll([
        'Big Shoulders Display',
        'Instrument Sans',
        'IBM Plex Mono',
      ]),
    );
  });
}
