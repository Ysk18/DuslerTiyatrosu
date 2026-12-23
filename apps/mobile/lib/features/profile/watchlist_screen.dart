import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/connection.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/test_id.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'parts.dart';
import 'refresh.dart';

const _id = ScreenIds.watchlist;

enum _Sort {
  added('Date added', null),
  release('Release date', 'release'),
  title('Title', null);

  const _Sort(this.label, this.query);

  final String label;

  /// The server's order (`sort=`, BG-PROF-05); Title is sorted here, once every film is read.
  final String? query;
}

/// The most pages read to put a watchlist in order of title (30 films each).
const _titlePages = 20;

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

class _WatchlistScreenState extends State<WatchlistScreen>
    with OnReconnect, ShownAgain {
  String? _me;
  String? _username;
  late final _list = PagedList<ProfileFilmCard>(() {
    if (mounted) setState(() {});
  });
  _Sort _sort = _Sort.added;
  bool _unreleased = false;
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

  @override
  void onShownAgain() => unawaited(_load());

  @override
  void onReconnect() => unawaited(_load());

  /// The films in the chosen order and filter, page by page.
  Future<PageOf<ProfileFilmCard>> Function(int page) _reader() {
    final profile = AppScope.of(context).api.profile;
    final username = _username!;
    final sort = _sort.query;
    final unreleased = _unreleased ? true : null;
    return (page) async {
      final answer = await profile.watchlist(
        username: username,
        sort: sort,
        unreleased: unreleased,
        page: page == 1 ? null : page,
      );
      return (
        items: answer.films,
        hasMore: answer.hasMore,
        total: answer.total,
      );
    };
  }

  Future<ApiError?> _load({bool fresh = false}) async {
    try {
      _me = await myUsername(context);
    } on DioException catch (error) {
      if (widget.username == null) return _list.fail(ApiError.from(error));
    }
    if (!mounted) return null;
    _username = widget.username ?? _me!;
    return _list.load(
      _reader(),
      fresh: fresh,
      // The server has no order by title: every film is read before they are sorted.
      minPages: _sort == _Sort.title ? _titlePages : 1,
    );
  }

  /// Pull to refresh: a failure says why, what is loaded stays.
  Future<void> _refresh() async {
    final error = await _load();
    if (error != null && mounted) {
      showToast(context, error.message, kind: ToastKind.error);
    }
  }

  Future<void> _loadMore() async {
    final error = await _list.more(_reader());
    if (error != null && mounted) {
      showToast(context, error.message, kind: ToastKind.error);
    }
  }

  /// The log sheet leaves the watchlist in view, so it reads itself again here.
  Future<void> _log(ProfileFilmCard film) async {
    final saved = await context.push<Object?>(
      Paths.logFilm,
      extra: FilmRef.fromProfile(film),
    );
    if (saved == true && mounted) await _load();
  }

  Future<void> _remove(ProfileFilmCard film) async {
    final scope = AppScope.of(context);
    final api = scope.api;
    final session = scope.session;
    final epoch = session.epoch;
    try {
      await api.profile.removeFromWatchlist(filmId: film.id);
    } on DioException catch (error) {
      if (mounted) {
        showToast(context, ApiError.from(error).message, kind: ToastKind.error);
      }
      return;
    }
    if (!mounted) return;
    _list.edit(
      (films) => films..removeWhere((f) => f.id == film.id),
      removed: 1,
    );
    showToast(
      context,
      'Removed from your watchlist',
      actionLabel: 'Undo',
      onAction: () {
        // The toast outlives a log out: the film is not for the next account's watchlist.
        if (session.epoch == epoch) unawaited(_undo(api, film));
      },
    );
  }

  Future<void> _undo(SolarisApi api, ProfileFilmCard film) async {
    try {
      await api.profile.addToWatchlist(filmId: film.id);
    } on DioException catch (error) {
      if (mounted) {
        showToast(context, ApiError.from(error).message, kind: ToastKind.error);
      }
      return;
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
    final reload =
        sort.query != _sort.query || (sort == _Sort.title && _list.hasMore);
    setState(() => _sort = sort);
    if (reload) await _load(fresh: true);
  }

  Future<void> _toggleUnreleased() async {
    setState(() => _unreleased = !_unreleased);
    await _load(fresh: true);
  }

  List<ProfileFilmCard> _sorted(List<ProfileFilmCard> films) => switch (_sort) {
    _Sort.added || _Sort.release => films,
    _Sort.title => [
      ...films,
    ]..sort((a, b) => a.title.toLowerCase().compareTo(b.title.toLowerCase())),
  };

  @override
  Widget build(BuildContext context) {
    final films = _list.items;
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
          ? (_list.hasMore ? null : shown.length)
          : knownTotal(
              _list.total,
              shown: shown.length,
              hasMore: _list.hasMore,
            );
      return '${total ?? '${shown.length}+'} unreleased';
    }
    final total = knownTotal(
      _list.total,
      shown: loaded.length,
      hasMore: _list.hasMore,
    );
    final films = total == null
        ? '${loaded.length}+ films'
        : countOf(total, 'film');
    if (_list.hasMore) return films;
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
      onRefresh: _refresh,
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
          if (_list.hasMore && films != null)
            Padding(
              padding: const EdgeInsets.only(top: SolarisSpacing.s4),
              child: Button.secondary(
                id: '$_id.load-more',
                label: 'Show more films',
                loading: _list.loadingMore,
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
              // A film that is not out cannot be logged (FR-08.1).
              if (soon == null)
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
                  if (soon == null)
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
