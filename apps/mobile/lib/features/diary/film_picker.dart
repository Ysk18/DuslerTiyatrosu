import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../core/test_id.dart';

/// `Title · Year`, as the web names a film result.
String filmLabel(FilmCardDto film) => film.releaseYear == null
    ? film.title
    : '${film.title} · ${film.releaseYear}';

/// A film search field with its results (catalog's `GET /api/films?q=`), searching once typing
/// pauses, like the web's `FilmSearch`. The mobile film page is not built yet, so the log screen
/// picks its film here. Results carry `<idPrefix>.result-<film id>`.
class FilmPicker extends StatefulWidget {
  const FilmPicker({super.key, required this.idPrefix, required this.onPick});

  final String idPrefix;
  final ValueChanged<FilmCardDto> onPick;

  /// How long typing must pause before a search.
  static const debounce = Duration(milliseconds: 250);

  /// The longest title search the catalog takes.
  static const maxQuery = 100;

  /// At most this many results are shown.
  static const shown = 8;

  @override
  State<FilmPicker> createState() => _FilmPickerState();
}

class _FilmPickerState extends State<FilmPicker> {
  Timer? _timer;
  CancelToken? _cancel;
  String _query = '';
  List<FilmCardDto>? _results;
  bool _failed = false;

  @override
  void dispose() {
    _timer?.cancel();
    _cancel?.cancel();
    super.dispose();
  }

  void _changed(String text) {
    _timer?.cancel();
    _cancel?.cancel();
    final query = text.trim();
    setState(() {
      _query = query;
      _results = null;
      _failed = false;
    });
    if (query.isEmpty) return;
    _timer = Timer(FilmPicker.debounce, () => _search(query));
  }

  Future<void> _search(String query) async {
    final cancel = CancelToken();
    _cancel = cancel;
    try {
      final page = await AppScope.of(context).api.catalog
          .searchFilms(q: query, cancelToken: cancel);
      if (!mounted || query != _query) return;
      setState(() => _results = page.films.take(FilmPicker.shown).toList());
    } on DioException {
      // An answer for an older query was cancelled; only the current one counts.
      if (!mounted || cancel.isCancelled || query != _query) return;
      setState(() => _failed = true);
    }
  }

  @override
  Widget build(BuildContext context) {
    final results = _results;
    final theme = Theme.of(context);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        TestId(
          '${widget.idPrefix}.search',
          child: TextField(
            autofocus: true,
            textInputAction: TextInputAction.search,
            decoration: const InputDecoration(
              labelText: 'Film',
              hintText: 'Search films',
              prefixIcon: Icon(Icons.search),
            ),
            inputFormatters: [
              LengthLimitingTextInputFormatter(FilmPicker.maxQuery),
            ],
            onChanged: _changed,
          ),
        ),
        if (_failed)
          Text(
            "Couldn't search. Check your connection and try again.",
            style: theme.textTheme.bodyMedium?.copyWith(
              color: theme.colorScheme.error,
            ),
          )
        else if (results != null && results.isEmpty)
          Text('No films match "$_query".', style: theme.textTheme.bodyMedium)
        else if (results != null)
          for (final film in results)
            TestId(
              '${widget.idPrefix}.result-${film.id}',
              child: ListTile(
                title: Text(filmLabel(film)),
                onTap: () => widget.onPick(film),
              ),
            ),
      ],
    );
  }
}
