import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';

import '../theme/solaris_theme.dart';
import 'bottom_sheet.dart';
import 'chip.dart';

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

/// The app's date picker in British English (UI-190): Monday first, dd/mm/yyyy when typed. Every
/// date picker goes through it. For a past day ([lastDate] is today) it is the drawn sheet with
/// Today and Yesterday (M-DIARY-01.date-picker-no-future), else the Material dialog. The keyboard
/// closes first, so that it does not open again over the page afterwards.
Future<DateTime?> showSolarisDatePicker({
  required BuildContext context,
  required DateTime initialDate,
  required DateTime firstDate,
  required DateTime lastDate,
  String? helpText,
}) {
  FocusManager.instance.primaryFocus?.unfocus();
  Widget british(BuildContext context, Widget? child) => Localizations.override(
    context: context,
    locale: const Locale('en', 'GB'),
    delegates: const [SolarisMaterialLocalizations.delegate],
    child: child,
  );
  if (!lastDate.isAfter(DateTime.now())) {
    return showSolarisSheet<DateTime>(
      context: context,
      builder: (context) => british(
        context,
        _PastDaySheet(
          title: helpText,
          initial: initialDate,
          first: firstDate,
          today: DateUtils.dateOnly(lastDate),
        ),
      ),
    );
  }
  return showDatePicker(
    context: context,
    initialDate: initialDate,
    firstDate: firstDate,
    lastDate: lastDate,
    helpText: helpText,
    builder: british,
  );
}

/// The calendar of past days: a tap on a day, Today or Yesterday chooses it and closes the sheet.
class _PastDaySheet extends StatefulWidget {
  const _PastDaySheet({
    required this.title,
    required this.initial,
    required this.first,
    required this.today,
  });

  final String? title;
  final DateTime initial;
  final DateTime first;
  final DateTime today;

  @override
  State<_PastDaySheet> createState() => _PastDaySheetState();
}

class _PastDaySheetState extends State<_PastDaySheet> {
  static const _id = 'C-DATE-SHEET';

  /// The calendar also reports a day when only another year was chosen, right after it turned to
  /// that month: that is no choice of a day yet.
  bool _turned = false;

  void _choose(DateTime day) => Navigator.of(context).pop(day);

  @override
  Widget build(BuildContext context) {
    final today = widget.today;
    final yesterday = DateTime(today.year, today.month, today.day - 1);
    return SolarisBottomSheet(
      id: _id,
      title: widget.title,
      content: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Wrap(
            spacing: SolarisSpacing.s2,
            children: [
              SolarisChip(
                id: '$_id.today',
                label: 'Today',
                onTap: () => _choose(today),
              ),
              if (!yesterday.isBefore(widget.first))
                SolarisChip(
                  id: '$_id.yesterday',
                  label: 'Yesterday',
                  onTap: () => _choose(yesterday),
                ),
            ],
          ),
          CalendarDatePicker(
            initialDate: widget.initial,
            firstDate: widget.first,
            lastDate: today,
            currentDate: today,
            onDisplayedMonthChanged: (_) {
              _turned = true;
              scheduleMicrotask(() => _turned = false);
            },
            onDateChanged: (day) {
              if (!_turned) _choose(day);
            },
          ),
          Text(
            "Future dates aren't available.",
            style: context.type.labelM.copyWith(
              color: context.colors.textTertiary,
            ),
          ),
        ],
      ),
    );
  }
}
