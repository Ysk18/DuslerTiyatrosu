import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/tokens.g.dart';
import 'diary_format.dart';
import 'diary_widgets.dart';
import 'film_picker.dart';
import 'star_rating.dart';

const _id = ScreenIds.logFilm;

/// M-DIARY-01 Log sheet: find a film and log a viewing with its date, an optional half-star
/// rating, the rewatch mark and an optional review with its spoiler mark (FR-08.1, FR-08.2,
/// FR-08.3, FR-08.6). Same texts and rules as the web's `LogDialog`.
///
/// Answers `true` through the navigator once the viewing is logged. The review is a second call
/// after the log: when only the review is refused, the viewing stays logged and Save sends just
/// the review again.
class LogFilmScreen extends StatefulWidget {
  const LogFilmScreen({super.key, this.film, this.today = DateTime.now});

  /// The film to log; without it the screen starts with a film search.
  final FilmCardDto? film;

  /// The clock, for tests.
  final DateTime Function() today;

  @override
  State<LogFilmScreen> createState() => _LogFilmScreenState();
}

class _LogFilmScreenState extends State<LogFilmScreen> {
  late FilmCardDto? _film = widget.film;
  late DateTime _date = dateOnly(widget.today());
  double? _rating;
  bool _rewatch = false;
  bool _spoiler = false;
  final _review = TextEditingController();
  bool _busy = false;
  String? _error;

  /// The logged entry, once the log is saved: the fields above it are then fixed.
  String? _entryId;

  bool get _logged => _entryId != null;

  @override
  void initState() {
    super.initState();
    _review.addListener(() => setState(() {}));
  }

  @override
  void dispose() {
    _review.dispose();
    super.dispose();
  }

  int get _reviewLength => _review.text.runes.length;

  Future<void> _pickDate() async {
    final last = dateOnly(widget.today());
    final picked = await showDatePicker(
      context: context,
      initialDate: _date.isAfter(last) ? last : _date,
      firstDate: DateTime(1888),
      lastDate: last,
      helpText: 'Date watched',
    );
    if (picked != null && mounted) setState(() => _date = picked);
  }

  Future<void> _save() async {
    final film = _film;
    if (film == null) {
      setState(() => _error = 'Choose the film you watched.');
      return;
    }
    if (_reviewLength > maxReviewLength) {
      setState(() => _error = 'Reviews can be up to 5,000 characters.');
      return;
    }
    final profile = AppScope.of(context).api.profile;
    setState(() {
      _busy = true;
      _error = null;
    });

    var entryId = _entryId;
    if (entryId == null) {
      try {
        final logged = await profile.logFilm(
          body: LogFilmRequest(
            filmId: film.id,
            watchedOn: isoDay(_date),
            rating: _rating,
            rewatch: _rewatch,
          ),
        );
        entryId = logged.id;
      } on Exception catch (error) {
        if (!mounted) return;
        setState(() {
          _busy = false;
          _error = failureText(
            error,
            "Couldn't save. Your log is still here. Try again.",
          );
        });
        return;
      }
      if (!mounted) return;
      setState(() => _entryId = entryId);
    }

    if (_review.text.trim().isNotEmpty) {
      try {
        await profile.writeReview(
          entryId: entryId,
          body: ReviewRequest(text: _review.text, spoiler: _spoiler),
        );
      } on Exception catch (error) {
        if (!mounted) return;
        setState(() {
          _busy = false;
          _error = reviewFailureText(error);
        });
        return;
      }
    }
    if (mounted) Navigator.of(context).pop(true);
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final film = _film;
    final open = !_busy && !_logged;
    final over = _reviewLength > maxReviewLength;

    return TestId(
      _id,
      child: Scaffold(
        appBar: AppBar(
          leading: TestId(
            '$_id.close',
            child: IconButton(
              icon: const Icon(Icons.close),
              tooltip: 'Close',
              onPressed: () => Navigator.of(context).pop(_logged ? true : null),
            ),
          ),
          title: const Text('Log a film'),
          actions: [
            TestId(
              '$_id.save',
              child: TextButton(
                onPressed: _busy ? null : _save,
                child: Text(_busy ? 'Saving…' : 'Save'),
              ),
            ),
          ],
        ),
        body: SafeArea(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              // Above the scrolling form, so a failure is seen wherever the user scrolled to.
              if (_error != null)
                Padding(
                  padding: const EdgeInsets.symmetric(
                    horizontal: SolarisSpacing.s4,
                  ),
                  child: ErrorLine(text: _error!),
                ),
              Expanded(
                child: ListView(
                  padding: const EdgeInsets.all(SolarisSpacing.s4),
                  children: [
                    if (film == null)
                      FilmPicker(
                        idPrefix: _id,
                        onPick: (picked) => setState(() {
                          _film = picked;
                          _error = null;
                        }),
                      )
                    else
                      ListTile(
                        contentPadding: EdgeInsets.zero,
                        leading: const Icon(Icons.movie_outlined),
                        title: Text(
                          filmLabel(film),
                          style: theme.textTheme.titleMedium,
                        ),
                        trailing: widget.film == null && open
                            ? TestId(
                                '$_id.change-film',
                                child: TextButton(
                                  onPressed: () => setState(() => _film = null),
                                  child: const Text('Change'),
                                ),
                              )
                            : null,
                      ),
                    const SizedBox(height: SolarisSpacing.s4),
                    TestId(
                      '$_id.date',
                      child: ListTile(
                        contentPadding: EdgeInsets.zero,
                        leading: const Icon(Icons.event_outlined),
                        title: const Text('Date watched'),
                        subtitle: Text(watchDate(isoDay(_date))),
                        enabled: open,
                        onTap: _pickDate,
                      ),
                    ),
                    const SizedBox(height: SolarisSpacing.s2),
                    Text('Rating', style: theme.textTheme.titleSmall),
                    StarRating(
                      idPrefix: '$_id.rating',
                      value: _rating,
                      enabled: open,
                      onChanged: (stars) => setState(() => _rating = stars),
                      onClear: () => setState(() => _rating = null),
                    ),
                    Text(
                      _rating == null
                          ? 'Not rated'
                          : '${starsNumber(_rating!)} stars',
                      style: theme.textTheme.bodyMedium,
                    ),
                    TestId(
                      '$_id.rewatch',
                      child: SwitchListTile(
                        contentPadding: EdgeInsets.zero,
                        title: const Text('Rewatch'),
                        value: _rewatch,
                        onChanged: open
                            ? (value) => setState(() => _rewatch = value)
                            : null,
                      ),
                    ),
                    const SizedBox(height: SolarisSpacing.s4),
                    TestId(
                      '$_id.review',
                      child: TextField(
                        controller: _review,
                        enabled: !_busy,
                        minLines: 4,
                        maxLines: 12,
                        keyboardType: TextInputType.multiline,
                        decoration: const InputDecoration(
                          labelText: 'Review (optional)',
                          alignLabelWithHint: true,
                        ),
                      ),
                    ),
                    Align(
                      alignment: Alignment.centerRight,
                      child: Text(
                        '$_reviewLength / $maxReviewLength',
                        style: theme.textTheme.labelSmall?.copyWith(
                          color: over ? theme.colorScheme.error : null,
                        ),
                      ),
                    ),
                    TestId(
                      '$_id.spoiler',
                      child: CheckboxListTile(
                        contentPadding: EdgeInsets.zero,
                        controlAffinity: ListTileControlAffinity.leading,
                        title: const Text('Contains spoilers'),
                        value: _spoiler,
                        onChanged: _busy
                            ? null
                            : (value) =>
                                  setState(() => _spoiler = value ?? false),
                      ),
                    ),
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
