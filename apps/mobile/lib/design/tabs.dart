import 'package:flutter/material.dart';

import '../theme/solaris_theme.dart';
import 'ids.dart';

/// One tab of [SolarisTabs]: its [value] (also the end of its test id), [label] and an optional
/// count after the label ([badge], read as [badgeLabel]).
class TabItem {
  const TabItem(this.value, this.label, {this.badge = 0, this.badgeLabel});

  final String value;
  final String label;
  final int badge;
  final String? badgeLabel;
}

/// C-TABS: underlined page tabs sharing the width (M-TWINS-02 Twins · Requests · Matches). The
/// selected tab is in text.primary with the accent underline, the others in text.secondary;
/// each is a 48 dp button, selected for screen readers. Test ids `<id>.<value>`.
class SolarisTabs extends StatelessWidget {
  const SolarisTabs({
    super.key,
    this.id,
    required this.tabs,
    required this.selected,
    required this.onSelect,
  });

  final String? id;
  final List<TabItem> tabs;
  final String selected;
  final ValueChanged<String> onSelect;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    Widget item(TabItem tab) {
      final on = tab.value == selected;
      return Expanded(
        child: withTestId(
          id == null ? null : '$id.${tab.value}',
          Semantics(
            selected: on,
            button: true,
            child: InkWell(
              onTap: () => onSelect(tab.value),
              child: Container(
                height: SolarisSize.touchMin,
                decoration: BoxDecoration(
                  border: Border(
                    bottom: BorderSide(
                      color: on ? colors.accentFill : Colors.transparent,
                      width: 2,
                    ),
                  ),
                ),
                alignment: Alignment.center,
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Flexible(
                      child: Text(
                        tab.label,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: type.labelL.copyWith(
                          color: on ? colors.textPrimary : colors.textSecondary,
                        ),
                      ),
                    ),
                    if (tab.badge > 0) ...[
                      const SizedBox(width: SolarisSpacing.s2),
                      Container(
                        constraints: const BoxConstraints(minWidth: 20),
                        height: 20,
                        padding: const EdgeInsets.symmetric(horizontal: 6),
                        alignment: Alignment.center,
                        decoration: BoxDecoration(
                          color: colors.accentFill,
                          borderRadius: BorderRadius.circular(
                            SolarisRadius.full,
                          ),
                        ),
                        child: Semantics(
                          container: true,
                          label: tab.badgeLabel ?? '${tab.badge}',
                          child: ExcludeSemantics(
                            child: Text(
                              tab.badge > 99 ? '99+' : '${tab.badge}',
                              style: type.labelM.copyWith(
                                color: colors.accentOnFill,
                              ),
                            ),
                          ),
                        ),
                      ),
                    ],
                  ],
                ),
              ),
            ),
          ),
        ),
      );
    }

    return DecoratedBox(
      decoration: BoxDecoration(
        border: Border(bottom: BorderSide(color: colors.outlineSubtle)),
      ),
      child: Row(children: [for (final tab in tabs) item(tab)]),
    );
  }
}
