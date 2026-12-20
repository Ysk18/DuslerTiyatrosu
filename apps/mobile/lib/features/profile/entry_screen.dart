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
import 'parts.dart';

const _id = ScreenIds.diaryEntry;

/// One diary entry (M-DIARY-03, FR-08.4). Mine opens ready to edit: date, rating in this log,
/// rewatch, the review, Save and Delete. Someone else's is read only. The entry comes from the
/// diary (`extra`); a link is read on its own (`GET /api/diary/{id}`, BG-PROF-15), and while
/// that answers nothing my newest diary pages are searched; anything else is not found.
class EntryScreen extends StatefulWidget {
  const EntryScreen({super.key, required this.entryId, this.args});

  final String entryId;
  final EntryArgs? args;

  @override
  State<EntryScreen> createState() => _EntryScreenState();
}

class _EntryScreenState extends State<EntryScreen> {
  Load<EntryArgs> _entry = const Loading();
  String? _me;
  DateTime _date = today();
  double? _rating;
  bool _rewatch = false;
  ReviewDto? _review;
  num? _currentRating;
  bool _saving = false;
  String? _banner;
  bool _started = false;

  bool get _owner {
    final entry = _entry;
    return _me != null &&
        entry is Ready<EntryArgs> &&
        sameUser(entry.data.username, _me!);
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_started) return;
    _started = true;
    unawaited(_load());
  }

  Future<void> _load() async {
    final api = AppScope.of(context).api;
    final result = await load(() async {
      final me = _me = await myUsername(context);
      final args = widget.args;
      if (args != null && args.entry.id == widget.entryId) return args;
      return readEntry(api, me, widget.entryId);
    });
    if (!mounted) return;
    setState(() {
      switch (result) {
        case Ready(data: null):
          _entry = const Hidden();
        case Ready(data: final EntryArgs args):
          _entry = Ready(args);
          _fill(args.entry);
        case Hidden():
          _entry = const Hidden();
        case Failed(:final error):
          _entry = Failed(error);
        case Loading():
          break;
      }
    });
    final entry = _entry;
    if (entry is Ready<EntryArgs> && _owner) {
      try {
        final state = await api.profile.filmState(
          filmId: entry.data.entry.film.id,
        );
        if (mounted) setState(() => _currentRating = state.rating);
      } on DioException {
        // The current rating line is optional.
      }
    }
  }

  void _fill(DiaryEntryDto entry) {
    _date = parseDay(entry.watchedOn);
    _rating = entry.rating?.toDouble();
    _rewatch = entry.rewatch;
    _review = entry.review;
  }

  DiaryEntryDto? get _data => switch (_entry) {
    Ready(:final data) => data.entry,
    _ => null,
  };

  bool get _dirty {
    final entry = _data;
    if (entry == null || !_owner) return false;
    return dayText(_date) != entry.watchedOn ||
        _rating != entry.rating?.toDouble() ||
        _rewatch != entry.rewatch;
  }

  Future<void> _leave() async {
    if (_dirty && !await confirmDiscard(context, id: '$_id.discard')) return;
    if (mounted) leaveScreen<void>(context);
  }

  Future<void> _save() async {
    final entry = _data;
    if (entry == null) return;
    setState(() {
      _saving = true;
      _banner = null;
    });
    try {
      await AppScope.of(context).api.profile.editEntry(
        entryId: entry.id,
        body: EditEntryRequest(
          watchedOn: dayText(_date),
          rating: _rating,
          rewatch: _rewatch,
        ),
      );
      if (!mounted) return;
      showToast(context, 'Entry saved');
      leaveScreen(context, result: true);
    } on DioException catch (error) {
      final apiError = ApiError.from(error);
      if (!mounted) return;
      setState(
        () => _banner = isRefusal(apiError)
            ? apiError.message
            : "Couldn't save. Your rating and date are still here.",
      );
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  Future<void> _openReview() async {
    final entry = _data;
    if (entry == null) return;
    final current = DiaryEntryDto(
      film: entry.film,
      id: entry.id,
      rating: _rating,
      review: _review,
      rewatch: _rewatch,
      watchedOn: dayText(_date),
    );
    final saved = await context.push<ReviewDto?>(
      Paths.review(entry.film.id),
      extra: EntryArgs(current, username: _me!),
    );
    if (!mounted) return;
    if (saved != null) {
      setState(() => _review = saved.text.isEmpty ? null : saved);
    }
  }

  Future<void> _delete() async {
    final entry = _data;
    if (entry == null) return;
    final deleted = await deleteEntry(
      context,
      id: '$_id.delete-dialog',
      entry: entry,
      changed: () async {},
    );
    if (deleted && mounted) leaveScreen(context, result: true);
  }

  @override
  Widget build(BuildContext context) {
    final entry = _entry;
    return switch (entry) {
      Loading() => const LoadingScreen(id: _id, title: 'Diary entry'),
      Hidden() => const HiddenScreen(id: _id),
      Failed() => FailedScreen(id: _id, title: 'Diary entry', onRetry: _load),
      Ready(:final data) => _owner ? _edit(data.entry) : _detail(data),
    };
  }

  Widget _edit(DiaryEntryDto entry) {
    final colors = context.colors;
    final type = context.type;
    final review = _review;
    return PopScope(
      canPop: !_dirty,
      onPopInvokedWithResult: (didPop, _) {
        if (!didPop) unawaited(_leave());
      },
      child: SolarisScaffold(
        id: _id,
        appBar: SolarisAppBar(
          id: _id,
          title: 'Edit entry',
          leading: AppBarLeading.close,
          onBack: _leave,
        ),
        bottomAction: Row(
          children: [
            Button(
              id: '$_id.delete',
              label: 'Delete',
              icon: Symbols.delete_rounded,
              semanticLabel: 'Delete entry',
              variant: ButtonVariant.destructive,
              onPressed: _delete,
            ),
            const SizedBox(width: SolarisSpacing.s2),
            Expanded(
              child: Button.primary(
                id: '$_id.save',
                label: 'Save changes',
                loading: _saving,
                loadingLabel: 'Saving',
                expand: true,
                onPressed: _save,
              ),
            ),
          ],
        ),
        body: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            FilmHeader(
              film: FilmRef.fromProfile(entry.film),
              kicker: 'Edit entry',
              trailing: WatchDateChip(
                id: '$_id.date',
                value: _date,
                onChanged: (day) => setState(() => _date = day),
              ),
            ),
            if (_banner != null) ...[
              const SizedBox(height: SolarisSpacing.s4),
              FormBanner(id: '$_id.error', text: _banner!),
            ],
            const SizedBox(height: SolarisSpacing.s5),
            Center(
              child: StarsField(
                id: '$_id.rating',
                value: _rating,
                onChanged: (value) => setState(() => _rating = value),
              ),
            ),
            if (_currentRating != null) ...[
              const SizedBox(height: SolarisSpacing.s2),
              Text(
                'Your current rating for this film: ${stars(_currentRating!)}',
                textAlign: TextAlign.center,
                style: type.labelM.copyWith(
                  color: colors.textTertiary,
                  fontWeight: FontWeight.w400,
                ),
              ),
            ],
            const SizedBox(height: SolarisSpacing.s3),
            SwitchRow(
              id: '$_id.rewatch',
              icon: Symbols.replay_rounded,
              label: 'Rewatch',
              value: _rewatch,
              onChanged: (value) => setState(() => _rewatch = value),
            ),
            Divider(color: colors.outlineSubtle, height: 1),
            EntryRow(
              id: '$_id.review',
              icon: Symbols.rate_review_rounded,
              label: review == null ? 'Add a review' : 'Edit review',
              detail: review?.text,
              onTap: () => unawaited(_openReview()),
            ),
          ],
        ),
      ),
    );
  }

  Widget _detail(EntryArgs args) {
    final colors = context.colors;
    final type = context.type;
    final entry = args.entry;
    final review = entry.review;
    final rating = entry.rating;
    Widget line(IconData icon, String label, Widget value) => Container(
      constraints: const BoxConstraints(minHeight: 52),
      decoration: BoxDecoration(
        border: Border(bottom: BorderSide(color: colors.surface2)),
      ),
      child: Row(
        children: [
          Icon(icon, size: 20, color: colors.textSecondary),
          const SizedBox(width: SolarisSpacing.s3),
          Expanded(
            child: Text(
              label,
              style: type.bodyM.copyWith(color: colors.textSecondary),
            ),
          ),
          value,
        ],
      ),
    );
    final reviewText = review == null
        ? null
        : withTestId('$_id.text', Text(review.text, style: type.bodyL));
    return SolarisScaffold(
      id: _id,
      appBar: const SolarisAppBar(id: _id, title: 'Diary entry'),
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          FilmHeader(
            film: FilmRef.fromProfile(entry.film),
            posterWidth: 96,
            detail: '@${args.username}',
          ),
          const SizedBox(height: SolarisSpacing.s5),
          line(
            Symbols.calendar_today_rounded,
            'Watched',
            Text(longDate(parseDay(entry.watchedOn)), style: type.labelL),
          ),
          if (rating != null)
            line(
              Symbols.star_rounded,
              'Rating in this log',
              RatingStars(value: rating.toDouble()),
            ),
          if (entry.rewatch)
            line(Symbols.replay_rounded, 'Rewatch', const SizedBox.shrink()),
          if (review != null && reviewText != null) ...[
            const SizedBox(height: SolarisSpacing.s4),
            if (review.spoiler)
              SpoilerVeil(
                id: '$_id.show-spoiler',
                filmTitle: entry.film.title,
                child: reviewText,
              )
            else
              reviewText,
          ],
        ],
      ),
    );
  }
}
