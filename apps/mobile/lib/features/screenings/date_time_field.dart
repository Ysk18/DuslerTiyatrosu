import 'package:flutter/material.dart';

import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'screenings_parts.dart';

/// A date and a time in the device's time zone (NFR-34), each with its own picker.
/// [id] is the field's test id; the buttons are `<id>-date` and `<id>-time`.
class DateTimeField extends StatelessWidget {
  const DateTimeField({
    super.key,
    required this.id,
    required this.label,
    required this.value,
    required this.onChanged,
    this.help,
  });

  final String id;
  final String label;
  final DateTime value;
  final ValueChanged<DateTime> onChanged;
  final String? help;

  Future<void> _pickDate(BuildContext context) async {
    final local = value.toLocal();
    final now = screeningsClock();
    final day = await showDatePicker(
      context: context,
      initialDate: local,
      firstDate: DateTime(now.year, now.month, now.day),
      lastDate: now.add(const Duration(days: 366)),
    );
    if (day == null) return;
    onChanged(DateTime(day.year, day.month, day.day, local.hour, local.minute));
  }

  Future<void> _pickTime(BuildContext context) async {
    final local = value.toLocal();
    final time = await showTimePicker(
      context: context,
      initialTime: TimeOfDay.fromDateTime(local),
      builder: (context, child) => MediaQuery(
        data: MediaQuery.of(context).copyWith(alwaysUse24HourFormat: true),
        child: child!,
      ),
    );
    if (time == null) return;
    onChanged(
      DateTime(local.year, local.month, local.day, time.hour, time.minute),
    );
  }

  @override
  Widget build(BuildContext context) {
    final local = value.toLocal();
    final text = when(local);
    final comma = text.indexOf(', ');
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(label, style: Theme.of(context).textTheme.labelLarge),
        const SizedBox(height: SolarisSpacing.s1),
        Row(
          children: [
            Expanded(
              child: TestId(
                '$id-date',
                child: OutlinedButton.icon(
                  onPressed: () => _pickDate(context),
                  icon: const Icon(Icons.calendar_today, size: 18),
                  label: Text(text.substring(0, comma)),
                ),
              ),
            ),
            const SizedBox(width: SolarisSpacing.s2),
            TestId(
              '$id-time',
              child: OutlinedButton.icon(
                onPressed: () => _pickTime(context),
                icon: const Icon(Icons.schedule, size: 18),
                label: Text(text.substring(comma + 2)),
              ),
            ),
          ],
        ),
        if (help != null)
          Padding(
            padding: const EdgeInsets.only(top: SolarisSpacing.s1),
            child: Text(
              help!,
              style: Theme.of(context).textTheme.bodySmall
                  ?.copyWith(color: context.palette.textSecondary),
            ),
          ),
      ],
    );
  }
}
