import 'dart:async';

import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'common.dart';
import 'film_states.dart' show filmStatesBatch;

/// M-SOON-01 · Coming Soon (FR-06.2): future releases nearest first, grouped by month, with a
/// genre filter; each film has its date (or a WORLDWIDE DATE tag when Turkey has none yet) and a
/// watchlist bookmark. More films load at the end of the reel.
class ComingSoonScreen extends StatefulWidget {
  const ComingSoonScreen({super.key});

  @override
  State<ComingSoonScreen> createState() => _ComingSoonScreenState();
}

class _ComingSoonScreenState extends State<ComingSoonScreen> {
  static const id = ScreenIds.comingSoon;

  List<api.GenreDto> _genres = const [];

  /// The genres of every upcoming film, when the whole list was read ([_scanGenres]); `null`
  /// while unknown, and then every genre is offered.
  Set<String>? _upcomingGenres;
  int? _genre;
  final List<api.UpcomingFilmDto> _films = [];
  int _page = 0;
  bool _hasMore = false;
  bool _loading = true;
  bool _loadingMore = false;
  Object? _error;
  final Map<int, bool> _onWatchlist = {};
  final Set<int> _busy = {};
  int _generation = 0;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_page == 0 && _loading && _error == null && _generation == 0) {
      _generation = 1;
      unawaited(
        loadMe(AppScope.of(context))
            .then((_) => mounted ? setState(() {}) : null),
      );
      unawaited(_loadGenres());
      unawaited(_scanGenres());
      unawaited(_reload());
    }
  }

  api.SolarisApi get _api => AppScope.of(context).api;

  Future<void> _loadGenres() async {
    try {
      final genres = await _api.catalog.genres();
      if (mounted) setState(() => _genres = genres);
    } on Object {
      // Without genres only "All" shows.
    }
  }

  /// The most pages [_scanGenres] reads (20 films each).
  static const _scanPages = 5;

  /// Reads the unfiltered list (up to [_scanPages] pages) for the genres that have films, so the
  /// genre row hides empty genres (UI-118). The API has no counts per genre; a longer list keeps
  /// every genre.
  Future<void> _scanGenres() async {
    final found = <String>{};
    try {
      for (var page = 1; page <= _scanPages; page++) {
        final next = await _api.catalog.upcoming(page: page);
        for (final film in next.films) {
          found.addAll(film.genres);
        }
        if (!next.hasMore) {
          if (mounted) setState(() => _upcomingGenres = found);
          return;
        }
      }
    } on Object {
      // Every genre stays offered.
    }
  }

  Future<void> _reload() async {
    final generation = ++_generation;
    setState(() {
      _films.clear();
      _page = 0;
      _hasMore = false;
      _loading = true;
      _error = null;
    });
    await _fetch(generation);
  }

  Future<void> _fetch(int generation) async {
    try {
      final next = await _api.catalog.upcoming(genre: _genre, page: _page + 1);
      if (!mounted || generation != _generation) return;
      setState(() {
        _films.addAll(next.films);
        _page = next.page;
        _hasMore = next.hasMore;
        _loading = false;
        _loadingMore = false;
      });
      unawaited(_loadStates(next.films));
    } on Object catch (error) {
      if (!mounted || generation != _generation) return;
      setState(() {
        if (_films.isEmpty) _error = error;
        _loading = false;
        _loadingMore = false;
      });
      if (_films.isNotEmpty) {
        showToast(
          context,
          "Couldn't load more. Try again.",
          kind: ToastKind.error,
        );
      }
    }
  }

  /// The bookmarks of a page from one `GET /api/profiles/me/films?ids=` (BG-PROF-09, UI-049)
  /// instead of one call per film. A bookmark changed meanwhile keeps its new state.
  Future<void> _loadStates(List<api.UpcomingFilmDto> films) async {
    final ids = [
      for (final film in films)
        if (!_onWatchlist.containsKey(film.id)) film.id,
    ];
    for (var start = 0; start < ids.length; start += filmStatesBatch) {
      final batch = ids.sublist(
        start,
        (start + filmStatesBatch).clamp(0, ids.length),
      );
      try {
        final answer = await _api.profile.filmStates(ids: batch.join(','));
        if (!mounted) return;
        setState(() {
          for (final item in answer.films) {
            if (!_busy.contains(item.filmId)) {
              _onWatchlist.putIfAbsent(item.filmId, () => item.onWatchlist);
            }
          }
        });
      } on Object {
        // The bookmarks show as not saved.
      }
    }
  }

  void _more() {
    if (!_hasMore || _loadingMore || _loading) return;
    setState(() => _loadingMore = true);
    unawaited(_fetch(_generation));
  }

  Future<void> _toggle(api.UpcomingFilmDto film) async {
    if (_busy.contains(film.id)) return;
    final adding = !(_onWatchlist[film.id] ?? false);
    setState(() {
      _busy.add(film.id);
      _onWatchlist[film.id] = adding;
    });
    try {
      if (adding) {
        await _api.profile.addToWatchlist(filmId: film.id);
      } else {
        await _api.profile.removeFromWatchlist(filmId: film.id);
      }
      if (mounted) {
        showToast(
          context,
          adding
              ? 'Added ${film.title} to your watchlist'
              : 'Removed ${film.title} from your watchlist',
        );
      }
    } on Object catch (error) {
      if (!mounted) return;
      setState(() => _onWatchlist[film.id] = !adding);
      showToast(
        context,
        failureText(error, "Couldn't change your watchlist. Try again."),
        kind: ToastKind.error,
      );
    } finally {
      if (mounted) setState(() => _busy.remove(film.id));
    }
  }

  /// A column per 180 dp of width, two to five.
  static int _columns(double width) => (width / 180).floor().clamp(2, 5);

  void _pick(int? genre) {
    if (genre == _genre) return;
    _genre = genre;
    unawaited(_reload());
  }

  @override
  Widget build(BuildContext context) {
    final country = countryName(AppScope.of(context).session.me?.country);
    return SolarisScaffold(
      id: id,
      scrollable: false,
      padding: EdgeInsets.zero,
      appBar: SolarisAppBar(
        title: 'Coming soon',
        subtitle: 'Release dates for $country',
      ),
      body: NotificationListener<ScrollNotification>(
        onNotification: (note) {
          if (note.metrics.extentAfter < 400) _more();
          return false;
        },
        child: CustomScrollView(
          slivers: [
            SliverToBoxAdapter(child: _genreRow()),
            ..._content(),
          ],
        ),
      ),
    );
  }

  Widget _genreRow() => SizedBox(
    height: 64,
    child: ListView(
      scrollDirection: Axis.horizontal,
      padding: const EdgeInsets.symmetric(
        horizontal: SolarisSpacing.s4,
        vertical: SolarisSpacing.s2,
      ),
      children: [
        SolarisChip(
          id: '$id.genre-all',
          label: 'All',
          kind: ChipKind.choice,
          selected: _genre == null,
          onTap: () => _pick(null),
        ),
        for (final genre in _genres.where(
          (genre) =>
              genre.id == _genre ||
              (_upcomingGenres?.contains(genre.name) ?? true),
        )) ...[
          const SizedBox(width: SolarisSpacing.s2),
          SolarisChip(
            id: '$id.genre-${genre.id}',
            label: genre.name,
            kind: ChipKind.choice,
            selected: _genre == genre.id,
            onTap: () => _pick(genre.id),
          ),
        ],
      ],
    ),
  );

  List<Widget> _content() {
    final error = _error;
    if (_loading) {
      return [
        SliverPadding(
          padding: const EdgeInsets.all(SolarisSpacing.s4),
          sliver: SliverGrid.count(
            crossAxisCount: 2,
            mainAxisSpacing: SolarisSpacing.s4,
            crossAxisSpacing: SolarisSpacing.s3,
            childAspectRatio: 0.55,
            children: const [
              Skeleton.poster(width: double.infinity),
              Skeleton.poster(width: double.infinity),
            ],
          ),
        ),
      ];
    }
    if (error != null) {
      return [
        SliverToBoxAdapter(
          child: Gutter(
            child: ErrorState(
              id: '$id.error',
              text: failureText(
                error,
                "Couldn't load the releases. Check your connection and try again.",
              ),
              onRetry: () => unawaited(_reload()),
            ),
          ),
        ),
      ];
    }
    if (_films.isEmpty) {
      final genre = _genres.where((g) => g.id == _genre).firstOrNull;
      return [
        SliverToBoxAdapter(
          child: Gutter(
            child: Column(
              children: [
                EmptyState(
                  id: '$id.empty',
                  icon: Symbols.event_upcoming_rounded,
                  title: genre == null
                      ? 'Nothing announced yet'
                      : 'No ${genre.name} coming soon',
                  text: genre == null
                      ? 'New releases show here as soon as they are announced.'
                      : 'Nothing in this genre is announced yet.',
                ),
                if (genre != null)
                  Padding(
                    padding: const EdgeInsets.only(top: SolarisSpacing.s3),
                    child: Button(
                      id: '$id.show-all',
                      variant: ButtonVariant.secondary,
                      label: 'Show all genres',
                      onPressed: () => _pick(null),
                    ),
                  ),
                const Attribution(id: '$id.attribution'),
              ],
            ),
          ),
        ),
      ];
    }
    final months = <String, List<api.UpcomingFilmDto>>{};
    for (final film in _films) {
      final date = calendarDate(film.releaseDate);
      final key = date == null
          ? 'Date to be announced'
          : '${monthName(date)} ${date.year}';
      months.putIfAbsent(key, () => []).add(film);
    }
    return [
      for (final MapEntry(key: month, value: films) in months.entries) ...[
        SliverToBoxAdapter(
          child: _MonthHeader(month: month, count: films.length),
        ),
        SliverPadding(
          padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4),
          sliver: SliverLayoutBuilder(
            builder: (context, constraints) {
              // Two columns on a phone, more on wider screens (UI-118).
              final columns = _columns(constraints.crossAxisExtent);
              return SliverGrid(
                gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(
                  crossAxisCount: columns,
                  mainAxisSpacing: SolarisSpacing.s4,
                  crossAxisSpacing: SolarisSpacing.s3,
                  // The poster (2:3) under its date tile, then up to two title lines, the genres
                  // and the date; text scales with the user's font size.
                  mainAxisExtent:
                      (constraints.crossAxisExtent -
                              SolarisSpacing.s3 * (columns - 1)) /
                          columns /
                          SolarisSize.posterRatio +
                      MediaQuery.textScalerOf(context).scale(124),
                ),
                delegate: SliverChildBuilderDelegate(
                  (context, index) => _WallCard(
                    film: films[index],
                    onWatchlist: _onWatchlist[films[index].id] ?? false,
                    busy: _busy.contains(films[index].id),
                    onToggle: () => unawaited(_toggle(films[index])),
                  ),
                  childCount: films.length,
                ),
              );
            },
          ),
        ),
      ],
      SliverToBoxAdapter(
        child: Gutter(
          child: Column(
            children: [
              const SizedBox(height: SolarisSpacing.s6),
              if (_hasMore)
                _loadingMore
                    ? const Skeleton.row()
                    : Button(
                        id: '$id.load-more',
                        variant: ButtonVariant.secondary,
                        label: 'Load more',
                        onPressed: _more,
                      )
              else ...[
                Text(
                  '— End of reel —',
                  style: context.type.monoS.copyWith(
                    color: context.colors.textTertiary,
                  ),
                ),
                const SizedBox(height: SolarisSpacing.s1),
                Text(
                  "That's everything announced so far.",
                  style: context.type.bodyM.copyWith(
                    color: context.colors.textSecondary,
                  ),
                ),
              ],
              const Attribution(id: '$id.attribution'),
            ],
          ),
        ),
      ),
    ];
  }
}

class _MonthHeader extends StatelessWidget {
  const _MonthHeader({required this.month, required this.count});

  final String month;
  final int count;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(
      SolarisSpacing.s4,
      SolarisSpacing.s4,
      SolarisSpacing.s4,
      SolarisSpacing.s3,
    ),
    child: Semantics(
      header: true,
      // The marquee month: a dotted outline (M-SOON-01).
      child: DashedBorder(
        style: DashStyle.dotted,
        color: context.colors.textSecondary,
        radius: SolarisRadius.s,
        child: Container(
          padding: const EdgeInsets.symmetric(
            horizontal: SolarisSpacing.s3,
            vertical: SolarisSpacing.s2,
          ),
          decoration: BoxDecoration(
            color: context.colors.surface1,
            borderRadius: BorderRadius.circular(SolarisRadius.s),
          ),
          child: Row(
            children: [
              Expanded(
                child: DisplayText(
                  month,
                  style: context.type.displayM.copyWith(
                    color: context.colors.textPrimary,
                  ),
                ),
              ),
              Eyebrow(count == 1 ? '1 film' : '$count films'),
            ],
          ),
        ),
      ),
    ),
  );
}

class _WallCard extends StatelessWidget {
  const _WallCard({
    required this.film,
    required this.onWatchlist,
    required this.busy,
    required this.onToggle,
  });

  final api.UpcomingFilmDto film;
  final bool onWatchlist;
  final bool busy;
  final VoidCallback onToggle;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final date = calendarDate(film.releaseDate);
    const id = ScreenIds.comingSoon;
    return TestId(
      '$id.film-${film.id}',
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          if (date != null) ...[
            PosterDateTag(
              text:
                  '${date.day.toString().padLeft(2, '0')} ${monthShort(date).toUpperCase()}',
            ),
            const SizedBox(height: SolarisSpacing.s2),
          ],
          Stack(
            children: [
              PosterCard(
                filmId: film.id,
                title: film.title,
                posterUrl: tmdbImage(film.posterPath),
                size: PosterSize.grid,
              ),
              // Top right, off the poster's title area (M-SOON-01.coming-soon-wall, RR-088).
              Positioned(
                right: SolarisSpacing.s1,
                top: SolarisSpacing.s1,
                child: TestId(
                  '$id.film-${film.id}.watchlist',
                  child: Semantics(
                    button: true,
                    toggled: onWatchlist,
                    label: onWatchlist
                        ? 'Remove ${film.title} from watchlist'
                        : 'Add ${film.title} to watchlist',
                    excludeSemantics: true,
                    child: IconButton(
                      onPressed: busy ? null : onToggle,
                      style: IconButton.styleFrom(
                        backgroundColor: colors.scrimDefault,
                        minimumSize: const Size.square(SolarisSize.touchMin),
                      ),
                      icon: Icon(
                        Symbols.bookmark_rounded,
                        fill: onWatchlist ? 1 : 0,
                        color: onWatchlist
                            ? colors.accentText
                            : colors.textPrimary,
                      ),
                    ),
                  ),
                ),
              ),
            ],
          ),
          const SizedBox(height: SolarisSpacing.s2),
          FilmLink(
            filmId: film.id,
            title: film.title,
            child: Text(
              film.title,
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: type.titleM.copyWith(color: colors.textPrimary),
            ),
          ),
          if (film.genres.isNotEmpty)
            Text(
              film.genres.take(2).join(' · '),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: type.bodyM.copyWith(color: colors.textTertiary),
            ),
          if (film.turkishDate && date != null)
            Text(
              shortDate(date),
              style: type.bodyM.copyWith(color: colors.textSecondary),
            )
          else
            TestId(
              '$id.film-${film.id}.worldwide',
              child: Container(
                margin: const EdgeInsets.only(top: SolarisSpacing.s1),
                padding: const EdgeInsets.symmetric(
                  horizontal: SolarisSpacing.s2,
                  vertical: 2,
                ),
                decoration: BoxDecoration(
                  border: Border.all(color: colors.outlineStrong),
                  borderRadius: BorderRadius.circular(SolarisRadius.xs),
                ),
                // One line in any column width (three columns on a tablet, UI-118).
                child: FittedBox(
                  fit: BoxFit.scaleDown,
                  alignment: Alignment.centerLeft,
                  child: Text(
                    date == null
                        ? 'WORLDWIDE DATE'
                        : 'WORLDWIDE DATE · ${shortDate(date)}',
                    maxLines: 1,
                    style: type.monoS.copyWith(color: colors.textSecondary),
                  ),
                ),
              ),
            ),
        ],
      ),
    );
  }
}
