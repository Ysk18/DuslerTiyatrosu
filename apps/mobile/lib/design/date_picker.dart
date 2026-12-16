import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';

/// British English for the Material pickers (UI-190): the calendar starts on Monday, dates read
/// "Fri 20 Nov 2026" and typed dates are dd/mm/yyyy, as everywhere else in the app.
class SolarisMaterialLocalizations extends DefaultMaterialLocalizations {
  const SolarisMaterialLocalizations();

  static const LocalizationsDelegate<MaterialLocalizations> delegate =
      _Delegate();

  static const _weekdays = [
    'Monday',
    'Tuesday',
    'Wednesday',
    'Thursday',
    'Friday',
    'Saturday',
    'Sunday',
  ];
  static const _months = [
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

  String _shortDay(DateTime date) =>
      _weekdays[date.weekday - 1].substring(0, 3);
  String _shortMonth(DateTime date) => _months[date.month - 1].substring(0, 3);
  String _two(int n) => n.toString().padLeft(2, '0');

  @override
  int get firstDayOfWeekIndex => 1;

  @override
  String get dateHelpText => 'dd/mm/yyyy';

  @override
  String formatCompactDate(DateTime date) =>
      '${_two(date.day)}/${_two(date.month)}/${date.year.toString().padLeft(4, '0')}';

  @override
  String formatShortDate(DateTime date) =>
      '${date.day} ${_shortMonth(date)} ${date.year}';

  @override
  String formatMediumDate(DateTime date) =>
      '${_shortDay(date)} ${date.day} ${_shortMonth(date)}';

  @override
  String formatFullDate(DateTime date) =>
      '${_weekdays[date.weekday - 1]} ${date.day} ${_months[date.month - 1]} ${date.year}';

  @override
  String formatShortMonthDay(DateTime date) =>
      '${date.day} ${_shortMonth(date)}';

  @override
  DateTime? parseCompactDate(String? inputString) {
    final parts = inputString?.split('/');
    if (parts == null || parts.length != 3) return null;
    final day = int.tryParse(parts[0]);
    final month = int.tryParse(parts[1]);
    final year = int.tryParse(parts[2]);
    if (day == null || month == null || year == null || year < 1) return null;
    if (month < 1 || month > 12 || day < 1) return null;
    final date = DateTime(year, month, day);
    // 31/02 rolls over into March: not a date.
    return date.month == month ? date : null;
  }
}

class _Delegate extends LocalizationsDelegate<MaterialLocalizations> {
  const _Delegate();

  @override
  bool isSupported(Locale locale) => locale.languageCode == 'en';

  @override
  Future<MaterialLocalizations> load(Locale locale) =>
      SynchronousFuture(const SolarisMaterialLocalizations());

  @override
  bool shouldReload(_Delegate old) => false;
}

/// `showDatePicker` in British English (UI-190): Monday first, dd/mm/yyyy when typed. Every
/// date picker in the app goes through it.
Future<DateTime?> showSolarisDatePicker({
  required BuildContext context,
  required DateTime initialDate,
  required DateTime firstDate,
  required DateTime lastDate,
  String? helpText,
}) => showDatePicker(
  context: context,
  initialDate: initialDate,
  firstDate: firstDate,
  lastDate: lastDate,
  helpText: helpText,
  builder: (context, child) => Localizations.override(
    context: context,
    locale: const Locale('en', 'GB'),
    delegates: const [SolarisMaterialLocalizations.delegate],
    child: child,
  ),
);
