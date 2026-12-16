import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../theme/tokens.g.dart';
import 'diary_format.dart';
import 'discard_guard.dart';
import 'form_parts.dart';

const _id = ScreenIds.diaryEntry;

/// M-DIARY-03 Diary entry, `.edit-entry`: change the date, rating and rewatch mark of one of the
/// caller's entries (FR-08.4), like the web's `EntryDialog`. The film does not change. Answers
/// `true` through the navigator once saved. Leaving with changes, also by system Back, asks first
/// ("Leave without saving?", copy.md).
class EntryEditScreen extends StatefulWidget {
  const EntryEditScreen({
    super.key,
    required this.entry,
    this.today = DateTime.now,
  });

  final DiaryEntryDto entry;

  /// The clock, for tests.
  final DateTime Function() today;

  @override
  State<EntryEditScreen> createState() => _EntryEditScreenState();
}

class _EntryEditScreenState extends State<EntryEditScreen> {
  late DateTime _date = dateOnly(DateTime.parse(widget.entry.watchedOn));
  late double? _rating = widget.entry.rating?.toDouble();
  late bool _rewatch = widget.entry.rewatch;
  bool _busy = false;
  String? _error;

  bool get _changed =>
      _date != dateOnly(DateTime.parse(widget.entry.watchedOn)) ||
      _rating != widget.entry.rating?.toDouble() ||
      _rewatch != widget.entry.rewatch;

  Future<void> _close() async {
    if (_changed &&
        !_busy &&
        !await confirmDiscard(context, id: _id, words: discardChanges)) {
      return;
    }
    if (mounted) Navigator.of(context).pop();
  }

  Future<void> _save() async {
    final profile = AppScope.of(context).api.profile;
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await profile.editEntry(
        entryId: widget.entry.id,
        body: EditEntryRequest(
          watchedOn: isoDay(_date),
          rating: _rating,
          rewatch: _rewatch,
        ),
      );
      if (mounted) Navigator.of(context).pop(true);
    } on Exception catch (error) {
      if (!mounted) return;
      setState(() {
        _busy = false;
        _error = failureText(
          error,
          "Couldn't save. Your changes are still here. Try again.",
        );
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final film = widget.entry.film;
    return DiscardGuard(
      dirty: _changed && !_busy,
      onBack: _close,
      child: FormScreen(
        id: _id,
        title: 'Edit entry',
        busy: _busy,
        error: _error,
        onSave: _save,
        onClose: _close,
        children: [
          Text(
            film.releaseYear == null
                ? film.title
                : '${film.title} · ${film.releaseYear}',
            style: Theme.of(context).textTheme.titleMedium,
          ),
          const SizedBox(height: SolarisSpacing.s4),
          ViewingFields(
            idPrefix: _id,
            today: widget.today,
            enabled: !_busy,
            date: _date,
            onDate: (date) => setState(() => _date = date),
            rating: _rating,
            onRating: (stars) => setState(() => _rating = stars),
            rewatch: _rewatch,
            onRewatch: (value) => setState(() => _rewatch = value),
          ),
        ],
      ),
    );
  }
}
