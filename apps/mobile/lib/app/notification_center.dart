import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/foundation.dart';

import '../api/generated/solaris_api.dart';
import '../core/live/live_connection.dart';
import '../core/session/session_controller.dart';

/// One arrival for the in-app banner (M-NOTIF-02). [serial] tells two arrivals of the same
/// combined message notice apart.
class Arrival {
  const Arrival(this.notification, this.serial);

  final NotificationView notification;
  final int serial;
}

/// The app's notifications while signed in (FR-12.3, FR-12.9): the unread counter shared by the
/// bell, the banner and the notification center, so a read on one shows on the others at once.
///
/// It listens to the live connection for as long as the user is signed in, so the bell counts
/// on every screen; the connection still closes in the background.
class NotificationCenter extends ChangeNotifier {
  NotificationCenter({
    required this._session,
    required this._api,
    LiveConnection? live,
  }) {
    _stopListening = live?.listen(
      LiveListener(frame: _frame, resync: () => unawaited(refresh())),
    );
    _session.addListener(_sessionChanged);
    _sessionChanged();
  }

  final SessionController _session;
  final NotificationClient _api;
  VoidCallback? _stopListening;

  int? _unread;
  int _openCenters = 0;
  int _serial = 0;
  Future<void>? _refreshing;
  final _arrival = ValueNotifier<Arrival?>(null);

  /// Unread notifications, or `null` before the first answer and while signed out.
  int? get unread => _unread;

  /// The latest arrival to show in the banner; `null` when there is none to show.
  ValueListenable<Arrival?> get arrival => _arrival;

  /// The notification center is open: arrivals go into its list instead of a banner.
  bool get centerOpen => _openCenters > 0;

  /// Called by the notification center while it is on screen.
  VoidCallback centerShown() {
    _openCenters += 1;
    _arrival.value = null;
    var done = false;
    return () {
      if (done) return;
      done = true;
      _openCenters -= 1;
    };
  }

  /// Reads the counter again (start, sign in, and every time the connection opens).
  Future<void> refresh() => _refreshing ??= _readUnread().whenComplete(() {
    _refreshing = null;
  });

  Future<void> _readUnread() async {
    if (_session.status != SessionStatus.signedIn) return;
    try {
      final count = await _api.unread();
      if (_session.status == SessionStatus.signedIn) _setUnread(count.unread);
    } on Object {
      // Offline or the server is down: the bell keeps what it showed; the next resync retries.
    }
  }

  /// Marks [notification] read when it is opened (FR-12.4). Returns `false` when it is gone (a
  /// block, a left room or removed content hid it since), so the list drops the row.
  Future<bool> markRead(NotificationView notification) async {
    if (notification.read) return true;
    try {
      await _api.markRead(id: notification.id);
      // Read the counter again, never lower it by one: the server also sends
      // `notification.read` with the new counter to this device, and that frame can come
      // before this answer. Not through [refresh]: a read started before the POST is too old.
      unawaited(_readUnread());
      return true;
    } on DioException catch (error) {
      if (error.response?.statusCode == 404) {
        unawaited(refresh());
        return false;
      }
      return true;
    }
  }

  /// "Mark all as read". Throws when the server could not be reached.
  Future<void> markAllRead() async {
    await _api.markAllRead();
    _setUnread(0);
  }

  /// The banner was swiped away or timed out. Dismissing does not mark it read
  /// (M-NOTIF-02.dismissed-counter-kept).
  void dismissBanner(Arrival arrival) {
    if (_arrival.value?.serial == arrival.serial) _arrival.value = null;
  }

  void _frame(LiveFrame frame) {
    final update = NotificationUpdate.of(frame);
    if (update == null || _session.status != SessionStatus.signedIn) return;
    _setUnread(update.unread);
    if (update is NotificationArrived && !centerOpen) {
      _arrival.value = Arrival(update.notification, ++_serial);
    }
  }

  void _setUnread(int value) {
    final next = value < 0 ? 0 : value;
    if (next == _unread) return;
    _unread = next;
    notifyListeners();
  }

  void _sessionChanged() {
    if (_session.status == SessionStatus.signedIn) {
      unawaited(refresh());
    } else {
      // Another user signing in on this phone starts from nothing.
      _arrival.value = null;
      if (_unread != null) {
        _unread = null;
        notifyListeners();
      }
    }
  }

  @override
  void dispose() {
    _stopListening?.call();
    _session.removeListener(_sessionChanged);
    _arrival.dispose();
    super.dispose();
  }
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
