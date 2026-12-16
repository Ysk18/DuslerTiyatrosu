import 'package:flutter/material.dart';

import 'tokens.g.dart';

export 'tokens.g.dart';

/// The Material themes of Solaris, built only from the design tokens (`tokens.g.dart`, generated
/// from `design/tokens/solaris.tokens.json`).
///
/// Screens never hard-code a colour, size or font: they read [SolarisColors] with
/// `context.colors`, the text styles with `context.type` and the spacing, radius, size and motion
/// constants of `tokens.g.dart` (`SolarisSpacing.s4`, `SolarisRadius.m`, …). Material widgets
/// pick up the same values from the [ThemeData] built here. The tokens are mapped by hand, never
/// with `ColorScheme.fromSeed`, so nothing looks stock (design system page).
abstract final class SolarisTheme {
  /// The app's theme; every screen is designed in it.
  static ThemeData dark() => _build(SolarisColors.dark, Brightness.dark);

  /// Exists as tokens; screens are not designed for it yet.
  static ThemeData light() => _build(SolarisColors.light, Brightness.light);

  static ThemeData _build(SolarisColors c, Brightness brightness) {
    final scheme = ColorScheme(
      brightness: brightness,
      primary: c.accentFill,
      onPrimary: c.accentOnFill,
      primaryContainer: c.accentContainer,
      onPrimaryContainer: c.textPrimary,
      secondary: c.accentText,
      onSecondary: c.surface0,
      secondaryContainer: c.accentContainer,
      onSecondaryContainer: c.textPrimary,
      tertiary: c.verifiedTick,
      onTertiary: c.surface0,
      error: c.dangerText,
      onError: c.surface0,
      errorContainer: c.dangerContainer,
      onErrorContainer: c.dangerText,
      surface: c.surface0,
      onSurface: c.textPrimary,
      onSurfaceVariant: c.textSecondary,
      surfaceContainerLowest: c.surface0,
      surfaceContainerLow: c.surface1,
      surfaceContainer: c.surface2,
      surfaceContainerHigh: c.surface3,
      surfaceContainerHighest: c.surface3,
      surfaceTint: Colors.transparent,
      outline: c.outlineStrong,
      outlineVariant: c.outlineSubtle,
      scrim: c.scrimDefault,
      shadow: Colors.black,
      inverseSurface: c.textPrimary,
      onInverseSurface: c.surface0,
      inversePrimary: c.accentText,
    );
    final type = SolarisType.of(c);
    final text = TextTheme(
      displayLarge: type.displayXl,
      displayMedium: type.displayL,
      displaySmall: type.displayM,
      headlineLarge: type.displayM,
      headlineMedium: type.displayS,
      headlineSmall: type.displayS,
      titleLarge: type.titleL,
      titleMedium: type.titleM,
      titleSmall: type.labelL,
      bodyLarge: type.bodyL,
      bodyMedium: type.bodyM,
      bodySmall: type.labelM.copyWith(color: c.textSecondary),
      labelLarge: type.labelL,
      labelMedium: type.labelM,
      labelSmall: type.monoS,
    );

    const touch = Size(SolarisSize.touchMin, SolarisSize.touchMin);
    final buttonShape = RoundedRectangleBorder(
      borderRadius: BorderRadius.circular(SolarisRadius.m),
    );
    OutlineInputBorder field(Color color, [double width = 1]) =>
        OutlineInputBorder(
          borderRadius: BorderRadius.circular(SolarisRadius.m),
          borderSide: BorderSide(color: color, width: width),
        );

    return ThemeData(
      useMaterial3: true,
      brightness: brightness,
      colorScheme: scheme,
      fontFamily: SolarisFonts.body,
      textTheme: text,
      primaryTextTheme: text,
      scaffoldBackgroundColor: c.surface0,
      canvasColor: c.surface0,
      // Pressed: the surface steps up one level (design system, C-BUTTON), no stock ripple.
      splashFactory: InkRipple.splashFactory,
      splashColor: c.textPrimary.withValues(alpha: 0.08),
      highlightColor: c.textPrimary.withValues(alpha: 0.06),
      hoverColor: c.textPrimary.withValues(alpha: 0.04),
      focusColor: c.accentText.withValues(alpha: 0.16),
      materialTapTargetSize: MaterialTapTargetSize.padded,
      visualDensity: VisualDensity.standard,
      iconTheme: IconThemeData(color: c.textPrimary, size: 24),
      dividerTheme: DividerThemeData(
        color: c.outlineSubtle,
        thickness: 1,
        space: 1,
      ),
      extensions: [c, type],
      appBarTheme: AppBarTheme(
        backgroundColor: c.surface0,
        foregroundColor: c.textPrimary,
        surfaceTintColor: Colors.transparent,
        elevation: 0,
        scrolledUnderElevation: 0,
        toolbarHeight: SolarisSize.appBar,
        titleTextStyle: type.displayS,
      ),
      navigationBarTheme: NavigationBarThemeData(
        height: SolarisSize.bottomNav,
        backgroundColor: c.surface1,
        surfaceTintColor: Colors.transparent,
        indicatorColor: Colors.transparent,
        labelTextStyle: WidgetStateProperty.resolveWith(
          (states) => type.labelM.copyWith(
            color: states.contains(WidgetState.selected)
                ? c.textPrimary
                : c.textTertiary,
          ),
        ),
      ),
      filledButtonTheme: FilledButtonThemeData(
        style: FilledButton.styleFrom(
          minimumSize: touch,
          shape: buttonShape,
          textStyle: type.labelL,
          backgroundColor: c.accentFill,
          foregroundColor: c.accentOnFill,
        ),
      ),
      outlinedButtonTheme: OutlinedButtonThemeData(
        style: OutlinedButton.styleFrom(
          minimumSize: touch,
          shape: buttonShape,
          textStyle: type.labelL,
          foregroundColor: c.textPrimary,
          backgroundColor: c.surface3,
          side: BorderSide(color: c.outlineSubtle),
        ),
      ),
      textButtonTheme: TextButtonThemeData(
        style: TextButton.styleFrom(
          minimumSize: touch,
          shape: buttonShape,
          textStyle: type.labelL,
          foregroundColor: c.accentText,
        ),
      ),
      iconButtonTheme: IconButtonThemeData(
        style: IconButton.styleFrom(
          minimumSize: touch,
          foregroundColor: c.textPrimary,
        ),
      ),
      inputDecorationTheme: InputDecorationTheme(
        filled: true,
        fillColor: c.surface1,
        labelStyle: type.bodyM.copyWith(color: c.textSecondary),
        hintStyle: type.bodyL.copyWith(color: c.textTertiary),
        errorStyle: type.labelM.copyWith(color: c.dangerText),
        contentPadding: const EdgeInsets.symmetric(
          horizontal: SolarisSpacing.s3,
          vertical: SolarisSpacing.s3,
        ),
        enabledBorder: field(c.outlineStrong),
        focusedBorder: field(c.accentText, 2),
        errorBorder: field(c.dangerText, 2),
        focusedErrorBorder: field(c.dangerText, 2),
        disabledBorder: field(c.outlineSubtle),
        border: field(c.outlineStrong),
      ),
      textSelectionTheme: TextSelectionThemeData(
        cursorColor: c.accentText,
        selectionColor: c.accentText.withValues(alpha: 0.32),
        selectionHandleColor: c.accentText,
      ),
      cardTheme: CardThemeData(
        color: c.surface2,
        surfaceTintColor: Colors.transparent,
        elevation: 0,
        margin: EdgeInsets.zero,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(SolarisRadius.l),
        ),
      ),
      bottomSheetTheme: BottomSheetThemeData(
        backgroundColor: c.surface3,
        modalBackgroundColor: c.surface3,
        surfaceTintColor: Colors.transparent,
        modalBarrierColor: c.scrimDefault,
        showDragHandle: false,
        shape: const RoundedRectangleBorder(
          borderRadius: BorderRadius.vertical(
            top: Radius.circular(SolarisRadius.sheet),
          ),
        ),
      ),
      dialogTheme: DialogThemeData(
        backgroundColor: c.surface3,
        surfaceTintColor: Colors.transparent,
        barrierColor: c.scrimDefault,
        titleTextStyle: type.displayS,
        contentTextStyle: type.bodyM.copyWith(color: c.textSecondary),
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(SolarisRadius.l),
        ),
      ),
      popupMenuTheme: PopupMenuThemeData(
        color: c.surface3,
        surfaceTintColor: Colors.transparent,
        elevation: 8,
        textStyle: type.bodyL,
        labelTextStyle: WidgetStatePropertyAll(type.bodyL),
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(SolarisRadius.m),
        ),
      ),
      snackBarTheme: SnackBarThemeData(
        backgroundColor: c.surface3,
        contentTextStyle: type.bodyM,
        actionTextColor: c.accentText,
        behavior: SnackBarBehavior.floating,
        elevation: 8,
        insetPadding: const EdgeInsets.all(SolarisSpacing.s4),
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(SolarisRadius.m),
        ),
      ),
      tooltipTheme: TooltipThemeData(
        textStyle: type.labelM,
        decoration: BoxDecoration(
          color: c.surface3,
          borderRadius: BorderRadius.circular(SolarisRadius.s),
        ),
      ),
      progressIndicatorTheme: ProgressIndicatorThemeData(
        color: c.accentText,
        linearTrackColor: c.surface2,
        circularTrackColor: Colors.transparent,
      ),
      radioTheme: RadioThemeData(
        fillColor: WidgetStateProperty.resolveWith(
          (states) => states.contains(WidgetState.selected)
              ? c.accentText
              : c.textTertiary,
        ),
      ),
      checkboxTheme: CheckboxThemeData(
        fillColor: WidgetStateProperty.resolveWith(
          (states) => states.contains(WidgetState.selected)
              ? c.accentFill
              : Colors.transparent,
        ),
        checkColor: WidgetStatePropertyAll(c.accentOnFill),
        side: BorderSide(color: c.outlineStrong, width: 1.5),
      ),
      switchTheme: SwitchThemeData(
        thumbColor: WidgetStateProperty.resolveWith(
          (states) => states.contains(WidgetState.selected)
              ? c.accentOnFill
              : c.textTertiary,
        ),
        trackColor: WidgetStateProperty.resolveWith(
          (states) =>
              states.contains(WidgetState.selected) ? c.accentFill : c.surface2,
        ),
        trackOutlineColor: WidgetStateProperty.resolveWith(
          (states) => states.contains(WidgetState.selected)
              ? c.accentFill
              : c.outlineStrong,
        ),
      ),
      tabBarTheme: TabBarThemeData(
        labelColor: c.textPrimary,
        unselectedLabelColor: c.textTertiary,
        labelStyle: type.titleM,
        unselectedLabelStyle: type.titleM,
        indicatorColor: c.accentFill,
        dividerColor: c.outlineSubtle,
      ),
      listTileTheme: ListTileThemeData(
        iconColor: c.textSecondary,
        textColor: c.textPrimary,
        titleTextStyle: type.bodyL,
        subtitleTextStyle: type.labelM.copyWith(color: c.textTertiary),
        minTileHeight: SolarisSpacing.s12 + SolarisSpacing.s2,
      ),
    );
  }
}

/// Every semantic colour of the token file (`color.dark.*` / `color.light.*`), as a theme
/// extension: `context.colors.surface0`, `context.colors.accentText`.
@immutable
class SolarisColors extends ThemeExtension<SolarisColors> {
  const SolarisColors({
    required this.surface0,
    required this.surface1,
    required this.surface2,
    required this.surface3,
    required this.outlineSubtle,
    required this.outlineStrong,
    required this.textPrimary,
    required this.textSecondary,
    required this.textTertiary,
    required this.accentFill,
    required this.accentOnFill,
    required this.accentText,
    required this.accentContainer,
    required this.successText,
    required this.successContainer,
    required this.warningText,
    required this.warningContainer,
    required this.dangerText,
    required this.dangerContainer,
    required this.verifiedTick,
    required this.verifiedContainer,
    required this.verifiedText,
    required this.spoilerVeil,
    required this.spoilerText,
    required this.scrimDefault,
    required this.scrimPoster,
  });

  /// The colours of one palette of `tokens.g.dart`.
  factory SolarisColors.from(SolarisPalette p) => SolarisColors(
    surface0: p.surface0,
    surface1: p.surface1,
    surface2: p.surface2,
    surface3: p.surface3,
    outlineSubtle: p.outlineSubtle,
    outlineStrong: p.outlineStrong,
    textPrimary: p.textPrimary,
    textSecondary: p.textSecondary,
    textTertiary: p.textTertiary,
    accentFill: p.accentFill,
    accentOnFill: p.accentOnFill,
    accentText: p.accentText,
    accentContainer: p.accentContainer,
    successText: p.successText,
    successContainer: p.successContainer,
    warningText: p.warningText,
    warningContainer: p.warningContainer,
    dangerText: p.dangerText,
    dangerContainer: p.dangerContainer,
    verifiedTick: p.verifiedTick,
    verifiedContainer: p.verifiedContainer,
    verifiedText: p.verifiedText,
    spoilerVeil: p.spoilerVeil,
    spoilerText: p.spoilerText,
    scrimDefault: p.scrimDefault,
    scrimPoster: p.scrimPoster,
  );

  static final dark = SolarisColors.from(SolarisPalette.dark);
  static final light = SolarisColors.from(SolarisPalette.light);

  /// App background.
  final Color surface0;

  /// Nav bars, fields, grouped rows.
  final Color surface1;

  /// Cards, other people's bubbles.
  final Color surface2;

  /// Sheets, dialogs, toasts, menus.
  final Color surface3;

  /// Dividers (decorative).
  final Color outlineSubtle;

  /// Input and chip borders.
  final Color outlineStrong;
  final Color textPrimary;
  final Color textSecondary;

  /// Tertiary text, inactive icons.
  final Color textTertiary;

  /// Primary buttons, the active nav marker, badges. Never the only signal.
  final Color accentFill;

  /// Text on [accentFill].
  final Color accentOnFill;

  /// Links, stars, the focus ring, accent text.
  final Color accentText;

  /// Own bubbles, selected chips.
  final Color accentContainer;
  final Color successText;
  final Color successContainer;

  /// Pending, changed, offline.
  final Color warningText;
  final Color warningContainer;

  /// Destructive actions, errors.
  final Color dangerText;
  final Color dangerContainer;

  /// The blue tick only.
  final Color verifiedTick;
  final Color verifiedContainer;
  final Color verifiedText;
  final Color spoilerVeil;
  final Color spoilerText;

  /// Behind sheets and dialogs.
  final Color scrimDefault;

  /// The bottom scrim for text over posters.
  final LinearGradient scrimPoster;

  @override
  SolarisColors copyWith({
    Color? surface0,
    Color? surface1,
    Color? surface2,
    Color? surface3,
    Color? outlineSubtle,
    Color? outlineStrong,
    Color? textPrimary,
    Color? textSecondary,
    Color? textTertiary,
    Color? accentFill,
    Color? accentOnFill,
    Color? accentText,
    Color? accentContainer,
    Color? successText,
    Color? successContainer,
    Color? warningText,
    Color? warningContainer,
    Color? dangerText,
    Color? dangerContainer,
    Color? verifiedTick,
    Color? verifiedContainer,
    Color? verifiedText,
    Color? spoilerVeil,
    Color? spoilerText,
    Color? scrimDefault,
    LinearGradient? scrimPoster,
  }) => SolarisColors(
    surface0: surface0 ?? this.surface0,
    surface1: surface1 ?? this.surface1,
    surface2: surface2 ?? this.surface2,
    surface3: surface3 ?? this.surface3,
    outlineSubtle: outlineSubtle ?? this.outlineSubtle,
    outlineStrong: outlineStrong ?? this.outlineStrong,
    textPrimary: textPrimary ?? this.textPrimary,
    textSecondary: textSecondary ?? this.textSecondary,
    textTertiary: textTertiary ?? this.textTertiary,
    accentFill: accentFill ?? this.accentFill,
    accentOnFill: accentOnFill ?? this.accentOnFill,
    accentText: accentText ?? this.accentText,
    accentContainer: accentContainer ?? this.accentContainer,
    successText: successText ?? this.successText,
    successContainer: successContainer ?? this.successContainer,
    warningText: warningText ?? this.warningText,
    warningContainer: warningContainer ?? this.warningContainer,
    dangerText: dangerText ?? this.dangerText,
    dangerContainer: dangerContainer ?? this.dangerContainer,
    verifiedTick: verifiedTick ?? this.verifiedTick,
    verifiedContainer: verifiedContainer ?? this.verifiedContainer,
    verifiedText: verifiedText ?? this.verifiedText,
    spoilerVeil: spoilerVeil ?? this.spoilerVeil,
    spoilerText: spoilerText ?? this.spoilerText,
    scrimDefault: scrimDefault ?? this.scrimDefault,
    scrimPoster: scrimPoster ?? this.scrimPoster,
  );

  @override
  SolarisColors lerp(SolarisColors? other, double t) {
    if (other == null) return this;
    Color l(Color a, Color b) => Color.lerp(a, b, t)!;
    return SolarisColors(
      surface0: l(surface0, other.surface0),
      surface1: l(surface1, other.surface1),
      surface2: l(surface2, other.surface2),
      surface3: l(surface3, other.surface3),
      outlineSubtle: l(outlineSubtle, other.outlineSubtle),
      outlineStrong: l(outlineStrong, other.outlineStrong),
      textPrimary: l(textPrimary, other.textPrimary),
      textSecondary: l(textSecondary, other.textSecondary),
      textTertiary: l(textTertiary, other.textTertiary),
      accentFill: l(accentFill, other.accentFill),
      accentOnFill: l(accentOnFill, other.accentOnFill),
      accentText: l(accentText, other.accentText),
      accentContainer: l(accentContainer, other.accentContainer),
      successText: l(successText, other.successText),
      successContainer: l(successContainer, other.successContainer),
      warningText: l(warningText, other.warningText),
      warningContainer: l(warningContainer, other.warningContainer),
      dangerText: l(dangerText, other.dangerText),
      dangerContainer: l(dangerContainer, other.dangerContainer),
      verifiedTick: l(verifiedTick, other.verifiedTick),
      verifiedContainer: l(verifiedContainer, other.verifiedContainer),
      verifiedText: l(verifiedText, other.verifiedText),
      spoilerVeil: l(spoilerVeil, other.spoilerVeil),
      spoilerText: l(spoilerText, other.spoilerText),
      scrimDefault: l(scrimDefault, other.scrimDefault),
      scrimPoster: LinearGradient.lerp(scrimPoster, other.scrimPoster, t)!,
    );
  }
}

/// The text styles of the token file by name (`typography.style.*`), coloured with
/// `textPrimary`: `context.type.displayL`. Display and mono styles are written in capitals by
/// the design; Flutter has no text-transform, so use [DisplayText] (or `toUpperCase()`) for them.
@immutable
class SolarisType extends ThemeExtension<SolarisType> {
  const SolarisType({
    required this.displayXl,
    required this.displayL,
    required this.displayM,
    required this.displayS,
    required this.titleL,
    required this.titleM,
    required this.bodyL,
    required this.bodyM,
    required this.labelL,
    required this.labelM,
    required this.monoS,
  });

  factory SolarisType.of(SolarisColors colors) {
    TextStyle c(TextStyle style) => style.copyWith(color: colors.textPrimary);
    return SolarisType(
      displayXl: c(SolarisText.displayXl),
      displayL: c(SolarisText.displayL),
      displayM: c(SolarisText.displayM),
      displayS: c(SolarisText.displayS),
      titleL: c(SolarisText.titleL),
      titleM: c(SolarisText.titleM),
      bodyL: c(SolarisText.bodyL),
      bodyM: c(SolarisText.bodyM),
      labelL: c(SolarisText.labelL),
      labelM: c(SolarisText.labelM),
      monoS: c(SolarisText.monoS),
    );
  }

  /// Big Shoulders Display 800 · 48/44 · caps.
  final TextStyle displayXl;

  /// Big Shoulders Display 800 · 36/36 · caps.
  final TextStyle displayL;

  /// Big Shoulders Display 800 · 28/30 · caps.
  final TextStyle displayM;

  /// Big Shoulders Display · 22/24 · caps: app bar titles, section heads.
  final TextStyle displayS;

  /// Instrument Sans 600 · 20/26.
  final TextStyle titleL;

  /// Instrument Sans 600 · 17/22.
  final TextStyle titleM;

  /// Instrument Sans 400 · 16/24.
  final TextStyle bodyL;

  /// Instrument Sans 400 · 14/20, the smallest body text.
  final TextStyle bodyM;

  /// Instrument Sans 600 · 14/20: buttons, names.
  final TextStyle labelL;

  /// Instrument Sans 600 · 12/16, the smallest UI text.
  final TextStyle labelM;

  /// IBM Plex Mono 500 · 11/14 · caps: data and eyebrows only.
  final TextStyle monoS;

  @override
  SolarisType copyWith({
    TextStyle? displayXl,
    TextStyle? displayL,
    TextStyle? displayM,
    TextStyle? displayS,
    TextStyle? titleL,
    TextStyle? titleM,
    TextStyle? bodyL,
    TextStyle? bodyM,
    TextStyle? labelL,
    TextStyle? labelM,
    TextStyle? monoS,
  }) => SolarisType(
    displayXl: displayXl ?? this.displayXl,
    displayL: displayL ?? this.displayL,
    displayM: displayM ?? this.displayM,
    displayS: displayS ?? this.displayS,
    titleL: titleL ?? this.titleL,
    titleM: titleM ?? this.titleM,
    bodyL: bodyL ?? this.bodyL,
    bodyM: bodyM ?? this.bodyM,
    labelL: labelL ?? this.labelL,
    labelM: labelM ?? this.labelM,
    monoS: monoS ?? this.monoS,
  );

  @override
  SolarisType lerp(SolarisType? other, double t) {
    if (other == null) return this;
    TextStyle l(TextStyle a, TextStyle b) => TextStyle.lerp(a, b, t)!;
    return SolarisType(
      displayXl: l(displayXl, other.displayXl),
      displayL: l(displayL, other.displayL),
      displayM: l(displayM, other.displayM),
      displayS: l(displayS, other.displayS),
      titleL: l(titleL, other.titleL),
      titleM: l(titleM, other.titleM),
      bodyL: l(bodyL, other.bodyL),
      bodyM: l(bodyM, other.bodyM),
      labelL: l(labelL, other.labelL),
      labelM: l(labelM, other.labelM),
      monoS: l(monoS, other.monoS),
    );
  }
}

/// The theme's tokens from any widget.
extension SolarisThemeContext on BuildContext {
  /// Every semantic colour of the current theme.
  SolarisColors get colors =>
      Theme.of(this).extension<SolarisColors>() ?? SolarisColors.dark;

  /// The text styles by token name.
  SolarisType get type =>
      Theme.of(this).extension<SolarisType>() ??
      SolarisType.of(SolarisColors.dark);

  /// Whether the platform asks for reduced motion (`motion.reduced` in the tokens).
  bool get reduceMotion => MediaQuery.maybeDisableAnimationsOf(this) ?? false;

  /// [normal] (a `SolarisMotion` duration), or its reduced-motion version: instant and fast
  /// become 0 ms, base a 120 ms crossfade, slow and leader 0 ms (cards swap, bars jump).
  Duration motion(Duration normal) {
    if (!reduceMotion) return normal;
    if (normal == SolarisMotion.base) return SolarisMotion.reducedBase;
    return Duration.zero;
  }
}

/// Display text as the design writes it: in capitals, while screen readers get the words as
/// written ([text]), never letter by letter.
class DisplayText extends StatelessWidget {
  const DisplayText(
    this.text, {
    super.key,
    this.style,
    this.maxLines,
    this.overflow,
    this.textAlign,
  });

  final String text;

  /// One of the display styles (`context.type.displayS` by default).
  final TextStyle? style;
  final int? maxLines;
  final TextOverflow? overflow;
  final TextAlign? textAlign;

  @override
  Widget build(BuildContext context) => Text(
    text.toUpperCase(),
    style: style ?? context.type.displayS,
    maxLines: maxLines,
    overflow: overflow,
    textAlign: textAlign,
    semanticsLabel: text,
  );
}
