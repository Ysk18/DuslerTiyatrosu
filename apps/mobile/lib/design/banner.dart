import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../theme/solaris_theme.dart';
import 'ids.dart';

/// The kinds of C-BANNER.
enum BannerKind {
  /// "You're offline. Some things may not load." (`warning`).
  offline,

  /// "Reconnecting…" with a spinner (`surface.2`).
  reconnecting,

  /// "Back online" (`success`).
  backOnline,

  /// A standing notice (flag-only mode, changed while open): `surface.2` with an accent icon.
  info,

  /// Something the user must act on (`danger`).
  danger,
}

/// The tones of the inline C-BANNER card.
enum BannerTone {
  /// Information (`surface.2`, an accent icon).
  info,

  /// Something to look at (`warning`).
  warning,

  /// Something went wrong (`danger`).
  danger,

  /// Done (`success`).
  success,
}

/// C-BANNER: a persistent full-width message under the app bar. `role="status"`: screen readers
/// hear it once when it appears. [action] is a short text button at the end ("Turn off",
/// "Reload").
///
/// [SolarisBanner.inline] is the card inside a form or a list (`.e-mail-not-verified`,
/// `.save-failed`): an icon, a bold title, an optional line and an optional action widget, with
/// a 16 dp gap under it.
class SolarisBanner extends StatelessWidget {
  const SolarisBanner({
    super.key,
    this.id,
    required this.kind,
    required String this.text,
    this.icon,
    this.action,
    this.onAction,
    this.actionId,
  }) : title = null,
       tone = null,
       inlineAction = null;

  /// The inline card: [title], an optional [text] and an optional [action] widget (a text
  /// button, a [Button]) in the colours of [tone]; [icon] replaces the tone's icon.
  const SolarisBanner.inline({
    super.key,
    this.id,
    required BannerTone this.tone,
    required String this.title,
    this.text,
    this.icon,
    Widget? action,
  }) : kind = BannerKind.info,
       inlineAction = action,
       action = null,
       onAction = null,
       actionId = null;

  /// The inline card's bold first line (null for the bar).
  final String? title;

  /// The inline card's tone (null for the bar).
  final BannerTone? tone;

  /// The inline card's action.
  final Widget? inlineAction;

  /// The banner's test id (`C-BANNER.offline`, `C-BANNER.flag-only`).
  final String? id;
  final BannerKind kind;

  /// The bar's message, or the inline card's line under the title.
  final String? text;
  final IconData? icon;
  final String? action;
  final VoidCallback? onAction;

  /// Defaults to `<id>.<action in kebab case>`.
  final String? actionId;

  @override
  Widget build(BuildContext context) {
    final tone = this.tone;
    if (tone != null) return _inline(context, tone);
    final colors = context.colors;
    final (background, foreground) = switch (kind) {
      BannerKind.offline => (colors.warningContainer, colors.warningText),
      BannerKind.reconnecting => (colors.surface2, colors.textSecondary),
      BannerKind.backOnline => (colors.successContainer, colors.successText),
      BannerKind.info => (colors.surface2, colors.textPrimary),
      BannerKind.danger => (colors.dangerContainer, colors.dangerText),
    };
    final Widget lead = kind == BannerKind.reconnecting
        ? SizedBox.square(
            dimension: 14,
            child: CircularProgressIndicator(strokeWidth: 2, color: foreground),
          )
        : Icon(
            icon ??
                switch (kind) {
                  BannerKind.offline => Symbols.wifi_off_rounded,
                  BannerKind.backOnline => Symbols.check_circle_rounded,
                  BannerKind.danger => Symbols.error_rounded,
                  _ => Symbols.info_rounded,
                },
            size: 18,
            color: kind == BannerKind.info ? colors.accentText : foreground,
          );
    final centered = action == null;
    final actionText = action;
    return withTestId(
      id,
      Semantics(
        liveRegion: true,
        container: true,
        child: Container(
          width: double.infinity,
          constraints: const BoxConstraints(minHeight: 36),
          color: background,
          padding: EdgeInsets.symmetric(
            horizontal: SolarisSpacing.s4,
            vertical: centered ? SolarisSpacing.s2 : 0,
          ),
          child: Row(
            mainAxisAlignment: centered
                ? MainAxisAlignment.center
                : MainAxisAlignment.start,
            children: [
              lead,
              const SizedBox(width: SolarisSpacing.s2),
              Flexible(
                fit: centered ? FlexFit.loose : FlexFit.tight,
                child: Text(
                  text ?? '',
                  style: context.type.labelL.copyWith(
                    fontSize: 13,
                    color: foreground,
                  ),
                ),
              ),
              if (actionText != null)
                withTestId(
                  actionId ??
                      (id == null
                          ? null
                          : '$id.${actionText.toLowerCase().replaceAll(RegExp('[^a-z0-9]+'), '-')}'),
                  TextButton(
                    onPressed: onAction,
                    style: TextButton.styleFrom(
                      foregroundColor: kind == BannerKind.info
                          ? colors.accentText
                          : foreground,
                    ),
                    child: Text(actionText),
                  ),
                ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _inline(BuildContext context, BannerTone tone) {
    final colors = context.colors;
    final type = context.type;
    final (background, foreground, standard) = switch (tone) {
      BannerTone.info => (
        colors.surface2,
        colors.accentText,
        Symbols.info_rounded,
      ),
      BannerTone.warning => (
        colors.warningContainer,
        colors.warningText,
        Symbols.warning_rounded,
      ),
      BannerTone.danger => (
        colors.dangerContainer,
        colors.dangerText,
        Symbols.error_rounded,
      ),
      BannerTone.success => (
        colors.successContainer,
        colors.successText,
        Symbols.check_circle_rounded,
      ),
    };
    final line = text;
    final action = inlineAction;
    return withTestId(
      id,
      Semantics(
        liveRegion: true,
        container: true,
        child: Container(
          margin: const EdgeInsets.only(bottom: SolarisSpacing.s4),
          padding: const EdgeInsets.fromLTRB(
            SolarisSpacing.s4,
            SolarisSpacing.s3 + 2,
            SolarisSpacing.s4,
            SolarisSpacing.s3 + 2,
          ),
          decoration: BoxDecoration(
            color: background,
            borderRadius: BorderRadius.circular(SolarisRadius.m),
            border: Border.all(color: foreground.withValues(alpha: 0.35)),
          ),
          child: Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Icon(icon ?? standard, size: 22, color: foreground),
              const SizedBox(width: SolarisSpacing.s3),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      title!,
                      style: type.labelL.copyWith(color: colors.textPrimary),
                    ),
                    if (line != null) ...[
                      const SizedBox(height: SolarisSpacing.s1 / 2),
                      Text(
                        line,
                        style: type.bodyM.copyWith(color: colors.textSecondary),
                      ),
                    ],
                    if (action != null) ...[
                      const SizedBox(height: SolarisSpacing.s1),
                      action,
                    ],
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
