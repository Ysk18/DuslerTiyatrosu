import 'package:flutter/material.dart';

import '../theme/solaris_theme.dart';
import 'button.dart';
import 'ids.dart';

/// C-NOT-FOUND: the one design for a missing, hidden, blocked or deleted target. It never says
/// "blocked" or "private". Go back ([onBack], `<id>.go-back`) and Go to Home ([onHome],
/// `<id>.go-home`). The app's not-found screen (M-SYSTEM-01) puts it under a Back app bar.
class NotFound extends StatelessWidget {
  const NotFound({
    super.key,
    this.id,
    this.title = 'Nothing here',
    this.text = "This page doesn't exist, or it's no longer available.",
    this.onBack,
    this.onHome,
    this.markRoot = true,
  });

  /// The test id; the buttons are `<id>.go-back` and `<id>.go-home`.
  final String? id;

  /// Puts [id] on the root too. The not-found screen puts it on its scaffold instead.
  final bool markRoot;
  final String title;
  final String text;
  final VoidCallback? onBack;
  final VoidCallback? onHome;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    return withTestId(
      markRoot ? id : null,
      Padding(
        padding: const EdgeInsets.all(SolarisSpacing.s6),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Expanded(
              child: Center(
                child: SingleChildScrollView(
                  child: Column(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      ExcludeSemantics(
                        child: Container(
                          width: 136,
                          height: 96,
                          decoration: BoxDecoration(
                            borderRadius: BorderRadius.circular(6),
                            border: Border.all(
                              color: colors.outlineStrong,
                              width: 2,
                            ),
                            gradient: RadialGradient(
                              colors: [colors.surface2, colors.surface0],
                            ),
                          ),
                        ),
                      ),
                      const SizedBox(height: SolarisSpacing.s6),
                      Semantics(
                        header: true,
                        child: DisplayText(
                          title,
                          textAlign: TextAlign.center,
                          style: type.displayL,
                        ),
                      ),
                      const SizedBox(height: SolarisSpacing.s3),
                      Text(
                        text,
                        textAlign: TextAlign.center,
                        style: type.bodyL.copyWith(color: colors.textSecondary),
                      ),
                    ],
                  ),
                ),
              ),
            ),
            if (onBack != null)
              Button.secondary(
                id: id == null ? null : '$id.go-back',
                label: 'Go back',
                expand: true,
                onPressed: onBack,
              ),
            if (onHome != null) ...[
              const SizedBox(height: SolarisSpacing.s2),
              Button.ghost(
                id: id == null ? null : '$id.go-home',
                label: 'Go to Home',
                expand: true,
                onPressed: onHome,
              ),
            ],
          ],
        ),
      ),
    );
  }
}
