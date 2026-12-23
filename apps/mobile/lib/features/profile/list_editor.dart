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
import 'film_search.dart';
import 'parts.dart';

const _id = ScreenIds.listEditor;

/// The limits of a list (FR-07.3), as on the server.
const listTitleLimit = 100;
const listDescriptionLimit = 1000;
const listFilmLimit = 500;

/// A whole list: its first page and every film, read page by page (a list holds at most
/// [listFilmLimit] films). Reordering sends every film once, so it needs them all.
Future<(ListDto, List<ProfileFilmCard>)> readWholeList(
  SolarisApi api,
  String listId,
) async {
  final first = await api.profile.list(listId: listId);
  final films = [...first.films];
  var page = first;
  while (page.hasMore && films.length < listFilmLimit) {
    page = await api.profile.list(listId: listId, page: page.page + 1);
    films.addAll(page.films);
  }
  return (first, films);
}

/// "Delete this list?" (M-LISTS-03.delete-list); deletes it when confirmed.
Future<bool> confirmDeleteList(
  BuildContext context, {
  required String id,
  required String listId,
  required String title,
}) async {
  final confirmed = await showConfirmation(
    context,
    id: id,
    title: 'Delete this list?',
    text:
        '"$title" and its order will be gone. The films stay in your diary and '
        'watchlist.',
    confirmLabel: 'Delete list',
  );
  if (!confirmed || !context.mounted) return false;
  try {
    await AppScope.of(context).api.profile.deleteList(listId: listId);
    return true;
  } on DioException catch (error) {
    if (context.mounted) {
      showToast(context, ApiError.from(error).message, kind: ToastKind.error);
    }
    return false;
  }
}

/// A new list or a list's edit (M-LISTS-03, FR-07.3): title (1–100 characters), optional
/// description, and the films: Add films (several in one sheet), drag, or ⋯ to move or remove.
/// Nothing is sent until Create / Save, which sends the texts and then the films once: removals,
/// additions and, when it changed, the order (UI-075). Leaving with changes asks first.
class ListEditorScreen extends StatefulWidget {
  const ListEditorScreen({super.key, this.listId});

  /// `null`: a new list.
  final String? listId;

  @override
  State<ListEditorScreen> createState() => _ListEditorScreenState();
}

class _ListEditorScreenState extends State<ListEditorScreen> {
  final _title = TextEditingController();
  final _description = TextEditingController();
  Load<ListDto> _list = const Loading();
  List<ProfileFilmCard> _films = [];

  /// The films as the server has them; [_films] is the edited copy.
  List<ProfileFilmCard> _savedFilms = [];
  String _savedTitle = '';
  String _savedDescription = '';
  bool _saving = false;
  String? _titleError;
  String? _descriptionError;
  String? _banner;
  DateTime? _retryAt;
  bool _started = false;

  bool get _isNew => widget.listId == null;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_started) return;
    _started = true;
    if (_isNew) {
      _list = Ready(
        ListDto(
          films: const [],
          hasMore: false,
          id: '',
          owner: const ListOwnerDto(id: '', username: '', verified: false),
          page: 1,
          title: '',
          updatedAt: DateTime.now().toUtc(),
          username: '',
        ),
      );
    } else {
      unawaited(_load());
    }
  }

  @override
  void dispose() {
    _title.dispose();
    _description.dispose();
    super.dispose();
  }

  Future<void> _load() async {
    final api = AppScope.of(context).api;
    final result = await load(() async {
      final me = await myUsername(context);
      final (first, films) = await readWholeList(api, widget.listId!);
      return (first, films, sameUser(first.username, me));
    });
    if (!mounted) return;
    setState(() {
      switch (result) {
        // Only the owner edits a list; anyone else's is not found here.
        case Ready(data: (_, _, false)):
          _list = const Hidden();
        case Ready(data: (final first, final films, _)):
          _savedTitle = first.title;
          _savedDescription = first.description ?? '';
          _title.text = _savedTitle;
          _description.text = _savedDescription;
          _films = films;
          _savedFilms = films;
          _list = Ready(first);
        case Hidden():
          _list = const Hidden();
        case Failed(:final error):
          _list = Failed(error);
        case Loading():
          break;
      }
    });
  }

  bool get _filmsChanged => !_sameOrder(_films, _savedFilms);

  bool get _textsChanged =>
      _title.text != _savedTitle || _description.text != _savedDescription;

  bool get _dirty => _textsChanged || _filmsChanged;

  Future<void> _leave() async {
    if (_dirty) {
      final fields = [
        if (_title.text != _savedTitle) 'title',
        if (_description.text != _savedDescription) 'description',
        if (_filmsChanged) 'films',
      ].join(' and ');
      if (!await confirmDiscard(context, id: '$_id.discard', fields: fields)) {
        return;
      }
    }
    if (mounted) leaveScreen<void>(context);
  }

  Future<void> _save() async {
    final title = _title.text.trim();
    final description = _description.text.trim();
    setState(() {
      _titleError = title.isEmpty || title.characters.length > listTitleLimit
          ? 'A list title has 1 to $listTitleLimit characters.'
          : null;
      _descriptionError = description.characters.length > listDescriptionLimit
          ? 'Use at most $listDescriptionLimit characters.'
          : null;
      _banner = null;
    });
    if (_titleError != null || _descriptionError != null) return;
    setState(() => _saving = true);
    final api = AppScope.of(context).api;
    final body = ListRequest(
      title: title,
      description: description.isEmpty ? null : description,
    );
    try {
      if (_isNew) {
        final created = await api.profile.createList(body: body);
        if (!mounted) return;
        _savedTitle = _title.text;
        _savedDescription = _description.text;
        var message = 'List created';
        try {
          await _saveFilms(api, created.id);
        } on DioException {
          // The list exists: open it, and say which part is missing.
          message = "List created, but some films couldn't be added";
        }
        if (!mounted) return;
        _savedFilms = _films;
        showToast(context, message);
        context.pushReplacement(Paths.list(created.id));
      } else {
        if (_textsChanged) {
          await api.profile.changeList(listId: widget.listId!, body: body);
          if (!mounted) return;
          _savedTitle = _title.text;
          _savedDescription = _description.text;
        }
        await _saveFilms(api, widget.listId!);
        if (!mounted) return;
        showToast(context, 'List saved');
        leaveScreen(context, result: true);
      }
    } on DioException catch (error) {
      final apiError = ApiError.from(error);
      final refused = isRefusal(apiError)
          ? await _refusedField(api, body, apiError)
          : null;
      if (!mounted) return;
      setState(() {
        _retryAt = retryAt(apiError);
        if (isRefusal(apiError)) {
          final text =
              "This ${refused ?? 'title or description'} can't be saved yet: "
              '${refusalReason(apiError.message)}. Your text is still here, so '
              'you can edit it.';
          switch (refused) {
            case 'title':
              _titleError = text;
            case 'description':
              _descriptionError = text;
            default:
              _banner = text;
          }
        } else if (apiError.status != 429) {
          _banner = apiError.status == 409
              ? apiError.message
              : "Couldn't save. Your text is still here.";
        }
      });
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  /// The text a refusal is about: the filter reads title and description as one and names
  /// neither. When both changed, the title is sent once more with the saved description; a new
  /// list cannot be tried that way (it would exist then), so its refusal names both (`null`).
  Future<String?> _refusedField(
    SolarisApi api,
    ListRequest body,
    ApiError error,
  ) async {
    final message = error.message.toLowerCase();
    if (message.contains('description')) return 'description';
    if (message.contains('title')) return 'title';
    final saved = _savedDescription.trim();
    if ((body.description ?? '') == saved) return 'title';
    if (body.title == _savedTitle.trim()) return 'description';
    if (_isNew) return null;
    try {
      await api.profile.changeList(
        listId: widget.listId!,
        body: ListRequest(
          title: body.title,
          description: saved.isEmpty ? null : saved,
        ),
      );
      _savedTitle = body.title;
      return 'description';
    } on DioException catch (again) {
      return isRefusal(ApiError.from(again)) ? 'title' : null;
    }
  }

  /// Sends the film changes of the list [listId]: removals, then additions (appended in the
  /// order they were picked), then the order when the server's is not already the edited one.
  /// [_savedFilms] follows every step that succeeded, so a failure leaves only the rest unsaved.
  /// The whole list in its new order, in one call: added, removed and moved films at once
  /// (BG-PROF-11, UI-075). Nothing is sent when the films did not change.
  Future<void> _saveFilms(SolarisApi api, String listId) async {
    if (!_filmsChanged) return;
    final films = _films;
    await api.profile.replaceListFilms(
      listId: listId,
      body: ListFilmsRequest(films: [for (final f in films) f.id]),
    );
    _savedFilms = films;
  }

  void _move(int from, int to) {
    if (to < 0 || to >= _films.length || from == to) return;
    final next = [..._films];
    final film = next.removeAt(from);
    next.insert(to, film);
    setState(() => _films = next);
  }

  void _remove(ProfileFilmCard film) =>
      setState(() => _films = [..._films]..removeWhere((f) => f.id == film.id));

  Future<void> _addFilms() async {
    final room = listFilmLimit - _films.length;
    // A field that keeps the focus would open the keyboard again after the sheet.
    FocusManager.instance.primaryFocus?.unfocus();
    final chosen = await showFilmSearchSheet(
      context,
      id: '$_id.add-sheet',
      title: _title.text.trim().isEmpty
          ? 'Add films'
          : 'Add to "${_title.text.trim()}"',
      multi: true,
      already: {for (final f in _films) f.id},
      actionLabel: (films) => films.length == 1
          ? 'Add ${films.single.title}'
          : 'Add ${films.length} films',
    );
    if (chosen.isEmpty || !mounted) return;
    final have = {for (final f in _films) f.id};
    final added = [
      for (final film in chosen)
        if (!have.contains(film.id)) FilmRef.fromCatalog(film).toCard(),
    ];
    setState(() => _films = [..._films, ...added.take(room)]);
    if (added.length > room) {
      showToast(
        context,
        'A list holds up to $listFilmLimit films.',
        kind: ToastKind.error,
      );
    }
  }

  Future<void> _delete() async {
    final deleted = await confirmDeleteList(
      context,
      id: '$_id.delete-dialog',
      listId: widget.listId!,
      title: _savedTitle,
    );
    if (!deleted || !mounted) return;
    showToast(context, 'List deleted');
    // The list page under the editor is gone too.
    context.go(Paths.profile);
  }

  @override
  Widget build(BuildContext context) {
    final title = _isNew ? 'New list' : 'Edit list';
    final list = _list;
    return switch (list) {
      Loading() => LoadingScreen(id: _id, title: title),
      Hidden() => const HiddenScreen(id: _id),
      Failed() => FailedScreen(id: _id, title: title, onRetry: _load),
      Ready() => _form(title),
    };
  }

  Widget _form(String title) {
    final colors = context.colors;
    final type = context.type;
    final header = Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        if (_banner != null) ...[
          FormBanner(id: '$_id.banner', text: _banner!),
          const SizedBox(height: SolarisSpacing.s4),
        ],
        SolarisTextField(
          id: '$_id.title',
          label: 'Title',
          controller: _title,
          maxLength: listTitleLimit,
          textCapitalization: TextCapitalization.sentences,
          errorText: _titleError,
          onChanged: (_) => setState(() => _titleError = null),
        ),
        const SizedBox(height: SolarisSpacing.s4),
        SolarisTextField(
          id: '$_id.description',
          label: 'Description (optional)',
          controller: _description,
          kind: TextFieldKind.multiline,
          minLines: 2,
          maxLines: 6,
          maxLength: listDescriptionLimit,
          errorText: _descriptionError,
          onChanged: (_) => setState(() => _descriptionError = null),
        ),
        const SizedBox(height: SolarisSpacing.s5),
        if (_films.isEmpty)
          _EmptyFilms(onAdd: _addFilms)
        else ...[
          Row(
            children: [
              Expanded(
                child: Text(
                  countOf(_films.length, 'film').toUpperCase(),
                  style: type.monoS.copyWith(
                    color: colors.textTertiary,
                    letterSpacing: 0.9,
                  ),
                ),
              ),
              Button.primary(
                id: '$_id.add-films',
                label: 'Add films',
                icon: Symbols.add_rounded,
                onPressed: _films.length >= listFilmLimit ? null : _addFilms,
              ),
            ],
          ),
          const SizedBox(height: SolarisSpacing.s2),
        ],
      ],
    );
    final footer = _isNew
        ? const SizedBox.shrink()
        : Padding(
            padding: const EdgeInsets.only(top: SolarisSpacing.s4),
            child: Align(
              alignment: Alignment.centerLeft,
              child: Button(
                id: '$_id.delete',
                label: 'Delete list',
                icon: Symbols.delete_rounded,
                variant: ButtonVariant.destructive,
                onPressed: _delete,
              ),
            ),
          );
    return PopScope(
      canPop: !_dirty,
      onPopInvokedWithResult: (didPop, _) {
        if (!didPop) unawaited(_leave());
      },
      child: SolarisScaffold(
        id: _id,
        scrollable: false,
        padding: EdgeInsets.zero,
        appBar: SolarisAppBar(
          id: _id,
          title: title,
          leading: AppBarLeading.close,
          onBack: _leave,
          trailing: Button.primary(
            id: '$_id.save',
            label: _isNew ? 'Create' : 'Save',
            loading: _saving,
            loadingLabel: 'Saving',
            rateLimitedUntil: _retryAt,
            onPressed: _save,
          ),
        ),
        body: ReorderableListView.builder(
          padding: const EdgeInsets.fromLTRB(
            SolarisSpacing.s4,
            SolarisSpacing.s2,
            SolarisSpacing.s4,
            SolarisSpacing.s8,
          ),
          header: header,
          footer: footer,
          buildDefaultDragHandles: false,
          itemCount: _films.length,
          onReorderItem: (from, to) {
            if (!_saving) _move(from, to);
          },
          itemBuilder: (context, i) => _FilmRow(
            key: ValueKey(_films[i].id),
            index: i,
            film: _films[i],
            last: i == _films.length - 1,
            onTop: () => _move(i, 0),
            onUp: () => _move(i, i - 1),
            onDown: () => _move(i, i + 1),
            onRemove: () => _remove(_films[i]),
          ),
        ),
      ),
    );
  }
}

bool _sameOrder(List<ProfileFilmCard> a, List<ProfileFilmCard> b) =>
    a.length == b.length &&
    Iterable<int>.generate(a.length).every((i) => a[i].id == b[i].id);

/// "An empty list" (M-LISTS-03.new-list): a dashed card that invites films, several at once.
class _EmptyFilms extends StatelessWidget {
  const _EmptyFilms({required this.onAdd});

  final VoidCallback onAdd;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    return DashedBorder(
      color: colors.outlineSubtle,
      strokeWidth: 1,
      child: Padding(
        padding: const EdgeInsets.symmetric(
          horizontal: SolarisSpacing.s5,
          vertical: SolarisSpacing.s6,
        ),
        child: Column(
          children: [
            Semantics(
              header: true,
              child: Text(
                'An empty list',
                textAlign: TextAlign.center,
                style: type.titleM,
              ),
            ),
            const SizedBox(height: SolarisSpacing.s2),
            Text(
              'Add films now or later. You can add many at once.',
              textAlign: TextAlign.center,
              style: type.bodyM.copyWith(color: colors.textSecondary),
            ),
            const SizedBox(height: SolarisSpacing.s4),
            Button.primary(
              id: '$_id.add-films',
              label: 'Add films',
              icon: Symbols.add_rounded,
              onPressed: onAdd,
            ),
          ],
        ),
      ),
    );
  }
}

class _FilmRow extends StatelessWidget {
  const _FilmRow({
    super.key,
    required this.index,
    required this.film,
    required this.last,
    required this.onTop,
    required this.onUp,
    required this.onDown,
    required this.onRemove,
  });

  final int index;
  final ProfileFilmCard film;
  final bool last;
  final VoidCallback onTop;
  final VoidCallback onUp;
  final VoidCallback onDown;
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
    return withTestId(
      id,
      Container(
        constraints: const BoxConstraints(minHeight: 68),
        decoration: BoxDecoration(
          color: colors.surface0,
          border: Border(bottom: BorderSide(color: colors.surface2)),
        ),
        child: Row(
          children: [
            ReorderableDragStartListener(
              index: index,
              child: Semantics(
                label: 'Drag to reorder ${film.title}',
                child: SizedBox.square(
                  dimension: SolarisSize.touchMin,
                  child: Icon(
                    Symbols.drag_indicator_rounded,
                    color: colors.textTertiary,
                  ),
                ),
              ),
            ),
            SizedBox(
              width: 24,
              child: Text(
                '${index + 1}',
                textAlign: TextAlign.center,
                style: type.labelM.copyWith(color: colors.textTertiary),
              ),
            ),
            const SizedBox(width: SolarisSpacing.s2),
            PosterImage(
              posterUrl: tmdbImage(film.posterPath, size: TmdbSize.w185),
              width: 36,
            ),
            const SizedBox(width: SolarisSpacing.s3),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                mainAxisSize: MainAxisSize.min,
                children: [
                  Text(
                    film.title,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: type.titleM.copyWith(fontSize: 15),
                  ),
                  if (film.releaseYear != null)
                    Text(
                      '${film.releaseYear}',
                      style: type.labelM.copyWith(
                        color: colors.textTertiary,
                        fontWeight: FontWeight.w400,
                      ),
                    ),
                ],
              ),
            ),
            // A labelled button ("Options for Mustang") that opens the menu at itself, so screen
            // readers and the acceptance suite find it by the film.
            Builder(
              builder: (button) => IconAction(
                id: '$id.more',
                icon: Symbols.more_horiz_rounded,
                label: 'Options for ${film.title}',
                onPressed: () async {
                  final box = button.findRenderObject()! as RenderBox;
                  final overlay =
                      Overlay.of(button).context.findRenderObject()!
                          as RenderBox;
                  final position = RelativeRect.fromRect(
                    Rect.fromPoints(
                      box.localToGlobal(Offset.zero, ancestor: overlay),
                      box.localToGlobal(
                        box.size.bottomRight(Offset.zero),
                        ancestor: overlay,
                      ),
                    ),
                    Offset.zero & overlay.size,
                  );
                  final action = await showMenu<VoidCallback>(
                    context: button,
                    position: position,
                    items: [
                      if (index > 0) ...[
                        item(
                          'top',
                          Symbols.vertical_align_top_rounded,
                          'Move to top',
                          onTop,
                        ),
                        item(
                          'up',
                          Symbols.arrow_upward_rounded,
                          'Move up',
                          onUp,
                        ),
                      ],
                      if (!last)
                        item(
                          'down',
                          Symbols.arrow_downward_rounded,
                          'Move down',
                          onDown,
                        ),
                      item(
                        'remove',
                        Symbols.do_not_disturb_on_rounded,
                        'Remove from list',
                        onRemove,
                        color: colors.dangerText,
                      ),
                    ],
                  );
                  action?.call();
                },
              ),
            ),
          ],
        ),
      ),
    );
  }
}
