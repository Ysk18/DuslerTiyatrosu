import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';

// Shared parts of the auth and account forms (design/mobile/auth.dc.html): a scrolling form with
// the buttons docked at the bottom, so they stay above the keyboard; banners; fields whose
// errors carry a test id; the client checks with the texts of design/copy.md.

/// A form screen: back button, eyebrow, title, optional subtitle, the fields, and the [dock]
/// (buttons and links) pinned at the bottom.
class AuthForm extends StatelessWidget {
  const AuthForm({
    super.key,
    required this.id,
    required this.title,
    required this.children,
    required this.dock,
    this.eyebrow,
    this.sub,
    this.back = true,
    this.onBack,
  });

  /// The screen's design ID: the root's test id; the back button is `<id>.back`.
  final String id;
  final String? eyebrow;
  final String title;
  final String? sub;
  final List<Widget> children;
  final List<Widget> dock;
  final bool back;

  /// What the back button does; the default pops the route.
  final VoidCallback? onBack;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final palette = context.palette;
    return TestId(
      id,
      child: Scaffold(
        appBar: AppBar(
          automaticallyImplyLeading: false,
          leading: back
              ? TestId(
                  '$id.back',
                  child: IconButton(
                    icon: const Icon(Icons.arrow_back),
                    tooltip: 'Back',
                    onPressed: onBack ?? () => Navigator.of(context).maybePop(),
                  ),
                )
              : null,
        ),
        body: SafeArea(
          top: false,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Expanded(
                child: SingleChildScrollView(
                  padding: const EdgeInsets.fromLTRB(
                    SolarisSpacing.s6,
                    SolarisSpacing.s2,
                    SolarisSpacing.s6,
                    SolarisSpacing.s6,
                  ),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: [
                      if (eyebrow != null) ...[
                        Text(
                          eyebrow!,
                          style: text.labelSmall?.copyWith(
                            color: palette.accentText,
                          ),
                        ),
                        const SizedBox(height: SolarisSpacing.s2),
                      ],
                      Text(title, style: text.displaySmall),
                      if (sub != null) ...[
                        const SizedBox(height: SolarisSpacing.s2),
                        Text(
                          sub!,
                          style: text.bodyMedium?.copyWith(
                            color: palette.textSecondary,
                          ),
                        ),
                      ],
                      const SizedBox(height: SolarisSpacing.s6),
                      ...children,
                    ],
                  ),
                ),
              ),
              Padding(
                padding: const EdgeInsets.fromLTRB(
                  SolarisSpacing.s6,
                  SolarisSpacing.s2,
                  SolarisSpacing.s6,
                  SolarisSpacing.s4,
                ),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    for (final (index, item) in dock.indexed) ...[
                      if (index > 0) const SizedBox(height: SolarisSpacing.s2),
                      item,
                    ],
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

enum BannerTone { info, warning, danger }

/// A message box above the fields (`.e-mail-not-verified`, `.network-error`, …).
class AuthBanner extends StatelessWidget {
  const AuthBanner({
    super.key,
    required this.id,
    required this.tone,
    required this.icon,
    required this.title,
    this.text,
    this.action,
  });

  final String id;
  final BannerTone tone;
  final IconData icon;
  final String title;
  final String? text;
  final Widget? action;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final textTheme = Theme.of(context).textTheme;
    final (background, foreground) = switch (tone) {
      BannerTone.info => (palette.surface2, palette.textSecondary),
      BannerTone.warning => (palette.warningContainer, palette.warningText),
      BannerTone.danger => (palette.dangerContainer, palette.dangerText),
    };
    return TestId(
      id,
      child: Semantics(
        liveRegion: true,
        child: Container(
          margin: const EdgeInsets.only(bottom: SolarisSpacing.s4),
          padding: const EdgeInsets.all(SolarisSpacing.s3),
          decoration: BoxDecoration(
            color: background,
            borderRadius: BorderRadius.circular(SolarisRadius.m),
            border: Border.all(color: foreground.withValues(alpha: 0.4)),
          ),
          child: Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Icon(icon, color: foreground),
              const SizedBox(width: SolarisSpacing.s3),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      title,
                      style: textTheme.titleMedium?.copyWith(color: foreground),
                    ),
                    if (text != null) ...[
                      const SizedBox(height: SolarisSpacing.s1),
                      Text(
                        text!,
                        style: textTheme.bodyMedium?.copyWith(
                          color: palette.textSecondary,
                        ),
                      ),
                    ],
                    if (action != null) ...[
                      const SizedBox(height: SolarisSpacing.s2),
                      action!,
                    ],
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

/// The "No connection" banner (M-AUTH-04.network-error), shared by every auth form.
class NetworkErrorBanner extends StatelessWidget {
  const NetworkErrorBanner({super.key, required this.screenId});

  final String screenId;

  @override
  Widget build(BuildContext context) => AuthBanner(
    id: '$screenId.network-error',
    tone: BannerTone.danger,
    icon: Icons.wifi_off,
    title: 'No connection',
    text: "We couldn't reach Solaris. Check your network and try again.",
  );
}

/// A labelled text field. Its test id is [id]; its error text is `<id>-error`, wrapped in
/// [errorStateId] when the error stands for a design state (`M-AUTH-04.wrong-e-mail-or-password`).
class AuthField extends StatelessWidget {
  const AuthField({
    super.key,
    required this.id,
    required this.controller,
    required this.label,
    this.error,
    this.helper,
    this.prefix,
    this.hint,
    this.keyboardType,
    this.autofillHints,
    this.textInputAction = TextInputAction.next,
    this.readOnly = false,
    this.obscure = false,
    this.suffix,
    this.inputFormatters,
    this.onSubmitted,
    this.focusNode,
    this.autocorrect = true,
    this.errorStateId,
  });

  final String id;
  final TextEditingController controller;
  final String label;
  final String? error;
  final String? helper;
  final String? prefix;
  final String? hint;
  final TextInputType? keyboardType;
  final Iterable<String>? autofillHints;
  final TextInputAction textInputAction;
  final bool readOnly;
  final bool obscure;
  final Widget? suffix;
  final List<TextInputFormatter>? inputFormatters;
  final ValueChanged<String>? onSubmitted;
  final FocusNode? focusNode;
  final bool autocorrect;
  final String? errorStateId;

  @override
  Widget build(BuildContext context) {
    final errorStyle = Theme.of(context).inputDecorationTheme.errorStyle;
    return Padding(
      padding: const EdgeInsets.only(bottom: SolarisSpacing.s4),
      child: TestId(
        id,
        child: TextField(
          controller: controller,
          focusNode: focusNode,
          readOnly: readOnly,
          obscureText: obscure,
          enableSuggestions: !obscure && autocorrect,
          autocorrect: !obscure && autocorrect,
          keyboardType: keyboardType,
          autofillHints: readOnly ? null : autofillHints,
          textInputAction: textInputAction,
          inputFormatters: inputFormatters,
          onSubmitted: onSubmitted,
          decoration: InputDecoration(
            labelText: label,
            hintText: hint,
            prefixText: prefix,
            helperText: error == null ? helper : null,
            helperMaxLines: 3,
            suffixIcon: suffix,
            error: error == null
                ? null
                : _withState(
                    TestId(
                      '$id-error',
                      child: Row(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Icon(
                            Icons.error_outline,
                            size: SolarisSpacing.s4,
                            color: errorStyle?.color,
                          ),
                          const SizedBox(width: SolarisSpacing.s1),
                          Expanded(child: Text(error!, style: errorStyle)),
                        ],
                      ),
                    ),
                  ),
          ),
        ),
      ),
    );
  }

  /// Nested `TestId`s are separate semantics nodes, so both ids stay findable.
  Widget _withState(Widget error) =>
      errorStateId == null ? error : TestId(errorStateId!, child: error);
}

/// A password field with the show/hide button `<screenId>.<showId>` (48 dp, "Show password").
class PasswordField extends StatefulWidget {
  const PasswordField({
    super.key,
    required this.id,
    required this.showId,
    required this.controller,
    this.label = 'Password',
    this.error,
    this.helper,
    this.hint,
    this.autofillHints = const [AutofillHints.password],
    this.textInputAction = TextInputAction.done,
    this.readOnly = false,
    this.onSubmitted,
    this.focusNode,
    this.errorStateId,
  });

  final String id;
  final String showId;
  final String? errorStateId;
  final FocusNode? focusNode;
  final TextEditingController controller;
  final String label;
  final String? error;
  final String? helper;
  final String? hint;
  final Iterable<String> autofillHints;
  final TextInputAction textInputAction;
  final bool readOnly;
  final ValueChanged<String>? onSubmitted;

  @override
  State<PasswordField> createState() => _PasswordFieldState();
}

class _PasswordFieldState extends State<PasswordField> {
  bool _shown = false;

  @override
  Widget build(BuildContext context) => AuthField(
    id: widget.id,
    controller: widget.controller,
    focusNode: widget.focusNode,
    label: widget.label,
    error: widget.error,
    errorStateId: widget.errorStateId,
    helper: widget.helper,
    hint: widget.hint,
    obscure: !_shown,
    readOnly: widget.readOnly,
    keyboardType: _shown ? TextInputType.visiblePassword : null,
    autofillHints: widget.autofillHints,
    textInputAction: widget.textInputAction,
    onSubmitted: widget.onSubmitted,
    suffix: TestId(
      widget.showId,
      child: IconButton(
        icon: Icon(_shown ? Icons.visibility_off : Icons.visibility),
        tooltip: _shown ? 'Hide password' : 'Show password',
        onPressed: () => setState(() => _shown = !_shown),
      ),
    ),
  );
}

/// A primary button that shows a spinner while [busy] and is disabled while [onPressed] is null.
class SubmitButton extends StatelessWidget {
  const SubmitButton({
    super.key,
    required this.id,
    required this.label,
    required this.onPressed,
    this.busy = false,
    this.icon,
    this.destructive = false,
  });

  final String id;
  final String label;
  final VoidCallback? onPressed;
  final bool busy;
  final IconData? icon;
  final bool destructive;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final style = destructive
        ? OutlinedButton.styleFrom(
            foregroundColor: palette.dangerText,
            side: BorderSide(color: palette.dangerText, width: 1.5),
            backgroundColor: Colors.transparent,
          )
        : null;
    final child = Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        if (busy) ...[
          SizedBox.square(
            dimension: SolarisSpacing.s4,
            child: CircularProgressIndicator(
              strokeWidth: 2,
              color: destructive ? palette.dangerText : palette.accentOnFill,
            ),
          ),
          const SizedBox(width: SolarisSpacing.s2),
        ] else if (icon != null) ...[
          Icon(icon, size: SolarisSpacing.s5),
          const SizedBox(width: SolarisSpacing.s2),
        ],
        Flexible(child: Text(label)),
      ],
    );
    // While busy the button keeps its look but ignores taps.
    final pressed = busy ? () {} : onPressed;
    return TestId(
      id,
      child: destructive
          ? OutlinedButton(style: style, onPressed: pressed, child: child)
          : FilledButton(onPressed: pressed, child: child),
    );
  }
}

/// "Already have an account? Log in": a sentence with a text button.
class AuthLink extends StatelessWidget {
  const AuthLink({
    super.key,
    required this.id,
    required this.lead,
    required this.label,
    required this.onPressed,
  });

  final String id;
  final String lead;
  final String label;
  final VoidCallback? onPressed;

  @override
  Widget build(BuildContext context) => Row(
    mainAxisAlignment: MainAxisAlignment.center,
    children: [
      Flexible(
        child: Text(
          lead,
          style: Theme.of(context).textTheme.bodyMedium
              ?.copyWith(color: context.palette.textSecondary),
        ),
      ),
      TestId(
        id,
        child: TextButton(onPressed: onPressed, child: Text(label)),
      ),
    ],
  );
}

// Client checks: the server's rules (identity spec §6) with the texts of copy.md. The server
// still decides; these only save a round trip.

final _emailShape = RegExp(r'^[^@\s]+@[^@\s.]+(\.[^@\s.]+)+$');
final _usernameShape = RegExp(r'^[a-z0-9_]{3,30}$');

String? emailError(String value) => _emailShape.hasMatch(value.trim())
    ? null
    : 'Enter an e-mail like name@example.com';

String? usernameError(String value) => _usernameShape.hasMatch(value)
    ? null
    : 'Use 3–30 lowercase letters, numbers or _.';

String? newPasswordError(String value) =>
    value.characters.length < 10 ? 'Use at least 10 characters.' : null;

/// Lowercases what is typed (usernames are lowercase).
final lowercase = TextInputFormatter.withFunction(
  (old, value) => value.copyWith(text: value.text.toLowerCase()),
);

/// An API message as a sentence: capital first letter, final full stop.
String sentence(String message) {
  final trimmed = message.trim();
  if (trimmed.isEmpty) return trimmed;
  final capital = trimmed[0].toUpperCase() + trimmed.substring(1);
  return RegExp(r'[.!?]$').hasMatch(capital) ? capital : '$capital.';
}

/// A wait as `m:ss` ("Try again in 0:42").
String formatWait(Duration wait) {
  String two(int n) => n.toString().padLeft(2, '0');
  final seconds = wait.inSeconds;
  if (seconds < 3600) return '${seconds ~/ 60}:${two(seconds % 60)}';
  return '${seconds ~/ 3600}:${two(seconds % 3600 ~/ 60)}:${two(seconds % 60)}';
}

/// Counts a wait down once a second; [remaining] is zero when it is over.
class Countdown extends ChangeNotifier {
  Timer? _timer;
  Duration _remaining = Duration.zero;

  Duration get remaining => _remaining;
  bool get running => _remaining > Duration.zero;

  void start(Duration wait) {
    _timer?.cancel();
    _remaining = wait;
    notifyListeners();
    if (!running) return;
    _timer = Timer.periodic(const Duration(seconds: 1), (timer) {
      _remaining -= const Duration(seconds: 1);
      if (!running) {
        _remaining = Duration.zero;
        timer.cancel();
      }
      notifyListeners();
    });
  }

  @override
  void dispose() {
    _timer?.cancel();
    super.dispose();
  }
}
