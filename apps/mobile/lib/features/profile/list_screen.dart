import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/profile/models/add_film_request.dart';
import '../../api/generated/profile/models/list_dto.dart';
import '../../api/generated/profile/models/list_order_request.dart';
import '../../api/generated/profile/models/profile_film_card.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import '../safety/report_sheet.dart';
import '../safety/safety_menu.dart';
import '../system/not_found_screen.dart';
import 'cinema_screen.dart';
import 'owner_sheets.dart';
import 'profile_parts.dart';
import 'share_link.dart';

enum _Status { loading, hidden, failed, ready }

/// A list (M-LISTS-04; FR-07.7, FR-07.8): its films in the owner's order, numbered. A removed
/// or hidden list is the not-found screen. The owner adds, removes and reorders films, renames
/// and deletes the list.
class ListScreen extends StatefulWidget {
  const ListScreen({super.key, required this.listId});

  final String listId;

  @override
  State<ListScreen> createState() => _ListScreenState();
}

class _ListScreenState extends State<ListScreen> {
  static const _id = ScreenIds.listDetail;

  Future<String?>? _viewer;
  var _status = _Status.loading;

  /// The first page: the list's own fields.
  ListDto? _list;
  var _films = <ProfileFilmCard>[];
  var _page = 0;
  var _hasMore = false;
  var _loadingMore = false;
  var _own = false;

  /// Who is looking; `null` when unknown, and then no ⋯ is offered (never on my own list).
  String? _viewerName;
  var _busy = false;
  String? _error;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_viewer == null) {
      _viewer = signedInUsername(context);
      _load();
    }
  }

  /// Reads the list again from its first page.
  Future<void> _load() async {
    final api = AppScope.of(context).api.profile;
    try {
      final list = await api.list(listId: widget.listId, page: 1);
      final viewer = await _viewer;
      if (!mounted) return;
      setState(() {
        _list = list;
        _films = [...list.films];
        _page = 1;
        _hasMore = list.hasMore;
        _viewerName = viewer;
        _own =
            viewer != null &&
            viewer.toLowerCase() == list.username.toLowerCase();
        _status = _Status.ready;
      });
    } catch (error) {
      if (!mounted) return;
      setState(
        () => _status = isNotFound(error) ? _Status.hidden : _Status.failed,
      );
    }
  }

  Future<void> _loadMore() async {
    if (_loadingMore || !_hasMore) return;
    setState(() => _loadingMore = true);
    try {
      final list = await AppScope.of(context).api.profile
          .list(listId: widget.listId, page: _page + 1);
      if (!mounted) return;
      setState(() {
        _films = [..._films, ...list.films];
        _page += 1;
        _hasMore = list.hasMore;
      });
    } catch (_) {
      // The loaded films stay, and so does the button.
    } finally {
      if (mounted) setState(() => _loadingMore = false);
    }
  }

  /// Runs an owner's change, then shows [done] and reads the list again, or, with [apply],
  /// applies the change to the loaded films instead (a move keeps every loaded page); a
  /// refusal shows why.
  Future<void> _write(
    Future<void> Function() run,
    String done, {
    List<ProfileFilmCard> Function()? apply,
  }) async {
    if (_busy) return;
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await run();
      if (!mounted) return;
      showToast(context, done);
      if (apply == null) {
        await _load();
      } else {
        setState(() => _films = apply());
      }
    } catch (error) {
      if (mounted) {
        setState(
          () => _error = failureText(
            error,
            "Couldn't save the change. Try again.",
          ),
        );
      }
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _addFilm(ListDto list) async {
    final film = await pickFilm(context, id: '$_id.add-sheet');
    if (film == null || !mounted) return;
    final api = AppScope.of(context).api.profile;
    await _write(
      () => api.addToList(
        listId: list.id,
        body: AddFilmRequest(filmId: film.id),
      ),
      'Added to ${list.title}',
    );
  }

  Future<void> _edit(ListDto list) async {
    final api = AppScope.of(context).api.profile;
    final saved = await editListTexts(
      context,
      heading: 'Edit list',
      title: list.title,
      description: list.description,
      save: (texts) => api.changeList(listId: list.id, body: texts),
    );
    if (!saved || !mounted) return;
    showToast(context, 'List saved');
    await _load();
  }

  Future<void> _delete(ListDto list) async {
    final api = AppScope.of(context).api.profile;
    if (!await confirm(
      context,
      id: '$_id.delete-dialog',
      title: 'Delete this list?',
      text:
          '“${list.title}” and its order will be gone. The films stay in your '
          'diary and watchlist.',
      action: 'Delete list',
    )) {
      return;
    }
    setState(() => _error = null);
    try {
      await api.deleteList(listId: list.id);
      if (!mounted) return;
      if (context.canPop()) {
        context.pop(true);
      } else {
        context.go(Routes.cinema(list.username));
      }
    } catch (error) {
      if (mounted) {
        setState(
          () => _error = failureText(
            error,
            "Couldn't delete the list. Try again.",
          ),
        );
      }
    }
  }

  void _move(ListDto list, int index, int step) {
    final films = moved(_films, index, step);
    final order = films.map((film) => film.id).toList();
    final api = AppScope.of(context).api.profile;
    _write(
      () => api.reorderList(
        listId: list.id,
        body: ListOrderRequest(films: order),
      ),
      'Order saved',
      apply: () => films,
    );
  }

  @override
  Widget build(BuildContext context) {
    final list = _list;
    if (_status == _Status.hidden) return const NotFoundScreen();
    return TestId(
      _id,
      child: Scaffold(
        appBar: AppBar(
          title: const Text('List'),
          actions: [
            if (list != null && _viewerName != null && !_own)
              _menu(context, list),
          ],
        ),
        body: switch (_status) {
          _Status.ready when list != null => _content(context, list),
          _Status.failed => FailedLoad(
            id: '$_id.try-again',
            retry: () {
              setState(() => _status = _Status.loading);
              _load();
            },
          ),
          _ => const LoadingLine(),
        },
      ),
    );
  }

  /// The ⋯ of someone else's list (M-LISTS-04.list-menu-report, FR-02.8): Share list and
  /// Report list. Lists get no Block entry in the design; their author is blocked from the
  /// cinema.
  Widget _menu(BuildContext context, ListDto list) {
    const menuId = '$_id.more';
    return SafetyMenuButton(
      id: menuId,
      target: ReportTarget.list(
        id: list.id,
        subtitle: '${list.title} by @${list.username}',
      ),
      items: [
        shareItem(
          context,
          menuId: menuId,
          label: 'Share list',
          link: webLink(Routes.list(list.id)),
        ),
      ],
    );
  }

  Widget _content(BuildContext context, ListDto list) {
    final text = Theme.of(context).textTheme;
    final palette = context.palette;
    final description = list.description;
    return ListView(
      padding: const EdgeInsets.all(SolarisSpacing.s4),
      children: [
        Text(list.title, style: text.headlineSmall),
        const SizedBox(height: SolarisSpacing.s1),
        TestId(
          '$_id.owner',
          child: Semantics(
            button: true,
            child: InkWell(
              onTap: () => context.push(Routes.cinema(list.username)),
              child: Padding(
                padding: const EdgeInsets.symmetric(
                  vertical: SolarisSpacing.s2,
                ),
                child: Text(
                  'A list by ${list.username}',
                  style: TextStyle(
                    color: palette.textSecondary,
                    decoration: TextDecoration.underline,
                  ),
                ),
              ),
            ),
          ),
        ),
        if (description != null && description.isNotEmpty) Text(description),
        if (_own) ...[
          const SizedBox(height: SolarisSpacing.s3),
          Wrap(
            spacing: SolarisSpacing.s2,
            runSpacing: SolarisSpacing.s2,
            children: [
              TestId(
                '$_id.add-films',
                child: FilledButton.icon(
                  onPressed: _busy ? null : () => _addFilm(list),
                  icon: const Icon(Icons.add),
                  label: const Text('Add films'),
                ),
              ),
              TestId(
                '$_id.edit',
                child: OutlinedButton(
                  onPressed: () => _edit(list),
                  child: const Text('Edit list'),
                ),
              ),
              TestId(
                '$_id.delete',
                child: TextButton(
                  style: TextButton.styleFrom(
                    foregroundColor: palette.dangerText,
                  ),
                  onPressed: () => _delete(list),
                  child: const Text('Delete list'),
                ),
              ),
            ],
          ),
        ],
        ErrorLine(_error),
        if (_own && _hasMore)
          Text(
            'Load every film to change the order.',
            style: TextStyle(color: palette.textSecondary),
          ),
        const SizedBox(height: SolarisSpacing.s2),
        if (_films.isEmpty) const EmptyState(title: 'This list is empty'),
        for (final (index, film) in _films.indexed)
          _FilmRow(
            id: '$_id.film-${film.id}',
            number: index + 1,
            film: film,
            owner: _own
                ? _RowActions(
                    canMove: !_hasMore,
                    first: index == 0,
                    last: index == _films.length - 1,
                    up: () => _move(list, index, -1),
                    down: () => _move(list, index, 1),
                    remove: _busy
                        ? null
                        : () => _write(
                            () => AppScope.of(context).api.profile
                                .removeFromList(
                                  listId: list.id,
                                  filmId: film.id,
                                ),
                            'Removed from ${list.title}',
                          ),
                  )
                : null,
          ),
        if (_hasMore)
          Padding(
            padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s4),
            child: Center(
              child: TestId(
                '$_id.load-more',
                child: OutlinedButton(
                  onPressed: _loadingMore ? null : _loadMore,
                  child: Text(_loadingMore ? 'Loading…' : 'Load more'),
                ),
              ),
            ),
          ),
      ],
    );
  }
}

class _RowActions {
  const _RowActions({
    required this.canMove,
    required this.first,
    required this.last,
    required this.up,
    required this.down,
    required this.remove,
  });

  final bool canMove;
  final bool first;
  final bool last;
  final VoidCallback up;
  final VoidCallback down;
  final VoidCallback? remove;
}

class _FilmRow extends StatelessWidget {
  const _FilmRow({
    required this.id,
    required this.number,
    required this.film,
    required this.owner,
  });

  final String id;
  final int number;
  final ProfileFilmCard film;
  final _RowActions? owner;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final year = film.releaseYear;
    final actions = owner;
    return TestId(
      id,
      child: Padding(
        padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s2),
        child: Row(
          children: [
            SizedBox(
              width: SolarisSpacing.s6,
              child: Text(
                '$number',
                style: SolarisText.monoS.copyWith(color: palette.textTertiary),
              ),
            ),
            Expanded(
              child: FilmLink(
                film: film,
                child: Row(
                  children: [
                    ProfilePoster(film: film, width: SolarisSpacing.s10),
                    const SizedBox(width: SolarisSpacing.s3),
                    Expanded(
                      child: Text(
                        year == null ? film.title : '${film.title} · $year',
                        maxLines: 2,
                        overflow: TextOverflow.ellipsis,
                      ),
                    ),
                  ],
                ),
              ),
            ),
            if (actions != null) ...[
              if (actions.canMove) ...[
                TestId(
                  '$id.up',
                  child: IconButton(
                    tooltip: 'Move up: ${film.title}',
                    onPressed: actions.first ? null : actions.up,
                    icon: const Icon(Icons.arrow_upward),
                  ),
                ),
                TestId(
                  '$id.down',
                  child: IconButton(
                    tooltip: 'Move down: ${film.title}',
                    onPressed: actions.last ? null : actions.down,
                    icon: const Icon(Icons.arrow_downward),
                  ),
                ),
              ],
              TestId(
                '$id.remove',
                child: IconButton(
                  tooltip: 'Remove from list: ${film.title}',
                  onPressed: actions.remove,
                  icon: const Icon(Icons.close),
                ),
              ),
            ],
          ],
        ),
      ),
    );
  }
}
