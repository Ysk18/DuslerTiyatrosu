import 'dart:async';

import 'package:flutter/material.dart';

import '../../app/app_scope.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'notification_center.dart';
import 'notification_data.dart';
import 'notification_row.dart';

/// The in-app banner (M-NOTIF-02): a notification that arrives while the app is in use slides
/// down from the top over any screen. Tapping it opens the target and marks it read; swiping it
/// up dismisses it, which keeps it unread; it hides by itself after [bannerTime]. The bell's
/// counter goes up at the same moment.
class NotificationBanner extends StatefulWidget {
  const NotificationBanner({
    super.key,
    required this.open,
    required this.child,
  });

  /// Shows a target path (the router's `push`).
  final void Function(String path) open;
  final Widget child;

  @override
  State<NotificationBanner> createState() => _NotificationBannerState();
}

class _NotificationBannerState extends State<NotificationBanner> {
  NotificationCenter? _center;
  Arrival? _shown;
  Timer? _hide;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final center = AppScope.maybeOf(context)?.notifications;
    if (center == _center) return;
    _center?.arrival.removeListener(_arrived);
    _center = center;
    center?.arrival.addListener(_arrived);
  }

  @override
  void dispose() {
    _hide?.cancel();
    _center?.arrival.removeListener(_arrived);
    super.dispose();
  }

  void _arrived() {
    final arrival = _center?.arrival.value;
    _hide?.cancel();
    if (arrival != null) {
      _hide = Timer(bannerTime, () => _center?.dismissBanner(arrival));
    }
    setState(() => _shown = arrival);
  }

  void _tap(Arrival arrival) {
    final center = _center;
    center?.dismissBanner(arrival);
    if (center != null) unawaited(center.markRead(arrival.notification));
    final target = targetOf(arrival.notification);
    if (target != null) widget.open(target);
  }

  @override
  Widget build(BuildContext context) {
    final shown = _shown;
    final reduced = MediaQuery.maybeDisableAnimationsOf(context) ?? false;
    return Stack(
      children: [
        widget.child,
        Positioned(
          left: SolarisSpacing.s2,
          right: SolarisSpacing.s2,
          top: 0,
          child: SafeArea(
            bottom: false,
            child: AnimatedSwitcher(
              duration: reduced
                  ? SolarisMotion.reducedBase
                  : SolarisMotion.base,
              switchInCurve: SolarisMotion.emphasized,
              switchOutCurve: SolarisMotion.exit,
              // Slides down from the top; with reduced motion it only fades in.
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
                  : _Card(
                      key: ValueKey(shown.serial),
                      arrival: shown,
                      onTap: () => _tap(shown),
                      onDismiss: () => _center?.dismissBanner(shown),
                    ),
            ),
          ),
        ),
      ],
    );
  }
}

class _Card extends StatelessWidget {
  const _Card({
    super.key,
    required this.arrival,
    required this.onTap,
    required this.onDismiss,
  });

  final Arrival arrival;
  final VoidCallback onTap;
  final VoidCallback onDismiss;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final notification = arrival.notification;
    return TestId(
      'M-NOTIF-02',
      child: Semantics(
        liveRegion: true,
        button: true,
        label: 'New notification: ${notification.text}',
        hint: targetOf(notification) == null ? null : 'Opens it',
        excludeSemantics: true,
        child: Dismissible(
          key: ValueKey('banner-${arrival.serial}'),
          direction: DismissDirection.up,
          onDismissed: (_) => onDismiss(),
          child: Padding(
            padding: const EdgeInsets.only(top: SolarisSpacing.s1),
            child: Material(
              color: palette.surface2,
              elevation: 6,
              borderRadius: BorderRadius.circular(SolarisRadius.l),
              clipBehavior: Clip.antiAlias,
              child: InkWell(
                onTap: onTap,
                child: ConstrainedBox(
                  constraints: const BoxConstraints(minHeight: 64),
                  child: Padding(
                    padding: const EdgeInsets.symmetric(
                      horizontal: SolarisSpacing.s3,
                      vertical: SolarisSpacing.s2,
                    ),
                    child: Row(
                      children: [
                        NotificationLeading(notification: notification),
                        const SizedBox(width: SolarisSpacing.s3),
                        Expanded(
                          child: Column(
                            mainAxisSize: MainAxisSize.min,
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              NotificationText(
                                notification: notification,
                                maxLines: 2,
                              ),
                              const SizedBox(height: 2),
                              Text(
                                targetOf(notification) == null
                                    ? 'Now'
                                    : 'Now · tap to open',
                                style: Theme.of(context).textTheme.bodySmall
                                    ?.copyWith(color: palette.textTertiary),
                              ),
                            ],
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
      ),
    );
  }
}
