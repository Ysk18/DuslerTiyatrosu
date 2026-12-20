import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'list_editor.dart';

const _id = ScreenIds.addToList;

/// The most pages of my lists the sheet reads (a user has at most 100 lists).
const _listPages = 10;

/// Add to list (M-LISTS-01, FR-07.3) over the film page: my lists with a tick each; a tick
/// saves at once ("Added to {list}" / "Removed from {list}"); New list makes a list and adds
/// the film. The film page opens it with the film's id and title.
Future<void> showAddToListSheet(
  BuildContext context, {
  required int filmId,
  required String title,
}) => showSolarisSheet<void>(
  context: context,
  builder: (sheet) => _AddToListSheet(filmId: filmId, title: title),
);

class _Row {
  _Row(this.summary, {required this.member});

  final ListSummaryDto summary;

  /// `null`: not known (the film is not on the list's first page, which has more).
  bool? member;
  bool busy = false;

  /// Films added (+) or removed (−) here, for the count.
  int added = 0;
}

class _AddToListSheet extends StatefulWidget {
  const _AddToListSheet({required this.filmId, required this.title});

  final int filmId;
  final String title;

  @override
  State<_AddToListSheet> createState() => _AddToListSheetState();
}

class _AddToListSheetState extends State<_AddToListSheet> {
  final _newTitle = TextEditingController();
  Load<List<_Row>> _rows = const Loading();
  bool _creating = false;

  /// The '+ New list' row was tapped: the title field shows (M-LISTS-01, RR-081).
  bool _naming = false;
  String? _createError;
  bool _started = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_started) return;
    _started = true;
    unawaited(_load());
  }

  @override
  void dispose() {
    _newTitle.dispose();
    super.dispose();
  }

  Future<void> _load() async {
    final api = AppScope.of(context).api;
    final result = await load(() async {
      final username = await myUsername(context);
      final lists = <ListSummaryDto>[];
      for (var page = 1; page <= _listPages; page++) {
        final answer = await api.profile.lists(username: username, page: page);
        lists.addAll(answer.lists);
        if (!answer.hasMore) break;
      }
      // There is no "lists containing this film" read (backend gap): each list's first page
      // says whether the film is on it; a longer list that does not show it there is unknown.
      return Future.wait([
        for (final list in lists)
          api.profile
              .list(listId: list.id)
              .then(
                (page) => _Row(
                  list,
                  member: page.films.any((f) => f.id == widget.filmId)
                      ? true
                      : page.hasMore
                      ? null
                      : false,
                ),
              )
              .catchError((Object _) => _Row(list, member: null)),
      ]);
    });
    if (mounted) setState(() => _rows = result);
  }

  Future<void> _toggle(_Row row) async {
    if (row.busy) return;
    final api = AppScope.of(context).api;
    final adding = row.member != true;
    setState(() => row.busy = true);
    try {
      if (adding) {
        await api.profile.addToList(
          listId: row.summary.id,
          body: AddFilmRequest(filmId: widget.filmId),
        );
      } else {
        await api.profile.removeFromList(
          listId: row.summary.id,
          filmId: widget.filmId,
        );
      }
      if (!mounted) return;
      setState(() {
        row.member = adding;
        row.added += adding ? 1 : -1;
      });
      showToast(
        context,
        adding
            ? 'Added to ${row.summary.title}'
            : 'Removed from ${row.summary.title}',
      );
    } on DioException catch (error) {
      final apiError = ApiError.from(error);
      if (!mounted) return;
      if (adding && apiError.status == 409 && _alreadyThere(apiError)) {
        // The film was on a later page: it is on the list already.
        setState(() => row.member = true);
        showToast(context, 'Already in ${row.summary.title}');
      } else {
        showToast(context, apiError.message, kind: ToastKind.error);
      }
    } finally {
      if (mounted) setState(() => row.busy = false);
    }
  }

  bool _alreadyThere(ApiError error) =>
      error.message.toLowerCase().contains('already');

  Future<void> _create() async {
    final title = _newTitle.text.trim();
    if (title.isEmpty || title.characters.length > listTitleLimit) {
      setState(
        () =>
            _createError = 'A list title has 1 to $listTitleLimit characters.',
      );
      return;
    }
    setState(() {
      _creating = true;
      _createError = null;
    });
    final api = AppScope.of(context).api;
    try {
      final created = await api.profile.createList(
        body: ListRequest(title: title),
      );
      await api.profile.addToList(
        listId: created.id,
        body: AddFilmRequest(filmId: widget.filmId),
      );
      if (!mounted) return;
      final row = _Row(
        ListSummaryDto(
          id: created.id,
          title: title,
          filmCount: 1,
          preview: const [],
        ),
        member: true,
      );
      setState(() {
        _newTitle.clear();
        if (_rows case Ready(:final data)) _rows = Ready([row, ...data]);
      });
      showToast(context, 'Added to $title');
    } on DioException catch (error) {
      final apiError = ApiError.from(error);
      if (!mounted) return;
      setState(
        () => _createError = isRefusal(apiError)
            ? "This title can't be saved yet: ${refusalReason(apiError.message)}."
            : apiError.message,
      );
    } finally {
      if (mounted) setState(() => _creating = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final rows = _rows;
    final Widget body = switch (rows) {
      Loading() => const Column(
        children: [Skeleton.row(), Skeleton.row(), Skeleton.row()],
      ),
      Hidden() || Failed() => ErrorState(
        id: '$_id.error',
        inline: true,
        onRetry: () {
          setState(() => _rows = const Loading());
          unawaited(_load());
        },
      ),
      Ready(:final data) when data.isEmpty => Padding(
        padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s3),
        child: Text(
          'No lists yet. Name one above to start it with ${widget.title}.',
          style: type.bodyM.copyWith(color: colors.textSecondary),
        ),
      ),
      Ready(:final data) => Column(
        children: [for (final row in data) _tick(row)],
      ),
    };
    return SolarisBottomSheet(
      id: _id,
      title: 'Add to list',
      content: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          if (!_naming)
            Align(
              alignment: Alignment.centerLeft,
              child: Button.ghost(
                id: '$_id.new-list-open',
                label: 'New list',
                icon: Symbols.add_rounded,
                onPressed: () => setState(() => _naming = true),
              ),
            )
          else
            Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Expanded(
                  child: SolarisTextField(
                    id: '$_id.new-list',
                    label: 'New list',
                    hint: 'Name a new list',
                    controller: _newTitle,
                    maxLength: listTitleLimit,
                    errorText: _createError,
                    autofocus: true,
                    onSubmitted: (_) => unawaited(_create()),
                  ),
                ),
                const SizedBox(width: SolarisSpacing.s2),
                Padding(
                  padding: const EdgeInsets.only(top: 22),
                  // Secondary: Done is the sheet's one primary (C-BUTTON).
                  child: Button.secondary(
                    id: '$_id.create',
                    label: 'Create',
                    loading: _creating,
                    onPressed: _create,
                  ),
                ),
              ],
            ),
          const SizedBox(height: SolarisSpacing.s3),
          body,
        ],
      ),
      actions: [
        Button.primary(
          id: '$_id.done',
          label: 'Done',
          expand: true,
          onPressed: () => Navigator.of(context).pop(),
        ),
      ],
    );
  }

  Widget _tick(_Row row) {
    final colors = context.colors;
    final type = context.type;
    final member = row.member ?? false;
    final list = row.summary;
    final count = list.filmCount + row.added;
    return withTestId(
      '$_id.list-${list.id}',
      Semantics(
        checked: member,
        label: '${list.title}, ${countOf(count, 'film')}',
        excludeSemantics: true,
        onTap: row.busy ? null : () => unawaited(_toggle(row)),
        child: InkWell(
          onTap: row.busy ? null : () => unawaited(_toggle(row)),
          child: Container(
            constraints: const BoxConstraints(minHeight: 60),
            decoration: BoxDecoration(
              border: Border(bottom: BorderSide(color: colors.surface3)),
            ),
            child: Row(
              children: [
                PosterImage(
                  posterUrl: list.preview.isEmpty
                      ? null
                      : tmdbImage(
                          list.preview.first.posterPath,
                          size: TmdbSize.w185,
                        ),
                  width: 30,
                ),
                const SizedBox(width: SolarisSpacing.s3),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Text(
                        list.title,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: type.titleM.copyWith(fontSize: 15),
                      ),
                      Text(
                        countOf(count, 'film'),
                        style: type.labelM.copyWith(
                          color: colors.textSecondary,
                          fontWeight: FontWeight.w400,
                        ),
                      ),
                    ],
                  ),
                ),
                if (row.busy)
                  const SizedBox.square(
                    dimension: 22,
                    child: CircularProgressIndicator(strokeWidth: 2),
                  )
                else
                  Container(
                    width: 24,
                    height: 24,
                    decoration: BoxDecoration(
                      color: member ? colors.accentFill : Colors.transparent,
                      borderRadius: BorderRadius.circular(SolarisRadius.xs + 2),
                      border: Border.all(
                        color: member
                            ? colors.accentFill
                            : colors.outlineStrong,
                        width: 2,
                      ),
                    ),
                    child: member
                        ? Icon(
                            Symbols.check_rounded,
                            size: 18,
                            color: colors.accentOnFill,
                          )
                        : null,
                  ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
