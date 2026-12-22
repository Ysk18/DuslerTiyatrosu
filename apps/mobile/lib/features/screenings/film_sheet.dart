import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../core/test_id.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';

/// Searches the film database in a sheet (Add a film on M-NIGHT-03, the film of M-EVENT-01).
/// [taken] films say "Already a candidate" with a disabled button. [onChoose] sends the
/// choice and answers `null` to close the sheet, or the problem to show in it.
///
/// Test ids: the sheet [id], `<id>.query`, `<id>.search`, the row buttons
/// `<id>.<rowPrefix>-<film id>`.
Future<void> showFilmSheet(
  BuildContext context, {
  required String id,
  required String title,
  required String rowPrefix,
  required String actionLabel,
  required Future<String?> Function(api.FilmCardDto film) onChoose,
  Set<int> taken = const {},
  String? note,
}) => showSolarisSheet<void>(
  context: context,
  builder: (_) => _FilmSheet(
    id: id,
    title: title,
    rowPrefix: rowPrefix,
    actionLabel: actionLabel,
    onChoose: onChoose,
    taken: taken,
    note: note,
  ),
);

class _FilmSheet extends StatefulWidget {
  const _FilmSheet({
    required this.id,
    required this.title,
    required this.rowPrefix,
    required this.actionLabel,
    required this.onChoose,
    required this.taken,
    this.note,
  });

  final String id;
  final String title;
  final String rowPrefix;
  final String actionLabel;
  final Future<String?> Function(api.FilmCardDto film) onChoose;
  final Set<int> taken;
  final String? note;

  @override
  State<_FilmSheet> createState() => _FilmSheetState();
}

class _FilmSheetState extends State<_FilmSheet> {
  final _query = TextEditingController();
  CancelToken? _cancel;
  List<api.FilmCardDto>? _films;
  bool _searching = false;
  String? _problem;
  int? _sending;

  @override
  void dispose() {
    _cancel?.cancel();
    _query.dispose();
    super.dispose();
  }

  Future<void> _search() async {
    final query = _query.text.trim();
    if (query.isEmpty) return;
    _cancel?.cancel();
    final cancel = _cancel = CancelToken();
    setState(() {
      _searching = true;
      _problem = null;
    });
    try {
      final page = await AppScope.of(context).api.catalog
          .searchFilms(q: query, cancelToken: cancel);
      if (!mounted || cancel.isCancelled) return;
      setState(() {
        _films = page.films;
        _searching = false;
      });
    } on Object catch (error) {
      if (!mounted || cancel.isCancelled) return;
      setState(() {
        _searching = false;
        _problem = failureText(error);
      });
    }
  }

  Future<void> _choose(api.FilmCardDto film) async {
    setState(() {
      _sending = film.id;
      _problem = null;
    });
    final problem = await widget.onChoose(film);
    if (!mounted) return;
    if (problem == null) {
      Navigator.of(context).pop();
      return;
    }
    setState(() {
      _sending = null;
      _problem = problem;
    });
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final films = _films;
    return SolarisBottomSheet(
      id: widget.id,
      title: widget.title,
      showClose: true,
      content: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            crossAxisAlignment: CrossAxisAlignment.end,
            children: [
              Expanded(
                child: SolarisTextField(
                  id: '${widget.id}.query',
                  label: 'Film title',
                  hideLabel: true,
                  hint: 'Search films',
                  controller: _query,
                  autofocus: true,
                  textInputAction: TextInputAction.search,
                  onSubmitted: (_) => unawaited(_search()),
                ),
              ),
              const SizedBox(width: SolarisSpacing.s2),
              Button.secondary(
                id: '${widget.id}.search',
                label: 'Search',
                loading: _searching,
                onPressed: () => unawaited(_search()),
              ),
            ],
          ),
          if (widget.note != null) ...[
            const SizedBox(height: SolarisSpacing.s2),
            Text(
              widget.note!,
              style: type.bodyM.copyWith(color: colors.textSecondary),
            ),
          ],
          if (_problem != null) ...[
            const SizedBox(height: SolarisSpacing.s2),
            TestId(
              '${widget.id}.error',
              child: Text(
                _problem!,
                style: type.bodyM.copyWith(color: colors.dangerText),
              ),
            ),
          ],
          const SizedBox(height: SolarisSpacing.s2),
          if (films != null && films.isEmpty)
            Padding(
              padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s4),
              child: Text(
                'No films match "${_query.text.trim()}".',
                style: type.bodyL.copyWith(color: colors.textSecondary),
              ),
            ),
          if (films != null)
            for (final film in films.take(20)) _row(context, film),
        ],
      ),
    );
  }

  Widget _row(BuildContext context, api.FilmCardDto film) {
    final colors = context.colors;
    final type = context.type;
    final taken = widget.taken.contains(film.id);
    final sub = taken
        ? 'Already a candidate'
        : [
            if (film.releaseYear != null) '${film.releaseYear}',
            if (film.originalTitle != film.title) film.originalTitle,
          ].join(' · ');
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s2),
      child: Row(
        children: [
          PosterImage(
            posterUrl: tmdbImage(film.posterPath, size: TmdbSize.w92),
            width: 40,
          ),
          const SizedBox(width: SolarisSpacing.s3),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  film.title,
                  style: type.titleM.copyWith(color: colors.textPrimary),
                ),
                if (sub.isNotEmpty)
                  Text(
                    sub,
                    style: type.bodyM.copyWith(
                      color: taken ? colors.warningText : colors.textSecondary,
                    ),
                  ),
              ],
            ),
          ),
          const SizedBox(width: SolarisSpacing.s2),
          if (taken)
            Button.secondary(
              id: '${widget.id}.${widget.rowPrefix}-${film.id}',
              label: 'Added',
              onPressed: null,
            )
          else
            Button.primary(
              id: '${widget.id}.${widget.rowPrefix}-${film.id}',
              label: widget.actionLabel,
              loading: _sending == film.id,
              onPressed: _sending == null
                  ? () => unawaited(_choose(film))
                  : null,
              semanticLabel: '${widget.actionLabel} ${film.title}',
            ),
        ],
      ),
    );
  }
}
