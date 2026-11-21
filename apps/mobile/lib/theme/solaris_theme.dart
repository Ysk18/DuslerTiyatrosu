import 'package:flutter/material.dart';

import 'tokens.g.dart';

/// The Material themes of Solaris, built from the design tokens (`tokens.g.dart`).
///
/// Material widgets pick up the colors, fonts and sizes from here. For a token Material has no
/// slot for (the blue tick, the spoiler veil, the poster scrim), use `context.palette`.
abstract final class SolarisTheme {
  /// The default theme; every screen is designed in it.
  static ThemeData dark() => _build(SolarisPalette.dark, Brightness.dark);

  /// Exists as tokens; screens are not designed for it yet.
  static ThemeData light() => _build(SolarisPalette.light, Brightness.light);

  static ThemeData _build(SolarisPalette p, Brightness brightness) {
    final scheme = ColorScheme(
      brightness: brightness,
      primary: p.accentFill,
      onPrimary: p.accentOnFill,
      primaryContainer: p.accentContainer,
      onPrimaryContainer: p.textPrimary,
      secondary: p.accentText,
      onSecondary: p.surface0,
      error: p.dangerText,
      onError: p.surface0,
      errorContainer: p.dangerContainer,
      onErrorContainer: p.dangerText,
      surface: p.surface0,
      onSurface: p.textPrimary,
      onSurfaceVariant: p.textSecondary,
      surfaceContainerLowest: p.surface0,
      surfaceContainerLow: p.surface1,
      surfaceContainer: p.surface2,
      surfaceContainerHigh: p.surface3,
      surfaceContainerHighest: p.surface3,
      outline: p.outlineStrong,
      outlineVariant: p.outlineSubtle,
      scrim: p.scrimDefault,
    );

    final text = const TextTheme(
      displayLarge: SolarisText.displayXl,
      displayMedium: SolarisText.displayL,
      displaySmall: SolarisText.displayM,
      headlineLarge: SolarisText.displayM,
      headlineMedium: SolarisText.displayS,
      headlineSmall: SolarisText.displayS,
      titleLarge: SolarisText.titleL,
      titleMedium: SolarisText.titleM,
      titleSmall: SolarisText.labelL,
      bodyLarge: SolarisText.bodyL,
      bodyMedium: SolarisText.bodyM,
      bodySmall: SolarisText.labelM,
      labelLarge: SolarisText.labelL,
      labelMedium: SolarisText.labelM,
      labelSmall: SolarisText.monoS,
    ).apply(bodyColor: p.textPrimary, displayColor: p.textPrimary);

    const touch = Size(SolarisSize.touchMin, SolarisSize.touchMin);
    final buttonShape = RoundedRectangleBorder(
      borderRadius: BorderRadius.circular(SolarisRadius.m),
    );
    OutlineInputBorder field(Color color, [double width = 1]) =>
        OutlineInputBorder(
          borderRadius: BorderRadius.circular(SolarisRadius.s),
          borderSide: BorderSide(color: color, width: width),
        );

    return ThemeData(
      useMaterial3: true,
      brightness: brightness,
      colorScheme: scheme,
      fontFamily: SolarisFonts.body,
      textTheme: text,
      scaffoldBackgroundColor: p.surface0,
      dividerTheme: DividerThemeData(
        color: p.outlineSubtle,
        thickness: 1,
        space: 1,
      ),
      extensions: [SolarisColors(p)],
      appBarTheme: AppBarTheme(
        backgroundColor: p.surface0,
        foregroundColor: p.textPrimary,
        surfaceTintColor: Colors.transparent,
        elevation: 0,
        scrolledUnderElevation: 0,
        toolbarHeight: SolarisSize.appBar,
        titleTextStyle: SolarisText.titleL.copyWith(color: p.textPrimary),
      ),
      navigationBarTheme: NavigationBarThemeData(
        height: SolarisSize.bottomNav,
        backgroundColor: p.surface1,
        surfaceTintColor: Colors.transparent,
        indicatorColor: p.accentContainer,
        labelTextStyle: WidgetStateProperty.resolveWith(
          (states) => SolarisText.labelM.copyWith(
            color: states.contains(WidgetState.selected)
                ? p.textPrimary
                : p.textTertiary,
          ),
        ),
        iconTheme: WidgetStateProperty.resolveWith(
          (states) => IconThemeData(
            color: states.contains(WidgetState.selected)
                ? p.accentText
                : p.textTertiary,
          ),
        ),
      ),
      filledButtonTheme: FilledButtonThemeData(
        style: FilledButton.styleFrom(
          minimumSize: touch,
          shape: buttonShape,
          textStyle: SolarisText.labelL,
          backgroundColor: p.accentFill,
          foregroundColor: p.accentOnFill,
        ),
      ),
      outlinedButtonTheme: OutlinedButtonThemeData(
        style: OutlinedButton.styleFrom(
          minimumSize: touch,
          shape: buttonShape,
          textStyle: SolarisText.labelL,
          foregroundColor: p.textPrimary,
          backgroundColor: p.surface2,
          side: BorderSide(color: p.outlineStrong),
        ),
      ),
      textButtonTheme: TextButtonThemeData(
        style: TextButton.styleFrom(
          minimumSize: touch,
          shape: buttonShape,
          textStyle: SolarisText.labelL,
          foregroundColor: p.accentText,
        ),
      ),
      iconButtonTheme: IconButtonThemeData(
        style: IconButton.styleFrom(
          minimumSize: touch,
          foregroundColor: p.textPrimary,
        ),
      ),
      inputDecorationTheme: InputDecorationTheme(
        filled: true,
        fillColor: p.surface1,
        labelStyle: SolarisText.bodyM.copyWith(color: p.textSecondary),
        hintStyle: SolarisText.bodyM.copyWith(color: p.textTertiary),
        errorStyle: SolarisText.labelM.copyWith(color: p.dangerText),
        enabledBorder: field(p.outlineStrong),
        focusedBorder: field(p.accentText, 2),
        errorBorder: field(p.dangerText),
        focusedErrorBorder: field(p.dangerText, 2),
        border: field(p.outlineStrong),
      ),
      cardTheme: CardThemeData(
        color: p.surface2,
        surfaceTintColor: Colors.transparent,
        elevation: 0,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(SolarisRadius.m),
        ),
      ),
      bottomSheetTheme: BottomSheetThemeData(
        backgroundColor: p.surface3,
        surfaceTintColor: Colors.transparent,
        shape: const RoundedRectangleBorder(
          borderRadius: BorderRadius.vertical(
            top: Radius.circular(SolarisRadius.sheet),
          ),
        ),
      ),
      dialogTheme: DialogThemeData(
        backgroundColor: p.surface3,
        surfaceTintColor: Colors.transparent,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(SolarisRadius.l),
        ),
      ),
      snackBarTheme: SnackBarThemeData(
        backgroundColor: p.surface3,
        contentTextStyle: SolarisText.bodyM.copyWith(color: p.textPrimary),
        behavior: SnackBarBehavior.floating,
      ),
    );
  }
}

/// Carries the whole token palette in the theme, for the colors Material has no slot for.
class SolarisColors extends ThemeExtension<SolarisColors> {
  const SolarisColors(this.palette);

  final SolarisPalette palette;

  @override
  SolarisColors copyWith({SolarisPalette? palette}) =>
      SolarisColors(palette ?? this.palette);

  @override
  SolarisColors lerp(SolarisColors? other, double t) =>
      other == null || t < 0.5 ? this : other;
}

/// The full token palette of the current theme.
extension SolarisPaletteContext on BuildContext {
  SolarisPalette get palette =>
      Theme.of(this).extension<SolarisColors>()?.palette ?? SolarisPalette.dark;
}
