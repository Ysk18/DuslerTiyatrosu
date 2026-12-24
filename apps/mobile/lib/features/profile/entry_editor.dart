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

/// How the edit sheet of an entry was left: saved (the [entry] as it is now) or deleted (`null`).
typedef EntryEdited = ({DiaryEntryDto? entry});

/// Edit entry (M-DIARY-03.edit-entry, FR-08.4), the log sheet in edit mode over the diary or the
/// entry's page: date, rating in this log, rewatch, the review, Save changes and Delete. `null` when
/// closed without either.
Future<EntryEdited?> showEntryEditor(BuildContext context, EntryArgs args) =>
    showSolarisSheet<EntryEdited>(
      context: context,
      // A drag would skip the question about unsaved changes.
      enableDrag: false,
      builder: (_) => _EntryEditor(args: args),
    );

class _EntryEditor extends StatefulWidget {
  const _EntryEditor({required this.args});

  final EntryArgs args;

  @override
  State<_EntryEditor> createState() => _EntryEditorState();
}

class _EntryEditorState extends State<_EntryEditor> {
  late DateTime _date = parseDay(_entry.watchedOn);
  late double? _rating = _entry.rating?.toDouble();
  late bool _rewatch = _entry.rewatch;
  late ReviewDto? _review = _entry.review;
  num? _currentRating;
  bool _saving = false;
  String? _banner;
  bool _started = false;

  DiaryEntryDto get _entry => widget.args.entry;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_started) return;
    _started = true;
    unawaited(_loadRating());
  }

  Future<void> _loadRating() async {
    try {
      final state = await AppScope.of(context).api.profile
          .filmState(filmId: _entry.film.id);
      if (mounted) setState(() => _currentRating = state.rating);
    } on DioException {
      // The current rating line is optional.
    }
  }

  bool get _dirty =>
      dayText(_date) != _entry.watchedOn ||
      _rating != _entry.rating?.toDouble() ||
      _rewatch != _entry.rewatch;

  /// The entry with what the form says.
  DiaryEntryDto get _edited => DiaryEntryDto(
    film: _entry.film,
    id: _entry.id,
    rating: _rating,
    review: _review,
    rewatch: _rewatch,
    watchedOn: dayText(_date),
  );

  Future<void> _leave() async {
    if (_dirty && !await confirmDiscard(context, id: '$_id.discard')) return;
    if (mounted) Navigator.of(context).pop();
  }

  Future<void> _save() async {
    setState(() {
      _saving = true;
      _banner = null;
    });
    try {
      await AppScope.of(context).api.profile.editEntry(
        entryId: _entry.id,
        body: EditEntryRequest(
          watchedOn: dayText(_date),
          rating: _rating,
          rewatch: _rewatch,
        ),
      );
      if (!mounted) return;
      final navigator = Navigator.of(context);
      showToast(navigator.context, 'Entry saved');
      navigator.pop((entry: _edited));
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
    final saved = await context.push<ReviewDto?>(
      Paths.review(_entry.film.id),
      extra: EntryArgs(_edited, username: widget.args.username),
    );
    if (!mounted || saved == null) return;
    setState(() => _review = saved.text.isEmpty ? null : saved);
  }

  Future<void> _delete() async {
    final deleted = await deleteEntry(
      context,
      id: '$_id.delete-dialog',
      entry: _entry,
    );
    if (deleted && mounted) Navigator.of(context).pop((entry: null));
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final current = _currentRating;
    return PopScope(
      canPop: !_dirty,
      onPopInvokedWithResult: (didPop, _) {
        if (!didPop) unawaited(_leave());
      },
      child: SolarisBottomSheet(
        id: _id,
        showClose: true,
        onClose: _leave,
        pinActions: true,
        content: AbsorbPointer(
          absorbing: _saving,
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              FilmHeader(
                film: FilmRef.fromProfile(_entry.film),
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
              if (current != null) ...[
                const SizedBox(height: SolarisSpacing.s2),
                Text(
                  'Your current rating for this film: ${stars(current)}',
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
              ReviewRow(
                id: '$_id.review',
                review: _review,
                onTap: () => unawaited(_openReview()),
              ),
            ],
          ),
        ),
        actions: [
          Row(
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
        ],
      ),
    );
  }
}
