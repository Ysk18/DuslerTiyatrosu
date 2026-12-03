import 'package:dio/dio.dart';

import '../../core/api/api_error.dart';

/// The longest review the API takes (FR-08.3), in characters after trimming.
const maxReviewLength = 5000;

/// What a review over [maxReviewLength] gets.
const reviewTooLong = 'Reviews can be up to 5,000 characters.';

/// The length of a review as the API counts it (Unicode code points).
int reviewLength(String text) => text.runes.length;

/// 0.5 to 5 in half-star steps (FR-08.2).
const ratingSteps = [0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 4.5, 5.0];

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

String _two(int value) => value.toString().padLeft(2, '0');

/// [day] as the API writes days (`YYYY-MM-DD`), from its local date.
String isoDay(DateTime day) =>
    '${day.year.toString().padLeft(4, '0')}-${_two(day.month)}-${_two(day.day)}';

/// The date of [day] only, at local midnight.
DateTime dateOnly(DateTime day) => DateTime(day.year, day.month, day.day);

/// An API day (`YYYY-MM-DD`) as the web shows it: `5 Nov 2026`.
String watchDate(String day) {
  final parsed = DateTime.parse(day);
  return '${parsed.day} ${_months[parsed.month - 1]} ${parsed.year}';
}

const _monthNames = [
  'January',
  'February',
  'March',
  'April',
  'May',
  'June',
  'July',
  'August',
  'September',
  'October',
  'November',
  'December',
];

/// A month as a heading: `November 2026`.
String monthTitle(int year, int month) => '${_monthNames[month - 1]} $year';

/// The name of a month (1–12), short: `Nov`.
String monthShort(int month) => _months[month - 1];

/// Stars as text: `★★★½`.
String starsText(num stars) =>
    '${'★' * stars.floor()}${stars % 1 == 0 ? '' : '½'}';

/// A star count without a needless `.0`: `4`, `4.5`.
String starsNumber(num stars) =>
    stars % 1 == 0 ? stars.toInt().toString() : stars.toString();

/// The element name of a rating in test ids: `stars-3-5` for 3.5.
String starsElement(num stars) =>
    'stars-${starsNumber(stars).replaceAll('.', '-')}';

/// What to tell the user when a change fails: the API's own reason when it refused the request
/// (`validation`, `conflict`), a rate-limit note, else [generic]. Same rule as the web
/// (`failureText` in `apps/web/src/features/profile/data.ts`).
String failureText(Object error, String generic) {
  final failure = switch (error) {
    final ApiError known => known,
    final DioException dio => ApiError.from(dio),
    _ => null,
  };
  if (failure == null) return generic;
  if (failure.code == 'validation' || failure.code == 'conflict') {
    return failure.message;
  }
  if (failure.code == 'rate_limited') {
    return 'Too many changes at once. Wait a moment and try again.';
  }
  return generic;
}

/// The review refusal of the design (M-DIARY-02, copy.md), or the generic one.
String reviewFailureText(Object error) {
  final reason = failureText(error, '');
  if (reason.isEmpty) {
    return "Couldn't save. Your text is still here. Try again.";
  }
  final sentence = reason.endsWith('.') ? reason : '$reason.';
  return "This review can't be saved yet: $sentence Your text is still here.";
}

/// A whole number with thousands separators, like the web's `toLocaleString('en-GB')`.
String grouped(int value) {
  final digits = value.abs().toString();
  final out = StringBuffer(value < 0 ? '-' : '');
  for (var i = 0; i < digits.length; i++) {
    if (i > 0 && (digits.length - i) % 3 == 0) out.write(',');
    out.write(digits[i]);
  }
  return out.toString();
}

/// `2 films`, `1 film`.
String counted(int value, String one, String many) =>
    '${grouped(value)} ${value == 1 ? one : many}';

/// 495 minutes as `8 h 15 min`.
String duration(int minutes) {
  final hours = minutes ~/ 60;
  final rest = minutes % 60;
  if (hours == 0) return '$rest min';
  return rest == 0 ? '${grouped(hours)} h' : '${grouped(hours)} h $rest min';
}

/// 4.5 as `4½`, 0.5 as `½`, for the narrow labels under rating columns.
String starLabel(num stars) {
  final whole = stars.floor();
  if (stars % 1 == 0) return '$whole';
  return '${whole == 0 ? '' : whole}½';
}

/// The full name of a month (1–12).
String monthName(int month) => _monthNames[month - 1];
