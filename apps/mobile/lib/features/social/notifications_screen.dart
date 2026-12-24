import 'dart:async';

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/live_updates.dart';
import '../../app/notification_center.dart';
import '../../app/screen_ids.dart';
import '../../core/live/live_connection.dart';
import '../../core/test_id.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import '../chat/widgets.dart' show ChatAvatar;
import 'data.dart';

/// M-NOTIF-01 · the notification center (FR-12.1, FR-12.4, FR-12.5, FR-12.9): every
/// notification, newest first, under Today / This week / Earlier; more load at the end. A row
/// opens its target (UI-031) and is marked read; one that is gone (a block, a left room) leaves
/// the list. Mark all as read while anything is unread. While it is open, arrivals join the
/// list instead of the banner.
class NotificationsScreen extends StatefulWidget {
  const NotificationsScreen({super.key});

  @override
  State<NotificationsScreen> createState() => _NotificationsScreenState();
}

class _NotificationsScreenState extends State<NotificationsScreen>
    with LiveUpdates {
  static const id = ScreenIds.notifications;

  final List<api.NotificationView> _items = [];
  int _page = 0;
  bool _more = false;
  bool _loading = true;
  bool _loadingMore = false;
  int _unread = 0;
  Object? _error;
  bool _started = false;
  bool _opening = false;
  VoidCallback? _shown;
  NotificationCenter? _center;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final center = AppScope.of(context).notifications;
    if (center != _center) {
      _shown?.call();
      _center?.removeListener(_counted);
      _center = center;
      _shown = center?.centerShown();
      center?.addListener(_counted);
    }
    if (!_started) {
      _started = true;
      unawaited(_reload());
    }
  }

  @override
  void dispose() {
    _shown?.call();
    _center?.removeListener(_counted);
    super.dispose();
  }

  void _counted() {
    final unread = _center?.unread;
    if (unread != null && mounted) setState(() => _unread = unread);
  }

  api.SolarisApi get _api => AppScope.of(context).api;

  @override
  void onLiveFrame(LiveFrame frame) {
    final update = NotificationUpdate.of(frame);
    if (update == null) return;
    setState(() {
      _unread = update.unread;
      switch (update) {
        case NotificationArrived(:final notification):
          _items.removeWhere((item) => item.id == notification.id);
          _items.insert(0, notification);
        case NotificationsRead(:final id):
          _markLocally(id);
        case NotificationsDeleted(:final ids):
          _items.removeWhere((item) => ids.contains(item.id));
      }
    });
  }

  @override
  void onLiveResync() => unawaited(_reload(quiet: true));

  void _markLocally(String? id) {
    for (var i = 0; i < _items.length; i++) {
      final item = _items[i];
      if ((id == null || item.id == id) && !item.read) {
        _items[i] = api.NotificationView.fromJson({
          ...item.toJson(),
          'read': true,
        });
      }
    }
  }

  /// Reads the first page. [quiet] keeps the list on the screen; [asked] (a pull to refresh)
  /// also says when it failed.
  Future<void> _reload({bool quiet = false, bool asked = false}) async {
    if (!quiet) {
      setState(() {
        _loading = true;
        _error = null;
      });
    }
    try {
      final first = await _api.notification.listNotifications(page: 1);
      if (!mounted) return;
      setState(() {
        _items
          ..clear()
          ..addAll(first.items);
        _page = 1;
        _more = first.hasMore;
        _unread = first.unread;
        _error = null;
        _loading = false;
      });
    } on Object catch (error) {
      if (!mounted) return;
      setState(() {
        if (!quiet || _items.isEmpty) _error = error;
        _loading = false;
      });
      if (asked && _items.isNotEmpty) {
        showToast(
          context,
          failureText(
            error,
            "Couldn't load your notifications. Check your connection and try again.",
          ),
          kind: ToastKind.error,
        );
      }
    }
  }

  Future<void> _loadMore() async {
    if (!_more || _loadingMore || _loading) return;
    setState(() => _loadingMore = true);
    try {
      final next = await _api.notification.listNotifications(page: _page + 1);
      if (!mounted) return;
      setState(() {
        final known = _items.map((item) => item.id).toSet();
        _items.addAll(next.items.where((item) => !known.contains(item.id)));
        _page = next.page;
        _more = next.hasMore;
      });
    } on Object {
      if (mounted) {
        showToast(
          context,
          "Couldn't load more. Try again.",
          kind: ToastKind.error,
        );
      }
    } finally {
      if (mounted) setState(() => _loadingMore = false);
    }
  }

  /// Marks [notification] read; false when it is gone.
  Future<bool> _markRead(api.NotificationView notification) async {
    if (notification.read) return true;
    final center = _center;
    if (center != null) return center.markRead(notification);
    try {
      await _api.notification.markRead(id: notification.id);
      return true;
    } on Object catch (error) {
      return !isNotFound(error);
    }
  }

  /// Opens the target at once and only once, also when the network is slow.
  Future<void> _open(api.NotificationView notification) async {
    if (_opening || !(ModalRoute.of(context)?.isCurrent ?? true)) return;
    _opening = true;
    final marked = _markRead(notification);
    unawaited(
      marked.then((read) {
        if (!mounted) return;
        setState(() {
          if (read) {
            _markLocally(notification.id);
          } else {
            _items.removeWhere((item) => item.id == notification.id);
          }
        });
      }),
    );
    final there = await canOpen(marked);
    _opening = false;
    if (!mounted) return;
    if (!there) {
      showToast(
        context,
        "This isn't available any more.",
        kind: ToastKind.info,
      );
      return;
    }
    final target = targetOf(notification);
    if (target != null) unawaited(context.push(target));
  }

  Future<void> _markAll() async {
    try {
      final center = _center;
      if (center != null) {
        await center.markAllRead();
      } else {
        await _api.notification.markAllRead();
      }
      if (!mounted) return;
      setState(() {
        _unread = 0;
        _markLocally(null);
      });
    } on Object catch (error) {
      if (mounted) {
        showToast(
          context,
          failureText(error, "Couldn't mark them read. Try again."),
          kind: ToastKind.error,
        );
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final anyUnread = _unread > 0 || _items.any((item) => !item.read);
    return SolarisScaffold(
      id: id,
      scrollable: false,
      padding: EdgeInsets.zero,
      onRefresh: () => _reload(quiet: true, asked: true),
      appBar: SolarisAppBar(
        title: 'Notifications',
        actions: [
          if (anyUnread)
            // Ends inside the screen's 16 dp gutter (RR-088).
            Padding(
              padding: const EdgeInsets.only(right: SolarisSpacing.s3),
              child: TestId(
                '$id.mark-all-read',
                child: TextButton(
                  onPressed: () => unawaited(_markAll()),
                  style: TextButton.styleFrom(
                    foregroundColor: context.colors.accentText,
                    textStyle: context.type.labelL,
                    minimumSize: const Size(
                      SolarisSize.touchMin,
                      SolarisSize.touchMin,
                    ),
                  ),
                  child: const Text('Mark all as read'),
                ),
              ),
            ),
        ],
      ),
      body: NotificationListener<ScrollNotification>(
        onNotification: (note) {
          if (note.metrics.extentAfter < 300) unawaited(_loadMore());
          return false;
        },
        child: _content(),
      ),
    );
  }

  Widget _content() {
    final error = _error;
    if (_loading) {
      return ListView(
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        children: const [
          Skeleton.row(),
          SizedBox(height: SolarisSpacing.s3),
          Skeleton.row(),
          SizedBox(height: SolarisSpacing.s3),
          Skeleton.row(),
        ],
      );
    }
    if (error != null) {
      return ListView(
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        children: [
          ErrorState(
            text: failureText(
              error,
              "Couldn't load your notifications. Check your connection and try again.",
            ),
            onRetry: () => unawaited(_reload()),
          ),
        ],
      );
    }
    if (_items.isEmpty) {
      return ListView(
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        children: const [
          EmptyState(
            id: '$id.all-caught-up',
            icon: Symbols.notifications_rounded,
            title: "You're all caught up",
            text: 'Match requests, Movie Nights, events and release reminders will show up here.',
          ),
        ],
      );
    }
    final now = DateTime.now();
    final groups = <NoticeGroup, List<api.NotificationView>>{};
    for (final item in _items) {
      groups.putIfAbsent(groupOf(item.time, now), () => []).add(item);
    }
    return ListView(
      padding: const EdgeInsets.only(bottom: SolarisSpacing.s8),
      children: [
        for (final group in NoticeGroup.values)
          if (groups[group] case final items?) ...[
            Padding(
              padding: const EdgeInsets.fromLTRB(
                SolarisSpacing.s4,
                SolarisSpacing.s4,
                SolarisSpacing.s4,
                SolarisSpacing.s1,
              ),
              child: Semantics(
                header: true,
                child: Text(
                  groupLabels[group]!.toUpperCase(),
                  semanticsLabel: groupLabels[group],
                  style: context.type.monoS.copyWith(
                    color: context.colors.textTertiary,
                  ),
                ),
              ),
            ),
            for (final item in items)
              NotifRow(
                id: '$id.row.${item.id}',
                leading: leadingOf(item),
                runs: runsOf(item),
                verified: item.actor?.verified ?? false,
                accountType: item.actor?.accountType,
                time: relativeTime(item.time, now),
                unread: !item.read,
                onTap: () => unawaited(_open(item)),
              ),
          ],
        if (_loadingMore)
          const Padding(
            padding: EdgeInsets.all(SolarisSpacing.s4),
            child: Center(child: CircularProgressIndicator()),
          ),
      ],
    );
  }
}

/// The row's text in runs (BG-SOC-07): the server's `parts` when they mark a key part and
/// join to exactly `text`; otherwise (one plain run, the contract placeholder, or an older
/// server) the key part is guessed as before.
List<NotifRun> runsOf(api.NotificationView notification) {
  final parts = notification.parts;
  if (parts.any((part) => part.strong) &&
      parts.map((part) => part.text).join() == notification.text) {
    return [
      for (final part in parts)
        if (part.text.isNotEmpty) NotifRun(part.text, strong: part.strong),
    ];
  }
  final (lead, rest) = splitNotificationText(
    notification.text,
    actor: notification.actor?.username,
  );
  return [
    NotifRun(lead, strong: true),
    if (rest.isNotEmpty) NotifRun(' $rest'),
  ];
}

/// The row's picture: the film's poster (BG-SOC-08), the person who did it, or the kind's
/// icon.
NotifLeading leadingOf(api.NotificationView notification) {
  final poster = tmdbImage(notification.posterPath, size: TmdbSize.w92);
  if (poster != null) return NotifPoster(poster);
  final actor = notification.actor;
  if (actor != null) {
    // The photo the reader may see (#485), read with the session as in chat.
    return NotifAvatar(
      actor.username,
      photo: (size) => ChatAvatar(
        name: actor.username,
        username: actor.username,
        photoVersion: actor.photoVersion,
        size: size,
      ),
    );
  }
  return NotifIcon(
    iconOf(notification.kind),
    danger: isDanger(notification.kind),
  );
}
