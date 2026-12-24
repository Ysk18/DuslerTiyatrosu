import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/catalog/models/film_card_dto.dart';
import '../../app/app_scope.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'parts.dart';

/// The longest title search the catalog takes.
const filmQueryLimit = 100;

/// A film search (catalog `GET /api/films?q=`) with its results as a poster grid, the Search
/// results look. It searches once typing pauses, and at once with the search button
/// (`<id>.search`) or the keyboard's search key. The field is `<id>.query`, each result
/// `<id>.result-<film id>`. A tap on a result calls [onPick]; [selected] results carry a check,
/// [already] results are on the target already and cannot be picked.
class FilmSearchPanel extends StatefulWidget {
  const FilmSearchPanel({
    super.key,
    required this.id,
    required this.onPick,
    this.selected = const {},
    this.already = const {},
    this.autofocus = false,
    this.columns = 4,
    this.label = 'Search films',
    this.queryId,
  });

  final String id;

  /// The field's test id when it is not `<id>.query` (the search button is then
  /// `<queryId>-go`).
  final String? queryId;
  final ValueChanged<FilmCardDto> onPick;
  final Set<int> selected;
  final Set<int> already;
  final bool autofocus;
  final int columns;
  final String label;

  @override
  State<FilmSearchPanel> createState() => _FilmSearchPanelState();
}

class _FilmSearchPanelState extends State<FilmSearchPanel> {
  final _query = TextEditingController();
  Timer? _timer;
  CancelToken? _cancel;
  String _searched = '';
  List<FilmCardDto>? _results;
  bool _busy = false;
  bool _failed = false;

  @override
  void dispose() {
    _timer?.cancel();
    _cancel?.cancel();
    _query.dispose();
    super.dispose();
  }

  void _changed(String text) {
    _timer?.cancel();
    _timer = Timer(const Duration(milliseconds: 300), _search);
  }

  Future<void> _search() async {
    _timer?.cancel();
    final query = _query.text.trim();
    if (query == _searched && (_results != null || _busy)) return;
    _cancel?.cancel();
    if (query.isEmpty) {
      setState(() {
        _searched = '';
        _results = null;
        _busy = false;
        _failed = false;
      });
      return;
    }
    final cancel = _cancel = CancelToken();
    setState(() {
      _searched = query;
      _busy = true;
      _failed = false;
    });
    try {
      final page = await AppScope.of(context).api.catalog
          .searchFilms(q: query, cancelToken: cancel);
      if (!mounted || cancel.isCancelled) return;
      setState(() {
        _results = page.films;
        _busy = false;
      });
    } on DioException catch (error) {
      if (!mounted || CancelToken.isCancel(error)) return;
      setState(() {
        _busy = false;
        _failed = true;
        _results = null;
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final id = widget.id;
    final results = _results;
    Widget body;
    if (_busy && results == null) {
      body = GridView.count(
        shrinkWrap: true,
        physics: const NeverScrollableScrollPhysics(),
        crossAxisCount: widget.columns,
        mainAxisSpacing: SolarisSpacing.s3,
        crossAxisSpacing: SolarisSpacing.s2,
        childAspectRatio: 0.5,
        children: [
          for (var i = 0; i < widget.columns; i++)
            const Skeleton.poster(width: 76),
        ],
      );
    } else if (_failed) {
      body = ErrorState(
        id: '$id.error',
        inline: true,
        onRetry: () {
          _searched = '';
          unawaited(_search());
        },
      );
    } else if (results == null) {
      body = const SizedBox.shrink();
    } else if (results.isEmpty) {
      body = Padding(
        padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s4),
        child: Text(
          'No films match “$_searched”.',
          style: type.bodyM.copyWith(color: colors.textSecondary),
        ),
      );
    } else {
      body = PosterGrid(
        columns: widget.columns,
        spacing: SolarisSpacing.s2,
        runSpacing: SolarisSpacing.s3,
        children: [
          for (final film in results)
            _Result(
              id: '$id.result-${film.id}',
              film: film,
              selected: widget.selected.contains(film.id),
              already: widget.already.contains(film.id),
              onTap: () => widget.onPick(film),
            ),
        ],
      );
    }
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      mainAxisSize: MainAxisSize.min,
      children: [
        Row(
          crossAxisAlignment: CrossAxisAlignment.end,
          children: [
            Expanded(
              child: SolarisTextField(
                id: widget.queryId ?? '$id.query',
                label: widget.label,
                hint: 'Film title',
                controller: _query,
                kind: TextFieldKind.search,
                autofocus: widget.autofocus,
                maxLength: filmQueryLimit,
                onChanged: _changed,
                onSubmitted: (_) => unawaited(_search()),
              ),
            ),
            const SizedBox(width: SolarisSpacing.s2),
            Padding(
              padding: const EdgeInsets.only(bottom: 2),
              child: IconAction(
                id: widget.queryId == null
                    ? '$id.search'
                    : '${widget.queryId}-go',
                icon: Symbols.search_rounded,
                label: 'Search',
                onPressed: () {
                  _searched = '';
                  unawaited(_search());
                },
              ),
            ),
          ],
        ),
        const SizedBox(height: SolarisSpacing.s3),
        body,
      ],
    );
  }
}

class _Result extends StatelessWidget {
  const _Result({
    required this.id,
    required this.film,
    required this.selected,
    required this.already,
    required this.onTap,
  });

  final String id;
  final FilmCardDto film;
  final bool selected;
  final bool already;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final year = film.releaseYear;
    final on = selected || already;
    return withTestId(
      id,
      Semantics(
        button: true,
        selected: on,
        enabled: !already,
        label: [
          film.title,
          if (year != null) '$year',
          if (already) 'already added',
        ].join(', '),
        excludeSemantics: true,
        onTap: already ? null : onTap,
        child: GestureDetector(
          behavior: HitTestBehavior.opaque,
          onTap: already ? null : onTap,
          child: Opacity(
            opacity: already ? 0.6 : 1,
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Stack(
                  children: [
                    LayoutBuilder(
                      builder: (context, constraints) => Container(
                        decoration: BoxDecoration(
                          borderRadius: BorderRadius.circular(
                            SolarisRadius.poster + 2,
                          ),
                          border: Border.all(
                            color: on ? colors.accentText : Colors.transparent,
                            width: 2,
                          ),
                        ),
                        child: PosterImage(
                          posterUrl: tmdbImage(
                            film.posterPath,
                            size: TmdbSize.w185,
                          ),
                          width: constraints.maxWidth - 4,
                        ),
                      ),
                    ),
                    if (on)
                      Positioned(
                        top: 6,
                        right: 6,
                        child: Container(
                          width: 22,
                          height: 22,
                          decoration: BoxDecoration(
                            color: colors.accentFill,
                            shape: BoxShape.circle,
                          ),
                          child: Icon(
                            Symbols.check_rounded,
                            size: 16,
                            color: colors.accentOnFill,
                          ),
                        ),
                      ),
                  ],
                ),
                const SizedBox(height: SolarisSpacing.s1),
                Text(
                  film.title,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: type.labelM,
                ),
                if (year != null)
                  Text(
                    '$year',
                    style: type.labelM.copyWith(
                      color: colors.textTertiary,
                      fontWeight: FontWeight.w400,
                    ),
                  ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

/// A sheet with [FilmSearchPanel] (`id` is the sheet's test id). Single: a tap picks the film
/// and closes the sheet. [multi]: taps select several, [actionLabel] adds them all at once
/// ("Add 3 films"). Returns the films chosen, empty when closed.
Future<List<FilmCardDto>> showFilmSearchSheet(
  BuildContext context, {
  required String id,
  required String title,
  bool multi = false,
  Set<int> already = const {},
  String Function(List<FilmCardDto> chosen)? actionLabel,
}) async {
  final chosen = await showSolarisSheet<List<FilmCardDto>>(
    context: context,
    builder: (sheet) => _SearchSheet(
      id: id,
      title: title,
      multi: multi,
      already: already,
      actionLabel: actionLabel,
    ),
  );
  return chosen ?? const [];
}

class _SearchSheet extends StatefulWidget {
  const _SearchSheet({
    required this.id,
    required this.title,
    required this.multi,
    required this.already,
    this.actionLabel,
  });

  final String id;
  final String title;
  final bool multi;
  final Set<int> already;
  final String Function(List<FilmCardDto> chosen)? actionLabel;

  @override
  State<_SearchSheet> createState() => _SearchSheetState();
}

class _SearchSheetState extends State<_SearchSheet> {
  final _chosen = <int, FilmCardDto>{};

  void _pick(FilmCardDto film) {
    if (!widget.multi) {
      Navigator.of(context).pop([film]);
      return;
    }
    setState(() {
      if (_chosen.remove(film.id) == null) _chosen[film.id] = film;
    });
  }

  @override
  Widget build(BuildContext context) {
    final chosen = _chosen.values.toList();
    return SolarisBottomSheet(
      id: widget.id,
      title: widget.title,
      showClose: !widget.multi,
      // "Add 3 films" stays in sight under any number of results.
      pinActions: widget.multi,
      content: FilmSearchPanel(
        id: widget.id,
        autofocus: true,
        onPick: _pick,
        selected: _chosen.keys.toSet(),
        already: widget.already,
      ),
      actions: [
        if (widget.multi)
          Button.primary(
            id: '${widget.id}.add',
            label: chosen.isEmpty
                ? 'Pick films to add'
                : widget.actionLabel?.call(chosen) ??
                      'Add ${countOf(chosen.length, 'film')}',
            expand: true,
            onPressed: chosen.isEmpty
                ? null
                : () => Navigator.of(context).pop(chosen),
          ),
      ],
    );
  }
}
