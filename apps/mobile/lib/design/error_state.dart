import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../theme/solaris_theme.dart';
import 'button.dart';
import 'ids.dart';

/// C-ERROR-STATE: could not load. Generic text, never technical detail: "The reel slipped" /
/// "Couldn't load this. Check your connection and try again." / Try again ([onRetry],
/// `<id>.retry`). [inline] is the compact version inside a section; otherwise it fills the
/// page centred.
class ErrorState extends StatelessWidget {
  const ErrorState({
    super.key,
    this.id,
    this.title = 'The reel slipped',
    this.text = "Couldn't load this. Check your connection and try again.",
    required this.onRetry,
    this.inline = false,
  });

  final String? id;
  final String title;
  final String text;
  final VoidCallback? onRetry;
  final bool inline;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final body = Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        Icon(
          Symbols.cloud_off_rounded,
          size: inline ? 32 : 40,
          color: colors.dangerText,
        ),
        const SizedBox(height: SolarisSpacing.s3),
        Semantics(
          header: true,
          child: DisplayText(
            title,
            textAlign: TextAlign.center,
            style: inline
                ? type.displayS.copyWith(fontSize: 20)
                : type.displayM,
          ),
        ),
        const SizedBox(height: SolarisSpacing.s2),
        Text(
          text,
          textAlign: TextAlign.center,
          style: type.bodyM.copyWith(color: colors.textSecondary),
        ),
        if (onRetry != null) ...[
          const SizedBox(height: SolarisSpacing.s4),
          Button.secondary(
            id: id == null ? null : '$id.retry',
            label: 'Try again',
            icon: Symbols.refresh_rounded,
            onPressed: onRetry,
          ),
        ],
      ],
    );
    final padded = Padding(
      padding: EdgeInsets.symmetric(
        horizontal: SolarisSpacing.s6,
        vertical: inline ? SolarisSpacing.s6 : SolarisSpacing.s10,
      ),
      child: body,
    );
    return withTestId(
      id,
      Semantics(
        liveRegion: true,
        container: true,
        child: inline
            ? Container(
                width: double.infinity,
                decoration: BoxDecoration(
                  color: colors.surface1,
                  borderRadius: BorderRadius.circular(SolarisRadius.m),
                ),
                child: padded,
              )
            : Center(child: padded),
      ),
    );
  }
}
