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
  if (placement == ToastPlacement.top) {
    _showTopToast(context, text, kind: kind, id: id, duration: duration);
    return;
  }
  final messenger = ScaffoldMessenger.maybeOf(context);
  if (messenger == null) return;
  final colors = context.colors;
  final (icon, color) = _look(context, kind);
  messenger
    ..hideCurrentSnackBar()
    ..showSnackBar(
      SnackBar(
        key: id == null ? null : ValueKey(id),
        duration: duration,
        // The action stays on the text's row ('View in diary', RR-078); Material moves it to a
        // second line once it is wider than a quarter of the toast.
        actionOverflowThreshold: 0.6,
        backgroundColor: colors.surface3,
        behavior: SnackBarBehavior.floating,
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
                style: context.type.bodyM.copyWith(color: colors.textPrimary),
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
}

(IconData, Color) _look(BuildContext context, ToastKind kind) {
  final colors = context.colors;
  return switch (kind) {
    ToastKind.success => (Symbols.check_circle_rounded, colors.successText),
    ToastKind.info => (Symbols.info_rounded, colors.textSecondary),
    ToastKind.error => (Symbols.error_rounded, colors.dangerText),
  };
}

/// The one top toast on screen; a new one replaces it.
OverlayEntry? _topToast;

void _showTopToast(
  BuildContext context,
  String text, {
  required ToastKind kind,
  required String? id,
  required Duration duration,
}) {
  final overlay = Overlay.maybeOf(context, rootOverlay: true);
  if (overlay == null) return;
  _topToast?.remove();
  late final OverlayEntry entry;
  entry = OverlayEntry(
    builder: (_) => _TopToast(
      key: id == null ? null : ValueKey(id),
      text: text,
      kind: kind,
      duration: duration,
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
    required this.onDone,
  });

  final String text;
  final ToastKind kind;
  final Duration duration;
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
