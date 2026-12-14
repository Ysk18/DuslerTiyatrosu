import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';

/// How long typing must pause before a search is sent.
const typingPause = Duration(milliseconds: 300);

/// TMDB's department as the screens name it: `Directing` → Director, `Acting` → Actor.
String roleOf(PersonCardDto person) => switch (person.knownForDepartment) {
  'Directing' => 'Director',
  'Acting' => 'Actor',
  final other => other ?? '',
};

/// The filters of a search (FR-05.6). Genres must all match.
@immutable
class SearchFilters {
  const SearchFilters({
    this.genres = const {},
    this.yearFrom,
    this.yearTo,
    this.director,
    this.actor,
  });

  /// Genre id → name, in the order they were picked.
  final Map<int, String> genres;
  final int? yearFrom;
  final int? yearTo;
  final PersonCardDto? director;
  final PersonCardDto? actor;

  static const none = SearchFilters();

  bool get isEmpty =>
      genres.isEmpty &&
      yearFrom == null &&
      yearTo == null &&
      director == null &&
      actor == null;

  int get count =>
      genres.length +
      (yearFrom != null || yearTo != null ? 1 : 0) +
      (director != null ? 1 : 0) +
      (actor != null ? 1 : 0);

  /// The `genre` parameter: the ids, comma-separated.
  String? get genreParam => genres.isEmpty ? null : genres.keys.join(',');

  /// `2000–2020`, `2000–` or `–2020`; `null` without years.
  String? get yearsLabel => yearFrom == null && yearTo == null
      ? null
      : '${yearFrom ?? ''}–${yearTo ?? ''}';

  SearchFilters copyWith({
    Map<int, String>? genres,
    int? Function()? yearFrom,
    int? Function()? yearTo,
    PersonCardDto? Function()? director,
    PersonCardDto? Function()? actor,
  }) => SearchFilters(
    genres: genres ?? this.genres,
    yearFrom: yearFrom == null ? this.yearFrom : yearFrom(),
    yearTo: yearTo == null ? this.yearTo : yearTo(),
    director: director == null ? this.director : director(),
    actor: actor == null ? this.actor : actor(),
  );
}

/// Opens M-SEARCH-01 over the search; resolves to the new filters, or `null` when dismissed.
Future<SearchFilters?> showSearchFilters(
  BuildContext context,
  SearchFilters current,
) => showModalBottomSheet<SearchFilters>(
  context: context,
  isScrollControlled: true,
  useSafeArea: true,
  builder: (context) => FiltersSheet(initial: current),
);

/// M-SEARCH-01: the filters sheet. Genres (all of), release years, director and actor.
class FiltersSheet extends StatefulWidget {
  const FiltersSheet({super.key, required this.initial});

  final SearchFilters initial;

  @override
  State<FiltersSheet> createState() => _FiltersSheetState();
}

class _FiltersSheetState extends State<FiltersSheet> {
  late SearchFilters _filters = widget.initial;
  List<GenreDto> _genres = const [];
  late final _from = TextEditingController(
    text: widget.initial.yearFrom?.toString() ?? '',
  );
  late final _to = TextEditingController(
    text: widget.initial.yearTo?.toString() ?? '',
  );

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_genres.isEmpty) _loadGenres();
  }

  Future<void> _loadGenres() async {
    try {
      final genres = await AppScope.of(context).api.catalog.genres();
      if (mounted) setState(() => _genres = genres);
    } on DioException {
      // The other filters still work; the genres show once the sheet is opened again.
    }
  }

  @override
  void dispose() {
    _from.dispose();
    _to.dispose();
    super.dispose();
  }

  int? _year(String text) =>
      RegExp(r'^\d{4}$').hasMatch(text.trim()) ? int.parse(text.trim()) : null;

  void _toggle(GenreDto genre) {
    final next = Map<int, String>.of(_filters.genres);
    if (next.remove(genre.id) == null) next[genre.id] = genre.name;
    setState(() => _filters = _filters.copyWith(genres: next));
  }

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final label = SolarisText.monoS.copyWith(color: palette.textSecondary);
    return TestId(
      ScreenIds.searchFilters,
      child: Padding(
        padding: EdgeInsets.only(
          bottom: MediaQuery.viewInsetsOf(context).bottom,
        ),
        child: ListView(
          shrinkWrap: true,
          padding: const EdgeInsets.all(SolarisSpacing.s4),
          children: [
            Row(
              children: [
                Expanded(
                  child: Text(
                    'FILTERS',
                    style: SolarisText.displayS.copyWith(
                      color: palette.textPrimary,
                    ),
                  ),
                ),
                TextButton(
                  onPressed: () {
                    _from.clear();
                    _to.clear();
                    setState(() => _filters = SearchFilters.none);
                  },
                  child: const Text('Clear all'),
                ),
              ],
            ),
            const SizedBox(height: SolarisSpacing.s3),
            Text('Genres · all of', style: label),
            const SizedBox(height: SolarisSpacing.s2),
            Wrap(
              spacing: SolarisSpacing.s2,
              runSpacing: SolarisSpacing.s2,
              children: [
                for (final genre in _genres)
                  FilterChip(
                    label: Text(genre.name),
                    selected: _filters.genres.containsKey(genre.id),
                    onSelected: (_) => _toggle(genre),
                  ),
              ],
            ),
            const SizedBox(height: SolarisSpacing.s4),
            Text('Release year', style: label),
            const SizedBox(height: SolarisSpacing.s2),
            Row(
              children: [
                Expanded(
                  child: TestId(
                    '${ScreenIds.searchFilters}.year-from',
                    child: TextField(
                      controller: _from,
                      keyboardType: TextInputType.number,
                      maxLength: 4,
                      decoration: const InputDecoration(
                        labelText: 'From',
                        counterText: '',
                      ),
                    ),
                  ),
                ),
                const SizedBox(width: SolarisSpacing.s3),
                Expanded(
                  child: TestId(
                    '${ScreenIds.searchFilters}.year-to',
                    child: TextField(
                      controller: _to,
                      keyboardType: TextInputType.number,
                      maxLength: 4,
                      decoration: const InputDecoration(
                        labelText: 'To',
                        counterText: '',
                      ),
                    ),
                  ),
                ),
              ],
            ),
            const SizedBox(height: SolarisSpacing.s4),
            _PersonPicker(
              id: 'director',
              label: 'Director',
              chosen: _filters.director,
              onChanged: (person) => setState(
                () => _filters = _filters.copyWith(director: () => person),
              ),
            ),
            const SizedBox(height: SolarisSpacing.s4),
            _PersonPicker(
              id: 'actor',
              label: 'Actor',
              chosen: _filters.actor,
              onChanged: (person) => setState(
                () => _filters = _filters.copyWith(actor: () => person),
              ),
            ),
            const SizedBox(height: SolarisSpacing.s6),
            TestId(
              '${ScreenIds.searchFilters}.show',
              child: FilledButton(
                onPressed: () => Navigator.of(context).pop(
                  _filters.copyWith(
                    yearFrom: () => _year(_from.text),
                    yearTo: () => _year(_to.text),
                  ),
                ),
                child: const Text('Show films'),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

/// A director or actor, found by name (`GET /api/people`).
class _PersonPicker extends StatefulWidget {
  const _PersonPicker({
    required this.id,
    required this.label,
    required this.chosen,
    required this.onChanged,
  });

  final String id;
  final String label;
  final PersonCardDto? chosen;
  final ValueChanged<PersonCardDto?> onChanged;

  @override
  State<_PersonPicker> createState() => _PersonPickerState();
}

class _PersonPickerState extends State<_PersonPicker> {
  final _text = TextEditingController();
  Timer? _pause;
  List<PersonCardDto> _found = const [];
  int _request = 0;

  @override
  void dispose() {
    _pause?.cancel();
    _text.dispose();
    super.dispose();
  }

  void _changed(String text) {
    _pause?.cancel();
    final query = text.trim();
    if (query.isEmpty) {
      setState(() => _found = const []);
      return;
    }
    _pause = Timer(typingPause, () => _search(query));
  }

  Future<void> _search(String query) async {
    final request = ++_request;
    try {
      final people = await AppScope.of(context).api.catalog
          .searchPeople(q: query);
      if (mounted && request == _request) setState(() => _found = people);
    } on DioException {
      if (mounted && request == _request) setState(() => _found = const []);
    }
  }

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final chosen = widget.chosen;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Text(
          widget.label,
          style: SolarisText.monoS.copyWith(color: palette.textSecondary),
        ),
        const SizedBox(height: SolarisSpacing.s2),
        if (chosen != null)
          Align(
            alignment: Alignment.centerLeft,
            child: InputChip(
              label: Text(chosen.name),
              deleteIcon: const Icon(Icons.close),
              onDeleted: () => widget.onChanged(null),
            ),
          )
        else ...[
          TestId(
            '${ScreenIds.searchFilters}.${widget.id}',
            child: TextField(
              controller: _text,
              onChanged: _changed,
              decoration: InputDecoration(
                hintText: 'Search ${widget.label.toLowerCase()}s',
                prefixIcon: const Icon(Icons.search),
              ),
            ),
          ),
          for (final person in _found.take(6))
            ListTile(
              title: Text(person.name),
              subtitle: Text(roleOf(person)),
              onTap: () {
                _text.clear();
                setState(() => _found = const []);
                widget.onChanged(person);
              },
            ),
        ],
      ],
    );
  }
}
