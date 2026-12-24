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

const _id = ScreenIds.reviewEditor;

/// The review of a diary entry (M-DIARY-02, FR-08.3): up to 5,000 characters and a spoiler
/// switch. Opened from an entry (`extra`); a link to a film finds my newest entry of it. A
/// refusal by the content filter keeps the text (FR-14.1); closing with changes asks first.
/// Pops with the saved review (an empty text when it was deleted).
///
/// With a [draft] (the log sheet) nothing is sent: Save hands the text back to the log, which
/// saves it with the entry; saved empty, the log has no review.
class ReviewEditorScreen extends StatefulWidget {
  const ReviewEditorScreen({
    super.key,
    required this.filmId,
    this.args,
    this.draft,
  });

  final int filmId;
  final EntryArgs? args;
  final ReviewDraft? draft;

  @override
  State<ReviewEditorScreen> createState() => _ReviewEditorScreenState();
}

class _ReviewEditorScreenState extends State<ReviewEditorScreen> {
  final _text = TextEditingController();
  Load<DiaryEntryDto?> _entry = const Loading();
  bool _spoiler = false;
  String _savedText = '';
  bool _savedSpoiler = false;
  bool _saving = false;
  String? _error;
  DateTime? _retryAt;
  bool _started = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_started) return;
    _started = true;
    final draft = widget.draft;
    if (draft == null) {
      unawaited(_load());
    } else {
      _fill(draft.entry);
      _entry = Ready(draft.entry);
    }
  }

  @override
  void dispose() {
    _text.dispose();
    super.dispose();
  }

  void _fill(DiaryEntryDto entry) {
    _savedText = entry.review?.text ?? '';
    _savedSpoiler = entry.review?.spoiler ?? false;
    _text.text = _savedText;
    _spoiler = _savedSpoiler;
  }

  Future<void> _load() async {
    final api = AppScope.of(context).api;
    final result = await load(() async {
      final me = await myUsername(context);
      final args = widget.args;
      if (args != null &&
          args.entry.film.id == widget.filmId &&
          sameUser(args.username, me)) {
        return args.entry;
      }
      return findEntry(api, me, filmId: widget.filmId);
    });
    if (!mounted) return;
    setState(() {
      _entry = result;
      if (result case Ready(:final data?)) _fill(data);
    });
  }

  bool get _dirty => _text.text != _savedText || _spoiler != _savedSpoiler;

  Future<void> _leave() async {
    if (_dirty && _text.text.trim().isNotEmpty) {
      final discard = await showConfirmation(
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
    if (mounted) leaveScreen<void>(context);
  }

  Future<void> _save(DiaryEntryDto entry) async {
    final text = _text.text.trim();
    final draft = widget.draft != null;
    if (text.isEmpty && !draft) {
      setState(
        () => _error = 'Write something first, or close to keep it as it was.',
      );
      return;
    }
    if (text.characters.length > reviewLimit) {
      setState(() => _error = 'Use at most 5,000 characters.');
      return;
    }
    if (draft) {
      leaveScreen<ReviewDto>(
        context,
        result: ReviewDto(id: '', spoiler: _spoiler, text: text),
      );
      return;
    }
    setState(() {
      _saving = true;
      _error = null;
    });
    try {
      await AppScope.of(context).api.profile.writeReview(
        entryId: entry.id,
        body: ReviewRequest(text: text, spoiler: _spoiler),
      );
      if (!mounted) return;
      _savedText = _text.text;
      _savedSpoiler = _spoiler;
      showToast(context, 'Review saved');
      leaveScreen<ReviewDto>(
        context,
        result: ReviewDto(
          id: entry.review?.id ?? '',
          spoiler: _spoiler,
          text: text,
        ),
      );
    } on DioException catch (error) {
      final apiError = ApiError.from(error);
      if (!mounted) return;
      setState(() {
        _retryAt = retryAt(apiError);
        _error = isRefusal(apiError)
            ? "This review can't be saved yet: ${refusalReason(apiError.message)}. "
                  'Your text is still here.'
            : apiError.status == 429
            ? null
            : "Couldn't save. Your text is still here.";
      });
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  Future<void> _delete(DiaryEntryDto entry) async {
    final confirmed = await showConfirmation(
      context,
      id: '$_id.delete-dialog',
      title: 'Delete this review?',
      text:
          'The review is removed from your diary and the film page. Your rating '
          'stays.',
      confirmLabel: 'Delete review',
    );
    if (!confirmed || !mounted) return;
    try {
      await AppScope.of(context).api.profile.deleteReview(entryId: entry.id);
      if (!mounted) return;
      _savedText = '';
      _text.clear();
      showToast(context, 'Review deleted. Your rating stays.');
      leaveScreen<ReviewDto>(
        context,
        result: ReviewDto(id: '', spoiler: false, text: ''),
      );
    } on DioException catch (error) {
      if (mounted) {
        showToast(context, ApiError.from(error).message, kind: ToastKind.error);
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final entry = _entry;
    return switch (entry) {
      Loading() => const LoadingScreen(id: _id, title: 'Review'),
      Hidden() => const HiddenScreen(id: _id),
      Failed() => FailedScreen(id: _id, title: 'Review', onRetry: _load),
      Ready(data: null) => SolarisScaffold(
        id: _id,
        appBar: const SolarisAppBar(
          id: _id,
          title: 'Review',
          leading: AppBarLeading.close,
        ),
        body: EmptyState(
          id: '$_id.not-logged',
          icon: Symbols.edit_note_rounded,
          title: 'Log it first',
          text: 'A review belongs to a diary entry. Log the film, then write about it.',
          actionLabel: 'Log a film',
          onAction: () => context.pushReplacement(Paths.logFilm),
        ),
      ),
      Ready(data: final DiaryEntryDto data) => _form(data),
    };
  }

  Widget _form(DiaryEntryDto entry) {
    final colors = context.colors;
    final type = context.type;
    final rating = entry.rating;
    final watched = watchDate(parseDay(entry.watchedOn));
    final film = entry.film;
    return PopScope(
      canPop: !_dirty || _text.text.trim().isEmpty,
      onPopInvokedWithResult: (didPop, _) {
        if (!didPop) unawaited(_leave());
      },
      child: SolarisScaffold(
        id: _id,
        appBar: SolarisAppBar(
          id: _id,
          title: 'Review',
          leading: AppBarLeading.close,
          onBack: _leave,
          trailing: Button.primary(
            id: '$_id.save',
            label: 'Save',
            loading: _saving,
            loadingLabel: 'Saving',
            rateLimitedUntil: _retryAt,
            onPressed: () => unawaited(_save(entry)),
          ),
        ),
        body: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Row(
              children: [
                PosterImage(
                  posterUrl: tmdbImage(film.posterPath, size: TmdbSize.w185),
                  width: 36,
                ),
                const SizedBox(width: SolarisSpacing.s3),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text.rich(
                        TextSpan(
                          text: film.title,
                          style: type.titleM.copyWith(fontSize: 15),
                          children: [
                            if (film.releaseYear != null)
                              TextSpan(
                                text: ' ${film.releaseYear}',
                                style: type.bodyM.copyWith(
                                  color: colors.textTertiary,
                                ),
                              ),
                          ],
                        ),
                        maxLines: 2,
                        overflow: TextOverflow.ellipsis,
                      ),
                      Row(
                        children: [
                          Flexible(
                            child: Text(
                              'Watched ${watched.toLowerCase() == 'today' || watched.toLowerCase() == 'yesterday' ? watched.toLowerCase() : watched}',
                              style: type.labelM.copyWith(
                                color: colors.textSecondary,
                                fontWeight: FontWeight.w400,
                              ),
                            ),
                          ),
                          if (rating != null) ...[
                            Text(
                              ' · ',
                              style: type.labelM.copyWith(
                                color: colors.textSecondary,
                              ),
                            ),
                            RatingStars(value: rating.toDouble(), size: 12),
                          ],
                        ],
                      ),
                    ],
                  ),
                ),
              ],
            ),
            const SizedBox(height: SolarisSpacing.s4),
            SolarisTextField(
              id: '$_id.text',
              label: 'Your review',
              controller: _text,
              kind: TextFieldKind.multiline,
              autofocus: _savedText.isEmpty,
              minLines: 8,
              maxLines: 16,
              maxLength: reviewLimit,
              textCapitalization: TextCapitalization.sentences,
              errorText: _error,
              onChanged: (_) => setState(() => _error = null),
            ),
            const SizedBox(height: SolarisSpacing.s4),
            Container(
              padding: const EdgeInsets.symmetric(
                horizontal: SolarisSpacing.s3,
              ),
              decoration: BoxDecoration(
                color: colors.surface1,
                borderRadius: BorderRadius.circular(SolarisRadius.m),
              ),
              child: SwitchRow(
                id: '$_id.spoiler',
                icon: Symbols.visibility_off_rounded,
                label: 'Contains spoilers',
                detail: 'Readers see it blurred until they tap to show it.',
                value: _spoiler,
                spoiler: true,
                onChanged: (value) => setState(() => _spoiler = value),
              ),
            ),
            if (entry.review != null && widget.draft == null) ...[
              const SizedBox(height: SolarisSpacing.s5),
              Align(
                alignment: Alignment.centerLeft,
                child: Button(
                  id: '$_id.delete',
                  label: 'Delete review',
                  icon: Symbols.delete_rounded,
                  variant: ButtonVariant.destructive,
                  onPressed: () => unawaited(_delete(entry)),
                ),
              ),
            ],
          ],
        ),
      ),
    );
  }
}
