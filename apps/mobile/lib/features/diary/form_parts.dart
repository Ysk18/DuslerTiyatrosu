import 'package:flutter/material.dart';

import '../../core/test_id.dart';
import '../../theme/tokens.g.dart';
import 'diary_format.dart';
import 'diary_widgets.dart';
import 'star_rating.dart';

/// A full-screen form of the diary (log, entry, review): Close on the left, the save button in
/// the app bar, a failure above the scrolling fields. Ids: `<id>.close`, `<id>.save`.
class FormScreen extends StatelessWidget {
  const FormScreen({
    super.key,
    required this.id,
    required this.title,
    required this.busy,
    required this.onSave,
    required this.onClose,
    required this.children,
    this.saveLabel = 'Save',
    this.error,
  });

  final String id;
  final String title;
  final String saveLabel;
  final bool busy;
  final VoidCallback onSave;
  final VoidCallback onClose;
  final String? error;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) => TestId(
    id,
    child: Scaffold(
      appBar: AppBar(
        leading: TestId(
          '$id.close',
          child: IconButton(
            icon: const Icon(Icons.close),
            tooltip: 'Close',
            onPressed: onClose,
          ),
        ),
        title: Text(title),
        actions: [
          TestId(
            '$id.save',
            child: TextButton(
              onPressed: busy ? null : onSave,
              child: Text(busy ? 'Saving…' : saveLabel),
            ),
          ),
        ],
      ),
      body: SafeArea(
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            // Above the scrolling form, so a failure is seen wherever the user scrolled to.
            if (error != null)
              Padding(
                padding: const EdgeInsets.symmetric(
                  horizontal: SolarisSpacing.s4,
                ),
                child: TestId('$id.error', child: ErrorLine(text: error!)),
              ),
            Expanded(
              child: ListView(
                padding: const EdgeInsets.all(SolarisSpacing.s4),
                children: children,
              ),
            ),
          ],
        ),
      ),
    ),
  );
}

/// The date, rating and rewatch mark of a viewing (FR-08.1, FR-08.2), for logging and editing.
/// The date picker offers no day after [today], like the web (`max` = today). Ids:
/// `<idPrefix>.date`, `<idPrefix>.rating.stars-3-5`, `<idPrefix>.rating.clear`,
/// `<idPrefix>.rewatch`.
class ViewingFields extends StatelessWidget {
  const ViewingFields({
    super.key,
    required this.idPrefix,
    required this.date,
    required this.onDate,
    required this.rating,
    required this.onRating,
    required this.rewatch,
    required this.onRewatch,
    required this.today,
    this.enabled = true,
  });

  final String idPrefix;
  final DateTime date;
  final ValueChanged<DateTime> onDate;
  final double? rating;
  final ValueChanged<double?> onRating;
  final bool rewatch;
  final ValueChanged<bool> onRewatch;
  final DateTime Function() today;
  final bool enabled;

  Future<void> _pickDate(BuildContext context) async {
    final last = dateOnly(today());
    final picked = await showDatePicker(
      context: context,
      initialDate: date.isAfter(last) ? last : date,
      firstDate: DateTime(1888),
      lastDate: last,
      helpText: 'Date watched',
    );
    if (picked != null) onDate(picked);
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final stars = rating;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        TestId(
          '$idPrefix.date',
          child: ListTile(
            contentPadding: EdgeInsets.zero,
            leading: const Icon(Icons.event_outlined),
            title: const Text('Date watched'),
            subtitle: Text(watchDate(isoDay(date))),
            enabled: enabled,
            onTap: () => _pickDate(context),
          ),
        ),
        const SizedBox(height: SolarisSpacing.s2),
        Text('Rating', style: theme.textTheme.titleSmall),
        Align(
          alignment: Alignment.centerLeft,
          child: StarRating(
            idPrefix: '$idPrefix.rating',
            value: stars,
            enabled: enabled,
            onChanged: onRating,
            onClear: () => onRating(null),
          ),
        ),
        Text(
          stars == null ? 'Not rated' : '${starsNumber(stars)} stars',
          style: theme.textTheme.bodyMedium,
        ),
        TestId(
          '$idPrefix.rewatch',
          child: SwitchListTile(
            contentPadding: EdgeInsets.zero,
            title: const Text('Rewatch'),
            value: rewatch,
            onChanged: enabled ? onRewatch : null,
          ),
        ),
      ],
    );
  }
}

/// A review's text with its character count and spoiler mark (FR-08.3). Ids:
/// `<idPrefix>.<textElement>`, `<idPrefix>.spoiler`.
class ReviewFields extends StatelessWidget {
  const ReviewFields({
    super.key,
    required this.idPrefix,
    required this.controller,
    required this.spoiler,
    required this.onSpoiler,
    this.textElement = 'text',
    this.label = 'Review',
    this.enabled = true,
  });

  final String idPrefix;
  final TextEditingController controller;
  final bool spoiler;
  final ValueChanged<bool> onSpoiler;
  final String textElement;
  final String label;
  final bool enabled;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return ListenableBuilder(
      listenable: controller,
      builder: (context, _) {
        final length = reviewLength(controller.text);
        final over = length > maxReviewLength;
        return Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            TestId(
              '$idPrefix.$textElement',
              child: TextField(
                controller: controller,
                enabled: enabled,
                minLines: 4,
                maxLines: 12,
                keyboardType: TextInputType.multiline,
                decoration: InputDecoration(
                  labelText: label,
                  alignLabelWithHint: true,
                ),
              ),
            ),
            Align(
              alignment: Alignment.centerRight,
              child: Text(
                '$length / $maxReviewLength',
                style: theme.textTheme.labelSmall?.copyWith(
                  color: over ? theme.colorScheme.error : null,
                ),
              ),
            ),
            TestId(
              '$idPrefix.spoiler',
              child: CheckboxListTile(
                contentPadding: EdgeInsets.zero,
                controlAffinity: ListTileControlAffinity.leading,
                title: const Text('Contains spoilers'),
                value: spoiler,
                onChanged: enabled
                    ? (value) => onSpoiler(value ?? false)
                    : null,
              ),
            ),
          ],
        );
      },
    );
  }
}
