import 'package:flutter/material.dart';

import '../api/generated/admin/models/account_type.dart';
import '../theme/solaris_theme.dart';
import 'blue_tick.dart';
import 'ids.dart';
import 'user_chip.dart';

/// What sits at the start of a C-NOTIF-ROW: a person's avatar, a film's poster, or an icon.
sealed class NotifLeading {
  const NotifLeading();
}

/// A person (match requests, messages).
class NotifAvatar extends NotifLeading {
  const NotifAvatar(this.name, {this.photo});

  final String name;

  /// The person's photo at a size, drawn by the screen (it reads it with the session, #485);
  /// without it, the initials.
  final Widget Function(double size)? photo;
}

/// A film (nights, events, releases).
class NotifPoster extends NotifLeading {
  const NotifPoster(this.url);

  final String? url;
}

/// Anything else (moderation, room roles).
class NotifIcon extends NotifLeading {
  const NotifIcon(this.icon, {this.danger = false});

  final IconData icon;
  final bool danger;
}

/// A run of a notification's text; [strong] runs are the key part, bold (BG-SOC-07).
class NotifRun {
  const NotifRun(this.text, {this.strong = false});

  final String text;
  final bool strong;
}

/// C-NOTIF-ROW: one notification. The key part ([lead], bold) starts the sentence, the [rest]
/// follows; or the text comes in [runs], the strong ones bold wherever they stand (BG-SOC-07).
/// Then the [time] and an optional [linkLabel] ("Read the community rules"). A [verified]
/// actor's tick follows the text and names their [accountType] (BG-SOC-09). Unread rows have
/// the velvet dot and say "Unread" to screen readers. Opening one marks it read and opens its
/// target ([onTap]); the screen shows "not found" for a gone target.
class NotifRow extends StatelessWidget {
  const NotifRow({
    super.key,
    this.id,
    required this.leading,
    this.lead = '',
    this.rest = '',
    this.runs,
    this.verified = false,
    this.accountType,
    required this.time,
    this.unread = false,
    this.onTap,
    this.linkLabel,
    this.onLink,
  });

  final String? id;
  final NotifLeading leading;
  final String lead;
  final String rest;
  final List<NotifRun>? runs;
  final bool verified;
  final AccountType? accountType;
  final String time;
  final bool unread;
  final VoidCallback? onTap;
  final String? linkLabel;
  final VoidCallback? onLink;

  /// [runs], or [lead] bold and [rest] after a space.
  List<NotifRun> get _runs =>
      runs ??
      [NotifRun(lead, strong: true), if (rest.isNotEmpty) NotifRun(' $rest')];

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final Widget start = switch (leading) {
      NotifAvatar(:final name, :final photo) =>
        photo?.call(SolarisSize.avatarM) ?? Avatar(name: name),
      NotifPoster(:final url) => ClipRRect(
        borderRadius: BorderRadius.circular(SolarisRadius.poster),
        child: SizedBox(
          width: 40,
          height: 60,
          child: url == null
              ? ColoredBox(color: colors.surface3)
              : Image.network(
                  url,
                  fit: BoxFit.cover,
                  errorBuilder: (_, _, _) => ColoredBox(color: colors.surface3),
                ),
        ),
      ),
      NotifIcon(:final icon, :final danger) => Container(
        width: SolarisSize.avatarM,
        height: SolarisSize.avatarM,
        decoration: BoxDecoration(
          shape: BoxShape.circle,
          color: danger ? colors.dangerContainer : colors.surface2,
        ),
        child: Icon(
          icon,
          size: 20,
          color: danger ? colors.dangerText : colors.textSecondary,
        ),
      ),
    };
    final row = InkWell(
      onTap: onTap,
      child: Container(
        constraints: const BoxConstraints(minHeight: 72),
        padding: const EdgeInsets.symmetric(
          horizontal: SolarisSpacing.s4,
          vertical: SolarisSpacing.s3,
        ),
        decoration: BoxDecoration(
          border: Border(bottom: BorderSide(color: colors.outlineSubtle)),
        ),
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            ExcludeSemantics(child: start),
            const SizedBox(width: SolarisSpacing.s3),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                mainAxisSize: MainAxisSize.min,
                children: [
                  Text.rich(
                    TextSpan(
                      children: [
                        for (final run in _runs)
                          TextSpan(
                            text: run.text,
                            style: run.strong
                                ? type.labelL.copyWith(fontSize: 15)
                                : type.bodyM.copyWith(
                                    fontSize: 15,
                                    color: unread
                                        ? colors.textPrimary
                                        : colors.textSecondary,
                                  ),
                          ),
                        if (verified)
                          WidgetSpan(
                            alignment: PlaceholderAlignment.middle,
                            child: Padding(
                              padding: const EdgeInsets.only(
                                left: SolarisSpacing.s1,
                              ),
                              child: BlueTick(
                                size: 14,
                                accountType: accountType,
                              ),
                            ),
                          ),
                      ],
                    ),
                  ),
                  const SizedBox(height: 2),
                  Text(
                    time,
                    style: type.labelM.copyWith(
                      color: colors.textTertiary,
                      fontWeight: FontWeight.w400,
                    ),
                  ),
                  if (linkLabel != null)
                    withTestId(
                      id == null ? null : '$id.link',
                      TextButton(
                        style: TextButton.styleFrom(
                          padding: EdgeInsets.zero,
                          alignment: Alignment.centerLeft,
                        ),
                        onPressed: onLink,
                        child: Text(linkLabel!),
                      ),
                    ),
                ],
              ),
            ),
            SizedBox(
              width: SolarisSpacing.s5,
              child: unread
                  ? Padding(
                      padding: const EdgeInsets.only(top: 6),
                      child: Align(
                        alignment: Alignment.topRight,
                        child: Container(
                          width: 8,
                          height: 8,
                          decoration: BoxDecoration(
                            color: colors.accentText,
                            shape: BoxShape.circle,
                          ),
                        ),
                      ),
                    )
                  : null,
            ),
          ],
        ),
      ),
    );
    return withTestId(
      id,
      Semantics(
        button: onTap != null,
        label:
            '${unread ? 'Unread. ' : ''}${_runs.map((run) => run.text).join()}'
            '${verified ? ', ${verifiedAs(accountType)}' : ''}. $time',
        excludeSemantics: linkLabel == null,
        explicitChildNodes: linkLabel != null,
        onTap: onTap,
        child: row,
      ),
    );
  }
}

/// The bold key part of a notification's text and the rest, for [NotifRow.lead] and
/// [NotifRow.rest] (UI-103): the person's name ([actor]) when the text starts with it, else its
/// first sentence, else the whole text. The API sends one text; the row bolds this part of it.
(String, String) splitNotificationText(String text, {String? actor}) {
  if (actor != null && actor.isNotEmpty && text.startsWith(actor)) {
    return (actor, text.substring(actor.length).trimLeft());
  }
  final stop = text.indexOf('. ');
  if (stop > 0) {
    return (text.substring(0, stop + 1), text.substring(stop + 1).trimLeft());
  }
  return (text, '');
}
