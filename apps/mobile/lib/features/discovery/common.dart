import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../design/design.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';

/// Whether [error] is the API's `404`: the thing is missing or hidden.
bool isNotFound(Object error) =>
    error is DioException && ApiError.from(error).status == 404;

/// The message to show for [error]: the API's text, written for users.
String failureText(Object error, String fallback) {
  if (error is! DioException) return fallback;
  final api = ApiError.from(error);
  if (api.isNetwork) return "Couldn't reach Solaris. Check your connection.";
  final wait = api.retryAfter;
  if (api.status == 429 && wait != null) {
    final m = wait.inMinutes;
    final s = (wait.inSeconds % 60).toString().padLeft(2, '0');
    return 'Too many changes. Try again in $m:$s.';
  }
  return fallback;
}

const _months = [
  'Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', //
  'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec',
];
const _monthNames = [
  'January', 'February', 'March', 'April', 'May', 'June', //
  'July', 'August', 'September', 'October', 'November', 'December',
];
const _weekdays = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];

String monthShort(DateTime date) => _months[date.month - 1];
String monthName(DateTime date) => _monthNames[date.month - 1];
String weekdayShort(DateTime date) => _weekdays[date.weekday - 1];

/// `Sat 14 Nov`.
String dayLabel(DateTime date) =>
    '${weekdayShort(date)} ${date.day} ${monthShort(date)}';

/// `4 Dec 2026`.
String shortDate(DateTime date) =>
    '${date.day} ${monthShort(date)} ${date.year}';

/// `21:00` in the phone's time zone.
String clock(DateTime date) =>
    '${date.hour.toString().padLeft(2, '0')}:${date.minute.toString().padLeft(2, '0')}';

bool sameDay(DateTime a, DateTime b) =>
    a.year == b.year && a.month == b.month && a.day == b.day;

/// A calendar date (`2026-12-04`) as a local date, or null when it is not one.
DateTime? calendarDate(String? iso) {
  if (iso == null) return null;
  final parts = iso.split('-');
  if (parts.length != 3) return null;
  final y = int.tryParse(parts[0]);
  final m = int.tryParse(parts[1]);
  final d = int.tryParse(parts[2]);
  if (y == null || m == null || d == null) return null;
  return DateTime(y, m, d);
}

/// "Good morning" until noon, "Good afternoon" until six, then "Good evening".
String greeting(DateTime now) {
  final hour = now.hour;
  if (hour >= 5 && hour < 12) return 'Good morning';
  if (hour >= 12 && hour < 18) return 'Good afternoon';
  return 'Good evening';
}

/// The clock of Home; a test sets it.
DateTime Function() discoveryClock = DateTime.now;

/// The API's English country names by code (`GET /api/users/countries`), once read.
Map<String, String> _countryNames = const {
  'GB': 'United Kingdom',
  'US': 'United States',
  'DE': 'Germany',
  'FR': 'France',
};

/// The country's English name; its code while the names are not read yet ([loadMe] reads them for
/// a country the app does not know).
String countryName(String? code) =>
    code == null || code == 'TR' ? 'Turkey' : _countryNames[code] ?? code;

Future<void> _readCountryName(api.SolarisApi client, String code) async {
  if (countryName(code) != code) return;
  try {
    _countryNames = {
      ..._countryNames,
      for (final country in await client.users.countries())
        country.code: country.name,
    };
  } on Object {
    // The code stays until the next screen asks.
  }
}

/// `1,284`: a count with thousands separated by commas, as the design writes it.
String thousands(int value) {
  final digits = value.abs().toString();
  final grouped = StringBuffer();
  for (var i = 0; i < digits.length; i++) {
    if (i > 0 && (digits.length - i) % 3 == 0) grouped.write(',');
    grouped.write(digits[i]);
  }
  return '${value < 0 ? '-' : ''}$grouped';
}

/// `148 MIN`.
String runtime(int minutes) => '$minutes MIN';

/// A star rating as the design writes it: `4`, `3.5`.
String stars(num value) => value == value.roundToDouble()
    ? value.toStringAsFixed(0)
    : value.toStringAsFixed(1);

/// A section heading in display type.
class SectionTitle extends StatelessWidget {
  const SectionTitle(this.text, {super.key, this.trailing});

  final String text;
  final Widget? trailing;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.only(bottom: SolarisSpacing.s3),
    child: Row(
      crossAxisAlignment: CrossAxisAlignment.center,
      children: [
        Expanded(
          child: Semantics(
            header: true,
            child: DisplayText(text, style: context.type.displayS),
          ),
        ),
        ?trailing,
      ],
    ),
  );
}

/// "✓ Watched" / "✓ Watched 2×" at the end of a film row (BG-PROF-09; M-PERSON-01, M-SEARCH-02):
/// a tick and the words in `success.text`.
class WatchedMark extends StatelessWidget {
  const WatchedMark({super.key, required this.id, required this.label});

  final String id;
  final String label;

  @override
  Widget build(BuildContext context) {
    final color = context.colors.successText;
    return TestId(
      id,
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(Symbols.check_rounded, size: 16, color: color),
          const SizedBox(width: SolarisSpacing.s1),
          Text(label, style: context.type.labelM.copyWith(color: color)),
        ],
      ),
    );
  }
}

/// The small upper-case label above a section or a value.
class Eyebrow extends StatelessWidget {
  const Eyebrow(this.text, {super.key, this.color});

  final String text;
  final Color? color;

  @override
  Widget build(BuildContext context) => Text(
    text.toUpperCase(),
    style: context.type.monoS.copyWith(
      color: color ?? context.colors.textTertiary,
    ),
  );
}

/// The TMDB credit every page with catalogue data ends with.
class Attribution extends StatelessWidget {
  const Attribution({super.key, required this.id});

  final String id;

  @override
  Widget build(BuildContext context) => TestId(
    id,
    child: Padding(
      padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s6),
      child: Text(
        'This product uses the TMDB API but is not endorsed or certified by TMDB.',
        style: context.type.bodyM.copyWith(color: context.colors.textTertiary),
      ),
    ),
  );
}

/// A tappable text link in the accent colour, at least 48 dp tall.
class TextAction extends StatelessWidget {
  const TextAction({
    super.key,
    this.id,
    required this.label,
    required this.onTap,
    this.icon,
  });

  final String? id;
  final String label;
  final VoidCallback onTap;
  final IconData? icon;

  @override
  Widget build(BuildContext context) {
    final link = Semantics(
      button: true,
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(SolarisRadius.s),
        child: ConstrainedBox(
          constraints: const BoxConstraints(minHeight: SolarisSize.touchMin),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              Text(
                label,
                style: context.type.labelL.copyWith(
                  color: context.colors.accentText,
                ),
              ),
              if (icon != null) ...[
                const SizedBox(width: SolarisSpacing.s1),
                Icon(icon, size: 18, color: context.colors.accentText),
              ],
            ],
          ),
        ),
      ),
    );
    return id == null ? link : TestId(id!, child: link);
  }
}

/// A missing or hidden film or person: M-SYSTEM-01's "Nothing here" inside the screen's own
/// scaffold (so the route keeps its screen id), never saying why.
class MissingScreen extends StatelessWidget {
  const MissingScreen({super.key, required this.screenId});

  final String screenId;

  void _home(BuildContext context) => GoRouter.of(context).go(Paths.home);

  void _back(BuildContext context) {
    final navigator = Navigator.of(context);
    if (navigator.canPop()) {
      navigator.pop();
    } else {
      _home(context);
    }
  }

  @override
  Widget build(BuildContext context) => SolarisScaffold(
    id: screenId,
    appBar: const SolarisAppBar(),
    scrollable: false,
    body: NotFound(
      id: ScreenIds.notFound,
      onBack: () => _back(context),
      onHome: () => _home(context),
    ),
  );
}

/// The signed-in account: the session's copy, or `GET /api/auth/me` after an app restart (the
/// session keeps it from then on). Null when it cannot be read.
Future<api.Me?> loadMe(AppScope scope) async {
  final known = scope.session.me;
  if (known != null) {
    await _readCountryName(scope.api, known.country);
    return known;
  }
  try {
    final me = await scope.api.auth.me();
    scope.session.updateMe(me);
    await _readCountryName(scope.api, me.country);
    return me;
  } on Object {
    return null;
  }
}
