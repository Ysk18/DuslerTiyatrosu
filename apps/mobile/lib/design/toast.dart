import 'dart:async';

import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../theme/solaris_theme.dart';

/// The kinds of C-TOAST.
enum ToastKind { success, info, error }

/// Where a C-TOAST appears: at the bottom (default), or at the top of the screen where the
/// bottom holds the screen's own buttons (M-AUTH-01.google-cancelled, UI-192).
enum ToastPlacement { bottom, top }

/// C-TOAST: a short result message at the bottom for 6 s, with an optional action (Undo, View,
/// Retry). Screen readers hear it once (`role="status"`). Never the only place an error is
/// shown: the screen keeps the error next to what failed too.
///
/// Called from a sheet or dialog it appears at the top, over the scrim: at the bottom it would
/// lie behind the sheet, or over the sheet's own buttons.
void showToast(
  BuildContext context,
  String text, {
  ToastKind kind = ToastKind.success,
  String? actionLabel,
  VoidCallback? onAction,
  String? id,
  Duration duration = const Duration(seconds: 6),
  ToastPlacement placement = ToastPlacement.bottom,
}) {
  if (placement == ToastPlacement.top || ModalRoute.of(context) is PopupRoute) {
    _showTopToast(
      context,
      text,
      kind: kind,
      id: id,
      duration: duration,
      actionLabel: actionLabel,
      onAction: onAction,
    );
    return;
  }
  final messenger = ScaffoldMessenger.maybeOf(context);
  if (messenger == null) return;
  final colors = context.colors;
  final type = context.type;
  final (icon, color) = _look(context, kind);
  _removeTopToast();
  messenger.hideCurrentSnackBar();
  final toast = _BottomToast(
    messenger: messenger,
    until: DateTime.now().add(duration),
    build: (duration) => SnackBar(
      key: id == null ? null : ValueKey(id),
      duration: duration,
      // With an action a SnackBar stays until it is tapped unless told otherwise.
      persist: false,
      // The action stays on the text's row ('View in diary', RR-078); Material moves it to a
      // second line once it is wider than a quarter of the toast.
      actionOverflowThreshold: 0.6,
      backgroundColor: colors.surface3,
      behavior: SnackBarBehavior.floating,
      // Above the composer or the docked buttons of the page, which stay free to tap (MOB-046,
      // #515).
      margin: _composerHeight == 0
          ? null
          : EdgeInsets.fromLTRB(
              SolarisSpacing.s4,
              0,
              SolarisSpacing.s4,
              _composerHeight + SolarisSpacing.s2,
            ),
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(SolarisRadius.m),
      ),
      content: Row(
        children: [
          Icon(icon, size: 20, fill: 1, color: color),
          const SizedBox(width: SolarisSpacing.s3),
          Expanded(
            child: Text(
              text,
              style: type.bodyM.copyWith(color: colors.textPrimary),
            ),
          ),
        ],
      ),
      action: actionLabel == null
          ? null
          : SnackBarAction(
              label: actionLabel,
              textColor: colors.accentText,
              onPressed: onAction ?? () {},
            ),
    ),
  );
  toast.show(duration);
}

/// The toast at the bottom, kept so that it can move while it is up.
class _BottomToast {
  _BottomToast({
    required this.messenger,
    required this.until,
    required this.build,
  });

  final ScaffoldMessengerState messenger;
  final DateTime until;
  final SnackBar Function(Duration duration) build;

  static _BottomToast? _up;

  void show(Duration duration) {
    _up = this;
    final shown = messenger.showSnackBar(build(duration));
    unawaited(
      shown.closed.then((reason) {
        // Removed only to be shown again at another height: still up.
        if (_up == this && reason != SnackBarClosedReason.remove) _up = null;
      }),
    );
  }

  static void move() {
    final toast = _up;
    if (toast == null || !toast.messenger.mounted) return;
    final left = toast.until.difference(DateTime.now());
    if (left <= Duration.zero) return;
    toast.messenger.removeCurrentSnackBar();
    toast.show(left);
  }
}

/// The bar at the bottom of the page on screen (a composer, or a screen's docked buttons), and
/// its height above the bottom inset.
Object? _composer;
double _composerHeight = 0;

/// A bar at the bottom of the page (a composer, [ToastClearance]) tells its [height] while its
/// page is on screen, and 0 when it is not any more. A toast that is already up ("You joined the
/// room", "Username saved." from the page before) moves with it, so it never lies over the
/// bar's buttons (MOB-046, #515).
void keepToastsAbove(Object composer, double height) {
  if (height == 0 && _composer != composer) return;
  final moved = height != _composerHeight;
  _composer = height == 0 ? null : composer;
  _composerHeight = height;
  if (moved) _BottomToast.move();
}

/// Keeps a bottom toast above [child], a bar docked at the bottom of its page (the scaffold's
/// `bottomAction`), while that page is the one on screen (#515).
class ToastClearance extends StatefulWidget {
  const ToastClearance({super.key, required this.child});

  final Widget child;

  @override
  State<ToastClearance> createState() => _ToastClearanceState();
}

class _ToastClearanceState extends State<ToastClearance> {
  @override
  void dispose() {
    // After this frame: a toast cannot move while the page is taken down.
    WidgetsBinding.instance.addPostFrameCallback(
      (_) => keepToastsAbove(this, 0),
    );
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final onScreen =
        (ModalRoute.isCurrentOf(context) ?? true) &&
        TickerMode.valuesOf(context).enabled;
    final inset = MediaQuery.paddingOf(context).bottom;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (!mounted) return;
      final height = this.context.size?.height ?? 0;
      keepToastsAbove(this, onScreen ? height - inset : 0);
    });
    return widget.child;
  }
}

(IconData, Color) _look(BuildContext context, ToastKind kind) {
  final colors = context.colors;
  return switch (kind) {
    ToastKind.success => (Symbols.check_circle_rounded, colors.successText),
    ToastKind.info => (Symbols.info_rounded, colors.textSecondary),
    ToastKind.error => (Symbols.error_rounded, colors.dangerText),
  };
}

/// Takes every toast away, when the account changes: an Undo must not act for the next one.
void clearToasts(ScaffoldMessengerState? messenger) {
  _BottomToast._up = null;
  messenger?.clearSnackBars();
  _removeTopToast();
}

/// The one top toast on screen; a new one replaces it.
OverlayEntry? _topToast;

void _removeTopToast() {
  final entry = _topToast;
  _topToast = null;
  if (entry?.mounted ?? false) entry!.remove();
}

void _showTopToast(
  BuildContext context,
  String text, {
  required ToastKind kind,
  required String? id,
  required Duration duration,
  String? actionLabel,
  VoidCallback? onAction,
}) {
  final overlay = Overlay.maybeOf(context, rootOverlay: true);
  if (overlay == null) return;
  _removeTopToast();
  late final OverlayEntry entry;
  entry = OverlayEntry(
    builder: (_) => _TopToast(
      key: id == null ? null : ValueKey(id),
      text: text,
      kind: kind,
      duration: duration,
      actionLabel: actionLabel,
      onAction: onAction,
      onDone: () {
        if (_topToast == entry) _topToast = null;
        if (entry.mounted) entry.remove();
      },
    ),
  );
  _topToast = entry;
  overlay.insert(entry);
}

/// A C-TOAST at the top, under the status bar, for [duration]; screen readers hear it once.
class _TopToast extends StatefulWidget {
  const _TopToast({
    super.key,
    required this.text,
    required this.kind,
    required this.duration,
    this.actionLabel,
    this.onAction,
    required this.onDone,
  });

  final String text;
  final ToastKind kind;
  final Duration duration;
  final String? actionLabel;
  final VoidCallback? onAction;
  final VoidCallback onDone;

  @override
  State<_TopToast> createState() => _TopToastState();
}

class _TopToastState extends State<_TopToast> {
  Timer? _timer;

  @override
  void initState() {
    super.initState();
    _timer = Timer(widget.duration, widget.onDone);
  }

  @override
  void dispose() {
    _timer?.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final (icon, color) = _look(context, widget.kind);
    return Positioned(
      left: 0,
      right: 0,
      top: 0,
      child: SafeArea(
        bottom: false,
        child: Padding(
          padding: const EdgeInsets.all(SolarisSpacing.s3),
          child: Semantics(
            liveRegion: true,
            container: true,
            child: Material(
              color: colors.surface3,
              elevation: 6,
              borderRadius: BorderRadius.circular(SolarisRadius.m),
              child: Padding(
                padding: const EdgeInsets.symmetric(
                  horizontal: SolarisSpacing.s4,
                  vertical: SolarisSpacing.s4,
                ),
                child: Row(
                  children: [
                    Icon(icon, size: 20, fill: 1, color: color),
                    const SizedBox(width: SolarisSpacing.s3),
                    Expanded(
                      child: Text(
                        widget.text,
                        style: context.type.bodyM.copyWith(
                          color: colors.textPrimary,
                        ),
                      ),
                    ),
                    if (widget.actionLabel case final label?)
                      TextButton(
                        style: TextButton.styleFrom(
                          foregroundColor: colors.accentText,
                        ),
                        onPressed: () {
                          widget.onDone();
                          widget.onAction?.call();
                        },
                        child: Text(label),
                      ),
                  ],
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}
