import 'package:flutter/material.dart';

import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';

/// A failure the user should read now, announced to screen readers.
class ErrorLine extends StatelessWidget {
  const ErrorLine({super.key, required this.text});

  final String text;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Semantics(
      liveRegion: true,
      child: Container(
        margin: const EdgeInsets.only(top: SolarisSpacing.s2),
        padding: const EdgeInsets.symmetric(
          horizontal: SolarisSpacing.s3,
          vertical: SolarisSpacing.s2,
        ),
        decoration: BoxDecoration(
          color: palette.dangerContainer,
          borderRadius: BorderRadius.circular(SolarisRadius.s),
        ),
        child: Text(
          text,
          style: Theme.of(context).textTheme.bodyMedium
              ?.copyWith(color: palette.dangerText),
        ),
      ),
    );
  }
}

/// Shows [text] as a short confirmation or failure at the bottom of the screen.
void showToast(BuildContext context, String text) {
  ScaffoldMessenger.maybeOf(context)
    ?..hideCurrentSnackBar()
    ..showSnackBar(SnackBar(content: Text(text)));
}
