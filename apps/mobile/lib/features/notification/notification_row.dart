import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'notification_data.dart';

/// The start of a row (C-NOTIF-ROW): the person's initials when a person caused it, an icon
/// otherwise (M-NOTIF-01.every-row-type).
class NotificationLeading extends StatelessWidget {
  const NotificationLeading({super.key, required this.notification});

  final NotificationView notification;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final actor = notification.actor;
    if (actor != null) {
      final name = actor.username;
      return CircleAvatar(
        radius: SolarisSize.avatarM / 2,
        backgroundColor: palette.surface3,
        child: Text(
          name.substring(0, name.length < 2 ? name.length : 2).toUpperCase(),
          style: Theme.of(context).textTheme.labelLarge?.copyWith(
            color: palette.textPrimary,
            fontWeight: FontWeight.w700,
          ),
        ),
      );
    }
    final (background, foreground) = switch (notification.kind) {
      NotificationKind.roomModerator => (
        palette.accentContainer,
        palette.accentText,
      ),
      NotificationKind.voteReminder => (
        palette.warningContainer,
        palette.warningText,
      ),
      _ => (palette.surface2, palette.textSecondary),
    };
    return CircleAvatar(
      radius: SolarisSize.avatarM / 2,
      backgroundColor: background,
      child: Icon(iconOf(notification.kind), size: 20, color: foreground),
    );
  }
}

/// The text of a row, with the blue tick after a verified person's notice (FR-03.4). Unread
/// rows are bold, like on the web.
class NotificationText extends StatelessWidget {
  const NotificationText({
    super.key,
    required this.notification,
    this.maxLines,
  });

  final NotificationView notification;
  final int? maxLines;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final unread = !notification.read;
    final style = Theme.of(context).textTheme.bodyMedium?.copyWith(
      color: unread ? palette.textPrimary : palette.textSecondary,
      fontWeight: unread ? FontWeight.w600 : FontWeight.w400,
    );
    return Text.rich(
      TextSpan(
        children: [
          TextSpan(text: notification.text),
          if (notification.actor?.verified ?? false) ...[
            const TextSpan(text: ' '),
            WidgetSpan(
              alignment: PlaceholderAlignment.middle,
              child: Icon(
                Icons.verified,
                size: 16,
                color: palette.verifiedTick,
              ),
            ),
          ],
        ],
      ),
      style: style,
      maxLines: maxLines,
      overflow: maxLines == null ? null : TextOverflow.ellipsis,
    );
  }
}

/// One row of the notification center (M-NOTIF-01): who or what, the text, the time and the
/// unread dot. Tapping it opens the target and marks it read.
class NotificationRow extends StatelessWidget {
  const NotificationRow({
    super.key,
    required this.notification,
    required this.now,
    required this.onTap,
  });

  final NotificationView notification;
  final DateTime now;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return Semantics(
      button: true,
      label: semanticsOf(notification, now),
      excludeSemantics: true,
      child: InkWell(
        onTap: onTap,
        child: Container(
          constraints: const BoxConstraints(minHeight: SolarisSize.touchMin),
          padding: const EdgeInsets.symmetric(
            horizontal: SolarisSpacing.s4,
            vertical: SolarisSpacing.s3,
          ),
          decoration: BoxDecoration(
            border: Border(bottom: BorderSide(color: palette.outlineSubtle)),
          ),
          child: Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              NotificationLeading(notification: notification),
              const SizedBox(width: SolarisSpacing.s3),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    NotificationText(notification: notification),
                    const SizedBox(height: SolarisSpacing.s1),
                    Text(
                      timeLabel(notification.time, now),
                      style: Theme.of(context).textTheme.bodySmall
                          ?.copyWith(color: palette.textTertiary),
                    ),
                  ],
                ),
              ),
              const SizedBox(width: SolarisSpacing.s2),
              Padding(
                padding: const EdgeInsets.only(top: 6),
                child: SizedBox.square(
                  dimension: 8,
                  child: notification.read
                      ? null
                      : DecoratedBox(
                          decoration: BoxDecoration(
                            color: palette.accentText,
                            shape: BoxShape.circle,
                          ),
                        ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
