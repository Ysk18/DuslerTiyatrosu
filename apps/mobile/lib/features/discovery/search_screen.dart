import 'dart:async';

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/connection.dart';
import '../../app/data_changes.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../app/shell_actions.dart';
import '../../core/test_id.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'common.dart';
import 'film_states.dart';
import 'search_filters.dart';

enum _View { grid, list }

/// M-SEARCH-02 · Search, the Search tab (FR-05.1, FR-05.2): one field for films and people,
/// results while typing, the filters sheet (M-SEARCH-01) and the active filters as removable
/// chips, grid or list. Coming Soon opens from the app bar.
///
/// The count line reads the server's `total` (BG-CAT-03; the shown count while it is 0, the
/// contract placeholder), list rows say "2023 · {first director}" (BG-CAT-02), several genres
/// match any of them (BG-CAT-04, UI-117), and my watched marks come from one call per page of
/// results (BG-PROF-09). The design has no sort menu on the phone, so `sort` stays the default.
class SearchScreen extends StatefulWidget {
  const SearchScreen({super.key, this.query});

  /// `?q=` of the address.
  final String? query;

  @override
  State<SearchScreen> createState() => _SearchScreenState();
}

class _SearchScreenState extends State<SearchScreen>
    with OnReconnect<SearchScreen>, OnDataChange<SearchScreen> {
  static const id = ScreenIds.search;

  late final _text = TextEditingController(text: widget.query ?? '');
  Timer? _debounce;
  SearchFilters _filters = const SearchFilters();
  List<api.GenreDto> _genres = const [];
  _View _view = _View.list;

  int _asked = 0;
  bool _loading = false;
  Object? _error;
  List<api.PersonCardDto> _people = const [];
  final List<api.FilmCardDto> _films = [];
  int _page = 0;
  bool _hasMore = false;
  bool _loadingMore = false;
  bool _started = false;

  /// Films of the whole query, counted by the server; 0 until it counts them.
  int _total = 0;

  late final _states = FilmStates((ids) => _api.profile.filmStates(ids: ids));

  String get _q => _text.text.trim();
  bool get _idle => _q.isEmpty && _filters.isEmpty;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_started) return;
    _started = true;
    unawaited(_loadGenres());
    if (!_idle) unawaited(_search());
  }

  @override
  void didUpdateWidget(SearchScreen old) {
    super.didUpdateWidget(old);
    if (widget.query != old.query && widget.query != null) {
      _text.text = widget.query!;
      unawaited(_search());
    }
  }

  @override
  void initState() {
    super.initState();
    _states.addListener(_statesChanged);
  }

  void _statesChanged() => setState(() {});

  @override
  void onReconnect() {
    if (_genres.isEmpty) unawaited(_loadGenres());
    if (_error != null) {
      unawaited(_search());
    } else {
      unawaited(_states.refresh());
    }
  }

  /// A film logged or rated on its page, opened from here.
  @override
  void onDataChanged(Set<DataChange> changes) {
    if (changes.any((change) => change.kind == DataKind.film)) {
      unawaited(_states.refresh());
    }
  }

  @override
  void dispose() {
    _debounce?.cancel();
    _states.dispose();
    _text.dispose();
    super.dispose();
  }

  api.SolarisApi get _api => AppScope.of(context).api;

  Future<List<api.GenreDto>> _loadGenres() async {
    try {
      final genres = await _api.catalog.genres();
      if (mounted) setState(() => _genres = genres);
      return genres;
    } on Object {
      return const []; // The filters sheet says so and offers Try again.
    }
  }

  void _typed(String _) {
    _debounce?.cancel();
    // Loading from the first letter on: nothing was looked for yet, so nothing is "not found".
    setState(() {
      _asked++;
      _loading = !_idle;
      _loadingMore = false;
      _error = null;
    });
    _debounce = Timer(const Duration(milliseconds: 300), () {
      unawaited(_search());
    });
  }

  Future<api.FilmCardsDto> _filmsPage(int page, [SearchFilters? filters]) {
    final chosen = filters ?? _filters;
    return _api.catalog.searchFilms(
      q: _q.isEmpty ? null : _q,
      genre: chosen.genres.isEmpty ? null : chosen.genres.keys.join(','),
      // Several genre chips mean "any of them" (BG-CAT-04, UI-117).
      genreMatch: chosen.genres.length > 1 ? 'any' : null,
      yearFrom: chosen.yearFrom,
      yearTo: chosen.yearTo,
      director: chosen.director?.id,
      actor: chosen.actor?.id,
      page: page,
    );
  }

  /// "Show N films" in the filters sheet: the server's total for [filters], `null` while it
  /// does not count them (or the count fails).
  Future<int?> _countFor(SearchFilters filters) async {
    if (_q.isEmpty && filters.isEmpty) return null;
    try {
      final page = await _filmsPage(1, filters);
      return page.total > 0 ? page.total : null;
    } on Object {
      return null;
    }
  }

  Future<void> _search() async {
    final asked = ++_asked;
    if (_idle) {
      setState(() {
        _loading = false;
        _loadingMore = false;
        _error = null;
        _films.clear();
        _people = const [];
      });
      return;
    }
    setState(() {
      _loading = true;
      // A next page of the search before is dropped (its answer is not for this one).
      _loadingMore = false;
      _error = null;
    });
    try {
      final q = _q;
      final results = await Future.wait([
        _filmsPage(1),
        if (q.isNotEmpty)
          _api.catalog
              .searchPeople(q: q)
              .catchError((Object _) => <api.PersonCardDto>[]),
      ]);
      if (!mounted || asked != _asked) return;
      final films = results.first as api.FilmCardsDto;
      setState(() {
        _films
          ..clear()
          ..addAll(films.films);
        _page = films.page;
        _hasMore = films.hasMore;
        _total = films.total;
        _people = results.length > 1
            ? (results[1] as List<api.PersonCardDto>)
            : const [];
        _loading = false;
      });
      unawaited(_states.want(films.films.map((film) => film.id)));
    } on Object catch (error) {
      if (!mounted || asked != _asked) return;
      setState(() {
        _error = error;
        _loading = false;
      });
    }
  }

  Future<void> _more() async {
    if (!_hasMore || _loadingMore) return;
    final asked = _asked;
    setState(() => _loadingMore = true);
    try {
      final next = await _filmsPage(_page + 1);
      if (!mounted || asked != _asked) return;
      setState(() {
        _films.addAll(next.films);
        _page = next.page;
        _hasMore = next.hasMore;
        _total = next.total;
        _loadingMore = false;
      });
      unawaited(_states.want(next.films.map((film) => film.id)));
    } on Object {
      if (!mounted || asked != _asked) return;
      setState(() => _loadingMore = false);
      showToast(
        context,
        "Couldn't load more. Try again.",
        kind: ToastKind.error,
      );
    }
  }

  Future<void> _openFilters() async {
    // Else the field takes the focus back when the sheet closes and the keyboard opens again.
    FocusManager.instance.primaryFocus?.unfocus();
    final next = await showSearchFilters(
      context,
      filters: _filters,
      genres: _genres,
      loadGenres: _loadGenres,
      count: _countFor,
    );
    if (next == null || !mounted) return;
    setState(() => _filters = next);
    unawaited(_search());
  }

  void _setFilters(SearchFilters filters) {
    setState(() => _filters = filters);
    unawaited(_search());
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final count = _filters.count;
    return SolarisScaffold(
      id: id,
      appBar: SolarisAppBar(
        title: 'Search',
        leading: AppBarLeading.none,
        actions: [
          AppBarAction(
            id: '$id.coming-soon',
            icon: Symbols.event_upcoming_rounded,
            label: 'Coming soon',
            onPressed: () => unawaited(context.push(Paths.soon)),
          ),
          NotificationsBell(screenId: id),
        ],
      ),
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            crossAxisAlignment: CrossAxisAlignment.end,
            children: [
              Expanded(
                child: SolarisTextField(
                  id: '$id.field',
                  label: 'Films and people',
                  hint: 'Search films and people',
                  kind: TextFieldKind.search,
                  controller: _text,
                  maxLength: 200,
                  // Ready to type when Search opens without a query (UI-055).
                  autofocus: widget.query == null || widget.query!.isEmpty,
                  textInputAction: TextInputAction.search,
                  onChanged: _typed,
                  onSubmitted: (_) {
                    _debounce?.cancel();
                    unawaited(_search());
                  },
                ),
              ),
              const SizedBox(width: SolarisSpacing.s2),
              Badge(
                isLabelVisible: count > 0,
                // The button already says 'Filters, n on' (UI-185).
                label: ExcludeSemantics(child: Text('$count')),
                backgroundColor: colors.accentFill,
                textColor: colors.accentOnFill,
                child: TestId(
                  '$id.filters',
                  child: IconButton(
                    tooltip: count == 0 ? 'Filters' : 'Filters, $count on',
                    style: IconButton.styleFrom(
                      backgroundColor: count == 0
                          ? colors.surface1
                          : colors.accentContainer,
                      minimumSize: const Size.square(52),
                      shape: RoundedRectangleBorder(
                        borderRadius: BorderRadius.circular(SolarisRadius.m),
                      ),
                    ),
                    onPressed: () => unawaited(_openFilters()),
                    icon: Icon(Symbols.tune_rounded, color: colors.textPrimary),
                  ),
                ),
              ),
            ],
          ),
          if (!_filters.isEmpty) ...[
            const SizedBox(height: SolarisSpacing.s3),
            _ActiveChips(filters: _filters, onChanged: _setFilters),
          ],
          const SizedBox(height: SolarisSpacing.s4),
          ..._results(),
        ],
      ),
    );
  }

  List<Widget> _results() {
    final colors = context.colors;
    final type = context.type;
    if (_idle) return [_Start(genres: _genres, onGenre: _pickGenre)];
    final error = _error;
    if (error != null) {
      return [
        ErrorState(
          id: '$id.error',
          title: "Couldn't load results",
          text: failureText(error, 'Check your connection and try again.'),
          onRetry: () => unawaited(_search()),
        ),
      ];
    }
    if (_loading) {
      return const [Skeleton.row(), Skeleton.row(), Skeleton.row()];
    }
    final noFilms = _films.isEmpty;
    return [
      if (_people.isNotEmpty) ...[
        const SectionTitle('People'),
        SizedBox(
          height: 128,
          child: ListView.separated(
            scrollDirection: Axis.horizontal,
            itemCount: _people.length,
            separatorBuilder: (_, _) =>
                const SizedBox(width: SolarisSpacing.s3),
            itemBuilder: (context, index) {
              final person = _people[index];
              return PersonLink(
                id: '$id.person.${person.id}',
                personId: person.id,
                name: person.name,
                child: SizedBox(
                  width: 88,
                  child: Column(
                    children: [
                      Avatar(
                        name: person.name,
                        photoUrl: tmdbImage(
                          person.profilePath,
                          size: TmdbSize.w185,
                        ),
                        size: 72,
                      ),
                      const SizedBox(height: SolarisSpacing.s2),
                      Text(
                        person.name,
                        maxLines: 2,
                        textAlign: TextAlign.center,
                        overflow: TextOverflow.ellipsis,
                        style: type.labelM.copyWith(color: colors.textPrimary),
                      ),
                    ],
                  ),
                ),
              );
            },
          ),
        ),
        const SizedBox(height: SolarisSpacing.s4),
      ],
      if (noFilms && _filters.isEmpty && _people.isEmpty)
        EmptyState(
          id: '$id.no-results',
          icon: Symbols.search_off_rounded,
          title: 'Nothing for “$_q”',
          text: 'Check the spelling, or try a shorter title or a name.',
        )
      else if (noFilms && !_filters.isEmpty)
        EmptyState(
          id: '$id.no-film-matches',
          icon: Symbols.filter_alt_off_rounded,
          title: 'No films match',
          text: 'Try fewer filters.',
          actionLabel: 'Clear filters',
          onAction: () => _setFilters(const SearchFilters()),
        )
      else if (!noFilms) ...[
        Row(
          children: [
            Expanded(child: TestId('$id.count', child: Eyebrow(_countLine()))),
            SizedBox(
              width: 136,
              child: Segmented<_View>(
                id: '$id.view',
                label: 'View',
                value: _view,
                options: const [
                  SegmentedOption(
                    value: _View.grid,
                    label: 'Grid',
                    icon: Symbols.grid_view_rounded,
                  ),
                  SegmentedOption(
                    value: _View.list,
                    label: 'List',
                    icon: Symbols.view_list_rounded,
                  ),
                ],
                onChanged: (view) => setState(() => _view = view),
              ),
            ),
          ],
        ),
        const SizedBox(height: SolarisSpacing.s3),
        const SectionTitle('Films'),
        if (_view == _View.grid)
          LayoutBuilder(
            builder: (context, constraints) {
              const gap = SolarisSpacing.s3;
              final width = (constraints.maxWidth - 2 * gap) / 3;
              return Wrap(
                spacing: gap,
                runSpacing: SolarisSpacing.s4,
                children: [
                  for (final film in _films)
                    SizedBox(
                      width: width,
                      child: PosterCard(
                        id: '$id.film.${film.id}',
                        filmId: film.id,
                        title: film.title,
                        year: film.releaseYear,
                        posterUrl: tmdbImage(film.posterPath),
                        size: PosterSize.grid,
                        caption: true,
                        watched: _states[film.id]?.watched ?? false,
                        myRating: _states[film.id]?.rating?.toDouble(),
                      ),
                    ),
                ],
              );
            },
          )
        else
          for (final film in _films)
            _FilmRow(film: film, state: _states[film.id]),
        const SizedBox(height: SolarisSpacing.s4),
        if (_hasMore)
          _loadingMore
              ? const Skeleton.row()
              : Button(
                  id: '$id.load-more',
                  variant: ButtonVariant.secondary,
                  label: 'Load more',
                  onPressed: () => unawaited(_more()),
                ),
      ],
      const Attribution(id: '$id.attribution'),
    ];
  }

  /// "1,284 films" from the server's total (BG-CAT-03); "20+ films" from what is shown while
  /// the server does not count them (0, the contract placeholder, or less than shown).
  String _countLine() {
    if (_total > 0 && _total >= _films.length) {
      return '${thousands(_total)} ${_total == 1 ? 'film' : 'films'}';
    }
    return '${_films.length}${_hasMore ? '+' : ''} '
        '${_films.length == 1 && !_hasMore ? 'film' : 'films'}';
  }

  void _pickGenre(api.GenreDto genre) =>
      _setFilters(_filters.copyWith(genres: {genre.id: genre.name}));
}

/// The active filters as removable chips, with Clear all.
class _ActiveChips extends StatelessWidget {
  const _ActiveChips({required this.filters, required this.onChanged});

  final SearchFilters filters;
  final ValueChanged<SearchFilters> onChanged;

  @override
  Widget build(BuildContext context) {
    const id = ScreenIds.search;
    final year = filters.yearLabel;
    return Wrap(
      spacing: SolarisSpacing.s2,
      runSpacing: SolarisSpacing.s2,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: [
        for (final MapEntry(key: genre, value: name) in filters.genres.entries)
          SolarisChip(
            id: '$id.chip.genre-$genre',
            label: name,
            kind: ChipKind.removable,
            selected: true,
            onTap: () => onChanged(
              filters.copyWith(genres: {...filters.genres}..remove(genre)),
            ),
          ),
        if (year != null)
          SolarisChip(
            id: '$id.chip.year',
            label: year,
            kind: ChipKind.removable,
            selected: true,
            onTap: () => onChanged(filters.copyWith(years: (null, null))),
          ),
        if (filters.director case final director?)
          SolarisChip(
            id: '$id.chip.director',
            label: director.name,
            kind: ChipKind.removable,
            selected: true,
            onTap: () => onChanged(filters.copyWith(director: () => null)),
          ),
        if (filters.actor case final actor?)
          SolarisChip(
            id: '$id.chip.actor',
            label: actor.name,
            kind: ChipKind.removable,
            selected: true,
            onTap: () => onChanged(filters.copyWith(actor: () => null)),
          ),
        TextAction(
          id: '$id.clear-filters',
          label: 'Clear all',
          onTap: () => onChanged(const SearchFilters()),
        ),
      ],
    );
  }
}

/// Before a search: Coming Soon and the genres to browse.
class _Start extends StatelessWidget {
  const _Start({required this.genres, required this.onGenre});

  final List<api.GenreDto> genres;
  final ValueChanged<api.GenreDto> onGenre;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    const id = ScreenIds.search;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        TestId(
          '$id.start',
          child: Semantics(
            button: true,
            label: 'Coming soon. New releases and their dates',
            excludeSemantics: true,
            child: InkWell(
              borderRadius: BorderRadius.circular(SolarisRadius.l),
              onTap: () => unawaited(context.push(Paths.soon)),
              child: Container(
                padding: const EdgeInsets.all(SolarisSpacing.s4),
                decoration: BoxDecoration(
                  color: colors.surface1,
                  borderRadius: BorderRadius.circular(SolarisRadius.l),
                ),
                child: Row(
                  children: [
                    Icon(
                      Symbols.event_upcoming_rounded,
                      color: colors.warningText,
                    ),
                    const SizedBox(width: SolarisSpacing.s3),
                    Expanded(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text(
                            'Coming soon',
                            style: type.titleM.copyWith(
                              color: colors.textPrimary,
                            ),
                          ),
                          Text(
                            'New releases and their dates',
                            style: type.bodyM.copyWith(
                              color: colors.textSecondary,
                            ),
                          ),
                        ],
                      ),
                    ),
                    Icon(
                      Symbols.chevron_right_rounded,
                      color: colors.textTertiary,
                    ),
                  ],
                ),
              ),
            ),
          ),
        ),
        if (genres.isNotEmpty) ...[
          const SizedBox(height: SolarisSpacing.s6),
          const SectionTitle('Browse by genre'),
          Wrap(
            spacing: SolarisSpacing.s2,
            runSpacing: SolarisSpacing.s2,
            children: [
              for (final genre in genres)
                SolarisChip(
                  id: '$id.suggest.genre-${genre.id}',
                  label: genre.name,
                  onTap: () => onGenre(genre),
                ),
            ],
          ),
        ],
      ],
    );
  }
}

/// A film in the list view: poster, title, "2023 · {first director}" (BG-CAT-02; the year alone
/// while the director is unknown), genres, and my watched mark (BG-PROF-09): the check on the
/// poster and "Watched" / "Watched 2×".
class _FilmRow extends StatelessWidget {
  const _FilmRow({required this.film, this.state});

  final api.FilmCardDto film;
  final api.FilmStateItemDto? state;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    const id = ScreenIds.search;
    final facts = [
      if (film.releaseYear != null) '${film.releaseYear}',
      if (film.directors.isNotEmpty) film.directors.first.name,
    ].join(' · ');
    final watched = watchedLabel(state);
    return FilmLink(
      id: '$id.film.${film.id}',
      filmId: film.id,
      title: film.title,
      child: Container(
        padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s3),
        decoration: BoxDecoration(
          border: Border(bottom: BorderSide(color: colors.outlineSubtle)),
        ),
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            ExcludeSemantics(
              child: PosterCard(
                filmId: film.id,
                title: film.title,
                year: film.releaseYear,
                posterUrl: tmdbImage(film.posterPath, size: TmdbSize.w185),
                size: PosterSize.s,
                watched: state?.watched ?? false,
              ),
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
                  if (facts.isNotEmpty)
                    TestId(
                      '$id.film.${film.id}.facts',
                      child: Text(
                        facts,
                        style: type.bodyM.copyWith(color: colors.textSecondary),
                      ),
                    ),
                  if (film.genres.isNotEmpty)
                    Text(
                      film.genres.join(' · '),
                      style: type.bodyM.copyWith(color: colors.textTertiary),
                    ),
                ],
              ),
            ),
            if (watched != null) ...[
              const SizedBox(width: SolarisSpacing.s2),
              WatchedMark(id: '$id.film.${film.id}.watched', label: watched),
            ],
          ],
        ),
      ),
    );
  }
}
