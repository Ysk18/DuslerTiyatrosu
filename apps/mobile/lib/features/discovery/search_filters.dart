import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'common.dart';

/// A person picked as a filter.
typedef PickedPerson = ({int id, String name});

/// The search filters (FR-05.2): genres (any of them matches, BG-CAT-04), a year or a range, a
/// director and an actor.
@immutable
class SearchFilters {
  const SearchFilters({
    this.genres = const {},
    this.yearFrom,
    this.yearTo,
    this.director,
    this.actor,
  });

  final Map<int, String> genres;
  final int? yearFrom;
  final int? yearTo;
  final PickedPerson? director;
  final PickedPerson? actor;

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

  String? get yearLabel {
    if (yearFrom == null && yearTo == null) return null;
    if (yearFrom == yearTo) return '$yearFrom';
    if (yearFrom == null) return 'Until $yearTo';
    if (yearTo == null) return 'From $yearFrom';
    return '$yearFrom–$yearTo';
  }

  SearchFilters copyWith({
    Map<int, String>? genres,
    (int?, int?)? years,
    PickedPerson? Function()? director,
    PickedPerson? Function()? actor,
  }) => SearchFilters(
    genres: genres ?? this.genres,
    yearFrom: years == null ? yearFrom : years.$1,
    yearTo: years == null ? yearTo : years.$2,
    director: director == null ? this.director : director(),
    actor: actor == null ? this.actor : actor(),
  );
}

/// The first year films exist in the catalogue.
const firstFilmYear = 1874;

/// What is wrong with a year range, or null.
String? yearProblem(int? from, int? to) {
  final last = DateTime.now().year + 5;
  for (final year in [from, to]) {
    if (year != null && (year < firstFilmYear || year > last)) {
      return 'Use a year between $firstFilmYear and $last.';
    }
  }
  if (from != null && to != null && from > to) {
    return 'The first year must not be after the last.';
  }
  return null;
}

/// How many films some filters give with the search text; `null` while the server does not count
/// them (BG-CAT-03).
typedef FilmCount = Future<int?> Function(SearchFilters filters);

/// M-SEARCH-01 · Filters sheet. Returns the new filters, or null when it is closed. [count] keeps
/// "Show N films" up to date with every change ("Show films" while it is unknown).
Future<SearchFilters?> showSearchFilters(
  BuildContext context, {
  required SearchFilters filters,
  required List<api.GenreDto> genres,
  Future<List<api.GenreDto>> Function()? loadGenres,
  FilmCount? count,
}) => showSolarisSheet<SearchFilters>(
  context: context,
  builder: (_) => _FiltersSheet(
    filters: filters,
    genres: genres,
    loadGenres: loadGenres,
    count: count,
  ),
);

class _FiltersSheet extends StatefulWidget {
  const _FiltersSheet({
    required this.filters,
    required this.genres,
    this.loadGenres,
    this.count,
  });

  final SearchFilters filters;
  final List<api.GenreDto> genres;

  /// Reads the genres when the screen has none yet.
  final Future<List<api.GenreDto>> Function()? loadGenres;
  final FilmCount? count;

  @override
  State<_FiltersSheet> createState() => _FiltersSheetState();
}

enum _YearMode { single, range }

class _FiltersSheetState extends State<_FiltersSheet> {
  static const id = ScreenIds.searchFilters;

  /// The genres shown before "Show all genres" (M-SEARCH-01).
  static const _fewGenres = 8;

  late Map<int, String> _genres = {...widget.filters.genres};
  late List<api.GenreDto> _offered = widget.genres;
  bool _allGenres = false;
  bool _genresFailed = false;
  late _YearMode _mode =
      widget.filters.yearFrom != null &&
          widget.filters.yearFrom == widget.filters.yearTo
      ? _YearMode.single
      : _YearMode.range;
  late final _from = TextEditingController(
    text: widget.filters.yearFrom?.toString() ?? '',
  );
  late final _to = TextEditingController(
    text: widget.filters.yearTo?.toString() ?? '',
  );
  late PickedPerson? _director = widget.filters.director;
  late PickedPerson? _actor = widget.filters.actor;
  String? _yearError;

  /// The server's count for the filters as they stand; `null` while unknown.
  int? _total;
  Timer? _counting;
  int _countAsked = 0;

  @override
  void initState() {
    super.initState();
    if (_offered.isEmpty) unawaited(_loadGenres());
    _recount();
  }

  Future<void> _loadGenres() async {
    if (_genresFailed) super.setState(() => _genresFailed = false);
    final genres = await widget.loadGenres?.call() ?? const [];
    if (!mounted) return;
    super.setState(() {
      _offered = genres;
      _genresFailed = genres.isEmpty;
    });
  }

  @override
  void setState(VoidCallback change) {
    super.setState(change);
    _recount();
  }

  /// Asks for the count 300 ms after the last change, for valid filters only.
  void _recount() {
    final count = widget.count;
    if (count == null) return;
    _counting?.cancel();
    final asked = ++_countAsked;
    final years = _years;
    if (yearProblem(years.$1, years.$2) != null) return;
    final filters = _current(years);
    _counting = Timer(const Duration(milliseconds: 300), () async {
      final total = await count(filters);
      if (mounted && asked == _countAsked && total != _total) {
        super.setState(() => _total = total);
      }
    });
  }

  SearchFilters _current((int?, int?) years) => SearchFilters(
    genres: _genres,
    yearFrom: years.$1,
    yearTo: years.$2,
    director: _director,
    actor: _actor,
  );

  @override
  void dispose() {
    _counting?.cancel();
    _from.dispose();
    _to.dispose();
    super.dispose();
  }

  (int?, int?) get _years {
    final from = int.tryParse(_from.text.trim());
    if (_mode == _YearMode.single) return (from, from);
    return (from, int.tryParse(_to.text.trim()));
  }

  void _clear() => setState(() {
    _genres = {};
    _from.clear();
    _to.clear();
    _director = null;
    _actor = null;
    _yearError = null;
  });

  void _show() {
    final years = _years;
    final problem = yearProblem(years.$1, years.$2);
    if (problem != null) {
      setState(() => _yearError = problem);
      return;
    }
    Navigator.of(context).pop(_current(years));
  }

  @override
  Widget build(BuildContext context) {
    final type = context.type;
    final colors = context.colors;
    // Four digits at most, without the field's 'n / 4' counter (RR-083).
    final digits = [
      FilteringTextInputFormatter.digitsOnly,
      LengthLimitingTextInputFormatter(4),
    ];
    return SolarisBottomSheet(
      id: id,
      title: 'Filters',
      titleTrailing: TextAction(
        id: '$id.clear',
        label: 'Clear all',
        onTap: _clear,
      ),
      pinActions: true,
      content: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          const Eyebrow('Genre · any of'),
          const SizedBox(height: SolarisSpacing.s2),
          Wrap(
            spacing: SolarisSpacing.s2,
            runSpacing: SolarisSpacing.s2,
            children: [
              for (final (index, genre) in _offered.indexed)
                if (_allGenres ||
                    index < _fewGenres ||
                    _genres.containsKey(genre.id))
                  SolarisChip(
                    id: '$id.genre.${genre.id}',
                    label: genre.name,
                    selected: _genres.containsKey(genre.id),
                    onTap: () => setState(() {
                      _genres = {..._genres};
                      if (_genres.remove(genre.id) == null) {
                        _genres[genre.id] = genre.name;
                      }
                    }),
                  ),
            ],
          ),
          if (_genresFailed)
            ErrorState(
              id: '$id.genres.error',
              inline: true,
              onRetry: () => unawaited(_loadGenres()),
            ),
          if (!_allGenres && _offered.length > _fewGenres)
            Align(
              alignment: Alignment.centerLeft,
              child: TextAction(
                id: '$id.all-genres',
                label: 'Show all genres',
                onTap: () => super.setState(() => _allGenres = true),
              ),
            ),
          const SizedBox(height: SolarisSpacing.s5),
          const Eyebrow('Release year'),
          const SizedBox(height: SolarisSpacing.s2),
          Row(
            children: [
              Expanded(
                child: Segmented<_YearMode>(
                  id: '$id.year-mode',
                  label: 'Release year',
                  value: _mode,
                  options: const [
                    SegmentedOption(
                      value: _YearMode.single,
                      label: 'Single year',
                    ),
                    SegmentedOption(value: _YearMode.range, label: 'Range'),
                  ],
                  onChanged: (mode) => setState(() {
                    _mode = mode;
                    _yearError = null;
                  }),
                ),
              ),
            ],
          ),
          const SizedBox(height: SolarisSpacing.s3),
          Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Expanded(
                child: SolarisTextField(
                  id: '$id.year-from',
                  label: _mode == _YearMode.single ? 'Year' : 'From',
                  controller: _from,
                  hint: _mode == _YearMode.single
                      ? 'Any year'
                      : '$firstFilmYear',
                  keyboardType: TextInputType.number,
                  inputFormatters: digits,
                  onChanged: (_) => setState(() => _yearError = null),
                ),
              ),
              if (_mode == _YearMode.range) ...[
                const SizedBox(width: SolarisSpacing.s3),
                Expanded(
                  child: SolarisTextField(
                    id: '$id.year-to',
                    label: 'To',
                    controller: _to,
                    hint: '${DateTime.now().year}',
                    keyboardType: TextInputType.number,
                    inputFormatters: digits,
                    onChanged: (_) => setState(() => _yearError = null),
                  ),
                ),
              ],
            ],
          ),
          if (_yearError != null)
            Padding(
              padding: const EdgeInsets.only(top: SolarisSpacing.s2),
              child: Semantics(
                liveRegion: true,
                child: Text(
                  _yearError!,
                  style: type.bodyM.copyWith(color: colors.dangerText),
                ),
              ),
            ),
          const SizedBox(height: SolarisSpacing.s5),
          _PersonPicker(
            id: '$id.director',
            role: 'director',
            label: 'Director',
            hint: 'Any director',
            picked: _director,
            onPicked: (person) => setState(() => _director = person),
          ),
          const SizedBox(height: SolarisSpacing.s4),
          _PersonPicker(
            id: '$id.actor',
            role: 'actor',
            label: 'Actor',
            hint: 'Any actor',
            picked: _actor,
            onPicked: (person) => setState(() => _actor = person),
          ),
        ],
      ),
      actions: [
        Button(
          id: '$id.show',
          label: switch (_total) {
            null => 'Show films',
            1 => 'Show 1 film',
            final total => 'Show ${thousands(total)} films',
          },
          expand: true,
          onPressed: _show,
        ),
      ],
    );
  }
}

/// A typed person search that picks one person, shown as a removable chip. [role] asks only for
/// people with such a credit (`director` or `actor`, BG-CAT-05, UI-047).
class _PersonPicker extends StatefulWidget {
  const _PersonPicker({
    required this.id,
    required this.role,
    required this.label,
    required this.hint,
    required this.picked,
    required this.onPicked,
  });

  final String id;
  final String role;
  final String label;
  final String hint;
  final PickedPerson? picked;
  final ValueChanged<PickedPerson?> onPicked;

  @override
  State<_PersonPicker> createState() => _PersonPickerState();
}

class _PersonPickerState extends State<_PersonPicker> {
  final _text = TextEditingController();
  Timer? _debounce;
  List<api.PersonCardDto> _options = const [];
  int _asked = 0;

  @override
  void dispose() {
    _debounce?.cancel();
    _text.dispose();
    super.dispose();
  }

  void _changed(String value) {
    _debounce?.cancel();
    final q = value.trim();
    if (q.isEmpty) {
      setState(() => _options = const []);
      return;
    }
    _debounce = Timer(const Duration(milliseconds: 300), () async {
      final asked = ++_asked;
      try {
        final people = await AppScope.of(context).api.catalog
            .searchPeople(q: q, role: widget.role);
        if (mounted && asked == _asked) {
          setState(() => _options = people.take(5).toList());
          _showOptions();
        }
      } on Object {
        if (mounted && asked == _asked) setState(() => _options = const []);
      }
    });
  }

  /// The suggestions open under the field; scroll the sheet so the last one sits above the
  /// keyboard (UI-186). Flutter only keeps the focused field itself in view.
  final _lastOption = GlobalKey();

  void _showOptions() {
    if (_options.isEmpty) return;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      final last = _lastOption.currentContext;
      if (last == null || !mounted) return;
      unawaited(
        Scrollable.ensureVisible(
          last,
          alignment: 1,
          duration: context.motion(const Duration(milliseconds: 200)),
          alignmentPolicy: ScrollPositionAlignmentPolicy.keepVisibleAtEnd,
        ),
      );
    });
  }

  @override
  Widget build(BuildContext context) {
    final picked = widget.picked;
    if (picked != null) {
      return Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Eyebrow(widget.label),
          const SizedBox(height: SolarisSpacing.s2),
          SolarisChip(
            id: '${widget.id}.picked',
            label: picked.name,
            kind: ChipKind.removable,
            selected: true,
            onTap: () => widget.onPicked(null),
          ),
        ],
      );
    }
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        SolarisTextField(
          id: widget.id,
          label: widget.label,
          hint: widget.hint,
          kind: TextFieldKind.search,
          controller: _text,
          maxLength: 100,
          onChanged: _changed,
        ),
        for (final (index, person) in _options.indexed)
          TestId(
            '${widget.id}.option.${person.id}',
            child: KeyedSubtree(
              key: index == _options.length - 1 ? _lastOption : null,
              child: ListTile(
                contentPadding: EdgeInsets.zero,
                minTileHeight: SolarisSize.touchMin,
                leading: Avatar(
                  name: person.name,
                  photoUrl: tmdbImage(person.profilePath, size: TmdbSize.w185),
                  size: SolarisSize.avatarS,
                ),
                title: Text(person.name),
                subtitle: person.knownForDepartment == null
                    ? null
                    : Text(person.knownForDepartment!),
                onTap: () {
                  _text.clear();
                  setState(() => _options = const []);
                  widget.onPicked((id: person.id, name: person.name));
                },
              ),
            ),
          ),
      ],
    );
  }
}
