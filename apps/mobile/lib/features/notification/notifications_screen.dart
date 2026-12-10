import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/live_updates.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/live/live_connection.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'notification_center.dart';
import 'notification_data.dart';
import 'notification_row.dart';

/// The notification center (M-NOTIF-01, FR-12.4): newest first under Today, This week and
/// Earlier, 20 at a time, "Mark all as read", and live arrivals at the top.
class NotificationsScreen extends StatefulWidget {
  const NotificationsScreen({super.key, this.clock = DateTime.now});

  /// The time the groups and labels are measured from; tests fix it.
  final DateTime Function() clock;

  @override
  State<NotificationsScreen> createState() => _NotificationsScreenState();
}

class _NotificationsScreenState extends State<NotificationsScreen>
    with LiveUpdates {
  static const id = ScreenIds.notifications;

  List<NotificationView>? _items;
  Object? _failure;
  bool _hasMore = false;
  bool _loadingMore = false;
  bool _markingAll = false;
  int _nextPage = 2;

  /// Bumped on every reload, so the answer of an older one is ignored.
  int _generation = 0;
  VoidCallback? _shown;
  NotificationCenter? _center;

  NotificationClient get _api => AppScope.of(context).api.notification;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final center = AppScope.of(context).notifications;
    if (center != _center) {
      _shown?.call();
      _center = center;
      _shown = center?.centerShown();
    }
    if (_items == null && _failure == null && _generation == 0) {
      unawaited(_load());
    }
  }

  @override
  void dispose() {
    _shown?.call();
    super.dispose();
  }

  /// The first page. A reload after a reconnect keeps the rows already on screen below the
  /// fresh ones, so the list does not jump back to 20 rows.
  Future<void> _load({bool keep = false}) async {
    final run = ++_generation;
    if (!keep && (_items != null || _failure != null)) {
      setState(() {
        _failure = null;
        _items = null;
      });
    }
    try {
      final page = await _api.listNotifications(page: 1);
      if (!mounted || run != _generation) return;
      final current = _items;
      setState(() {
        _items = keep && current != null
            ? appended(page.items, current)
            : page.items;
        if (!keep || current == null) {
          _nextPage = 2;
          _hasMore = page.hasMore;
        }
      });
    } on DioException catch (error) {
      if (!mounted || run != _generation || keep) return;
      setState(() => _failure = error);
    }
  }

  Future<void> _loadMore() async {
    if (_loadingMore || !_hasMore) return;
    final run = _generation;
    setState(() => _loadingMore = true);
    try {
      final page = await _api.listNotifications(page: _nextPage);
      if (!mounted || run != _generation) return;
      setState(() {
        _items = appended(_items ?? const [], page.items);
        _nextPage += 1;
        _hasMore = page.hasMore;
      });
    } on DioException {
      // The spinner turns back into "Load more" and the user can try again.
    } finally {
      if (mounted) setState(() => _loadingMore = false);
    }
  }

  Future<void> _markAll() async {
    final center = _center;
    setState(() => _markingAll = true);
    try {
      if (center != null) {
        await center.markAllRead();
      } else {
        await _api.markAllRead();
      }
      if (!mounted) return;
      setState(() => _items = withRead(_items ?? const [], null));
    } on DioException catch (error) {
      if (!mounted) return;
      ScaffoldMessenger.of(context)
          .showSnackBar(SnackBar(content: Text(ApiError.from(error).message)));
    } finally {
      if (mounted) setState(() => _markingAll = false);
    }
  }

  /// Opens [notification]'s target and marks it read. A notice that is gone since disappears.
  void _open(NotificationView notification) {
    final target = targetOf(notification);
    setState(() => _items = withRead(_items ?? const [], notification.id));
    final center = _center;
    unawaited(
      (center?.markRead(notification) ?? _markRead(notification)).then((found) {
        if (!found && mounted) {
          setState(
            () => _items = [
              for (final item in _items ?? const <NotificationView>[])
                if (item.id != notification.id) item,
            ],
          );
        }
      }),
    );
    if (target != null) unawaited(context.push(target));
  }

  Future<bool> _markRead(NotificationView notification) async {
    if (notification.read) return true;
    try {
      await _api.markRead(id: notification.id);
      return true;
    } on DioException catch (error) {
      return error.response?.statusCode != 404;
    }
  }

  @override
  void onLiveFrame(LiveFrame frame) {
    final items = _items;
    final update = NotificationUpdate.of(frame);
    if (items == null || update == null) return;
    setState(() {
      _items = switch (update) {
        NotificationArrived(:final notification) => withArrived(
          items,
          notification,
        ),
        NotificationsRead(:final id) => withRead(items, id),
        NotificationsDeleted(:final ids) => withoutDeleted(items, ids),
      };
    });
  }

  @override
  void onLiveResync() {
    if (_items != null) unawaited(_load(keep: true));
  }

  @override
  Widget build(BuildContext context) {
    final items = _items;
    final anyUnread = items?.any((item) => !item.read) ?? false;
    return TestId(
      id,
      child: Scaffold(
        appBar: AppBar(
          title: const Text('Notifications'),
          actions: [
            if (anyUnread)
              TestId(
                '$id.mark-all-read',
                child: TextButton(
                  onPressed: _markingAll ? null : _markAll,
                  child: const Text('Mark all as read'),
                ),
              ),
          ],
        ),
        body: _body(items),
      ),
    );
  }

  Widget _body(List<NotificationView>? items) {
    if (_failure != null) return _Failed(onRetry: _load);
    if (items == null) {
      return const Center(child: CircularProgressIndicator());
    }
    if (items.isEmpty) return const _CaughtUp();
    final now = widget.clock();
    final rows = <Widget>[];
    NotificationGroup? group;
    for (final item in items) {
      final next = groupOf(item.time, now);
      if (next != group) {
        group = next;
        rows.add(_Heading(next));
      }
      rows.add(
        TestId(
          '$id.row.${item.id}',
          child: NotificationRow(
            notification: item,
            now: now,
            onTap: () => _open(item),
          ),
        ),
      );
    }
    return RefreshIndicator(
      onRefresh: _load,
      child: NotificationListener<ScrollNotification>(
        onNotification: (scroll) {
          // "Next 20 load near the end" (M-NOTIF-01.loading-more).
          if (scroll.metrics.extentAfter < 400) unawaited(_loadMore());
          return false;
        },
        child: ListView(
          physics: const AlwaysScrollableScrollPhysics(),
          children: [
            ...rows,
            if (_hasMore)
              TestId(
                '$id.loading-more',
                child: _loadingMore
                    ? const _LoadingMore()
                    : TextButton(
                        onPressed: _loadMore,
                        child: const Text('Load more'),
                      ),
              ),
          ],
        ),
      ),
    );
  }
}

class _Heading extends StatelessWidget {
  const _Heading(this.group);

  final NotificationGroup group;

  @override
  Widget build(BuildContext context) => Semantics(
    header: true,
    child: Padding(
      padding: const EdgeInsets.fromLTRB(
        SolarisSpacing.s4,
        SolarisSpacing.s3,
        SolarisSpacing.s4,
        SolarisSpacing.s1,
      ),
      child: Text(
        group.title,
        style: Theme.of(context).textTheme.labelSmall
            ?.copyWith(color: context.palette.textTertiary, letterSpacing: 0.9),
      ),
    ),
  );
}

class _LoadingMore extends StatelessWidget {
  const _LoadingMore();

  @override
  Widget build(BuildContext context) => SizedBox(
    height: SolarisSpacing.s12,
    child: Row(
      mainAxisAlignment: MainAxisAlignment.center,
      children: [
        const SizedBox.square(
          dimension: 16,
          child: CircularProgressIndicator(strokeWidth: 2),
        ),
        const SizedBox(width: SolarisSpacing.s2),
        Text(
          'Loading more',
          style: Theme.of(context).textTheme.bodySmall
              ?.copyWith(color: context.palette.textTertiary),
        ),
      ],
    ),
  );
}

/// M-NOTIF-01.all-caught-up.
class _CaughtUp extends StatelessWidget {
  const _CaughtUp();

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final text = Theme.of(context).textTheme;
    return TestId(
      'M-NOTIF-01.all-caught-up',
      child: ListView(
        padding: const EdgeInsets.fromLTRB(
          SolarisSpacing.s4,
          SolarisSpacing.s16 * 2,
          SolarisSpacing.s4,
          0,
        ),
        children: [
          Icon(
            Icons.notifications_paused_outlined,
            size: 48,
            color: palette.textTertiary,
          ),
          const SizedBox(height: SolarisSpacing.s3),
          Text(
            "You're all caught up",
            textAlign: TextAlign.center,
            style: text.titleMedium?.copyWith(color: palette.textPrimary),
          ),
          const SizedBox(height: SolarisSpacing.s2),
          Text(
            'Match requests, Movie Nights, events and release reminders will show up here.',
            textAlign: TextAlign.center,
            style: text.bodyMedium?.copyWith(color: palette.textSecondary),
          ),
        ],
      ),
    );
  }
}

class _Failed extends StatelessWidget {
  const _Failed({required this.onRetry});

  final VoidCallback onRetry;

  @override
  Widget build(BuildContext context) => Center(
    child: Padding(
      padding: const EdgeInsets.all(SolarisSpacing.s6),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Text(
            "Couldn't load your notifications.",
            textAlign: TextAlign.center,
            style: Theme.of(context).textTheme.bodyMedium
                ?.copyWith(color: context.palette.textSecondary),
          ),
          const SizedBox(height: SolarisSpacing.s3),
          TestId(
            'M-NOTIF-01.try-again',
            child: FilledButton(
              onPressed: onRetry,
              child: const Text('Try again'),
            ),
          ),
        ],
      ),
    ),
  );
}
