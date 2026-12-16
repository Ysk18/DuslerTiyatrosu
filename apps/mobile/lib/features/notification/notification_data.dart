import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/routes.dart';
import '../../core/live/live_connection.dart';

/// How long the in-app banner stays (M-NOTIF-02.banner-arrives: "auto-hides after 5 s").
const bannerTime = Duration(seconds: 5);

/// Where a notification is acted on in the app, or `null` when there is nothing to open (a
/// removal, or a page the app does not have yet). Same targets as the web's `linkOf`.
///
/// The film twins (M-TWINS, #122) and the rooms (M-CHAT-10, #154) are other open PRs; until
/// they are on `develop`, the router shows its "not found" screen for these paths.
String? targetOf(NotificationView notification) {
  final id = Uri.encodeComponent(notification.targetId);
  return switch (notification.kind) {
    NotificationKind.matchRequested ||
    NotificationKind.matchApproved => '/twins',
    NotificationKind.directMessage ||
    NotificationKind.roomModerator ||
    NotificationKind.roomOwner ||
    NotificationKind.spoilerMarked => '/rooms/$id',
    // A decision on the user's own blue tick application (M-VERIFIED-04 shows the status).
    NotificationKind.verificationApproved ||
    NotificationKind.verificationRejected ||
    NotificationKind.verificationRevoked => Routes.verified,
    // A film on the watchlist is out today (FR-06.7): its page.
    NotificationKind.releaseReminder => switch (notification.film) {
      final film? => Routes.filmOf(film),
      null => null,
    },
    // Movie Nights and Film Events have no page of their own in the app yet (#121 shows them
    // inside the room), so these rows only mark themselves read. So does a reviewed report:
    // the reporter's own report list has no screen yet, and the content is never opened from
    // here (moderation decisions design, D7).
    _ => null,
  };
}

/// A notification frame from `Topic::User`, or nothing for another area's frame.
sealed class NotificationUpdate {
  const NotificationUpdate(this.unread);

  /// The unread counter after this change.
  final int unread;

  static NotificationUpdate? of(LiveFrame frame) {
    final data = frame.object;
    if (data == null) return null;
    try {
      return switch (frame.type) {
        'notification.created' || 'notification.updated' => NotificationArrived(
          NotificationFrame.fromJson(data),
        ),
        'notification.read' => NotificationsRead(
          NotificationReadFrame.fromJson(data),
        ),
        'notification.deleted' => NotificationsDeleted(
          NotificationDeletedFrame.fromJson(data),
        ),
        _ => null,
      };
    } on Object {
      // A shape this build does not know (such as a newer kind): the next resync reloads it.
      return null;
    }
  }
}

/// A new notification, or an unread message notice that combined another message and moved
/// to the top.
final class NotificationArrived extends NotificationUpdate {
  NotificationArrived(NotificationFrame frame)
    : notification = frame.notification,
      super(frame.unread);

  final NotificationView notification;
}

/// One notification read ([id]), or all of them ([id] is `null`), here or on another device.
final class NotificationsRead extends NotificationUpdate {
  NotificationsRead(NotificationReadFrame frame)
    : id = frame.id,
      super(frame.unread);

  final String? id;
}

/// Notifications the server deleted ([ids]): the user left or lost the room, it closed, or
/// moderation removed what they link to.
final class NotificationsDeleted extends NotificationUpdate {
  NotificationsDeleted(NotificationDeletedFrame frame)
    : ids = frame.ids,
      super(frame.unread);

  final List<String> ids;
}

/// [arrived] at the top: new, or a combined message notice moving up (newest first).
List<NotificationView> withArrived(
  List<NotificationView> items,
  NotificationView arrived,
) => [arrived, ...items.where((item) => item.id != arrived.id)];

/// [id] read, or every row when [id] is `null` ("Mark all as read").
List<NotificationView> withRead(List<NotificationView> items, String? id) => [
  for (final item in items)
    if (!item.read && (id == null || item.id == id)) readCopy(item) else item,
];

/// [notification] marked read.
NotificationView readCopy(NotificationView notification) => NotificationView(
  actor: notification.actor,
  count: notification.count,
  film: notification.film,
  id: notification.id,
  kind: notification.kind,
  parts: notification.parts,
  posterPath: notification.posterPath,
  read: true,
  room: notification.room,
  targetId: notification.targetId,
  targetKind: notification.targetKind,
  text: notification.text,
  time: notification.time,
);

/// [items] without the rows in [ids].
List<NotificationView> withoutDeleted(
  List<NotificationView> items,
  List<String> ids,
) => [
  for (final item in items)
    if (!ids.contains(item.id)) item,
];

/// [next] after [current] without repeating a row: a row that moved up while the next page
/// loaded shows once, where it is newest.
List<NotificationView> appended(
  List<NotificationView> current,
  List<NotificationView> next,
) {
  final seen = {for (final item in current) item.id};
  return [...current, ...next.where((item) => !seen.contains(item.id))];
}

/// The headings of M-NOTIF-01, newest first.
enum NotificationGroup {
  today('TODAY'),
  thisWeek('THIS WEEK'),
  earlier('EARLIER');

  const NotificationGroup(this.title);

  final String title;
}

/// The heading [time] falls under, in the phone's time zone.
NotificationGroup groupOf(DateTime time, DateTime now) {
  final at = time.toLocal();
  final today = DateTime(now.year, now.month, now.day);
  if (!at.isBefore(today)) return NotificationGroup.today;
  return now.difference(at) < const Duration(days: 7)
      ? NotificationGroup.thisWeek
      : NotificationGroup.earlier;
}

/// "14:05" today, "Tue" this week, otherwise "28 Nov".
String timeLabel(DateTime time, DateTime now) {
  final at = time.toLocal();
  String two(int n) => n.toString().padLeft(2, '0');
  return switch (groupOf(time, now)) {
    NotificationGroup.today => '${two(at.hour)}:${two(at.minute)}',
    NotificationGroup.thisWeek => _weekdays[at.weekday - 1],
    NotificationGroup.earlier => '${at.day} ${_months[at.month - 1]}',
  };
}

const _weekdays = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];
const _months = [
  'Jan',
  'Feb',
  'Mar',
  'Apr',
  'May',
  'Jun',
  'Jul',
  'Aug',
  'Sep',
  'Oct',
  'Nov',
  'Dec',
];

/// The row's icon when it has no person (M-NOTIF-01.every-row-type): "avatar for people, icon
/// otherwise". The app has no posters in a notification, so film notices use an icon too.
IconData iconOf(NotificationKind kind) => switch (kind) {
  NotificationKind.matchRequested ||
  NotificationKind.matchApproved => Icons.favorite_outline,
  NotificationKind.directMessage => Icons.chat_bubble_outline,
  NotificationKind.roomModerator ||
  NotificationKind.roomOwner => Icons.shield_outlined,
  NotificationKind.removedFromRoom => Icons.person_remove_outlined,
  NotificationKind.contentRemoved => Icons.gavel,
  NotificationKind.voteReminder => Icons.how_to_vote_outlined,
  NotificationKind.nightChanged ||
  NotificationKind.eventChanged => Icons.update,
  NotificationKind.nightCancelled ||
  NotificationKind.eventCancelled => Icons.event_busy_outlined,
  NotificationKind.nightLive => Icons.play_circle_outline,
  NotificationKind.nightCreated ||
  NotificationKind.nightDecided ||
  NotificationKind.nightPickNeeded => Icons.movie_outlined,
  NotificationKind.eventReminder => Icons.event_outlined,
  NotificationKind.verificationApproved => Icons.verified_outlined,
  NotificationKind.verificationRejected ||
  NotificationKind.verificationRevoked => Icons.gpp_bad_outlined,
  NotificationKind.releaseReminder => Icons.local_movies_outlined,
  NotificationKind.reportReviewed => Icons.flag_outlined,
  NotificationKind.spoilerMarked => Icons.visibility_off_outlined,
};

/// What a screen reader hears for a row: the text, the tick, unread and the time.
String semanticsOf(NotificationView notification, DateTime now) => [
  notification.text,
  if (notification.actor?.verified ?? false) 'verified',
  if (!notification.read) 'unread',
  timeLabel(notification.time, now),
].join(', ');
