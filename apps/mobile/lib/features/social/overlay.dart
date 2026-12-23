import 'dart:async';

import 'package:flutter/foundation.dart';

import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';

import '../../app/app_scope.dart';
import '../../app/notification_center.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'notifications_screen.dart' show leadingOf;

/// Over every screen (`MaterialApp.builder`): the in-app notification banner (M-NOTIF-02). It
/// sits above the router's navigator, so it opens a notification's target with [open] (the
/// router's `push`), not with `context.push`. [location] is the router's current location: an
/// arrival whose target is the screen already open shows no banner (UI-183); the notification
/// center itself is handled by `NotificationCenter.centerShown`.
class SocialOverlay extends StatelessWidget {
  const SocialOverlay({
    super.key,
    required this.open,
    this.location,
    required this.child,
  });

  final void Function(String path) open;
  final String Function()? location;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    final center = AppScope.maybeOf(context)?.notifications;
    if (center == null) return child;
    return NotificationBanner(
      arrival: center.arrival,
      onOpen: (shown, path) {
        // A second tap while the banner leaves opens nothing more.
        if (center.arrival.value?.serial != shown.serial) return;
        center.dismissBanner(shown);
        unawaited(
          openFromBanner(center.markRead(shown.notification), path, open),
        );
      },
      onDismiss: center.dismissBanner,
      location: location,
      child: child,
    );
  }
}

/// Opens [path] once [markedRead] answers, or after [openWait]. A notification that is gone (`false`: a block, a
/// left room or removed content hid it) opens the notification center instead, which no
/// longer lists it, as a tap on its row there does (M-NOTIF-01).
@visibleForTesting
Future<void> openFromBanner(
  Future<bool> markedRead,
  String path,
  void Function(String path) open,
) async {
  open(await canOpen(markedRead) ? path : Paths.notifications);
}

/// M-NOTIF-02 · the newest arrival over [child]: who or what, the text, "Now · tap to open".
/// It slides down from the top (fades with reduced motion), opens its target on a tap (the
/// notification center when it has none), hides itself after 5 seconds and goes on a swipe up.
/// Hiding leaves it unread: the bell keeps counting it.
class NotificationBanner extends StatefulWidget {
  const NotificationBanner({
    super.key,
    required this.arrival,
    required this.onOpen,
    required this.onDismiss,
    this.location,
    required this.child,
  });

  final ValueListenable<Arrival?> arrival;
  final void Function(Arrival shown, String path) onOpen;
  final void Function(Arrival shown) onDismiss;

  /// Where the app is now; an arrival for this screen shows no banner (UI-183).
  final String Function()? location;
  final Widget child;

  /// How long a banner stays without a touch.
  static const shownFor = Duration(seconds: 5);

  @override
  State<NotificationBanner> createState() => _NotificationBannerState();
}

class _NotificationBannerState extends State<NotificationBanner> {
  Arrival? _shown;
  Timer? _hide;

  @override
  void initState() {
    super.initState();
    widget.arrival.addListener(_changed);
    _arrived();
  }

  @override
  void didUpdateWidget(NotificationBanner oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.arrival != widget.arrival) {
      oldWidget.arrival.removeListener(_changed);
      widget.arrival.addListener(_changed);
      _arrived();
    }
  }

  @override
  void dispose() {
    widget.arrival.removeListener(_changed);
    _hide?.cancel();
    super.dispose();
  }

  /// The arrival changed. It can change while a route builds: the notification center clears
  /// it in `didChangeDependencies`. This banner sits above the navigator, so a rebuild then
  /// waits for the end of the frame.
  void _changed() {
    final scheduler = SchedulerBinding.instance;
    if (scheduler.schedulerPhase == SchedulerPhase.persistentCallbacks) {
      scheduler.addPostFrameCallback((_) {
        if (mounted) _arrived();
      });
    } else {
      _arrived();
    }
  }

  void _arrived() {
    var next = widget.arrival.value;
    _hide?.cancel();
    if (next != null && _onScreen(next)) {
      // The screen already shows it (the conversation, the requests): no banner, and it stays
      // unread for the screen to handle.
      final skipped = next;
      next = null;
      WidgetsBinding.instance.addPostFrameCallback(
        (_) => widget.onDismiss(skipped),
      );
    }
    final shown = next;
    if (shown != null) {
      _hide = Timer(NotificationBanner.shownFor, () => _dismiss(shown));
    }
    setState(() => _shown = shown);
  }

  /// The arrival's target is the screen that is open (same path; the query is a tab of it).
  bool _onScreen(Arrival arrival) {
    final here = widget.location?.call();
    final target = targetOf(arrival.notification);
    if (here == null || target == null) return false;
    return Uri.parse(here).path == Uri.parse(target).path;
  }

  void _dismiss(Arrival shown) {
    _hide?.cancel();
    if (_shown?.serial == shown.serial) setState(() => _shown = null);
    widget.onDismiss(shown);
  }

  void _open(Arrival shown) {
    _hide?.cancel();
    setState(() => _shown = null);
    widget.onOpen(shown, targetOf(shown.notification) ?? Paths.notifications);
  }

  @override
  Widget build(BuildContext context) {
    final shown = _shown;
    final reduced = MediaQuery.maybeDisableAnimationsOf(context) ?? false;
    return Stack(
      children: [
        widget.child,
        Positioned(
          top: 0,
          left: 0,
          right: 0,
          child: SafeArea(
            bottom: false,
            child: AnimatedSwitcher(
              duration: SolarisMotion.base,
              transitionBuilder: (child, animation) => reduced
                  ? FadeTransition(opacity: animation, child: child)
                  : SlideTransition(
                      position: Tween(
                        begin: const Offset(0, -1.2),
                        end: Offset.zero,
                      ).animate(animation),
                      child: child,
                    ),
              child: shown == null
                  ? const SizedBox.shrink()
                  : _Banner(
                      key: ValueKey(shown.serial),
                      shown: shown,
                      onTap: () => _open(shown),
                      onDismiss: () => _dismiss(shown),
                    ),
            ),
          ),
        ),
      ],
    );
  }
}

class _Banner extends StatelessWidget {
  const _Banner({
    super.key,
    required this.shown,
    required this.onTap,
    required this.onDismiss,
  });

  final Arrival shown;
  final VoidCallback onTap;
  final VoidCallback onDismiss;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final notification = shown.notification;
    final leading = leadingOf(notification);
    return Padding(
      padding: const EdgeInsets.all(SolarisSpacing.s2),
      child: Dismissible(
        key: ValueKey('banner-${shown.serial}'),
        direction: DismissDirection.up,
        onDismissed: (_) => onDismiss(),
        child: TestId(
          ScreenIds.notificationBanner,
          child: Semantics(
            liveRegion: true,
            button: true,
            label: '${notification.text}. Now, tap to open',
            excludeSemantics: true,
            child: Material(
              color: colors.surface3,
              elevation: 8,
              borderRadius: BorderRadius.circular(SolarisRadius.l),
              child: InkWell(
                borderRadius: BorderRadius.circular(SolarisRadius.l),
                onTap: onTap,
                child: Padding(
                  padding: const EdgeInsets.fromLTRB(
                    SolarisSpacing.s3,
                    SolarisSpacing.s3,
                    SolarisSpacing.s3,
                    SolarisSpacing.s2,
                  ),
                  child: Column(
                    children: [
                      Row(
                        children: [
                          switch (leading) {
                            NotifAvatar(:final name) => Avatar(
                              name: name,
                              size: 40,
                            ),
                            NotifIcon(:final icon, :final danger) =>
                              CircleAvatar(
                                radius: 20,
                                backgroundColor: colors.surface2,
                                child: Icon(
                                  icon,
                                  color: danger
                                      ? colors.dangerText
                                      : colors.textSecondary,
                                ),
                              ),
                            // A film notice's poster (BG-SOC-08).
                            NotifPoster(:final url) => ClipRRect(
                              borderRadius: BorderRadius.circular(
                                SolarisRadius.poster,
                              ),
                              child: SizedBox(
                                width: 28,
                                height: 40,
                                child: url == null
                                    ? ColoredBox(color: colors.surface2)
                                    : Image.network(
                                        url,
                                        fit: BoxFit.cover,
                                        errorBuilder: (_, _, _) =>
                                            ColoredBox(color: colors.surface2),
                                      ),
                              ),
                            ),
                          },
                          const SizedBox(width: SolarisSpacing.s3),
                          Expanded(
                            child: Column(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                Text(
                                  notification.text,
                                  maxLines: 2,
                                  overflow: TextOverflow.ellipsis,
                                  style: context.type.bodyM,
                                ),
                                Text(
                                  'Now · tap to open',
                                  style: context.type.bodyM.copyWith(
                                    color: colors.textTertiary,
                                  ),
                                ),
                              ],
                            ),
                          ),
                        ],
                      ),
                      const SizedBox(height: SolarisSpacing.s2),
                      Container(
                        width: 32,
                        height: 4,
                        decoration: BoxDecoration(
                          color: colors.outlineStrong,
                          borderRadius: BorderRadius.circular(
                            SolarisRadius.full,
                          ),
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}
