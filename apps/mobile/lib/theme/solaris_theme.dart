import 'package:flutter/material.dart';

import 'tokens.g.dart';

/// The Material themes of Solaris, built from the design tokens.
abstract final class SolarisTheme {
  static ThemeData dark() => throw UnimplementedError();

  static ThemeData light() => throw UnimplementedError();
}

/// The full token palette of the current theme.
extension SolarisPaletteContext on BuildContext {
  SolarisPalette get palette => throw UnimplementedError();
}
