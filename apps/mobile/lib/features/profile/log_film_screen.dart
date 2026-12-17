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
import 'film_search.dart';
import 'parts.dart';

const _id = ScreenIds.logFilm;

/// Log a film (M-DIARY-01, FR-08.1): find the film (unless the film page gave it), the date
/// (no future day), stars, rewatch and an optional review with its spoiler switch. A film on
/// the watchlist leaves it ("Logged. Removed from your watchlist."). A failed save keeps
/// everything; when the log was saved but its review was refused, Try again sends only the
/// review.
class LogFilmScreen extends StatefulWidget {
  const LogFilmScreen({super.key, this.film});

  final FilmRef? film;

  @override
  State<LogFilmScreen> createState() => _LogFilmScreenState();
}

class _LogFilmScreenState extends State<LogFilmScreen> {
  final _review = TextEditingController();
  FilmRef? _film;
  FilmStateDto? _state;
  DateTime _date = today();
  double? _rating;
  bool _rewatch = false;
  bool _spoiler = false;
  bool _saving = false;
  String? _error;
  String? _reviewError;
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

  @override
  void dispose() {
    _review.dispose();
    super.dispose();
  }

  Future<void> _choose(FilmRef film) async {
    setState(() {
      _film = film;
      _state = null;
      _error = null;
      _savedEntry = null;
    });
    try {
      final state = await AppScope.of(context).api.profile
          .filmState(filmId: film.id);
      if (!mounted || _film?.id != film.id) return;
      setState(() {
        _state = state;
        // Logged before: this is most likely a rewatch.
        _rewatch = state.logged;
        _rating ??= state.rating?.toDouble();
      });
    } on DioException {
      // Without the state the form still logs.
    }
  }

  bool get _dirty =>
      (_film != null && widget.film == null) ||
      _rating != null ||
      _review.text.trim().isNotEmpty;

  Future<void> _leave() async {
    if (_dirty &&
        !await confirmDiscard(context, id: '$_id.discard', fields: 'log')) {
      return;
    }
    if (mounted) leaveScreen<void>(context);
  }

  Future<void> _save() async {
    final film = _film;
    if (film == null) {
      setState(() => _error = 'Choose the film you watched.');
      return;
    }
    final text = _review.text.trim();
    if (text.characters.length > reviewLimit) {
      setState(() => _reviewError = 'Use at most 5,000 characters.');
      return;
    }
    setState(() {
      _saving = true;
      _error = null;
      _reviewError = null;
    });
    final api = AppScope.of(context).api;
    try {
      var entry = _savedEntry;
      if (entry == null) {
        final logged = await api.profile.logFilm(
          body: LogFilmRequest(
            filmId: film.id,
            watchedOn: dayText(_date),
            rating: _rating,
            rewatch: _rewatch,
          ),
        );
        entry = _savedEntry = logged.id;
      }
      if (text.isNotEmpty) {
        await api.profile.writeReview(
          entryId: entry,
          body: ReviewRequest(text: text, spoiler: _spoiler),
        );
      }
      if (!mounted) return;
      final wasOnWatchlist = _state?.onWatchlist ?? false;
      final router = GoRouter.of(context);
      showToast(
        context,
        wasOnWatchlist ? 'Logged. Removed from your watchlist.' : 'Logged.',
        actionLabel: 'View in diary',
        onAction: () => unawaited(router.push(Paths.diary())),
      );
      leaveScreen(context, result: true);
    } on DioException catch (error) {
      final apiError = ApiError.from(error);
      if (!mounted) return;
      setState(() {
        _retryAt = retryAt(apiError);
        if (_savedEntry != null && isRefusal(apiError)) {
          _reviewError =
              "This review can't be saved yet: ${refusalReason(apiError.message)}. "
              'Your text is still here.';
        } else if (isRefusal(apiError)) {
          _error = apiError.message;
        } else if (apiError.status != 429) {
          _error = _savedEntry != null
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
      canPop: !_dirty,
      onPopInvokedWithResult: (didPop, _) {
        if (!didPop) unawaited(_leave());
      },
      child: SolarisScaffold(
        id: _id,
        appBar: SolarisAppBar(
          id: _id,
          title: 'Log a film',
          leading: AppBarLeading.close,
          onBack: _leave,
        ),
        bottomAction: Button.primary(
          id: '$_id.save',
          label: _savedEntry == null ? 'Save' : 'Save review',
          loading: _saving,
          loadingLabel: 'Saving',
          rateLimitedUntil: _retryAt,
          expand: true,
          onPressed: _save,
        ),
        body: film == null ? _search() : _form(film),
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
      FilmSearchPanel(
        id: _id,
        queryId: '$_id.search',
        label: 'Which film did you watch?',
        autofocus: true,
        columns: 3,
        onPick: (film) => unawaited(_choose(FilmRef.fromCatalog(film))),
      ),
    ],
  );

  Widget _form(FilmRef film) {
    final colors = context.colors;
    final logged = _state?.logged ?? false;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        FilmHeader(
          film: film,
          kicker: 'Log film',
          trailing: WatchDateChip(
            id: '$_id.date',
            value: _date,
            onChanged: (day) => setState(() => _date = day),
          ),
        ),
        if (widget.film == null)
          Align(
            alignment: Alignment.centerLeft,
            child: QuietLink(
              id: '$_id.change-film',
              label: 'Change film',
              onTap: () => setState(() {
                _film = null;
                _state = null;
                _savedEntry = null;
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
            value: _rating,
            onChanged: (value) => setState(() => _rating = value),
          ),
        ),
        const SizedBox(height: SolarisSpacing.s3),
        SwitchRow(
          id: '$_id.rewatch',
          icon: Symbols.replay_rounded,
          label: 'Rewatch',
          detail: logged ? 'You have logged this film before.' : null,
          value: _rewatch,
          onChanged: _savedEntry == null
              ? (value) => setState(() => _rewatch = value)
              : null,
        ),
        Divider(color: colors.outlineSubtle, height: 1),
        const SizedBox(height: SolarisSpacing.s4),
        SolarisTextField(
          id: '$_id.review',
          label: 'Review (optional)',
          hint: 'What stayed with you?',
          controller: _review,
          kind: TextFieldKind.multiline,
          minLines: 3,
          maxLines: 10,
          maxLength: reviewLimit,
          textCapitalization: TextCapitalization.sentences,
          errorText: _reviewError,
          onChanged: (_) => setState(() => _reviewError = null),
        ),
        SwitchRow(
          id: '$_id.spoiler',
          icon: Symbols.visibility_off_rounded,
          label: 'Contains spoilers',
          detail: 'Readers see it blurred until they tap to show it.',
          value: _spoiler,
          spoiler: true,
          onChanged: (value) => setState(() => _spoiler = value),
        ),
      ],
    );
  }
}
