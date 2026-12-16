import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/tokens.g.dart';
import 'diary_format.dart';
import 'discard_guard.dart';
import 'film_picker.dart';
import 'form_parts.dart';

const _id = ScreenIds.logFilm;

/// M-DIARY-01 Log sheet: find a film and log a viewing with its date, an optional half-star
/// rating, the rewatch mark and an optional review with its spoiler mark (FR-08.1, FR-08.2,
/// FR-08.3, FR-08.6). Same texts and rules as the web's `LogDialog`. A film the user logged
/// before starts with the rewatch mark on (UC-08.1 A2), unless the user already set it. Leaving
/// with unsaved input, also by system Back, asks first (UI-184): "Leave without saving?", or
/// "Discard this review?" once only the review is left to save (copy.md).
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

  /// The logged entry, once the log is saved: the fields above the review are then fixed.
  String? _entryId;

  bool get _logged => _entryId != null;

  /// The user changed the rewatch mark, so the film's history no longer sets it.
  bool _rewatchSet = false;

  /// The film given by the caller was looked up in the user's diary.
  bool _asked = false;

  @override
  void initState() {
    super.initState();
    // Typing a review changes whether leaving asks first.
    _review.addListener(_typed);
  }

  void _typed() => setState(() {});

  /// Input that leaving would lose. Once the viewing is logged, only the review is left.
  bool get _changed {
    final review = _review.text.trim().isNotEmpty || _spoiler;
    if (_logged) return review;
    return review ||
        _film?.id != widget.film?.id ||
        _date != dateOnly(widget.today()) ||
        _rating != null ||
        _rewatchSet;
  }

  Future<void> _close() async {
    if (_changed &&
        !_busy &&
        !await confirmDiscard(
          context,
          id: _id,
          words: _logged ? discardReview : discardChanges,
        )) {
      return;
    }
    if (mounted) Navigator.of(context).pop(_logged ? true : null);
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final film = _film;
    if (film != null && !_asked) {
      _asked = true;
      _markRewatch(film);
    }
  }

  /// Turns the rewatch mark on when the user's diary already has [film] (UC-08.1 A2). Without
  /// an answer the mark stays as it is: logging still works.
  Future<void> _markRewatch(FilmCardDto film) async {
    try {
      final state = await AppScope.of(context).api.profile
          .filmState(filmId: film.id);
      if (!mounted || !state.logged || _rewatchSet || _logged) return;
      if (_film?.id != film.id) return;
      setState(() => _rewatch = true);
    } catch (_) {
      // The mark is a convenience; the log does not depend on it.
    }
  }

  @override
  void dispose() {
    _review.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    final film = _film;
    if (film == null) {
      setState(() => _error = 'Choose the film you watched.');
      return;
    }
    if (reviewLength(_review.text) > maxReviewLength) {
      setState(() => _error = reviewTooLong);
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
      } catch (error) {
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
      } catch (error) {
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
    final film = _film;
    final open = !_busy && !_logged;

    return DiscardGuard(
      dirty: _changed && !_busy,
      onBack: _close,
      child: FormScreen(
        id: _id,
        title: 'Log a film',
        busy: _busy,
        error: _error,
        onSave: _save,
        onClose: _close,
        children: [
          if (film == null)
            FilmPicker(
              idPrefix: _id,
              onPick: (picked) {
                setState(() {
                  _film = picked;
                  _error = null;
                });
                _markRewatch(picked);
              },
            )
          else
            ListTile(
              contentPadding: EdgeInsets.zero,
              leading: const Icon(Icons.movie_outlined),
              title: Text(
                filmLabel(film),
                style: Theme.of(context).textTheme.titleMedium,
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
          ViewingFields(
            idPrefix: _id,
            today: widget.today,
            enabled: open,
            date: _date,
            onDate: (date) => setState(() => _date = date),
            rating: _rating,
            onRating: (stars) => setState(() => _rating = stars),
            rewatch: _rewatch,
            onRewatch: (value) => setState(() {
              _rewatch = value;
              _rewatchSet = true;
            }),
          ),
          const SizedBox(height: SolarisSpacing.s4),
          ReviewFields(
            idPrefix: _id,
            textElement: 'review',
            label: 'Review (optional)',
            controller: _review,
            enabled: !_busy,
            spoiler: _spoiler,
            onSpoiler: (value) => setState(() => _spoiler = value),
          ),
        ],
      ),
    );
  }
}
