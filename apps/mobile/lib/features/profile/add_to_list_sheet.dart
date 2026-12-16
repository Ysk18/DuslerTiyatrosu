import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/profile/models/add_film_request.dart';
import '../../api/generated/profile/models/list_request.dart';
import '../../api/generated/profile/models/list_summary_dto.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'profile_parts.dart';

/// Opens the Add to list sheet (M-LISTS-01, FR-07.7) for film [filmId].
Future<void> showAddToListSheet(BuildContext context, {required int filmId}) =>
    showModalBottomSheet<void>(
      context: context,
      useRootNavigator: true,
      isScrollControlled: true,
      useSafeArea: true,
      showDragHandle: true,
      builder: (_) =>
          AddToListSheet(filmId: filmId, scope: AppScope.of(context)),
    );

/// M-LISTS-01: the viewer's own lists, one checkbox each, and "New list" inline
/// (`.new-list-inline`). Every tick saves at once (`POST`/`DELETE /api/lists/{id}/films`).
///
/// The API does not say which lists hold a film: a list starts ticked only when the film is
/// among its first four (the preview), and an add the server answers with `409` ("already on
/// the list") ticks it, as on the web (W-LISTS-01).
///
/// Test ids: `M-LISTS-01`, `.list-<id>`, `.new-list`, `.new-list-title`, `.create`,
/// `.load-more`, `.status`, `.error`, `.done`.
class AddToListSheet extends StatefulWidget {
  const AddToListSheet({super.key, required this.filmId, required this.scope});

  final int filmId;

  /// The screen's scope: the sheet lives on the root navigator.
  final AppScope scope;

  @override
  State<AddToListSheet> createState() => _AddToListSheetState();
}

enum _Status { loading, failed, ready }

class _AddToListSheetState extends State<AddToListSheet> {
  static const _id = ScreenIds.addToList;

  final _title = TextEditingController();
  var _status = _Status.loading;
  String? _username;
  final _lists = <ListSummaryDto>[];
  final _holding = <String>{};
  var _page = 0;
  var _hasMore = false;
  var _loadingMore = false;
  var _creating = false;
  var _busy = false;
  String? _done;
  String? _error;

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    _title.dispose();
    super.dispose();
  }

  Future<void> _load() async {
    setState(() => _status = _Status.loading);
    try {
      final api = widget.scope.api;
      final username = _username ??= (await api.auth.me()).username;
      final page = await api.profile.lists(username: username, page: 1);
      if (!mounted) return;
      setState(() {
        _lists
          ..clear()
          ..addAll(page.lists);
        _holding
          ..clear()
          ..addAll(_knownHolders(page.lists));
        _page = page.page;
        _hasMore = page.hasMore;
        _status = _Status.ready;
      });
    } on DioException {
      if (mounted) setState(() => _status = _Status.failed);
    }
  }

  Future<void> _loadMore() async {
    final username = _username;
    if (username == null || _loadingMore) return;
    setState(() => _loadingMore = true);
    try {
      final page = await widget.scope.api.profile.lists(
        username: username,
        page: _page + 1,
      );
      if (!mounted) return;
      setState(() {
        _lists.addAll(page.lists);
        _holding.addAll(_knownHolders(page.lists));
        _page = page.page;
        _hasMore = page.hasMore;
      });
    } on DioException {
      if (mounted) setState(() => _error = "Couldn't load more. Try again.");
    } finally {
      if (mounted) setState(() => _loadingMore = false);
    }
  }

  Iterable<String> _knownHolders(List<ListSummaryDto> lists) => lists
      .where((list) => list.preview.any((film) => film.id == widget.filmId))
      .map((list) => list.id);

  /// Runs one change at a time; [work] answers the line to show once it is saved.
  Future<void> _run(Future<String> Function() work) async {
    if (_busy) return;
    setState(() {
      _busy = true;
      _done = null;
      _error = null;
    });
    try {
      final done = await work();
      if (mounted) setState(() => _done = done);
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

  void _toggle(ListSummaryDto list) => _run(() async {
    final api = widget.scope.api.profile;
    if (_holding.contains(list.id)) {
      await api.removeFromList(listId: list.id, filmId: widget.filmId);
      _mark(list, false);
      return 'Removed from ${list.title}';
    }
    try {
      await api.addToList(
        listId: list.id,
        body: AddFilmRequest(filmId: widget.filmId),
      );
    } on DioException catch (error) {
      if (error.response?.statusCode != 409) rethrow;
      // Already on it: the API could not tell before.
      _mark(list, true, counted: false);
      return 'Already on ${list.title}';
    }
    _mark(list, true);
    return 'Added to ${list.title}';
  });

  /// Ticks or unticks [list]; [counted] changes its film count too.
  void _mark(ListSummaryDto list, bool on, {bool counted = true}) {
    if (!mounted) return;
    setState(() {
      if (on) {
        _holding.add(list.id);
      } else {
        _holding.remove(list.id);
      }
      if (!counted) return;
      final index = _lists.indexWhere((other) => other.id == list.id);
      if (index < 0) return;
      final old = _lists[index];
      _lists[index] = ListSummaryDto(
        id: old.id,
        title: old.title,
        description: old.description,
        filmCount: old.filmCount + (on ? 1 : -1),
        preview: old.preview,
      );
    });
  }

  /// `.new-list-inline`: Create makes the list and puts the film on it straight away.
  void _create() {
    final title = _title.text.trim();
    if (title.isEmpty) return;
    _run(() async {
      final api = widget.scope.api.profile;
      final created = await api.createList(body: ListRequest(title: title));
      await api.addToList(
        listId: created.id,
        body: AddFilmRequest(filmId: widget.filmId),
      );
      if (mounted) {
        setState(() {
          _lists.insert(
            0,
            ListSummaryDto(
              id: created.id,
              title: title,
              filmCount: 1,
              preview: const [],
            ),
          );
          _holding.add(created.id);
          _creating = false;
          _title.clear();
        });
      }
      return 'Added to $title';
    });
  }

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    return TestId(
      _id,
      child: Padding(
        padding: EdgeInsets.only(
          left: SolarisSpacing.s4,
          right: SolarisSpacing.s4,
          bottom: MediaQuery.viewInsetsOf(context).bottom + SolarisSpacing.s4,
        ),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Semantics(
              header: true,
              child: Text(
                'Add to list'.toUpperCase(),
                style: text.headlineSmall,
              ),
            ),
            const SizedBox(height: SolarisSpacing.s3),
            if (_status == _Status.ready) _newList(context),
            Flexible(child: _body(context)),
            if (_done case final done?)
              Padding(
                padding: const EdgeInsets.only(top: SolarisSpacing.s2),
                child: TestId(
                  '$_id.status',
                  child: Semantics(
                    liveRegion: true,
                    child: Text(
                      done,
                      style: text.bodyMedium?.copyWith(
                        color: context.palette.textSecondary,
                      ),
                    ),
                  ),
                ),
              ),
            if (_error case final error?)
              Padding(
                padding: const EdgeInsets.only(top: SolarisSpacing.s2),
                child: TestId('$_id.error', child: ErrorLine(error)),
              ),
            const SizedBox(height: SolarisSpacing.s4),
            TestId(
              '$_id.done',
              child: FilledButton(
                onPressed: () => Navigator.of(context).pop(),
                child: const Text('Done'),
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _newList(BuildContext context) {
    if (!_creating) {
      return Align(
        alignment: Alignment.centerLeft,
        child: TestId(
          '$_id.new-list',
          child: TextButton.icon(
            onPressed: _busy ? null : () => setState(() => _creating = true),
            icon: const Icon(Icons.add),
            label: const Text('New list'),
          ),
        ),
      );
    }
    return Padding(
      padding: const EdgeInsets.only(bottom: SolarisSpacing.s2),
      child: Row(
        children: [
          Expanded(
            child: TestId(
              '$_id.new-list-title',
              child: TextField(
                controller: _title,
                autofocus: true,
                maxLength: 100,
                enabled: !_busy,
                textInputAction: TextInputAction.done,
                decoration: const InputDecoration(
                  labelText: 'List name',
                  counterText: '',
                ),
                onChanged: (_) => setState(() {}),
                onSubmitted: (_) => _create(),
              ),
            ),
          ),
          const SizedBox(width: SolarisSpacing.s2),
          TestId(
            '$_id.create',
            child: FilledButton(
              onPressed: _busy || _title.text.trim().isEmpty ? null : _create,
              child: const Text('Create'),
            ),
          ),
        ],
      ),
    );
  }

  Widget _body(BuildContext context) {
    switch (_status) {
      case _Status.loading:
        return const LoadingLine();
      case _Status.failed:
        return FailedLoad(id: '$_id.try-again', retry: _load);
      case _Status.ready:
        if (_lists.isEmpty) {
          return Padding(
            padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s3),
            child: Text(
              'Group films your way: a marathon plan, a rainy-day stack, a list for a friend.',
              style: Theme.of(context).textTheme.bodyMedium
                  ?.copyWith(color: context.palette.textSecondary),
            ),
          );
        }
        return ListView(
          shrinkWrap: true,
          children: [
            for (final list in _lists) ...[
              _row(context, list),
              const Divider(height: 1),
            ],
            if (_hasMore)
              Center(
                child: TestId(
                  '$_id.load-more',
                  child: TextButton(
                    onPressed: _loadingMore ? null : _loadMore,
                    child: Text(_loadingMore ? 'Loading…' : 'Load more'),
                  ),
                ),
              ),
          ],
        );
    }
  }

  Widget _row(BuildContext context, ListSummaryDto list) {
    final count = list.filmCount == 1 ? '1 film' : '${list.filmCount} films';
    final first = list.preview.isEmpty ? null : list.preview.first;
    const width = SolarisSpacing.s8;
    return TestId(
      '$_id.list-${list.id}',
      child: CheckboxListTile(
        value: _holding.contains(list.id),
        onChanged: _busy ? null : (_) => _toggle(list),
        contentPadding: EdgeInsets.zero,
        secondary: first == null
            ? Container(
                width: width,
                height: width / SolarisSize.posterRatio,
                decoration: BoxDecoration(
                  color: context.palette.surface2,
                  borderRadius: BorderRadius.circular(SolarisRadius.poster),
                ),
              )
            : ExcludeSemantics(
                child: ProfilePoster(film: first, width: width),
              ),
        title: Text(list.title, maxLines: 2, overflow: TextOverflow.ellipsis),
        subtitle: Text(count),
      ),
    );
  }
}

/// "Add to list" on the film page (M-FILM-01, the row under the diary actions in the M-LISTS-01
/// frame): opens [showAddToListSheet].
class AddToListButton extends StatelessWidget {
  const AddToListButton({super.key, required this.filmId});

  static const id = '${ScreenIds.film}.add-to-list';

  final int filmId;

  @override
  Widget build(BuildContext context) => TestId(
    id,
    child: OutlinedButton.icon(
      onPressed: () => showAddToListSheet(context, filmId: filmId),
      style: OutlinedButton.styleFrom(alignment: Alignment.centerLeft),
      icon: const Icon(Icons.playlist_add),
      label: const Text('Add to list'),
    ),
  );
}
