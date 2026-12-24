import 'dart:async';
import 'dart:math' as math;

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';

// Shared parts of the identity screens (design/mobile/auth.dc.html, account.dc.html): the form
// frame with its docked buttons, the inline notices, the link lines under the buttons, the
// settings rows, the confirmation sheets, and the client checks with the texts of copy.md.

/// The 20 dp side margin of the auth and account forms (design: 20 px gutters).
const formGutter = SolarisSpacing.s5;

/// Whether the keyboard covers part of the screen.
bool keyboardOpen(BuildContext context) =>
    MediaQuery.viewInsetsOf(context).bottom > 0;

/// Leaves a settings screen for the one below it, with [result], or for [parent] when it is the
/// only screen: logging in again after a session ended reopens just that screen (UI-171).
void leaveTo(BuildContext context, String parent, {Object? result}) =>
    context.canPop() ? context.pop(result) : context.go(parent);

/// A form screen (M-AUTH-*, M-ACCOUNT-02..04): Back, the mono eyebrow in accent, the display
/// title, an optional line under it, the fields, and the [dock] (the primary button and the link
/// lines) above the keyboard.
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

  /// The screen's design ID: the root's test id; Back is `<id>.back`.
  final String id;
  final String? eyebrow;
  final String title;
  final String? sub;
  final List<Widget> children;
  final List<Widget> dock;
  final bool back;

  /// What Back does; the default pops the route.
  final VoidCallback? onBack;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    return SolarisScaffold(
      id: id,
      appBar: SolarisAppBar(
        id: id,
        leading: back ? AppBarLeading.back : AppBarLeading.none,
        onBack: onBack,
      ),
      padding: const EdgeInsets.fromLTRB(
        formGutter,
        0,
        formGutter,
        SolarisSpacing.s6,
      ),
      bottomGutter: formGutter,
      bottomAction: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          for (final (index, item) in dock.indexed) ...[
            if (index > 0) const SizedBox(height: SolarisSpacing.s2),
            item,
          ],
        ],
      ),
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          if (eyebrow != null) ...[
            Eyebrow(eyebrow!),
            const SizedBox(height: SolarisSpacing.s1),
          ],
          Semantics(
            header: true,
            child: DisplayText(title, style: type.displayL),
          ),
          if (sub != null) ...[
            const SizedBox(height: SolarisSpacing.s2),
            Text(sub!, style: type.bodyL.copyWith(color: colors.textSecondary)),
          ],
          const SizedBox(height: SolarisSpacing.s5),
          ...children,
        ],
      ),
    );
  }
}

/// The mono eyebrow above a title ("WELCOME BACK"), in `accent.text`.
class Eyebrow extends StatelessWidget {
  const Eyebrow(this.text, {super.key, this.color});

  final String text;
  final Color? color;

  @override
  Widget build(BuildContext context) => Text(
    text,
    style: context.type.monoS.copyWith(
      color: color ?? context.colors.accentText,
    ),
  );
}

/// The text action of an inline C-BANNER ("Resend link", "Try again"): accent text, no
/// padding at the start, so it lines up with the banner's text. `null` [onPressed] disables it.
class NoticeAction extends StatelessWidget {
  const NoticeAction({
    super.key,
    required this.id,
    required this.label,
    required this.onPressed,
    this.busy = false,
  });

  final String id;
  final String label;
  final VoidCallback? onPressed;
  final bool busy;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return withTestId(
      id,
      TextButton(
        onPressed: busy ? null : onPressed,
        style: TextButton.styleFrom(
          foregroundColor: colors.accentText,
          disabledForegroundColor: colors.textTertiary,
          padding: EdgeInsets.zero,
          minimumSize: const Size(0, SolarisSize.touchMin),
          tapTargetSize: MaterialTapTargetSize.padded,
          alignment: Alignment.centerLeft,
          textStyle: context.type.labelL,
        ),
        child: Text(label),
      ),
    );
  }
}

/// "No connection" (`<screen>.network-error`), shared by every form.
class NetworkErrorNotice extends StatelessWidget {
  const NetworkErrorNotice({super.key, required this.screenId});

  final String screenId;

  @override
  Widget build(BuildContext context) => SolarisBanner.inline(
    id: '$screenId.network-error',
    tone: BannerTone.danger,
    icon: Symbols.wifi_off_rounded,
    title: 'No connection',
    text: "We couldn't reach Solaris. Check your network and try again.",
  );
}

/// An answer the form cannot put under one field (a server error it did not expect): a banner
/// at the top of the form, `<screen>.error`, never a field's error text (UI-130).
class FormErrorNotice extends StatelessWidget {
  const FormErrorNotice({
    super.key,
    required this.screenId,
    required this.message,
  });

  final String screenId;
  final String message;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.only(bottom: SolarisSpacing.s4),
    child: SolarisBanner.inline(
      id: '$screenId.error',
      tone: BannerTone.danger,
      icon: Symbols.error_rounded,
      title: "That didn't work",
      text: message,
    ),
  );
}

/// "Already have an account? Log in": a quiet sentence and an accent text button, centred.
class LinkLine extends StatelessWidget {
  const LinkLine({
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
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    return Row(
      mainAxisAlignment: MainAxisAlignment.center,
      children: [
        Flexible(
          child: Text(
            lead,
            style: type.bodyM.copyWith(color: colors.textSecondary),
          ),
        ),
        TextLink(id: id, label: label, onPressed: onPressed),
      ],
    );
  }
}

/// An accent text button ("Forgot password?", "Log in" after a sentence). 48 dp high.
class TextLink extends StatelessWidget {
  const TextLink({
    super.key,
    required this.id,
    required this.label,
    required this.onPressed,
  });

  final String id;
  final String label;
  final VoidCallback? onPressed;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return withTestId(
      id,
      TextButton(
        onPressed: onPressed,
        style: TextButton.styleFrom(
          foregroundColor: colors.accentText,
          disabledForegroundColor: colors.textTertiary,
          padding: const EdgeInsets.symmetric(
            horizontal: SolarisSpacing.s1 + 2,
          ),
          minimumSize: const Size(0, SolarisSize.touchMin),
          textStyle: context.type.labelL,
        ),
        child: Text(label),
      ),
    );
  }
}

/// A field with a little space under it, so the forms read as the design's 16 dp rhythm.
class FieldGap extends StatelessWidget {
  const FieldGap({super.key, required this.child});

  final Widget child;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.only(bottom: SolarisSpacing.s4),
    child: child,
  );
}

// ── Settings lists (M-SETTINGS-01, M-ACCOUNT-01, M-PRIVACY-01) ──

/// A mono section label above a group ("SIGN-IN", "SESSIONS").
class SectionLabel extends StatelessWidget {
  const SectionLabel(this.title, {super.key});

  final String title;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(
      SolarisSpacing.s1,
      SolarisSpacing.s5,
      SolarisSpacing.s1,
      SolarisSpacing.s2,
    ),
    child: Semantics(
      header: true,
      child: Text(
        title,
        style: context.type.monoS.copyWith(color: context.colors.textTertiary),
      ),
    ),
  );
}

/// A card of rows on `surface.1` with hairlines between them.
class SettingsGroup extends StatelessWidget {
  const SettingsGroup({super.key, required this.children});

  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return Material(
      color: colors.surface1,
      borderRadius: BorderRadius.circular(SolarisRadius.l),
      clipBehavior: Clip.antiAlias,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          for (final (index, child) in children.indexed) ...[
            if (index > 0)
              Divider(height: 1, thickness: 1, color: colors.outlineSubtle),
            child,
          ],
        ],
      ),
    );
  }
}

/// One settings row: icon, label, a value under it, an optional helper with an info icon, and
/// what is at its end (a chevron, a lock, a button). [danger] colours it as a destructive
/// action; [warnValue] shows the value in the warning colour ("Not set · Set a password").
class SettingsRow extends StatelessWidget {
  const SettingsRow({
    super.key,
    required this.id,
    required this.icon,
    required this.label,
    this.value,
    this.helper,
    this.onTap,
    this.trailing,
    this.badge,
    this.danger = false,
    this.warnValue = false,
    this.enabled,
    this.leading,
  });

  final String id;
  final IconData icon;
  final String label;
  final String? value;
  final String? helper;
  final VoidCallback? onTap;
  final Widget? trailing;

  /// A small pill after the label ("Verified").
  final Widget? badge;
  final bool danger;
  final bool warnValue;

  /// Whether the row looks active; by default when it has [onTap]. A row whose action is its
  /// [trailing] button passes `true`.
  final bool? enabled;

  /// Replaces the icon (the Google mark).
  final Widget? leading;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final enabled = this.enabled ?? onTap != null;
    final labelColor = !enabled
        ? colors.textTertiary
        : danger
        ? colors.dangerText
        : colors.textPrimary;
    final row = ConstrainedBox(
      constraints: const BoxConstraints(minHeight: 60),
      child: Padding(
        padding: const EdgeInsets.symmetric(
          horizontal: SolarisSpacing.s4,
          vertical: SolarisSpacing.s3,
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Row(
              children: [
                leading ??
                    Icon(
                      icon,
                      size: 24,
                      color: danger
                          ? colors.dangerText
                          : enabled
                          ? colors.textSecondary
                          : colors.textTertiary,
                    ),
                const SizedBox(width: SolarisSpacing.s4),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        label,
                        style: type.titleM.copyWith(color: labelColor),
                      ),
                      if (value != null)
                        Text(
                          value!,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: type.bodyM.copyWith(
                            color: warnValue
                                ? colors.warningText
                                : colors.textSecondary,
                          ),
                        ),
                    ],
                  ),
                ),
                if (badge != null) ...[
                  const SizedBox(width: SolarisSpacing.s2),
                  badge!,
                ],
                if (trailing != null) ...[
                  const SizedBox(width: SolarisSpacing.s2),
                  trailing!,
                ],
              ],
            ),
            if (helper != null)
              Padding(
                padding: const EdgeInsets.only(
                  left: 24 + SolarisSpacing.s4,
                  top: SolarisSpacing.s2,
                ),
                child: Row(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Padding(
                      padding: const EdgeInsets.only(top: 1),
                      child: Icon(
                        Symbols.info_rounded,
                        size: 16,
                        color: colors.textTertiary,
                      ),
                    ),
                    const SizedBox(width: SolarisSpacing.s1 + 2),
                    Expanded(
                      child: Text(
                        helper!,
                        style: type.labelM.copyWith(
                          color: colors.textSecondary,
                          fontWeight: FontWeight.w400,
                        ),
                      ),
                    ),
                  ],
                ),
              ),
          ],
        ),
      ),
    );
    return withTestId(
      id,
      Semantics(
        button: onTap != null,
        enabled: enabled,
        child: Material(
          type: MaterialType.transparency,
          child: InkWell(onTap: onTap, child: row),
        ),
      ),
    );
  }
}

/// The chevron of a row that opens another screen.
class Chevron extends StatelessWidget {
  const Chevron({super.key});

  @override
  Widget build(BuildContext context) => Icon(
    Symbols.chevron_right_rounded,
    size: 22,
    color: context.colors.textSecondary,
  );
}

/// A small rounded pill ("Verified", "DEFAULT").
class Pill extends StatelessWidget {
  const Pill({
    super.key,
    required this.text,
    this.icon,
    this.background,
    this.foreground,
    this.semanticsLabel,
  });

  final String text;
  final IconData? icon;
  final Color? background;
  final Color? foreground;
  final String? semanticsLabel;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final color = foreground ?? colors.textSecondary;
    return Container(
      padding: const EdgeInsets.symmetric(
        horizontal: SolarisSpacing.s2,
        vertical: SolarisSpacing.s1 / 2,
      ),
      decoration: BoxDecoration(
        color: background ?? colors.surface2,
        borderRadius: BorderRadius.circular(SolarisRadius.full),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          if (icon != null) ...[
            Icon(icon, size: 14, color: color),
            const SizedBox(width: SolarisSpacing.s1),
          ],
          Text(
            text,
            semanticsLabel: semanticsLabel,
            style: context.type.monoS.copyWith(color: color),
          ),
        ],
      ),
    );
  }
}

/// A confirmation sheet with the design's own element ids (C-CONFIRMATION): the question as the
/// title, the consequence, the verb ([confirmId]) and Cancel ([cancelId], focused first).
/// Returns `true` only for the verb. [sheetId] marks the sheet (`.log-out-of-all-devices`).
Future<bool> confirmSheet(
  BuildContext context, {
  String? sheetId,
  required String confirmId,
  required String cancelId,
  required String title,
  String? text,
  required String confirmLabel,
  bool destructive = true,
}) async {
  final answer = await showSolarisSheet<bool>(
    context: context,
    builder: (sheet) => SolarisBottomSheet(
      id: sheetId,
      title: title,
      text: text,
      actions: [
        Button(
          id: confirmId,
          label: confirmLabel,
          variant: destructive
              ? ButtonVariant.destructive
              : ButtonVariant.primary,
          expand: true,
          onPressed: () => Navigator.of(sheet).pop(true),
        ),
        Button.secondary(
          id: cancelId,
          label: 'Cancel',
          expand: true,
          autofocus: true,
          onPressed: () => Navigator.of(sheet).pop(false),
        ),
      ],
    ),
  );
  return answer ?? false;
}

// ── Client checks: the server's rules (identity spec §6) with the texts of copy.md. The server
// still decides; these only save a round trip. ──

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

/// When a rate-limited action may run again (`429` with `Retry-After`; 60 s without one).
DateTime retryAt(Duration? wait) =>
    DateTime.now().add(wait ?? const Duration(seconds: 60));

/// A `Retry-After` wait in words, for the sentence next to a countdown (UI-122): "42 seconds",
/// "1 minute", "15 minutes" (minutes rounded up from a minute on; 60 s without a wait).
String waitInWords(Duration? wait) {
  final seconds = math.max(1, wait?.inSeconds ?? 60);
  if (seconds < 60) return seconds == 1 ? '1 second' : '$seconds seconds';
  final minutes = (seconds + 59) ~/ 60;
  return minutes == 1 ? '1 minute' : '$minutes minutes';
}

/// Counts a wait down once a second; [remaining] is zero when it is over. For waits that are not
/// a button's own (`Button.rateLimitedUntil`): "Resend in 0:48", the privacy "Try again".
///
/// The timer stands still while the phone keeps the app in the background, so the clock ([now]) is
/// read again on return.
class WaitCountdown extends ChangeNotifier {
  // ignore: prefer_initializing_formals, `_now` would be the parameter name.
  WaitCountdown({DateTime Function() now = DateTime.now}) : _now = now;

  final DateTime Function() _now;
  DateTime? _until;
  AppLifecycleListener? _lifecycle;
  Timer? _timer;
  Duration _remaining = Duration.zero;

  Duration get remaining => _remaining;
  bool get running => _remaining > Duration.zero;

  void start(Duration wait) {
    _until = _now().add(wait);
    _lifecycle ??= AppLifecycleListener(
      onResume: () {
        if (running) _count(_until!.difference(_now()));
      },
    );
    _count(wait);
  }

  void _count(Duration wait) {
    _timer?.cancel();
    if (wait.isNegative) wait = Duration.zero;
    _remaining = Duration(seconds: (wait.inMilliseconds / 1000).ceil());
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
    _lifecycle?.dispose();
    super.dispose();
  }
}

// ── Account data ──

/// The countries of "Where to watch" until `GET /api/users/countries` answers (BG-ID-07: the
/// server lists every TMDB watch-provider region; [loadCountries]): the eight of the first
/// release, Turkey first because it is the default (FR-05.10), then by name.
const countries = <(String, String)>[
  ('TR', 'Turkey'),
  ('DE', 'Germany'),
  ('ES', 'Spain'),
  ('FR', 'France'),
  ('IT', 'Italy'),
  ('NL', 'Netherlands'),
  ('GB', 'United Kingdom'),
  ('US', 'United States'),
];

/// The name of a country code in [among] (the server's list, or the first eight), or the code
/// itself.
String countryName(String code, [List<(String, String)> among = countries]) =>
    among
        .firstWhere((entry) => entry.$1 == code, orElse: () => (code, code))
        .$2;

/// `GET /api/users/countries` (BG-ID-07) as `(code, name)`, Turkey first, then by name; `null`
/// when it fails or answers none, so the caller keeps [countries].
Future<List<(String, String)>?> loadCountries(BuildContext context) async {
  try {
    final answer = await AppScope.of(context).api.users.countries();
    if (answer.isEmpty) return null;
    final list = [for (final country in answer) (country.code, country.name)]
      ..sort(
        (a, b) => a.$1 == 'TR'
            ? -1
            : b.$1 == 'TR'
            ? 1
            : a.$2.compareTo(b.$2),
      );
    return list;
  } on Object {
    return null;
  }
}

/// Reads the caller's account (`GET /api/auth/me`) and keeps it in the session. Returns `null`
/// when it could not be read; a `401` or `403` is already handled by the API layer.
Future<Me?> loadMe(BuildContext context) async {
  final scope = AppScope.of(context);
  try {
    final me = await scope.api.auth.me();
    scope.session.updateMe(me);
    return me;
  } on DioException {
    return null;
  }
}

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

/// An absolute date as the design writes it ("3 Nov 2026"), in the device's time zone.
String formatDay(DateTime time) {
  final local = time.toLocal();
  return '${local.day} ${_months[local.month - 1]} ${local.year}';
}

/// "13 Nov 2026" in UTC, like the web's verified page, so a date never shifts by a day.
String utcDay(DateTime time) {
  final utc = time.toUtc();
  return '${utc.day} ${_months[utc.month - 1]} ${utc.year}';
}
