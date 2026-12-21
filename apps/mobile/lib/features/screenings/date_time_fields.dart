import 'dart:async';

import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../core/test_id.dart';
import '../../design/date_picker.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';

/// A date and a time side by side (M-NIGHT-02, M-EVENT-01): "Fri 20 Nov" opens the date picker
/// (today to [days] ahead, decision 37), "21:00" the 24-hour time picker. Under them the
/// error, or [help] with the time zone ("Your time zone: Europe/Istanbul").
///
/// Test ids: the date [id] (`M-NIGHT-02.starts`), the time `<id>-time`, the error
/// `<id>-error`.
class DateTimeFields extends StatelessWidget {
  const DateTimeFields({
    super.key,
    required this.id,
    required this.label,
    required this.value,
    required this.onChanged,
    required this.days,
    this.error,
    this.help,
  });

  final String id;
  final String label;
  final DateTime value;
  final ValueChanged<DateTime> onChanged;
  final int days;
  final String? error;

  /// A line before the time zone ("Set to 22 hours before the start.").
  final String? help;

  Future<void> _pickDate(BuildContext context) async {
    final now = DateTime.now();
    final first = DateTime(now.year, now.month, now.day);
    final last = horizon(now, days);
    final local = value.toLocal();
    final picked = await showSolarisDatePicker(
      context: context,
      initialDate: local.isBefore(first)
          ? first
          : (local.isAfter(last) ? last : local),
      firstDate: first,
      lastDate: last,
    );
    if (picked == null) return;
    onChanged(
      DateTime(picked.year, picked.month, picked.day, local.hour, local.minute),
    );
  }

  Future<void> _pickTime(BuildContext context) async {
    final local = value.toLocal();
    final picked = await showTimePicker(
      context: context,
      initialTime: TimeOfDay(hour: local.hour, minute: local.minute),
      builder: (context, child) => MediaQuery(
        data: MediaQuery.of(context).copyWith(alwaysUse24HourFormat: true),
        child: child!,
      ),
    );
    if (picked == null) return;
    onChanged(
      DateTime(local.year, local.month, local.day, picked.hour, picked.minute),
    );
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final problem = error != null;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          label,
          style: type.labelL.copyWith(
            color: problem ? colors.dangerText : colors.textSecondary,
          ),
        ),
        const SizedBox(height: SolarisSpacing.s2),
        Row(
          children: [
            Expanded(
              flex: 3,
              child: _PickerBox(
                id: id,
                icon: Symbols.calendar_today_rounded,
                text: dayLabel(value),
                semantics: '$label date, ${dayLabel(value)}',
                problem: problem,
                onTap: () => unawaited(_pickDate(context)),
              ),
            ),
            const SizedBox(width: SolarisSpacing.s2),
            Expanded(
              flex: 2,
              child: _PickerBox(
                id: '$id-time',
                icon: Symbols.schedule_rounded,
                text: clock(value),
                semantics: '$label time, ${clock(value)}',
                problem: problem,
                onTap: () => unawaited(_pickTime(context)),
              ),
            ),
          ],
        ),
        const SizedBox(height: SolarisSpacing.s2),
        if (problem)
          TestId(
            '$id-error',
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Icon(Symbols.error_rounded, size: 16, color: colors.dangerText),
                const SizedBox(width: SolarisSpacing.s1),
                Expanded(
                  child: Text(
                    error!,
                    style: type.bodyM.copyWith(color: colors.dangerText),
                  ),
                ),
              ],
            ),
          )
        else
          Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Icon(
                help == null ? Symbols.schedule_rounded : Symbols.info_rounded,
                size: 16,
                color: colors.textTertiary,
              ),
              const SizedBox(width: SolarisSpacing.s1),
              Expanded(
                child: Text(
                  help == null
                      ? 'Your time zone: ${timeZoneName()}'
                      : 'Your time zone: ${timeZoneName()}. $help',
                  style: type.bodyM.copyWith(color: colors.textTertiary),
                ),
              ),
            ],
          ),
      ],
    );
  }
}

class _PickerBox extends StatelessWidget {
  const _PickerBox({
    required this.id,
    required this.icon,
    required this.text,
    required this.semantics,
    required this.problem,
    required this.onTap,
  });

  final String id;
  final IconData icon;
  final String text;
  final String semantics;
  final bool problem;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return TestId(
      id,
      child: Semantics(
        button: true,
        label: semantics,
        excludeSemantics: true,
        child: Material(
          color: colors.surface1,
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(SolarisRadius.m),
            side: BorderSide(
              color: problem ? colors.dangerText : colors.outlineSubtle,
            ),
          ),
          child: InkWell(
            borderRadius: BorderRadius.circular(SolarisRadius.m),
            onTap: onTap,
            child: SizedBox(
              height: 52,
              child: Padding(
                padding: const EdgeInsets.symmetric(
                  horizontal: SolarisSpacing.s3,
                ),
                child: Row(
                  children: [
                    Icon(icon, size: 18, color: colors.textSecondary),
                    const SizedBox(width: SolarisSpacing.s2),
                    Expanded(
                      child: Text(
                        text,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: context.type.bodyL.copyWith(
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
