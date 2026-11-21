import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/theme/font_licenses.dart';
import 'package:solaris/theme/solaris_theme.dart';
import 'package:solaris/theme/tokens.g.dart';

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

  testWidgets('widgets reach the whole palette through the context', (
    tester,
  ) async {
    late SolarisPalette seen;
    await tester.pumpWidget(
      MaterialApp(
        theme: SolarisTheme.dark(),
        home: Builder(
          builder: (context) {
            seen = context.palette;
            return const SizedBox.shrink();
          },
        ),
      ),
    );
    expect(seen.verifiedTick, SolarisPalette.dark.verifiedTick);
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
