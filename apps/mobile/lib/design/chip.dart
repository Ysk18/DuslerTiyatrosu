import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../theme/solaris_theme.dart';
import 'ids.dart';

/// The kinds of C-CHIP.
enum ChipKind {
  /// One of several choices that can be on at once (search filters).
  filter,

  /// The one choice of a group.
  choice,

  /// An active filter with × to remove it.
  removable,

  /// Opens a picker: ends with ▾ ("Turkey").
  dropdown,
}

/// C-CHIP: 36 dp visual, 48 dp hit area. Selected is never colour only: it adds the check icon
/// and the `accent.container` fill.
class SolarisChip extends StatelessWidget {
  const SolarisChip({
    super.key,
    this.id,
    required this.label,
    this.selected = false,
    this.onTap,
    this.kind = ChipKind.filter,
    this.icon,
    this.enabled = true,
  });

  final String? id;
  final String label;
  final bool selected;

  /// Toggles, picks, opens the picker or removes ([ChipKind.removable]).
  final VoidCallback? onTap;
  final ChipKind kind;
  final IconData? icon;
  final bool enabled;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final on = selected || kind == ChipKind.removable;
    final active = enabled && onTap != null;
    final foreground = !enabled
        ? colors.textTertiary
        : on
        ? colors.textPrimary
        : colors.textSecondary;
    final leading = on && kind != ChipKind.removable
        ? Symbols.check_rounded
        : icon;
    final trailing = switch (kind) {
      ChipKind.removable => Symbols.close_rounded,
      ChipKind.dropdown => Symbols.expand_more_rounded,
      _ => null,
    };
    final chip = Container(
      height: 36,
      padding: EdgeInsets.only(
        left: leading == null ? 14 : 10,
        right: trailing == null ? 14 : 10,
      ),
      decoration: BoxDecoration(
        color: on && enabled ? colors.accentContainer : Colors.transparent,
        borderRadius: BorderRadius.circular(SolarisRadius.full),
        border: Border.all(
          color: !enabled
              ? colors.outlineSubtle
              : on
              ? colors.accentText
              : colors.outlineStrong,
        ),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          if (leading != null) ...[
            Icon(leading, size: 18, color: foreground),
            const SizedBox(width: 6),
          ],
          Flexible(
            child: Text(
              label,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: context.type.labelL.copyWith(color: foreground),
            ),
          ),
          if (trailing != null) ...[
            const SizedBox(width: SolarisSpacing.s1),
            Icon(trailing, size: 18, color: foreground),
          ],
        ],
      ),
    );
    return withTestId(
      id,
      Semantics(
        button: true,
        selected: kind == ChipKind.removable ? null : selected,
        enabled: active,
        label: kind == ChipKind.removable ? 'Remove filter $label' : label,
        excludeSemantics: true,
        onTap: active ? onTap : null,
        child: GestureDetector(
          behavior: HitTestBehavior.opaque,
          onTap: active ? onTap : null,
          child: ConstrainedBox(
            constraints: const BoxConstraints(minHeight: SolarisSize.touchMin),
            child: Align(widthFactor: 1, heightFactor: 1, child: chip),
          ),
        ),
      ),
    );
  }
}
