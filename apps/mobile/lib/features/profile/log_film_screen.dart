import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'diary_parts.dart';
import 'diary_screen.dart';
import 'film_search.dart';
import 'parts.dart';

const _id = ScreenIds.logFilm;

/// Log a film (M-DIARY-01, FR-08.1), a sheet over the page it was opened from: find the film
/// (unless the film page gave it), the date (no future day), stars, rewatch and an optional review,
/// written in the review editor (M-DIARY-02). A film on the watchlist leaves it ("Logged. Removed
/// from your watchlist."). A failed save keeps everything; when the entry was saved but its review
/// was not, the next Save sends the review and what else was changed meanwhile.
class LogFilmScreen extends StatefulWidget {
  const LogFilmScreen({super.key, this.film});

  final FilmRef? film;

  @override
  State<LogFilmScreen> createState() => _LogFilmScreenState();
}

/// What an entry says besides its review.
typedef _Log = ({DateTime date, double? rating, bool rewatch});

class _LogFilmScreenState extends State<LogFilmScreen> {
  FilmRef? _film;
  FilmStateDto? _state;
  _Log _log = (date: today(), rating: null, rewatch: false);

  /// What the form filled in by itself, or what the entry has once it is saved: only a difference
  /// from this is a change of the user's.
  _Log _base = (date: today(), rating: null, rewatch: false);
  ReviewDto? _review;
  bool _saving = false;
  String? _error;
  DateTime? _retryAt;

  /// The entry saved by an earlier try whose review failed.
  String? _savedEntry;
  bool _started = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_started) return;
    _started = true;
    final film = widget.film;
    if (film != null) unawaited(_choose(film));
  }

  Future<void> _choose(FilmRef film) async {
    setState(() {
      _film = film;
      _state = null;
      _error = null;
      // The rating and the rewatch mark belong to the film chosen before.
      _log = (date: _log.date, rating: null, rewatch: false);
      _base = (date: _base.date, rating: null, rewatch: false);
    });
    try {
      final state = await AppScope.of(context).api.profile
          .filmState(filmId: film.id);
      if (!mounted || _film?.id != film.id || _savedEntry != null) return;
      setState(() {
        _state = state;
        // The film's rating, and logged before: this is most likely a rewatch. What the user set
        // while this was read stays.
        final rating = state.rating?.toDouble();
        _log = (
          date: _log.date,
          rating: _log.rating == _base.rating ? rating : _log.rating,
          rewatch: _log.rewatch == _base.rewatch ? state.logged : _log.rewatch,
        );
        _base = (date: _base.date, rating: rating, rewatch: state.logged);
      });
    } on DioException {
      // Without the state the form still logs.
    }
  }

  void _change({DateTime? date, double? Function()? rating, bool? rewatch}) =>
      setState(
        () => _log = (
          date: date ?? _log.date,
          rating: rating == null ? _log.rating : rating(),
          rewatch: rewatch ?? _log.rewatch,
        ),
      );

  bool get _logChanged =>
      _log != _base ||
      (_savedEntry == null && _film != null && widget.film == null);

  bool get _dirty => _logChanged || _review != null;

  Future<void> _leave() async {
    if (_dirty) {
      final discard = _logChanged
          ? await confirmDiscard(context, id: '$_id.discard', fields: 'log')
          // The entry is in the diary; only its review is not saved.
          : await showConfirmation(
              context,
              id: '$_id.discard',
              title: 'Discard this review?',
              text: "You'll lose what you wrote.",
              confirmLabel: 'Discard',
              cancelLabel: 'Keep writing',
              confirmElement: 'discard',
              cancelElement: 'keep-writing',
            );
      if (!discard) return;
    }
    // The page below shows an entry that was saved.
    if (mounted) {
      leaveScreen<bool>(context, result: _savedEntry == null ? null : true);
    }
  }

  Future<void> _openReview() async {
    final film = _film;
    if (film == null) return;
    final review = await context.push<ReviewDto?>(
      Paths.review(film.id),
      extra: ReviewDraft(
        film: film,
        watchedOn: _log.date,
        rating: _log.rating,
        review: _review,
      ),
    );
    if (review == null || !mounted) return;
    setState(() {
      _review = review.text.isEmpty ? null : review;
      _error = null;
    });
  }

  Future<void> _save() async {
    final film = _film;
    if (film == null) {
      setState(() => _error = 'Choose the film you watched.');
      return;
    }
    setState(() {
      _saving = true;
      _error = null;
    });
    final api = AppScope.of(context).api;
    final review = _review;
    final log = _log;
    try {
      var entry = _savedEntry;
      if (entry == null) {
        final logged = await api.profile.logFilm(
          body: LogFilmRequest(
            filmId: film.id,
            watchedOn: dayText(log.date),
            rating: log.rating,
            rewatch: log.rewatch,
          ),
        );
        entry = _savedEntry = logged.id;
      } else if (log != _base) {
        await api.profile.editEntry(
          entryId: entry,
          body: EditEntryRequest(
            watchedOn: dayText(log.date),
            rating: log.rating,
            rewatch: log.rewatch,
          ),
        );
      }
      _base = log;
      if (review != null) {
        await api.profile.writeReview(
          entryId: entry,
          body: ReviewRequest(text: review.text, spoiler: review.spoiler),
        );
      }
      if (!mounted) return;
      final wasOnWatchlist = _state?.onWatchlist ?? false;
      final router = GoRouter.of(context);
      final year = log.date.year;
      showToast(
        Navigator.of(context).context,
        wasOnWatchlist ? 'Logged. Removed from your watchlist.' : 'Logged.',
        actionLabel: 'View in diary',
        onAction: () => showMyDiary(router, year: year),
      );
      leaveScreen(context, result: true);
    } on DioException catch (error) {
      final apiError = ApiError.from(error);
      if (!mounted) return;
      final saved = _savedEntry != null && log == _base;
      setState(() {
        _retryAt = retryAt(apiError);
        if (saved && isRefusal(apiError)) {
          _error =
              "This review can't be saved yet: ${refusalReason(apiError.message)}. "
              'Your text is still here.';
        } else if (isRefusal(apiError)) {
          _error = apiError.message;
        } else if (apiError.status != 429) {
          _error = saved
              ? "Logged, but the review didn't save. Your text is still here. "
                    'Try again.'
              : "Couldn't save. Your log is still here. Try again.";
        }
      });
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final film = _film;
    return PopScope(
      canPop: !_dirty && _savedEntry == null,
      onPopInvokedWithResult: (didPop, _) {
        if (!didPop) unawaited(_leave());
      },
      child: SolarisBottomSheet(
        id: _id,
        title: film == null ? 'Log a film' : null,
        showClose: true,
        onClose: _leave,
        pinActions: true,
        content: AbsorbPointer(
          absorbing: _saving,
          child: film == null ? _search() : _form(film),
        ),
        actions: [
          Button.primary(
            id: '$_id.save',
            label: _savedEntry == null ? 'Save' : 'Save review',
            loading: _saving,
            loadingLabel: 'Saving',
            rateLimitedUntil: _retryAt,
            expand: true,
            onPressed: _save,
          ),
        ],
      ),
    );
  }

  Widget _search() => Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    children: [
      if (_error != null) ...[
        FormBanner(id: '$_id.error', text: _error!),
        const SizedBox(height: SolarisSpacing.s3),
      ],
      ConstrainedBox(
        // The sheet keeps its height while results come and go.
        constraints: BoxConstraints(
          minHeight: MediaQuery.sizeOf(context).height * 0.45,
        ),
        child: FilmSearchPanel(
          id: _id,
          queryId: '$_id.search',
          label: 'Which film did you watch?',
          autofocus: true,
          columns: 3,
          onPick: (film) => unawaited(_choose(FilmRef.fromCatalog(film))),
        ),
      ),
    ],
  );

  Widget _form(FilmRef film) {
    final colors = context.colors;
    final review = _review;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        FilmHeader(
          film: film,
          kicker: 'Log film',
          trailing: WatchDateChip(
            id: '$_id.date',
            value: _log.date,
            onChanged: (day) => _change(date: day),
          ),
        ),
        if (widget.film == null && _savedEntry == null)
          Align(
            alignment: Alignment.centerLeft,
            child: QuietLink(
              id: '$_id.change-film',
              label: 'Change film',
              onTap: () => setState(() {
                _film = null;
                _state = null;
              }),
            ),
          ),
        if (_error != null) ...[
          const SizedBox(height: SolarisSpacing.s3),
          FormBanner(id: '$_id.error', text: _error!),
        ],
        const SizedBox(height: SolarisSpacing.s5),
        Center(
          child: StarsField(
            id: '$_id.rating',
            value: _log.rating,
            onChanged: (value) => _change(rating: () => value),
          ),
        ),
        const SizedBox(height: SolarisSpacing.s3),
        SwitchRow(
          id: '$_id.rewatch',
          icon: Symbols.replay_rounded,
          label: 'Rewatch',
          detail: _state?.logged ?? false
              ? 'You have logged this film before.'
              : null,
          value: _log.rewatch,
          onChanged: (value) => _change(rewatch: value),
        ),
        Divider(color: colors.outlineSubtle, height: 1),
        ReviewRow(
          id: '$_id.add-review',
          review: review,
          onTap: () => unawaited(_openReview()),
        ),
      ],
    );
  }
}
