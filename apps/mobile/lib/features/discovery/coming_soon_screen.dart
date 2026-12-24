import 'dart:async';

import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/connection.dart';
import '../../app/data_changes.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'common.dart';
import 'film_states.dart';

/// M-SOON-01 · Coming Soon (FR-06.2): future releases nearest first, grouped by month, with a
/// genre filter; each film has its date (or a WORLDWIDE DATE tag when Turkey has none yet) and a
/// watchlist bookmark. More films load at the end of the reel.
class ComingSoonScreen extends StatefulWidget {
  const ComingSoonScreen({super.key});

  @override
  State<ComingSoonScreen> createState() => _ComingSoonScreenState();
}

class _ComingSoonScreenState extends State<ComingSoonScreen>
    with OnReconnect<ComingSoonScreen>, OnDataChange<ComingSoonScreen> {
  static const id = ScreenIds.comingSoon;

  /// The genres with a film coming (UI-118).
  List<api.GenreDto> _genres = const [];
  int? _genre;
  final List<api.UpcomingFilmDto> _films = [];
  int _page = 0;
  bool _hasMore = false;
  bool _loading = true;
  bool _loadingMore = false;

  /// The next page failed: only the button asks again, not every scroll.
  bool _moreFailed = false;
  Object? _error;
  late final _states = FilmStates((ids) => _api.profile.filmStates(ids: ids))
    ..addListener(_statesChanged);
  final Set<int> _busy = {};
  int _generation = 0;

  void _statesChanged() => setState(() {});

  @override
  void dispose() {
    _states.dispose();
    super.dispose();
  }

  @override
  void onReconnect() {
    if (_genres.isEmpty) unawaited(_loadGenres());
    if (_films.isEmpty) {
      unawaited(_reload());
    } else {
      unawaited(_states.refresh());
    }
  }

  /// A bookmark or a log on another screen (a film page opened from here).
  @override
  void onDataChanged(Set<DataChange> changes) {
    if (changes.any((change) => change.kind == DataKind.film)) {
      unawaited(_states.refresh());
    }
  }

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
      unawaited(_reload());
    }
  }

  api.SolarisApi get _api => AppScope.of(context).api;

  Future<void> _loadGenres() async {
    List<api.GenreDto> genres;
    try {
      genres = await _api.catalog.upcomingGenres();
    } on Object {
      try {
        genres = await _api.catalog.genres();
      } on Object {
        return; // Without genres only "All" shows.
      }
    }
    if (mounted) setState(() => _genres = genres);
  }

  Future<void> _reload() async {
    final generation = ++_generation;
    setState(() {
      _films.clear();
      _page = 0;
      _hasMore = false;
      _loading = true;
      _loadingMore = false;
      _moreFailed = false;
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
      unawaited(_states.want(next.films.map((film) => film.id)));
    } on Object catch (error) {
      if (!mounted || generation != _generation) return;
      setState(() {
        if (_films.isEmpty) _error = error;
        _moreFailed = _films.isNotEmpty;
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

  void _more() {
    if (!_hasMore || _loadingMore || _loading) return;
    setState(() {
      _loadingMore = true;
      _moreFailed = false;
    });
    unawaited(_fetch(_generation));
  }

  Future<void> _toggle(api.UpcomingFilmDto film) async {
    if (_busy.contains(film.id)) return;
    final adding = !(_states[film.id]?.onWatchlist ?? false);
    _busy.add(film.id);
    _states.setOnWatchlist(film.id, adding);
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
              ? "Added to your watchlist. We'll remind you on release day."
              : 'Removed from your watchlist.',
          actionLabel: adding ? 'Undo' : null,
          onAction: adding
              ? () {
                  if (mounted) unawaited(_toggle(film));
                }
              : null,
        );
      }
    } on Object catch (error) {
      if (!mounted) return;
      _states.setOnWatchlist(film.id, !adding);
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
    return SolarisScaffold(
      id: id,
      scrollable: false,
      padding: EdgeInsets.zero,
      // The dates are Turkish ones for everyone (FR-06.2), whatever my country is.
      appBar: const SolarisAppBar(
        title: 'Coming soon',
        subtitle: 'Release dates for Turkey',
      ),
      body: NotificationListener<ScrollNotification>(
        onNotification: (note) {
          if (note.metrics.extentAfter < 400 && !_moreFailed) _more();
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
        for (final genre in _genres) ...[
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
    // The API sends the films without a poster after all the others: one group at the end.
    final months = <String, List<api.UpcomingFilmDto>>{};
    for (final film in _films) {
      final date = calendarDate(film.releaseDate);
      final key = film.posterPath == null
          ? 'Posters to come'
          : date == null
          ? 'Date to be announced'
          : '${monthName(date)} ${date.year}';
      months.putIfAbsent(key, () => []).add(film);
    }
    return [
      for (final MapEntry(key: month, value: films) in months.entries) ...[
        SliverToBoxAdapter(
          child: _MonthHeader(
            month: month,
            // The last month may go on on the next page: no count until it is whole.
            count: _hasMore && month == months.keys.last ? null : films.length,
          ),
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
                    onWatchlist: _states[films[index].id]?.onWatchlist,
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

  /// `null` while more films of the month may follow.
  final int? count;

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
              if (count case final count?)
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

  /// `null` while unknown: the bookmark then says neither saved nor not saved, and waits.
  final bool? onWatchlist;
  final bool busy;
  final VoidCallback onToggle;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final date = calendarDate(film.releaseDate);
    final saved = onWatchlist ?? false;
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
                    toggled: saved,
                    label: saved
                        ? 'Remove ${film.title} from watchlist'
                        : 'Add ${film.title} to watchlist',
                    excludeSemantics: true,
                    child: IconButton(
                      onPressed: busy || onWatchlist == null ? null : onToggle,
                      style: IconButton.styleFrom(
                        backgroundColor: colors.scrimDefault,
                        minimumSize: const Size.square(SolarisSize.touchMin),
                      ),
                      icon: Icon(
                        Symbols.bookmark_rounded,
                        fill: saved ? 1 : 0,
                        color: onWatchlist == null
                            ? colors.textTertiary
                            : saved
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
