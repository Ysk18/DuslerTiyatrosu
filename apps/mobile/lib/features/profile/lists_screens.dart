import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';
import 'package:share_plus/share_plus.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/connection.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_config.dart';
import '../../core/api/api_error.dart';
import '../../design/design.dart';
import '../../safety/safety.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'film_search.dart';
import 'list_editor.dart';
import 'parts.dart';
import 'refresh.dart';

/// The most pages of a watchlist read to mark the films already on it.
const _watchlistPages = 10;

/// The signed-in user's watchlist as film ids (its first pages), for the bookmarks.
Future<Set<int>> myWatchlistIds(SolarisApi api, String me) async {
  final ids = <int>{};
  for (var page = 1; page <= _watchlistPages; page++) {
    final answer = await api.profile.watchlist(username: me, page: page);
    ids.addAll(answer.films.map((f) => f.id));
    if (!answer.hasMore) break;
  }
  return ids;
}

// ── M-LISTS-02 ──

const _listsId = ScreenIds.lists;

/// A user's lists (M-LISTS-02, FR-07.3): collage, title and count each; my own has New list.
class ListsScreen extends StatefulWidget {
  const ListsScreen({super.key, required this.username});

  final String username;

  @override
  State<ListsScreen> createState() => _ListsScreenState();
}

class _ListsScreenState extends State<ListsScreen>
    with OnReconnect, ShownAgain {
  late final _lists = PagedList<ListSummaryDto>(() {
    if (mounted) setState(() {});
  });
  String? _me;
  bool _started = false;

  bool get _owner => _me != null && sameUser(_me!, widget.username);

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

  Future<PageOf<ListSummaryDto>> Function(int page) _reader() {
    final profile = AppScope.of(context).api.profile;
    return (page) async {
      final answer = await profile.lists(
        username: widget.username,
        page: page == 1 ? null : page,
      );
      return (
        items: answer.lists,
        hasMore: answer.hasMore,
        total: answer.total,
      );
    };
  }

  Future<ApiError?> _load() async {
    try {
      _me = await myUsername(context);
    } on DioException {
      // Read as a visitor.
    }
    return mounted ? _lists.load(_reader()) : null;
  }

  /// Pull to refresh: a failure says why, what is loaded stays.
  Future<void> _refresh() async {
    final error = await _load();
    if (error != null && mounted) {
      showToast(context, error.message, kind: ToastKind.error);
    }
  }

  Future<void> _loadMore() async {
    final error = await _lists.more(_reader());
    if (error != null && mounted) {
      showToast(context, error.message, kind: ToastKind.error);
    }
  }

  Future<void> _newList() => context.push(Paths.newList);

  @override
  Widget build(BuildContext context) {
    final title = _owner ? 'My lists' : 'Lists';
    final lists = _lists.items;
    return switch (lists) {
      Loading() => LoadingScreen(id: _listsId, title: title),
      Hidden() => const HiddenScreen(id: _listsId),
      Failed() => FailedScreen(id: _listsId, title: title, onRetry: _load),
      Ready(:final data) => SolarisScaffold(
        id: _listsId,
        onRefresh: _refresh,
        appBar: SolarisAppBar(
          id: _listsId,
          title: title,
          subtitle: _owner ? null : '@${widget.username}',
          actions: [
            if (_owner)
              AppBarAction(
                id: '$_listsId.new-list',
                icon: Symbols.add_rounded,
                label: 'New list',
                onPressed: () => unawaited(_newList()),
              ),
          ],
        ),
        body: data.isEmpty
            ? EmptyState(
                id: '$_listsId.empty',
                icon: Symbols.format_list_bulleted_rounded,
                title: 'No lists yet',
                text: _owner
                    ? 'Group films your way: a marathon plan, a rainy-day stack, a '
                          'list for a friend.'
                    : '@${widget.username} hasn\'t made any lists.',
                actionLabel: _owner ? 'New list' : null,
                onAction: _owner ? () => unawaited(_newList()) : null,
              )
            : Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  for (final list in data)
                    ListRow(id: '$_listsId.list-${list.id}', list: list),
                  if (_lists.hasMore)
                    Padding(
                      padding: const EdgeInsets.only(top: SolarisSpacing.s4),
                      child: Button.secondary(
                        id: '$_listsId.load-more',
                        label: 'Show more lists',
                        loading: _lists.loadingMore,
                        onPressed: _loadMore,
                      ),
                    ),
                ],
              ),
      ),
    };
  }
}

// ── M-LISTS-04 ──

const _listId = ScreenIds.listDetail;

enum _View { list, grid }

/// A list (M-LISTS-04, FR-07.3): title, description, owner and count, then the films in
/// order as numbered rows or a grid. My own list: Edit, Delete and Add films (several in one
/// sheet); order and removal are edited in Edit list and saved once (UI-075). Someone else's: a
/// watchlist bookmark per film and Share / Report.
class ListScreen extends StatefulWidget {
  const ListScreen({super.key, required this.listId});

  final String listId;

  @override
  State<ListScreen> createState() => _ListScreenState();
}

class _ListScreenState extends State<ListScreen> with OnReconnect, ShownAgain {
  Load<ListDto> _list = const Loading();
  List<ProfileFilmCard> _films = [];
  String? _me;

  /// The films on my watchlist; `null` while unknown: then no bookmark shows, so none lies.
  Set<int>? _watchlist;
  final Set<int> _watchlistBusy = {};
  _View _view = _View.list;
  bool _started = false;

  bool get _owner {
    final list = _list;
    return _me != null &&
        list is Ready<ListDto> &&
        sameUser(list.data.username, _me!);
  }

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

  /// Reads the list. Answers the error of a failed read; the loaded list stays then.
  Future<ApiError?> _load() async {
    final api = AppScope.of(context).api;
    try {
      _me = await myUsername(context);
    } on DioException {
      // Read as a visitor.
    }
    if (!mounted) return null;
    final result = await load(() => readWholeList(api, widget.listId));
    if (!mounted) return null;
    setState(() {
      switch (result) {
        case Ready(data: (final first, final films)):
          _list = Ready(first);
          _films = films;
        case Hidden():
          _list = const Hidden();
        case Failed(:final error):
          _list = keepShown(_list, Failed(error));
        case Loading():
          break;
      }
    });
    if (result is Failed<(ListDto, List<ProfileFilmCard>)>) return result.error;
    final list = _list;
    final me = _me;
    if (list is! Ready<ListDto> || me == null || _owner) return null;
    // A visitor: my watchlist for the bookmarks. The owner's id for Report and Block comes
    // with the list (BG-PROF-10).
    try {
      final ids = await myWatchlistIds(api, me);
      if (mounted) setState(() => _watchlist = ids);
    } on DioException {
      // Without it the bookmarks stay as they are, or away.
    }
    return null;
  }

  /// Pull to refresh: a failure says why, what is loaded stays.
  Future<void> _refresh() async {
    final error = await _load();
    if (error != null && mounted) {
      showToast(context, error.message, kind: ToastKind.error);
    }
  }

  ListDto? get _data => switch (_list) {
    Ready(:final data) => data,
    _ => null,
  };

  Future<void> _edit() => context.push(Paths.listEdit(widget.listId));

  Future<void> _delete() async {
    final list = _data;
    if (list == null) return;
    final deleted = await confirmDeleteList(
      context,
      id: '$_listId.delete-dialog',
      listId: widget.listId,
      title: list.title,
    );
    if (!deleted || !mounted) return;
    showToast(context, 'List deleted');
    leaveScreen(context, result: true);
  }

  Future<void> _addFilms() async {
    final list = _data;
    if (list == null) return;
    final chosen = await showFilmSearchSheet(
      context,
      id: '$_listId.add-sheet',
      title: 'Add to "${list.title}"',
      multi: true,
      already: {for (final f in _films) f.id},
      actionLabel: (films) => films.length == 1
          ? 'Add ${films.single.title}'
          : 'Add ${films.length} films',
    );
    if (chosen.isEmpty || !mounted) return;
    final api = AppScope.of(context).api;
    final added = <ProfileFilmCard>[];
    String? problem;
    for (final film in chosen.take(listFilmLimit - _films.length)) {
      try {
        await api.profile.addToList(
          listId: widget.listId,
          body: AddFilmRequest(filmId: film.id),
        );
        added.add(FilmRef.fromCatalog(film).toCard());
      } on DioException catch (error) {
        final apiError = ApiError.from(error);
        if (apiError.status != 409) problem ??= apiError.message;
      }
    }
    if (!mounted) return;
    setState(() => _films = [..._films, ...added]);
    if (problem != null) {
      showToast(context, problem, kind: ToastKind.error);
    } else if (added.length == 1) {
      showToast(context, 'Added to ${list.title}');
    } else if (added.isNotEmpty) {
      showToast(context, '${added.length} films added to ${list.title}');
    } else {
      showToast(context, 'Already in ${list.title}');
    }
  }

  Future<void> _toggleWatchlist(
    ProfileFilmCard film, {
    bool undo = false,
  }) async {
    final watchlist = _watchlist;
    if (watchlist == null || _watchlistBusy.contains(film.id)) return;
    final api = AppScope.of(context).api;
    final on = watchlist.contains(film.id);
    setState(() => _watchlistBusy.add(film.id));
    try {
      if (on) {
        await api.profile.removeFromWatchlist(filmId: film.id);
      } else {
        await api.profile.addToWatchlist(filmId: film.id);
      }
      if (!mounted) return;
      setState(() {
        final now = _watchlist ?? watchlist;
        _watchlist = on ? ({...now}..remove(film.id)) : {...now, film.id};
      });
      if (!undo) {
        showToast(
          context,
          on ? 'Removed from your watchlist' : 'Added to your watchlist',
          actionLabel: 'Undo',
          onAction: () => unawaited(_toggleWatchlist(film, undo: true)),
        );
      }
    } on DioException catch (error) {
      if (mounted) {
        showToast(context, ApiError.from(error).message, kind: ToastKind.error);
      }
    } finally {
      if (mounted) setState(() => _watchlistBusy.remove(film.id));
    }
  }

  Future<void> _share(ListDto list) async {
    final link = Uri.parse(ApiConfig.webBaseUrl()).resolve(Paths.list(list.id));
    await SharePlus.instance.share(ShareParams(uri: link, title: list.title));
  }

  @override
  Widget build(BuildContext context) {
    final list = _list;
    return switch (list) {
      Loading() => const LoadingScreen(id: _listId),
      Hidden() => const HiddenScreen(id: _listId),
      Failed() => FailedScreen(id: _listId, onRetry: _load),
      Ready(:final data) => _page(data),
    };
  }

  Widget _page(ListDto list) {
    final colors = context.colors;
    final type = context.type;
    final owner = _owner;
    final signedIn = _me != null;
    final updated = _updatedDay(list.updatedAt);
    final description = list.description?.trim() ?? '';
    final header = Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Semantics(
          header: true,
          child: DisplayText(list.title, style: type.displayM),
        ),
        if (description.isNotEmpty) ...[
          const SizedBox(height: SolarisSpacing.s2),
          Text(
            description,
            style: type.bodyM.copyWith(color: colors.textSecondary),
          ),
        ],
        const SizedBox(height: SolarisSpacing.s3),
        Row(
          children: [
            Flexible(
              child: _OwnerLink(owner: list.owner, mine: owner),
            ),
            Text(
              ' · ${countOf(_films.length, 'film')}',
              style: type.labelM.copyWith(
                color: colors.textSecondary,
                fontWeight: FontWeight.w400,
              ),
            ),
            const Spacer(),
            if (_films.isNotEmpty)
              Container(
                decoration: BoxDecoration(
                  borderRadius: BorderRadius.circular(SolarisRadius.m),
                  border: Border.all(color: colors.outlineSubtle),
                ),
                child: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    IconAction(
                      id: '$_listId.view-list',
                      icon: Symbols.format_list_numbered_rounded,
                      label: 'Show as a list',
                      selected: _view == _View.list,
                      onPressed: () => setState(() => _view = _View.list),
                    ),
                    IconAction(
                      id: '$_listId.view-grid',
                      icon: Symbols.grid_view_rounded,
                      label: 'Show as a grid',
                      selected: _view == _View.grid,
                      onPressed: () => setState(() => _view = _View.grid),
                    ),
                  ],
                ),
              ),
          ],
        ),
        // The day the list last changed (BG-PROF-10, UI-075).
        if (updated != null)
          withTestId(
            '$_listId.updated',
            Text(
              'Updated $updated',
              style: type.labelM.copyWith(
                color: colors.textTertiary,
                fontWeight: FontWeight.w400,
              ),
            ),
          ),
        if (owner) ...[
          const SizedBox(height: SolarisSpacing.s3),
          Button.secondary(
            id: '$_listId.add-films',
            label: 'Add films',
            icon: Symbols.add_rounded,
            expand: true,
            onPressed: _films.length >= listFilmLimit ? null : _addFilms,
          ),
        ],
        const SizedBox(height: SolarisSpacing.s3),
      ],
    );

    final Widget films;
    if (_films.isEmpty) {
      films = EmptyState(
        id: '$_listId.empty',
        icon: Symbols.movie_rounded,
        title: owner ? 'This list is empty' : 'Nothing here yet',
        text: owner
            ? 'Add the films you want in it, then put them in order.'
            : 'The films of this list show here.',
      );
    } else if (_view == _View.grid) {
      films = PosterGrid(
        columns: 3,
        children: [
          for (var i = 0; i < _films.length; i++)
            _GridItem(
              index: i,
              film: _films[i],
              bookmark: signedIn && !owner && _watchlist != null,
              onWatchlist: _watchlist?.contains(_films[i].id) ?? false,
              onBookmark: () => unawaited(_toggleWatchlist(_films[i])),
            ),
        ],
      );
    } else {
      films = Column(
        children: [
          for (var i = 0; i < _films.length; i++)
            _FilmRow(
              index: i,
              film: _films[i],
              bookmark: signedIn && !owner && _watchlist != null,
              onWatchlist: _watchlist?.contains(_films[i].id) ?? false,
              onBookmark: () => unawaited(_toggleWatchlist(_films[i])),
            ),
        ],
      );
    }

    return SolarisScaffold(
      id: _listId,
      onRefresh: _refresh,
      appBar: SolarisAppBar(
        id: _listId,
        actions: [
          if (owner) ...[
            AppBarAction(
              id: '$_listId.edit',
              icon: Symbols.edit_rounded,
              label: 'Edit list',
              onPressed: () => unawaited(_edit()),
            ),
            AppBarAction(
              id: '$_listId.delete',
              icon: Symbols.delete_rounded,
              label: 'Delete list',
              onPressed: () => unawaited(_delete()),
            ),
          ] else if (signedIn)
            SafetyMenuButton(
              id: '$_listId.more',
              target: ReportTarget.list(
                id: list.id,
                subtitle: list.title,
                author: (id: list.owner.id, username: list.owner.username),
              ),
              items: [
                SafetyMenuItem(
                  id: '$_listId.more.share',
                  icon: Symbols.ios_share_rounded,
                  label: 'Share list',
                  onSelected: () => unawaited(_share(list)),
                ),
              ],
              onBlocked: () => leaveScreen<void>(context, fallback: Paths.home),
            ),
        ],
      ),
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [header, films],
      ),
    );
  }
}

/// "3 Nov 2026": the day a list last changed, or `null` when it is not known (the contract
/// placeholder answers the Unix epoch).
String? _updatedDay(DateTime time) {
  if (time.millisecondsSinceEpoch <= 0) return null;
  return longDate(time.toLocal());
}

/// The list's owner from the list (BG-PROF-10): photo, display name (else the username) and
/// tick; their cinema, or the Profile tab for my own list (UI-139: never a second copy of my
/// cinema on top of the tab).
class _OwnerLink extends StatelessWidget {
  const _OwnerLink({required this.owner, required this.mine});

  final ListOwnerDto owner;
  final bool mine;

  @override
  Widget build(BuildContext context) {
    final type = context.type;
    final username = owner.username;
    final shown = owner.displayName?.trim();
    final name = shown == null || shown.isEmpty ? username : shown;
    final child = Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        ProfilePhoto(
          username: username,
          name: name,
          version: owner.photoVersion,
          size: 28,
        ),
        const SizedBox(width: SolarisSpacing.s2),
        Flexible(
          child: Text(
            name,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: type.labelL,
          ),
        ),
        if (owner.verified) ...[
          const SizedBox(width: SolarisSpacing.s1),
          const BlueTick(id: '$_listId.owner-verified', size: 14),
        ],
      ],
    );
    if (!mine) {
      return UserLink(id: '$_listId.owner', username: username, child: child);
    }
    return withTestId(
      '$_listId.owner',
      Semantics(
        link: true,
        label: 'Your cinema',
        excludeSemantics: true,
        onTap: () => context.go(Paths.profile),
        child: InkWell(
          onTap: () => context.go(Paths.profile),
          child: ConstrainedBox(
            constraints: const BoxConstraints(minHeight: SolarisSize.touchMin),
            child: child,
          ),
        ),
      ),
    );
  }
}

class _Bookmark extends StatelessWidget {
  const _Bookmark({
    required this.id,
    required this.title,
    required this.on,
    required this.onTap,
  });

  final String id;
  final String title;
  final bool on;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) => IconAction(
    id: id,
    icon: Symbols.bookmark_rounded,
    label: on
        ? 'Remove $title from my watchlist'
        : 'Add $title to my watchlist',
    selected: on,
    onPressed: onTap,
  );
}

class _FilmRow extends StatelessWidget {
  const _FilmRow({
    required this.index,
    required this.film,
    required this.bookmark,
    required this.onWatchlist,
    required this.onBookmark,
  });

  final int index;
  final ProfileFilmCard film;
  final bool bookmark;
  final bool onWatchlist;
  final VoidCallback onBookmark;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final id = '$_listId.film-${film.id}';
    final year = film.releaseYear;
    return Container(
      constraints: const BoxConstraints(minHeight: 76),
      decoration: BoxDecoration(
        border: Border(bottom: BorderSide(color: colors.surface2)),
      ),
      child: Row(
        children: [
          SizedBox(
            width: 32,
            child: ExcludeSemantics(
              child: Text(
                '${index + 1}',
                textAlign: TextAlign.center,
                style: type.displayS.copyWith(color: colors.textTertiary),
              ),
            ),
          ),
          const SizedBox(width: SolarisSpacing.s2),
          Expanded(
            child: FilmLink(
              id: id,
              filmId: film.id,
              title: film.title,
              label:
                  '${index + 1}. ${film.title}${year == null ? '' : ', $year'}',
              child: Padding(
                padding: const EdgeInsets.symmetric(
                  vertical: SolarisSpacing.s2,
                ),
                child: Row(
                  children: [
                    PosterImage(
                      posterUrl: tmdbImage(
                        film.posterPath,
                        size: TmdbSize.w185,
                      ),
                      width: 40,
                    ),
                    const SizedBox(width: SolarisSpacing.s3),
                    Expanded(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Text(
                            film.title,
                            maxLines: 2,
                            overflow: TextOverflow.ellipsis,
                            style: type.titleM.copyWith(fontSize: 15),
                          ),
                          if (_yearAndDirectors(film) case final line?)
                            Text(
                              line,
                              maxLines: 2,
                              overflow: TextOverflow.ellipsis,
                              style: type.labelM.copyWith(
                                color: colors.textTertiary,
                                fontWeight: FontWeight.w400,
                              ),
                            ),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ),
          if (bookmark)
            _Bookmark(
              id: '$id.watchlist',
              title: film.title,
              on: onWatchlist,
              onTap: onBookmark,
            ),
        ],
      ),
    );
  }
}

/// "2014 · Nuri Bilge Ceylan": the year and the directors in credit order (BG-PROF-04).
String? _yearAndDirectors(ProfileFilmCard film) {
  final parts = [
    if (film.releaseYear != null) '${film.releaseYear}',
    if (film.directors.isNotEmpty) film.directors.map((d) => d.name).join(', '),
  ];
  return parts.isEmpty ? null : parts.join(' · ');
}

class _GridItem extends StatelessWidget {
  const _GridItem({
    required this.index,
    required this.film,
    required this.bookmark,
    required this.onWatchlist,
    required this.onBookmark,
  });

  final int index;
  final ProfileFilmCard film;
  final bool bookmark;
  final bool onWatchlist;
  final VoidCallback onBookmark;

  @override
  Widget build(BuildContext context) {
    final id = '$_listId.film-${film.id}';
    return LayoutBuilder(
      builder: (context, constraints) =>
          _stack(context, id, constraints.maxWidth / SolarisSize.posterRatio),
    );
  }

  Widget _stack(BuildContext context, String id, double posterHeight) {
    final colors = context.colors;
    final type = context.type;
    return Stack(
      children: [
        PosterCard(
          id: id,
          filmId: film.id,
          title: film.title,
          year: film.releaseYear,
          posterUrl: tmdbImage(film.posterPath),
          size: PosterSize.grid,
          caption: true,
          captionDetail: film.releaseYear?.toString(),
          onWatchlist: onWatchlist,
        ),
        Positioned(
          left: 0,
          top: 0,
          child: ExcludeSemantics(
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
              decoration: BoxDecoration(
                color: colors.surface0,
                borderRadius: const BorderRadius.only(
                  topLeft: Radius.circular(SolarisRadius.poster),
                  bottomRight: Radius.circular(SolarisRadius.s),
                ),
              ),
              child: Text(
                '${index + 1}',
                style: type.displayS.copyWith(fontSize: 18),
              ),
            ),
          ),
        ),
        if (bookmark)
          // On the poster's lower right corner, on a dark disc so it reads on any poster.
          Positioned(
            right: 0,
            top: posterHeight - SolarisSize.touchMin,
            child: DecoratedBox(
              decoration: BoxDecoration(
                color: colors.surface0.withValues(alpha: 0.85),
                shape: BoxShape.circle,
              ),
              child: _Bookmark(
                id: '$id.watchlist',
                title: film.title,
                on: onWatchlist,
                onTap: onBookmark,
              ),
            ),
          ),
      ],
    );
  }
}
