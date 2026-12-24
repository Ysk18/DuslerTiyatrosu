import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../theme/solaris_theme.dart';
import 'ids.dart';

/// One option of a [Segmented] control.
class SegmentedOption<T> {
  const SegmentedOption({
    required this.value,
    required this.label,
    this.icon,
    this.id,
  });

  final T value;
  final String label;

  /// Drawn above the label (the privacy level of the whole profile).
  final IconData? icon;

  /// The option's test id suffix (`public` → `<id>.public`).
  final String? id;
}

/// C-SEGMENTED: a 2–3 way choice of equal tiles (privacy level, view toggles), a radio group
/// with text labels. The selected tile gets the check and the `accent.container` fill, never
/// colour alone. [limitReason] shows under it with a lock when a stricter level applies
/// ("Limited by profile: Private. Only you can see it."); the choice stays open.
class Segmented<T> extends StatelessWidget {
  const Segmented({
    super.key,
    this.id,
    required this.options,
    required this.value,
    required this.onChanged,
    this.limitReason,
    this.label,
  });

  final String? id;
  final List<SegmentedOption<T>> options;
  final T? value;

  /// `null` disables every option (while saving, or rate-limited).
  final ValueChanged<T>? onChanged;
  final String? limitReason;

  /// The group's name for screen readers ("Who can see my cinema").
  final String? label;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final hasIcons = options.any((o) => o.icon != null);
    // Three words side by side have no room for the check: it goes to the corner
    // (M-PRIVACY-01.saving).
    final corner = !hasIcons && options.length > 2;
    final tiles = <Widget>[];
    for (final option in options) {
      final selected = option.value == value;
      final enabled = onChanged != null;
      final foreground = selected
          ? colors.textPrimary
          : enabled
          ? colors.textSecondary
          : colors.textTertiary;
      Widget tile = AnimatedContainer(
        duration: context.motion(SolarisMotion.fast),
        constraints: BoxConstraints(
          minHeight: hasIcons ? 72 : SolarisSize.touchMin,
        ),
        padding: EdgeInsets.symmetric(
          horizontal: corner ? SolarisSpacing.s1 : SolarisSpacing.s2,
          vertical: SolarisSpacing.s2,
        ),
        decoration: BoxDecoration(
          color: selected ? colors.accentContainer : colors.surface0,
          borderRadius: BorderRadius.circular(SolarisRadius.m),
          border: Border.all(
            color: selected ? colors.accentText : colors.outlineSubtle,
          ),
        ),
        child: Stack(
          clipBehavior: Clip.none,
          children: [
            if (corner && selected)
              Positioned(
                top: -SolarisSpacing.s1,
                right: 0,
                child: Icon(
                  Symbols.check_rounded,
                  size: 14,
                  color: colors.textPrimary,
                ),
              ),
            Center(
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  if (option.icon != null) ...[
                    Icon(
                      option.icon,
                      size: 22,
                      fill: selected ? 1 : 0,
                      color: foreground,
                    ),
                    const SizedBox(height: SolarisSpacing.s1 + 2),
                  ],
                  // The check sits before the label ('✓ Range', RR-083).
                  Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      if (selected && !hasIcons && !corner) ...[
                        Icon(
                          Symbols.check_rounded,
                          size: 16,
                          color: colors.textPrimary,
                        ),
                        const SizedBox(width: SolarisSpacing.s1),
                      ],
                      Flexible(
                        child: Text(
                          option.label,
                          textAlign: TextAlign.center,
                          maxLines: 2,
                          overflow: TextOverflow.ellipsis,
                          style: type.labelL.copyWith(color: foreground),
                        ),
                      ),
                    ],
                  ),
                ],
              ),
            ),
          ],
        ),
      );
      tile = Semantics(
        inMutuallyExclusiveGroup: true,
        checked: selected,
        button: true,
        enabled: enabled,
        label: option.label,
        excludeSemantics: true,
        onTap: enabled ? () => onChanged!(option.value) : null,
        child: GestureDetector(
          behavior: HitTestBehavior.opaque,
          onTap: enabled ? () => onChanged!(option.value) : null,
          child: tile,
        ),
      );
      tiles.add(
        Expanded(
          child: withTestId(
            id == null || option.id == null ? null : '$id.${option.id}',
            tile,
          ),
        ),
      );
    }
    final reason = limitReason;
    return withTestId(
      id,
      Semantics(
        container: true,
        label: label,
        explicitChildNodes: true,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            IntrinsicHeight(
              child: Row(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  for (var i = 0; i < tiles.length; i++) ...[
                    if (i > 0) const SizedBox(width: SolarisSpacing.s1 + 2),
                    tiles[i],
                  ],
                ],
              ),
            ),
            if (reason != null) ...[
              const SizedBox(height: SolarisSpacing.s2),
              Row(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Icon(
                    Symbols.lock_rounded,
                    size: 16,
                    color: colors.warningText,
                  ),
                  const SizedBox(width: SolarisSpacing.s1 + 2),
                  Expanded(
                    child: Text(
                      reason,
                      style: type.bodyM.copyWith(color: colors.warningText),
                    ),
                  ),
                ],
              ),
            ],
          ],
        ),
      ),
    );
  }
}
