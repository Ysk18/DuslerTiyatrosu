import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/semantics.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../theme/solaris_theme.dart';
import 'ids.dart';
import 'motion.dart';

/// The kinds of C-BUTTON. One [primary] per screen or sheet; destructive actions use the
/// outlined [destructive] style, also as the verb of a confirmation sheet (the M-DIARY-04,
/// M-SAFETY-01 and M-SETTINGS-01 frames, RR-020); [destructiveConfirm] (filled) is kept for the
/// last step of deleting the account.
enum ButtonVariant {
  primary,
  secondary,
  ghost,
  destructive,
  destructiveConfirm,
}

/// "m:ss" (or "h:mm:ss") for a wait, as in "Try again in 0:42".
String formatWait(Duration wait) {
  String two(int n) => n.toString().padLeft(2, '0');
  final seconds = wait.inSeconds < 0 ? 0 : wait.inSeconds;
  if (seconds < 3600) return '${seconds ~/ 60}:${two(seconds % 60)}';
  return '${seconds ~/ 3600}:${two(seconds % 3600 ~/ 60)}:${two(seconds % 60)}';
}

/// C-BUTTON: 48 dp high, radius m, label from `copy.md`.
///
/// States: pressed (the surface steps up and gives way a little), focus (2 dp `accent.text` ring),
/// [loading] (spinner and [loadingLabel], "Saving"), disabled ([onPressed] `null`, with a visible
/// [disabledReason] when it matters), and rate-limited: until [rateLimitedUntil] it reads
/// "Try again in 0:42", counts down once a second and cannot be pressed; screen readers hear it
/// once, not every second. Build [rateLimitedUntil] from `ApiError.retryAfter`
/// (`DateTime.now().add(retryAfter)`); a `429` never signs anyone out (UI-159).
class Button extends StatefulWidget {
  const Button({
    super.key,
    this.id,
    required this.label,
    required this.onPressed,
    this.variant = ButtonVariant.primary,
    this.icon,
    this.loading = false,
    this.loadingLabel,
    this.disabledReason,
    this.rateLimitedUntil,
    this.expand = false,
    this.autofocus = false,
    this.semanticLabel,
    this.dense = false,
    this.selected = false,
  });

  const Button.primary({
    super.key,
    this.id,
    required this.label,
    required this.onPressed,
    this.icon,
    this.loading = false,
    this.loadingLabel,
    this.disabledReason,
    this.rateLimitedUntil,
    this.expand = false,
    this.autofocus = false,
    this.semanticLabel,
    this.dense = false,
    this.selected = false,
  }) : variant = ButtonVariant.primary;

  const Button.secondary({
    super.key,
    this.id,
    required this.label,
    required this.onPressed,
    this.icon,
    this.loading = false,
    this.loadingLabel,
    this.disabledReason,
    this.rateLimitedUntil,
    this.expand = false,
    this.autofocus = false,
    this.semanticLabel,
    this.dense = false,
    this.selected = false,
  }) : variant = ButtonVariant.secondary;

  const Button.ghost({
    super.key,
    this.id,
    required this.label,
    required this.onPressed,
    this.icon,
    this.loading = false,
    this.loadingLabel,
    this.disabledReason,
    this.rateLimitedUntil,
    this.expand = false,
    this.autofocus = false,
    this.semanticLabel,
    this.dense = false,
    this.selected = false,
  }) : variant = ButtonVariant.ghost;

  const Button.destructive({
    super.key,
    this.id,
    required this.label,
    required this.onPressed,
    this.icon,
    this.loading = false,
    this.loadingLabel,
    this.disabledReason,
    this.rateLimitedUntil,
    this.expand = false,
    this.autofocus = false,
    this.semanticLabel,
    this.dense = false,
    this.selected = false,
  }) : variant = ButtonVariant.destructive;

  /// The test id (`M-AUTH-04.log-in`).
  final String? id;
  final String label;

  /// `null` disables the button.
  final VoidCallback? onPressed;
  final ButtonVariant variant;
  final IconData? icon;
  final bool loading;

  /// The verb shown while [loading] ("Saving", "Sending"); [label] when not given.
  final String? loadingLabel;

  /// Shown under a disabled button, so it never looks broken without a reason.
  final String? disabledReason;

  /// Rate-limited until then (`429` with `Retry-After`).
  final DateTime? rateLimitedUntil;

  /// Fills the width of its parent.
  final bool expand;
  final bool autofocus;

  /// What screen readers hear instead of [label] ("Accept match request from Deniz").
  final String? semanticLabel;

  /// Narrow side padding, for a row of three buttons on a phone (the film page's Log, Rate,
  /// Watchlist, RR-075): the labels and icons stay whole at 360 dp.
  final bool dense;

  /// A secondary button whose state is on ("On watchlist"): label and filled icon in `accent.text`.
  final bool selected;

  @override
  State<Button> createState() => _ButtonState();
}

class _ButtonState extends State<Button> {
  Timer? _timer;
  AppLifecycleListener? _lifecycle;
  Duration _wait = Duration.zero;
  bool _focused = false;

  @override
  void initState() {
    super.initState();
    _startWait();
    FocusManager.instance.addHighlightModeListener(_highlightModeChanged);
  }

  /// The focus ring is for keyboards: on a touch screen a focused button (Cancel in a
  /// confirmation has the focus first) must not look like a second action (RR-020).
  bool get _showRing =>
      _focused &&
      FocusManager.instance.highlightMode == FocusHighlightMode.traditional;

  void _highlightModeChanged(FocusHighlightMode mode) {
    if (mounted && _focused) setState(() {});
  }

  @override
  void didUpdateWidget(Button old) {
    super.didUpdateWidget(old);
    if (old.rateLimitedUntil != widget.rateLimitedUntil) _startWait();
  }

  void _startWait() {
    _timer?.cancel();
    final until = widget.rateLimitedUntil;
    _wait = until == null ? Duration.zero : until.difference(DateTime.now());
    if (_wait <= Duration.zero) {
      _wait = Duration.zero;
      return;
    }
    // The timer stands still while the phone sleeps: read the clock again on return.
    _lifecycle ??= AppLifecycleListener(
      onResume: () {
        if (mounted && _waiting) setState(_startWait);
      },
    );
    // Rounded up, so "0:00" is never shown while it still refuses.
    _wait = Duration(seconds: (_wait.inMilliseconds / 1000).ceil());
    final announce = 'Too many attempts. Try again in ${formatWait(_wait)}';
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (!mounted) return;
      unawaited(
        SemanticsService.sendAnnouncement(
          View.of(context),
          announce,
          Directionality.of(context),
        ),
      );
    });
    _timer = Timer.periodic(const Duration(seconds: 1), (timer) {
      if (!mounted) return timer.cancel();
      setState(() {
        _wait -= const Duration(seconds: 1);
        if (_wait <= Duration.zero) {
          _wait = Duration.zero;
          timer.cancel();
        }
      });
    });
  }

  @override
  void dispose() {
    _timer?.cancel();
    _lifecycle?.dispose();
    FocusManager.instance.removeHighlightModeListener(_highlightModeChanged);
    super.dispose();
  }

  bool get _waiting => _wait > Duration.zero;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final waiting = _waiting;
    final enabled = widget.onPressed != null && !widget.loading && !waiting;
    final variant = widget.variant;

    final (
      Color background,
      Color foreground,
      Color? border,
      double width,
    ) = switch (variant) {
      _ when !enabled && !widget.loading => (
        variant == ButtonVariant.ghost ? Colors.transparent : colors.surface2,
        colors.outlineStrong,
        null,
        0.0,
      ),
      ButtonVariant.primary => (
        colors.accentFill,
        colors.accentOnFill,
        null,
        0.0,
      ),
      ButtonVariant.secondary when widget.selected => (
        colors.surface2,
        colors.accentText,
        colors.outlineSubtle,
        1.0,
      ),
      ButtonVariant.secondary => (
        colors.surface2,
        colors.textPrimary,
        colors.outlineSubtle,
        1.0,
      ),
      ButtonVariant.ghost => (Colors.transparent, colors.accentText, null, 0.0),
      ButtonVariant.destructive => (
        Colors.transparent,
        colors.dangerText,
        colors.dangerText,
        1.5,
      ),
      ButtonVariant.destructiveConfirm => (
        colors.dangerText,
        colors.surface0,
        null,
        0.0,
      ),
    };

    final String text;
    final Widget? leading;
    if (waiting) {
      text = 'Try again in ${formatWait(_wait)}';
      leading = Icon(Symbols.timer_rounded, size: 20, color: foreground);
    } else if (widget.loading) {
      text = widget.loadingLabel ?? widget.label;
      leading = SizedBox.square(
        dimension: 16,
        child: CircularProgressIndicator(strokeWidth: 2, color: foreground),
      );
    } else {
      text = widget.label;
      leading = widget.icon == null
          ? null
          : Icon(
              widget.icon,
              size: 20,
              fill: widget.selected ? 1 : 0,
              color: foreground,
            );
    }

    final radius = BorderRadius.circular(SolarisRadius.m);
    final horizontal = widget.dense
        ? SolarisSpacing.s2
        : variant == ButtonVariant.ghost
        ? SolarisSpacing.s4
        : SolarisSpacing.s5;
    Widget button(BuildContext context, ValueChanged<bool> onPress) => Material(
      color: background,
      // Keyboard focus: a 2 dp accent.text ring (components.md, common rules).
      shape: RoundedRectangleBorder(
        borderRadius: radius,
        side: _showRing
            ? BorderSide(color: colors.accentText, width: 2)
            : border == null
            ? BorderSide.none
            : BorderSide(color: border, width: width),
      ),
      clipBehavior: Clip.antiAlias,
      child: InkWell(
        onTap: enabled ? widget.onPressed : null,
        onHighlightChanged: onPress,
        autofocus: widget.autofocus,
        onFocusChange: (focused) => setState(() => _focused = focused),
        highlightColor: colors.textPrimary.withValues(alpha: 0.08),
        splashColor: colors.textPrimary.withValues(alpha: 0.06),
        child: ConstrainedBox(
          constraints: const BoxConstraints(
            minHeight: SolarisSize.touchMin,
            minWidth: SolarisSize.touchMin,
          ),
          child: Padding(
            padding: EdgeInsets.symmetric(horizontal: horizontal),
            child: Row(
              mainAxisSize: widget.expand ? MainAxisSize.max : MainAxisSize.min,
              mainAxisAlignment: MainAxisAlignment.center,
              children: [
                if (leading != null) ...[
                  leading,
                  SizedBox(
                    width: widget.dense
                        ? SolarisSpacing.s1 + 2
                        : SolarisSpacing.s2,
                  ),
                ],
                Flexible(
                  child: Text(
                    text,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: type.labelL.copyWith(color: foreground),
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );

    final reason = widget.disabledReason;
    final semantics = Semantics(
      button: true,
      enabled: enabled,
      label: waiting
          ? 'Try again in ${formatWait(_wait)}'
          : widget.loading
          ? text
          : (widget.semanticLabel ?? widget.label),
      hint: !enabled && reason != null ? reason : null,
      excludeSemantics: true,
      onTap: enabled ? widget.onPressed : null,
      child: PressScale(builder: button),
    );

    Widget result = semantics;
    if (!enabled && reason != null && !widget.loading && !waiting) {
      result = Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: widget.expand
            ? CrossAxisAlignment.stretch
            : CrossAxisAlignment.center,
        children: [
          semantics,
          const SizedBox(height: SolarisSpacing.s1),
          ExcludeSemantics(
            child: Text(
              reason,
              textAlign: TextAlign.center,
              style: type.labelM.copyWith(color: colors.textTertiary),
            ),
          ),
        ],
      );
    }
    return withTestId(widget.id, result);
  }
}
