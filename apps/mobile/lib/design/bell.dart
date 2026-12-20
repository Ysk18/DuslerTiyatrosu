import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../theme/solaris_theme.dart';
import 'ids.dart';

/// "3", "99+".
String badgeCount(int count) => count > 99 ? '99+' : '$count';

/// The small count on the bell and the Rooms tab: `accent.fill`, mono.
class CountBadge extends StatelessWidget {
  const CountBadge({super.key, required this.count});

  final int count;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return Container(
      constraints: const BoxConstraints(minWidth: 18, minHeight: 18),
      padding: const EdgeInsets.symmetric(horizontal: 4),
      decoration: BoxDecoration(
        color: colors.accentFill,
        borderRadius: BorderRadius.circular(9),
        border: Border.all(color: colors.surface0, width: 1.5),
      ),
      alignment: Alignment.center,
      child: Text(
        badgeCount(count),
        style: context.type.monoS.copyWith(
          fontSize: 10,
          height: 1.2,
          letterSpacing: 0,
          fontWeight: FontWeight.w600,
          color: colors.accentOnFill,
        ),
      ),
    );
  }
}

/// C-BELL: the notifications entry in a tab root's app bar, with the unread count (none at 0,
/// "99+" above 99). Labelled "Notifications, 3 unread".
class Bell extends StatelessWidget {
  const Bell({
    super.key,
    this.id,
    required this.unread,
    required this.onPressed,
  });

  /// The screen's bell id, `<screen>.bell` (`M-HOME-01.bell`).
  final String? id;
  final int unread;
  final VoidCallback onPressed;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final label = unread > 0
        ? 'Notifications, ${badgeCount(unread)} unread'
        : 'Notifications';
    return withTestId(
      id,
      Semantics(
        button: true,
        label: label,
        excludeSemantics: true,
        onTap: onPressed,
        child: Tooltip(
          message: label,
          excludeFromSemantics: true,
          child: InkResponse(
            onTap: onPressed,
            radius: 24,
            child: SizedBox.square(
              dimension: SolarisSize.touchMin,
              child: Stack(
                clipBehavior: Clip.none,
                children: [
                  Center(
                    child: Icon(
                      Symbols.notifications_rounded,
                      size: 24,
                      color: colors.textPrimary,
                    ),
                  ),
                  if (unread > 0)
                    Positioned(
                      top: 6,
                      left: 24,
                      child: CountBadge(count: unread),
                    ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}
