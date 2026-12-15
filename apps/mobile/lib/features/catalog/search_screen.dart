import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/app_shell.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'search_filters.dart';
import 'tmdb.dart';

/// TMDB ids of the genres offered before typing: Drama, Comedy, Thriller, Animation, Documentary.
const _suggestedGenres = [18, 35, 53, 16, 99];

enum _Status { idle, loading, ok, error }

/// M-SEARCH-02: the Search tab (FR-05.5, FR-05.6, UC-05.1). It opens with the field focused,
/// Coming soon and some genres (M-SEARCH-02.on-open). Films and people by name after
/// typing pauses, the filters of M-SEARCH-01 as removable chips, Load more, and the empty and
/// error states. A film opens its page.
class SearchScreen extends StatefulWidget {
  const SearchScreen({super.key});

  @override
  State<SearchScreen> createState() => _SearchScreenState();
}

class _SearchScreenState extends State<SearchScreen> {
  final _text = TextEditingController();
  Timer? _pause;
  String _query = '';
  SearchFilters _filters = SearchFilters.none;

  _Status _status = _Status.idle;
  List<PersonCardDto> _people = const [];
  List<FilmCardDto> _films = const [];
  int _page = 1;
  bool _hasMore = false;
  bool _loadingMore = false;
  bool _moreFailed = false;
  int _request = 0;
  List<GenreDto>? _genres;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_genres == null) _loadGenres();
  }

  Future<void> _loadGenres() async {
    _genres = const [];
    try {
      final all = await AppScope.of(context).api.catalog.genres();
      if (!mounted) return;
      setState(
        () => _genres = [
          for (final id in _suggestedGenres)
            ...all.where((genre) => genre.id == id),
        ],
      );
    } on DioException {
      // Coming soon is still offered.
    }
  }

  @override
  void dispose() {
    _pause?.cancel();
    _text.dispose();
    super.dispose();
  }

  void _typed(String text) {
    _pause?.cancel();
    _pause = Timer(typingPause, () {
      _query = text.trim();
      _run();
    });
  }

  void _clear() {
    _pause?.cancel();
    _text.clear();
    _query = '';
    _run();
  }

  Future<List<Object>> _fetch(int page) {
    final catalog = AppScope.of(context).api.catalog;
    final films = catalog.searchFilms(
      q: _query.isEmpty ? null : _query,
      genre: _filters.genreParam,
      yearFrom: _filters.yearFrom,
      yearTo: _filters.yearTo,
      director: _filters.director?.id,
      actor: _filters.actor?.id,
      page: page > 1 ? page : null,
    );
    if (page > 1 || _query.isEmpty) return Future.wait<Object>([films]);
    return Future.wait<Object>([films, catalog.searchPeople(q: _query)]);
  }

  Future<void> _run() async {
    final request = ++_request;
    if (_query.isEmpty && _filters.isEmpty) {
      setState(() => _status = _Status.idle);
      return;
    }
    setState(() => _status = _Status.loading);
    try {
      final answers = await _fetch(1);
      if (!mounted || request != _request) return;
      final films = answers[0] as FilmCardsDto;
      setState(() {
        _films = films.films;
        _people = answers.length > 1
            ? answers[1] as List<PersonCardDto>
            : const [];
        _page = films.page;
        _hasMore = films.hasMore;
        _moreFailed = false;
        _status = _Status.ok;
      });
    } on DioException {
      if (mounted && request == _request) {
        setState(() => _status = _Status.error);
      }
    }
  }

  Future<void> _loadMore() async {
    final request = _request;
    setState(() => _loadingMore = true);
    try {
      final answers = await _fetch(_page + 1);
      if (!mounted || request != _request) return;
      final films = answers[0] as FilmCardsDto;
      setState(() {
        _films = [..._films, ...films.films];
        _page = films.page;
        _hasMore = films.hasMore;
        _moreFailed = false;
      });
    } on DioException {
      // The films already shown stay.
      if (mounted && request == _request) setState(() => _moreFailed = true);
    } finally {
      if (mounted) setState(() => _loadingMore = false);
    }
  }

  /// `4 PEOPLE · 6 FILMS`; `20+` while there are more pages, since the API gives no total.
  String get _countText => [
    if (_people.isNotEmpty)
      _people.length == 1 ? '1 PERSON' : '${_people.length} PEOPLE',
    if (_hasMore)
      '${_films.length}+ FILMS'
    else
      _films.length == 1 ? '1 FILM' : '${_films.length} FILMS',
  ].join(' · ');

  void _setFilters(SearchFilters filters) {
    setState(() => _filters = filters);
    _run();
  }

  Future<void> _openFilters() async {
    final next = await showSearchFilters(context, _filters);
    if (next != null) _setFilters(next);
  }

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return TestId(
      ScreenIds.search,
      child: Scaffold(
        appBar: AppBar(
          titleSpacing: SolarisSpacing.s4,
          title: TestId(
            '${ScreenIds.search}.field',
            child: ValueListenableBuilder(
              valueListenable: _text,
              builder: (context, value, _) => TextField(
                controller: _text,
                autofocus: true,
                onChanged: _typed,
                textInputAction: TextInputAction.search,
                maxLength: 100,
                decoration: InputDecoration(
                  hintText: 'Films and people',
                  prefixIcon: const Icon(Icons.search),
                  suffixIcon: value.text.isEmpty
                      ? null
                      : TestId(
                          '${ScreenIds.search}.clear',
                          child: IconButton(
                            tooltip: 'Clear the search',
                            onPressed: _clear,
                            icon: const Icon(Icons.close),
                          ),
                        ),
                  counterText: '',
                  isDense: true,
                ),
              ),
            ),
          ),
          actions: [
            TestId(
              '${ScreenIds.search}.filters',
              child: IconButton(
                tooltip: 'Filters',
                onPressed: _openFilters,
                icon: Badge(
                  isLabelVisible: !_filters.isEmpty,
                  label: Text('${_filters.count}'),
                  child: const Icon(Icons.tune),
                ),
              ),
            ),
            BellButton(screenId: ScreenIds.search),
          ],
        ),
        body: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            if (!_filters.isEmpty)
              _Chips(filters: _filters, onChanged: _setFilters),
            Expanded(child: _body(palette)),
          ],
        ),
      ),
    );
  }

  Widget _body(SolarisPalette palette) {
    final text = Theme.of(context).textTheme;
    Widget message(
      String title,
      String? detail, {
      Widget? action,
      String? id,
    }) => TestId(
      id ?? '${ScreenIds.search}.message',
      child: Padding(
        padding: const EdgeInsets.all(SolarisSpacing.s6),
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(title, style: text.titleLarge, textAlign: TextAlign.center),
            if (detail != null) ...[
              const SizedBox(height: SolarisSpacing.s2),
              Text(
                detail,
                style: text.bodyMedium?.copyWith(color: palette.textSecondary),
                textAlign: TextAlign.center,
              ),
            ],
            if (action != null) ...[
              const SizedBox(height: SolarisSpacing.s4),
              action,
            ],
          ],
        ),
      ),
    );

    final clearFilters = TestId(
      '${ScreenIds.search}.clear-filters',
      child: OutlinedButton(
        onPressed: () => _setFilters(SearchFilters.none),
        child: const Text('Clear filters'),
      ),
    );

    switch (_status) {
      case _Status.idle:
        return _OnOpen(
          genres: _genres ?? const [],
          onGenre: (genre) =>
              _setFilters(SearchFilters(genres: {genre.id: genre.name})),
        );
      case _Status.loading:
        return const Center(child: CircularProgressIndicator());
      case _Status.error:
        return message(
          "Couldn't load results",
          'Check your connection and try again.',
          action: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              TestId(
                '${ScreenIds.search}.try-again',
                child: FilledButton(
                  onPressed: _run,
                  child: const Text('Try again'),
                ),
              ),
              if (!_filters.isEmpty) ...[
                const SizedBox(height: SolarisSpacing.s2),
                clearFilters,
              ],
            ],
          ),
        );
      case _Status.ok:
        if (_films.isEmpty && _people.isEmpty) {
          if (!_filters.isEmpty) {
            return message('No films match', null, action: clearFilters);
          }
          return message(
            'Nothing for “$_query”',
            'Check the spelling, or search for a director or actor.',
            id: '${ScreenIds.search}.no-results',
          );
        }
        return ListView(
          padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s3),
          children: [
            Padding(
              padding: const EdgeInsets.fromLTRB(
                SolarisSpacing.s4,
                0,
                SolarisSpacing.s4,
                SolarisSpacing.s2,
              ),
              child: TestId(
                '${ScreenIds.search}.count',
                child: Text(
                  _countText,
                  style: SolarisText.monoS.copyWith(
                    color: palette.textSecondary,
                  ),
                ),
              ),
            ),
            if (_people.isNotEmpty) _People(people: _people),
            if (_films.isNotEmpty) ...[
              Padding(
                padding: const EdgeInsets.fromLTRB(
                  SolarisSpacing.s4,
                  SolarisSpacing.s3,
                  SolarisSpacing.s4,
                  SolarisSpacing.s1,
                ),
                child: Text(
                  'FILMS',
                  style: SolarisText.displayS.copyWith(
                    color: palette.textPrimary,
                  ),
                ),
              ),
              for (final film in _films) _FilmRow(film: film),
            ] else if (!_filters.isEmpty)
              message('No films match', null, action: clearFilters),
            if (_hasMore)
              Padding(
                padding: const EdgeInsets.all(SolarisSpacing.s4),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    if (_moreFailed) ...[
                      Text(
                        'Couldn’t load more films.',
                        textAlign: TextAlign.center,
                        style: text.bodyMedium?.copyWith(
                          color: palette.textSecondary,
                        ),
                      ),
                      const SizedBox(height: SolarisSpacing.s2),
                    ],
                    TestId(
                      '${ScreenIds.search}.load-more',
                      child: OutlinedButton(
                        onPressed: _loadingMore ? null : _loadMore,
                        child: Text(
                          _loadingMore
                              ? 'Loading…'
                              : _moreFailed
                              ? 'Try again'
                              : 'Load more',
                        ),
                      ),
                    ),
                  ],
                ),
              ),
            Padding(
              padding: const EdgeInsets.all(SolarisSpacing.s4),
              child: Text(
                'This product uses the TMDB API but is not endorsed or certified by TMDB.',
                style: text.bodySmall?.copyWith(color: palette.textTertiary),
              ),
            ),
          ],
        );
    }
  }
}

/// Before a search (M-SEARCH-02.on-open): the way to Coming soon, and genres to start from.
/// Coming soon is first, so the keyboard does not cover it.
class _OnOpen extends StatelessWidget {
  const _OnOpen({required this.genres, required this.onGenre});

  final List<GenreDto> genres;
  final ValueChanged<GenreDto> onGenre;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return ListView(
      padding: const EdgeInsets.all(SolarisSpacing.s4),
      children: [
        TestId(
          '${ScreenIds.search}.coming-soon',
          child: Card(
            margin: EdgeInsets.zero,
            clipBehavior: Clip.antiAlias,
            child: ListTile(
              onTap: () => context.push(Routes.comingSoon),
              leading: const Icon(Icons.upcoming_outlined),
              title: const Text('Coming soon'),
              subtitle: const Text('Upcoming releases in Turkey'),
              trailing: const Icon(Icons.chevron_right),
            ),
          ),
        ),
        if (genres.isNotEmpty) ...[
          const SizedBox(height: SolarisSpacing.s6),
          Text(
            'Genres',
            style: SolarisText.monoS.copyWith(color: palette.textSecondary),
          ),
          const SizedBox(height: SolarisSpacing.s2),
          Wrap(
            spacing: SolarisSpacing.s2,
            runSpacing: SolarisSpacing.s2,
            children: [
              for (final genre in genres)
                TestId(
                  '${ScreenIds.search}.genre.${genre.id}',
                  child: ActionChip(
                    label: Text(genre.name),
                    onPressed: () => onGenre(genre),
                  ),
                ),
            ],
          ),
        ],
      ],
    );
  }
}

/// The active filters as chips, each removable (M-SEARCH-02.results-with-filter-chips).
class _Chips extends StatelessWidget {
  const _Chips({required this.filters, required this.onChanged});

  final SearchFilters filters;
  final ValueChanged<SearchFilters> onChanged;

  @override
  Widget build(BuildContext context) {
    Widget chip(String id, String label, SearchFilters without) => TestId(
      '${ScreenIds.search}.chip.$id',
      child: InputChip(
        label: Text(label),
        deleteIcon: const Icon(Icons.close),
        onDeleted: () => onChanged(without),
      ),
    );
    final years = filters.yearsLabel;
    // One line that scrolls, so the chips never push the films down.
    return SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      padding: const EdgeInsets.fromLTRB(
        SolarisSpacing.s4,
        SolarisSpacing.s2,
        SolarisSpacing.s4,
        0,
      ),
      child: Row(
        spacing: SolarisSpacing.s2,
        children: [
          for (final MapEntry(key: id, value: name) in filters.genres.entries)
            chip(
              'genre-$id',
              name,
              filters.copyWith(genres: Map.of(filters.genres)..remove(id)),
            ),
          if (years != null)
            chip(
              'years',
              years,
              filters.copyWith(yearFrom: () => null, yearTo: () => null),
            ),
          if (filters.director != null)
            chip(
              'director',
              filters.director!.name,
              filters.copyWith(director: () => null),
            ),
          if (filters.actor != null)
            chip(
              'actor',
              filters.actor!.name,
              filters.copyWith(actor: () => null),
            ),
          TextButton(
            onPressed: () => onChanged(SearchFilters.none),
            child: const Text('Clear all'),
          ),
        ],
      ),
    );
  }
}

class _People extends StatelessWidget {
  const _People({required this.people});

  final List<PersonCardDto> people;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final text = Theme.of(context).textTheme;
    return SizedBox(
      height: 150,
      child: ListView.separated(
        scrollDirection: Axis.horizontal,
        padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4),
        itemCount: people.length,
        separatorBuilder: (context, index) =>
            const SizedBox(width: SolarisSpacing.s3),
        itemBuilder: (context, index) {
          final person = people[index];
          final url = tmdbImage(person.profilePath, 'w185');
          return TestId(
            '${ScreenIds.search}.person.${person.id}',
            child: InkWell(
              onTap: () => context.push(Routes.personOf(person.id)),
              child: SizedBox(
                width: SolarisSize.avatarL + SolarisSpacing.s4,
                child: Column(
                  children: [
                    CircleAvatar(
                      radius: SolarisSize.avatarL / 2,
                      backgroundColor: palette.surface2,
                      foregroundImage: url == null ? null : NetworkImage(url),
                      onForegroundImageError: url == null ? null : (_, _) {},
                      child: Icon(Icons.person, color: palette.textTertiary),
                    ),
                    const SizedBox(height: SolarisSpacing.s1),
                    Text(
                      person.name,
                      maxLines: 2,
                      overflow: TextOverflow.ellipsis,
                      textAlign: TextAlign.center,
                      style: text.labelLarge,
                    ),
                    Text(
                      roleOf(person),
                      style: SolarisText.monoS.copyWith(
                        color: palette.textSecondary,
                      ),
                    ),
                  ],
                ),
              ),
            ),
          );
        },
      ),
    );
  }
}

/// A film in the list view: poster, title, year and genres (no director: film cards have
/// none, #56 review).
class _FilmRow extends StatelessWidget {
  const _FilmRow({required this.film});

  final FilmCardDto film;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final url = tmdbImage(film.posterPath, 'w185');
    final detail = [
      if (film.releaseYear != null) '${film.releaseYear}',
      if (film.genres.isNotEmpty) film.genres.join(', '),
    ].join(' · ');
    final placeholder = ColoredBox(
      color: palette.surface2,
      child: Icon(Icons.movie_outlined, color: palette.textTertiary),
    );
    return TestId(
      '${ScreenIds.search}.film.${film.id}',
      child: ListTile(
        onTap: () => context.push(Routes.filmOf(film.id)),
        leading: ClipRRect(
          borderRadius: BorderRadius.circular(SolarisRadius.poster),
          child: SizedBox(
            width: SolarisSize.posterSWidth / 1.5,
            height: SolarisSize.posterSWidth / 1.5 / SolarisSize.posterRatio,
            child: url == null
                ? placeholder
                : Image.network(
                    url,
                    fit: BoxFit.cover,
                    errorBuilder: (context, error, stack) => placeholder,
                  ),
          ),
        ),
        title: Text(film.title, maxLines: 2, overflow: TextOverflow.ellipsis),
        subtitle: detail.isEmpty ? null : Text(detail),
      ),
    );
  }
}
