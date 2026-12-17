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
import '../../core/test_id.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'parts.dart';

const _id = ScreenIds.watchlist;

enum _Sort {
  added('Date added', null),
  release('Release date', 'release'),
  title('Title', null);

  const _Sort(this.label, this.query);

  final String label;

  /// The server's order (`sort=`, BG-PROF-05); Title sorts what is loaded.
  final String? query;
}

/// A watchlist (M-DIARY-05, FR-08.2): the films newest first, by release date (the server's
/// order, BG-PROF-05) or by title, three to a row; the Unreleased chip keeps only films still to
/// come. An unreleased film carries its date on the poster and under the title (BG-PROF-04).
/// Mine: Log (+) and ⋯ (Log, Film page, Remove with Undo) under each film.
class WatchlistScreen extends StatefulWidget {
  const WatchlistScreen({super.key, this.username});

  /// `null`: my own watchlist.
  final String? username;

  @override
  State<WatchlistScreen> createState() => _WatchlistScreenState();
}

class _WatchlistScreenState extends State<WatchlistScreen> {
  String? _me;
  String? _username;
  Load<List<ProfileFilmCard>> _films = const Loading();
  bool _hasMore = false;
  int _page = 1;
  bool _more = false;
  _Sort _sort = _Sort.added;
  bool _unreleased = false;
  int _total = 0;
  bool _started = false;

  bool get _owner =>
      _me != null && _username != null && sameUser(_me!, _username!);

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_started) return;
    _started = true;
    unawaited(_load());
  }

  Future<void> _load() async {
    try {
      _me ??= await myUsername(context);
    } on DioException catch (error) {
      if (widget.username == null) {
        if (mounted) setState(() => _films = Failed(ApiError.from(error)));
        return;
      }
    }
    if (!mounted) return;
    final username = _username = widget.username ?? _me!;
    final result = await load(
      () => AppScope.of(context).api.profile.watchlist(
        username: username,
        sort: _sort.query,
        unreleased: _unreleased ? true : null,
      ),
    );
    if (!mounted) return;
    setState(() {
      _films = switch (result) {
        Ready(:final data) => Ready(data.films),
        Hidden() => const Hidden(),
        Failed(:final error) => Failed(error),
        Loading() => const Loading(),
      };
      if (result case Ready(:final data)) {
        _hasMore = data.hasMore;
        _page = data.page;
        _total = data.total;
      }
    });
  }

  Future<void> _loadMore() async {
    final films = _films;
    if (films is! Ready<List<ProfileFilmCard>>) return;
    setState(() => _more = true);
    try {
      final next = await AppScope.of(context).api.profile.watchlist(
        username: _username!,
        sort: _sort.query,
        unreleased: _unreleased ? true : null,
        page: _page + 1,
      );
      if (!mounted) return;
      setState(() {
        _films = Ready([...films.data, ...next.films]);
        _hasMore = next.hasMore;
        _page = next.page;
      });
    } on DioException catch (error) {
      if (mounted) {
        showToast(context, ApiError.from(error).message, kind: ToastKind.error);
      }
    } finally {
      if (mounted) setState(() => _more = false);
    }
  }

  Future<void> _log(ProfileFilmCard film) async {
    await context.push(Paths.logFilm, extra: FilmRef.fromProfile(film));
    if (mounted) await _load();
  }

  Future<void> _remove(ProfileFilmCard film) async {
    final films = _films;
    if (films is! Ready<List<ProfileFilmCard>>) return;
    final api = AppScope.of(context).api;
    final index = films.data.indexWhere((f) => f.id == film.id);
    try {
      await api.profile.removeFromWatchlist(filmId: film.id);
    } on DioException catch (error) {
      if (mounted) {
        showToast(context, ApiError.from(error).message, kind: ToastKind.error);
      }
      return;
    }
    if (!mounted) return;
    setState(() {
      _films = Ready([...films.data]..removeAt(index));
      if (_total > 0) _total--;
    });
    showToast(
      context,
      'Removed from your watchlist',
      actionLabel: 'Undo',
      onAction: () => unawaited(_undo(api, film)),
    );
  }

  Future<void> _undo(SolarisApi api, ProfileFilmCard film) async {
    try {
      await api.profile.addToWatchlist(filmId: film.id);
    } on DioException {
      // The film stays off the list; the next read shows the truth.
    }
    if (mounted) await _load();
  }

  Future<void> _pickSort() async {
    final sort = await showSolarisSheet<_Sort>(
      context: context,
      builder: (sheet) => SolarisBottomSheet(
        id: '$_id.sort-sheet',
        title: 'Sort by',
        content: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            for (final s in _Sort.values)
              EntryRow(
                id: '$_id.sort-sheet.${s.name}',
                icon: s == _sort ? Symbols.check_rounded : Symbols.sort_rounded,
                label: s.label,
                onTap: () => Navigator.of(sheet).pop(s),
              ),
          ],
        ),
      ),
    );
    if (sort == null || sort == _sort || !mounted) return;
    final reload = sort.query != _sort.query;
    setState(() => _sort = sort);
    if (reload) await _reload();
  }

  Future<void> _toggleUnreleased() async {
    setState(() => _unreleased = !_unreleased);
    await _reload();
  }

  Future<void> _reload() async {
    setState(() => _films = const Loading());
    await _load();
  }

  List<ProfileFilmCard> _sorted(List<ProfileFilmCard> films) => switch (_sort) {
    _Sort.added || _Sort.release => films,
    _Sort.title => [
      ...films,
    ]..sort((a, b) => a.title.toLowerCase().compareTo(b.title.toLowerCase())),
  };

  @override
  Widget build(BuildContext context) {
    final films = _films;
    final title = _owner || widget.username == null
        ? 'Watchlist'
        : "${widget.username}'s watchlist";
    return switch (films) {
      Loading() when _username == null => LoadingScreen(id: _id, title: title),
      Loading() => _screen(title, null),
      Hidden() => const HiddenScreen(id: _id),
      Failed() => FailedScreen(id: _id, title: title, onRetry: _load),
      Ready(:final data) => _screen(title, data),
    };
  }

  /// "27 FILMS · 4 UNRELEASED" (BG-PROF-03): the total; the unreleased part only when every
  /// film is read. Under Unreleased: "4 UNRELEASED".
  String _count(List<ProfileFilmCard> loaded, List<ProfileFilmCard> shown) {
    if (_unreleased) {
      // Films left out here (an answer that ignored the filter) make the total meaningless.
      final total = shown.length < loaded.length
          ? (_hasMore ? null : shown.length)
          : knownTotal(_total, shown: shown.length, hasMore: _hasMore);
      return '${total ?? '${shown.length}+'} unreleased';
    }
    final total = knownTotal(_total, shown: loaded.length, hasMore: _hasMore);
    final films = total == null
        ? '${loaded.length}+ films'
        : countOf(total, 'film');
    if (_hasMore) return films;
    final unreleased = loaded.where((f) => comingSoon(f) != null).length;
    return unreleased == 0 ? films : '$films · $unreleased unreleased';
  }

  Widget _screen(String title, List<ProfileFilmCard>? loaded) {
    final colors = context.colors;
    final type = context.type;
    final owner = _owner;
    // Under Unreleased only films still to come show, whatever the answer holds: an answer
    // that ignores the filter (the contract placeholder) then shows none of its released ones.
    final films = loaded == null
        ? null
        : _unreleased
        ? loaded.where((f) => comingSoon(f) != null).toList()
        : loaded;
    final count = loaded == null || films == null ? '' : _count(loaded, films);
    return SolarisScaffold(
      id: _id,
      onRefresh: _load,
      appBar: SolarisAppBar(id: _id, title: title),
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Row(
            children: [
              Expanded(
                child: Text(
                  count.toUpperCase(),
                  style: type.monoS.copyWith(
                    color: colors.textTertiary,
                    letterSpacing: 0.9,
                  ),
                ),
              ),
              SolarisChip(
                id: '$_id.sort',
                label: _sort.label,
                icon: Symbols.sort_rounded,
                kind: ChipKind.dropdown,
                onTap: () => unawaited(_pickSort()),
              ),
            ],
          ),
          const SizedBox(height: SolarisSpacing.s2),
          Align(
            alignment: Alignment.centerLeft,
            child: SolarisChip(
              id: '$_id.unreleased',
              label: 'Unreleased',
              selected: _unreleased,
              onTap: () => unawaited(_toggleUnreleased()),
            ),
          ),
          const SizedBox(height: SolarisSpacing.s4),
          if (films == null)
            const Column(
              children: [Skeleton.row(), Skeleton.row(), Skeleton.row()],
            )
          else if (films.isEmpty && _unreleased)
            EmptyState(
              id: '$_id.no-unreleased',
              icon: Symbols.event_upcoming_rounded,
              title: 'No unreleased films',
              text: 'Every film on this watchlist is out already.',
              actionLabel: 'Show all films',
              onAction: () => unawaited(_toggleUnreleased()),
              card: false,
            )
          else if (films.isEmpty)
            EmptyState(
              id: '$_id.empty',
              icon: Symbols.bookmark_rounded,
              title: 'Nothing saved yet',
              text: owner
                  ? 'Bookmark films you want to see. Unreleased ones remind you on '
                        'release day.'
                  : '${widget.username} has nothing on their watchlist.',
              actionLabel: owner ? 'Search' : null,
              onAction: owner ? () => context.go(Paths.search()) : null,
              card: false,
            )
          else
            PosterGrid(
              columns: 3,
              children: [
                for (final film in _sorted(films))
                  _Tile(
                    film: film,
                    owner: owner,
                    onLog: () => unawaited(_log(film)),
                    onRemove: () => unawaited(_remove(film)),
                  ),
              ],
            ),
          if (_hasMore && films != null)
            Padding(
              padding: const EdgeInsets.only(top: SolarisSpacing.s4),
              child: Button.secondary(
                id: '$_id.load-more',
                label: 'Show more films',
                loading: _more,
                onPressed: _loadMore,
              ),
            ),
        ],
      ),
    );
  }
}

class _Tile extends StatelessWidget {
  const _Tile({
    required this.film,
    required this.owner,
    required this.onLog,
    required this.onRemove,
  });

  final ProfileFilmCard film;
  final bool owner;
  final VoidCallback onLog;
  final VoidCallback onRemove;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final id = '$_id.film-${film.id}';
    PopupMenuItem<VoidCallback> item(
      String element,
      IconData icon,
      String label,
      VoidCallback action, {
      Color? color,
    }) => PopupMenuItem(
      value: action,
      child: TestId(
        '$id.$element',
        child: Row(
          children: [
            Icon(icon, size: 20, color: color ?? colors.textSecondary),
            const SizedBox(width: SolarisSpacing.s3),
            Flexible(
              child: Text(label, style: type.bodyL.copyWith(color: color)),
            ),
          ],
        ),
      ),
    );
    final soon = comingSoon(film);
    final poster = PosterCard(
      id: id,
      filmId: film.id,
      title: film.title,
      year: soon == null ? film.releaseYear : null,
      posterUrl: tmdbImage(film.posterPath),
      size: PosterSize.grid,
      caption: true,
      captionLines: 1,
      // An unreleased film gives its date instead of the year (BG-PROF-04, UI-161).
      captionDetail: soon == null
          ? film.releaseYear?.toString()
          : '${soon.long}${soon.worldwide ? ' · Worldwide date' : ''}',
      captionDetailColor: colors.textSecondary,
    );
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        if (soon == null)
          poster
        else
          Stack(
            children: [
              poster,
              // The release-date tag on the poster (M-DIARY-05: "12 DEC").
              Positioned(
                left: 6,
                top: 6,
                child: withTestId(
                  '$id.date-tag',
                  ExcludeSemantics(
                    child: Container(
                      padding: const EdgeInsets.symmetric(
                        horizontal: 6,
                        vertical: 2,
                      ),
                      decoration: BoxDecoration(
                        color: colors.surface0,
                        borderRadius: BorderRadius.circular(SolarisRadius.xs),
                      ),
                      child: Text(
                        soon.short.toUpperCase(),
                        style: type.monoS.copyWith(color: colors.textPrimary),
                      ),
                    ),
                  ),
                ),
              ),
            ],
          ),
        if (owner)
          Row(
            children: [
              IconAction(
                id: '$id.log',
                icon: Symbols.add_circle_rounded,
                label: 'Log ${film.title}',
                onPressed: onLog,
              ),
              PopupMenuButton<VoidCallback>(
                key: ValueKey('$id.menu'),
                tooltip: 'Options for ${film.title}',
                icon: Icon(
                  Symbols.more_horiz_rounded,
                  color: colors.textSecondary,
                ),
                onSelected: (action) => action(),
                itemBuilder: (menu) => [
                  item(
                    'log-film',
                    Symbols.add_circle_rounded,
                    'Log film',
                    onLog,
                  ),
                  item(
                    'film-page',
                    Symbols.movie_rounded,
                    'Film page',
                    () => unawaited(context.push(Paths.film(film.id))),
                  ),
                  item(
                    'remove',
                    Symbols.bookmark_remove_rounded,
                    'Remove from watchlist',
                    onRemove,
                    color: colors.dangerText,
                  ),
                ],
              ),
            ],
          ),
      ],
    );
  }
}
