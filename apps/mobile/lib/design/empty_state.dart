import 'package:flutter/material.dart';

import '../theme/solaris_theme.dart';
import 'button.dart';
import 'ids.dart';

/// C-EMPTY-STATE: nothing to show, calm and never blaming. An outlined frame (or an [icon]), the
/// display title, one line and at most one action ([actionLabel] / [onAction], a ghost button).
/// [card] puts it on `surface.1` (inside a list section); a full page leaves it bare.
class EmptyState extends StatelessWidget {
  const EmptyState({
    super.key,
    this.id,
    this.icon,
    required this.title,
    this.text,
    this.actionLabel,
    this.onAction,
    this.card = true,
  });

  final String? id;
  final IconData? icon;
  final String title;
  final String? text;
  final String? actionLabel;
  final VoidCallback? onAction;
  final bool card;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final body = Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        ExcludeSemantics(
          child: icon == null
              ? Container(
                  width: 56,
                  height: 40,
                  decoration: BoxDecoration(
                    border: Border.all(color: colors.outlineStrong, width: 2),
                    borderRadius: BorderRadius.circular(SolarisRadius.xs),
                  ),
                )
              : Icon(icon, size: 36, color: colors.textTertiary),
        ),
        const SizedBox(height: SolarisSpacing.s4),
        Semantics(
          header: true,
          child: DisplayText(
            title,
            textAlign: TextAlign.center,
            style: type.displayS.copyWith(fontSize: 20),
          ),
        ),
        if (text != null) ...[
          const SizedBox(height: SolarisSpacing.s2),
          Text(
            text!,
            textAlign: TextAlign.center,
            style: type.bodyM.copyWith(color: colors.textSecondary),
          ),
        ],
        if (actionLabel != null) ...[
          const SizedBox(height: SolarisSpacing.s2),
          Button.ghost(
            id: id == null ? null : '$id.action',
            label: actionLabel!,
            onPressed: onAction,
          ),
        ],
      ],
    );
    return withTestId(
      id,
      Container(
        width: double.infinity,
        padding: const EdgeInsets.symmetric(
          horizontal: SolarisSpacing.s6,
          vertical: SolarisSpacing.s8,
        ),
        decoration: card
            ? BoxDecoration(
                color: colors.surface1,
                borderRadius: BorderRadius.circular(SolarisRadius.m),
              )
            : null,
        child: body,
      ),
    );
  }
}
