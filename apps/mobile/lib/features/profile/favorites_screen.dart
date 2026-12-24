import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter/semantics.dart';
import 'package:flutter/services.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'film_search.dart';
import 'parts.dart';

const _id = ScreenIds.favoritesPicker;

/// How many favorites a lobby shows (FR-07.1).
const favoriteSlots = 4;

/// Favorites edited as part of the cinema's edit mode: the picker hands the films back and the
/// cinema's Save sends them.
class FavoritesDraft {
  const FavoritesDraft(this.films);

  final List<ProfileFilmCard> films;
}

/// The four favorites (M-PROFILE-05, FR-07.1): four frames in order; an empty frame opens the
/// film search, a full set asks which frame to swap, ⋯ moves, replaces or removes a film and a long
/// press drags it; Save sends the order. Opened with the
/// current favorites as `extra`, else it reads them from the lobby.
class FavoritesScreen extends StatefulWidget {
  const FavoritesScreen({super.key, this.films, this.draft});

  final List<ProfileFilmCard>? films;
  final FavoritesDraft? draft;

  @override
  State<FavoritesScreen> createState() => _FavoritesScreenState();
}

class _FavoritesScreenState extends State<FavoritesScreen> {
  Load<List<ProfileFilmCard>> _initial = const Loading();
  List<ProfileFilmCard> _films = [];
  List<ProfileFilmCard> _diary = [];
  bool _saving = false;
  String? _error;
  bool _started = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_started) return;
    _started = true;
    final films = widget.draft?.films ?? widget.films;
    if (films != null) {
      _films = [...films.take(favoriteSlots)];
      _initial = Ready(films);
    }
    unawaited(_load(lobby: films == null));
  }

  Future<void> _load({required bool lobby}) async {
    final api = AppScope.of(context).api;
    String username;
    try {
      username = await myUsername(context);
    } on DioException catch (error) {
      if (lobby && mounted) {
        setState(() => _initial = Failed(ApiError.from(error)));
      }
      return;
    }
    if (lobby) {
      final result = await load(() => api.profile.lobby(username: username));
      if (!mounted) return;
      setState(() {
        _initial = switch (result) {
          Ready(:final data) => Ready(data.favorites),
          Hidden() => const Hidden(),
          Failed(:final error) => Failed(error),
          Loading() => const Loading(),
        };
        if (result case Ready(:final data)) {
          _films = [...data.favorites.take(favoriteSlots)];
        }
      });
    }
    // "From your diary": the films most recently watched, as quick picks.
    try {
      final shelf = await api.profile.shelves(username: username);
      if (mounted) {
        setState(() => _diary = [for (final f in shelf.films.take(12)) f.film]);
      }
    } on DioException {
      // The suggestions are optional.
    }
  }

  bool get _dirty {
    final initial = _initial;
    if (initial is! Ready<List<ProfileFilmCard>>) return false;
    final before = initial.data.take(favoriteSlots).map((f) => f.id).toList();
    final now = _films.map((f) => f.id).toList();
    if (before.length != now.length) return true;
    for (var i = 0; i < now.length; i++) {
      if (before[i] != now[i]) return true;
    }
    return false;
  }

  Future<void> _pick(int slot) async {
    final chosen = await showFilmSearchSheet(
      context,
      id: '$_id.add-sheet',
      title: 'Pick favorite ${slot + 1}',
      already: {for (final f in _films) f.id},
    );
    if (chosen.isEmpty || !mounted) return;
    await _place(FilmRef.fromCatalog(chosen.first).toCard());
  }

  Future<void> _replace(int index) async {
    final old = _films[index];
    final chosen = await showFilmSearchSheet(
      context,
      id: '$_id.add-sheet',
      title: 'Pick favorite ${index + 1}',
      already: {for (final f in _films) f.id},
    );
    final at = _films.indexWhere((f) => f.id == old.id);
    if (chosen.isEmpty || !mounted || at < 0) return;
    setState(
      () =>
          _films = [..._films]
            ..[at] = FilmRef.fromCatalog(chosen.first).toCard(),
    );
  }

  /// Puts [film] in the first empty frame, or asks which frame it replaces.
  Future<void> _place(ProfileFilmCard film) async {
    if (_films.any((f) => f.id == film.id)) return;
    if (_films.length < favoriteSlots) {
      setState(() => _films = [..._films, film]);
      return;
    }
    final slot = await showSolarisSheet<int>(
      context: context,
      builder: (sheet) => SolarisBottomSheet(
        id: '$_id.swap',
        title: 'Replace which favorite?',
        text: 'Your four are full. Pick a frame to swap for ${film.title}.',
        content: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            for (var i = 0; i < _films.length; i++)
              EntryRow(
                id: '$_id.swap.slot-${i + 1}',
                icon: _slotIcon(i),
                label: _films[i].title,
                onTap: () => Navigator.of(sheet).pop(i),
              ),
          ],
        ),
        actions: [
          Button.secondary(
            id: '$_id.swap.cancel',
            label: 'Cancel',
            expand: true,
            onPressed: () => Navigator.of(sheet).pop(),
          ),
        ],
      ),
    );
    if (slot == null || !mounted) return;
    setState(() => _films = [..._films]..[slot] = film);
  }

  IconData _slotIcon(int i) => switch (i) {
    0 => Symbols.counter_1_rounded,
    1 => Symbols.counter_2_rounded,
    2 => Symbols.counter_3_rounded,
    _ => Symbols.counter_4_rounded,
  };

  void _move(int from, int to) {
    if (to < 0 || to >= _films.length || from == to) return;
    final films = [..._films];
    final film = films.removeAt(from);
    films.insert(to, film);
    setState(() => _films = films);
    unawaited(
      SemanticsService.sendAnnouncement(
        View.of(context),
        '${film.title}, moved to position ${to + 1} of $favoriteSlots',
        TextDirection.ltr,
      ),
    );
  }

  void _remove(int index) =>
      setState(() => _films = [..._films]..removeAt(index));

  Future<void> _save() async {
    if (widget.draft != null) {
      leaveScreen<List<ProfileFilmCard>>(context, result: _films);
      return;
    }
    setState(() {
      _saving = true;
      _error = null;
    });
    try {
      await AppScope.of(context).api.profile.setFavorites(
        body: FavoritesRequest(films: [for (final f in _films) f.id]),
      );
      if (!mounted) return;
      showToast(context, 'Your lobby is saved');
      leaveScreen(context, result: true);
    } on DioException catch (error) {
      if (mounted) setState(() => _error = ApiError.from(error).message);
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  Future<void> _leave() async {
    if (_dirty &&
        !await confirmDiscard(
          context,
          id: '$_id.discard',
          fields: 'favorites',
        )) {
      return;
    }
    if (mounted) leaveScreen<void>(context);
  }

  @override
  Widget build(BuildContext context) {
    final initial = _initial;
    return switch (initial) {
      Loading() => const LoadingScreen(id: _id, title: 'Four favorites'),
      Hidden() => const HiddenScreen(id: _id),
      Failed() => FailedScreen(
        id: _id,
        title: 'Four favorites',
        onRetry: () => _load(lobby: true),
      ),
      Ready() => _page(),
    };
  }

  Widget _page() {
    final colors = context.colors;
    final type = context.type;
    final suggestions = [
      for (final film in _diary)
        if (!_films.any((f) => f.id == film.id)) film,
    ];
    return PopScope(
      canPop: !_dirty,
      onPopInvokedWithResult: (didPop, _) {
        if (!didPop) unawaited(_leave());
      },
      child: SolarisScaffold(
        id: _id,
        appBar: SolarisAppBar(
          id: _id,
          title: 'Four favorites',
          leading: AppBarLeading.close,
          onBack: _leave,
          trailing: Button.primary(
            id: '$_id.save',
            label: 'Save',
            loading: _saving,
            loadingLabel: 'Saving',
            onPressed: _dirty ? _save : null,
          ),
        ),
        body: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(
              "The four films in your lobby's frames. Drag to reorder, or use ⋯ on "
              'a film.',
              style: type.bodyM.copyWith(color: colors.textSecondary),
            ),
            if (_error != null) ...[
              const SizedBox(height: SolarisSpacing.s3),
              FormBanner(id: '$_id.error', text: _error!),
            ],
            const SizedBox(height: SolarisSpacing.s4),
            Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                for (var i = 0; i < favoriteSlots; i++) ...[
                  if (i > 0) const SizedBox(width: SolarisSpacing.s2),
                  Expanded(child: _slot(i)),
                ],
              ],
            ),
            if (suggestions.isNotEmpty) ...[
              const SizedBox(height: SolarisSpacing.s6),
              Text(
                'FROM YOUR DIARY',
                style: type.monoS.copyWith(
                  color: colors.textTertiary,
                  letterSpacing: 0.9,
                ),
              ),
              const SizedBox(height: SolarisSpacing.s2),
              SizedBox(
                height: 130,
                child: ListView.separated(
                  scrollDirection: Axis.horizontal,
                  itemCount: suggestions.length,
                  separatorBuilder: (_, _) =>
                      const SizedBox(width: SolarisSpacing.s2),
                  itemBuilder: (context, i) {
                    final film = suggestions[i];
                    return withTestId(
                      '$_id.suggestion-${film.id}',
                      Semantics(
                        button: true,
                        label: 'Add ${film.title} to your favorites',
                        excludeSemantics: true,
                        onTap: () => unawaited(_place(film)),
                        child: GestureDetector(
                          onTap: () => unawaited(_place(film)),
                          child: SizedBox(
                            width: 72,
                            child: Column(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                PosterImage(
                                  posterUrl: tmdbImage(
                                    film.posterPath,
                                    size: TmdbSize.w185,
                                  ),
                                  width: 72,
                                ),
                                const SizedBox(height: 2),
                                Text(
                                  film.title,
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                  style: type.labelM.copyWith(
                                    color: colors.textSecondary,
                                    fontWeight: FontWeight.w400,
                                  ),
                                ),
                              ],
                            ),
                          ),
                        ),
                      ),
                    );
                  },
                ),
              ),
            ],
          ],
        ),
      ),
    );
  }

  Widget _slot(int i) {
    final colors = context.colors;
    final type = context.type;
    final number = Center(
      child: Text(
        '${i + 1}',
        style: type.labelM.copyWith(color: colors.textTertiary),
      ),
    );
    if (i >= _films.length) {
      final first = i == _films.length;
      return Column(
        children: [
          number,
          const SizedBox(height: SolarisSpacing.s2),
          withTestId(
            first ? '$_id.add' : '$_id.slot-${i + 1}',
            Semantics(
              button: true,
              label: 'Pick favorite ${i + 1}',
              excludeSemantics: true,
              onTap: () => unawaited(_pick(i)),
              child: GestureDetector(
                behavior: HitTestBehavior.opaque,
                onTap: () => unawaited(_pick(i)),
                child: AspectRatio(
                  aspectRatio: SolarisSize.posterRatio,
                  child: CustomPaint(
                    painter: _DashedSlot(
                      color: first ? colors.accentText : colors.outlineStrong,
                    ),
                    child: Center(
                      child: Icon(
                        Symbols.add_rounded,
                        size: 28,
                        color: first ? colors.accentText : colors.textTertiary,
                      ),
                    ),
                  ),
                ),
              ),
            ),
          ),
          const SizedBox(height: SolarisSpacing.s2),
          Text(
            'Empty',
            style: type.labelM.copyWith(
              color: colors.textTertiary,
              fontWeight: FontWeight.w400,
            ),
          ),
        ],
      );
    }
    final film = _films[i];
    return Column(
      children: [
        number,
        const SizedBox(height: SolarisSpacing.s2),
        withTestId(
          '$_id.favorite-${film.id}',
          Semantics(
            label: 'Favorite ${i + 1}: ${film.title}',
            child: _Draggable(
              film: film,
              onDrop: (id) => _move(_films.indexWhere((f) => f.id == id), i),
            ),
          ),
        ),
        const SizedBox(height: SolarisSpacing.s1),
        Text(
          film.title,
          maxLines: 2,
          textAlign: TextAlign.center,
          overflow: TextOverflow.ellipsis,
          style: type.labelM.copyWith(
            color: colors.textSecondary,
            fontWeight: FontWeight.w400,
          ),
        ),
        _menu(i, film),
      ],
    );
  }

  /// ⋯ of a favorite (M-PROFILE-05.all-four-full-menu): the way to reorder without dragging.
  Widget _menu(int i, ProfileFilmCard film) {
    final colors = context.colors;
    final id = '$_id.favorite-${film.id}';
    PopupMenuItem<VoidCallback> item(
      String element,
      IconData icon,
      String label,
      VoidCallback action, {
      bool enabled = true,
      Color? color,
    }) => PopupMenuItem(
      value: action,
      enabled: enabled,
      child: withTestId(
        '$id.$element',
        Row(
          children: [
            Icon(
              icon,
              size: 20,
              color: enabled
                  ? color ?? colors.textSecondary
                  : colors.textTertiary,
            ),
            const SizedBox(width: SolarisSpacing.s3),
            Flexible(
              child: Text(
                label,
                style: context.type.bodyL.copyWith(
                  color: enabled ? color : colors.textTertiary,
                ),
              ),
            ),
          ],
        ),
      ),
    );
    return Builder(
      builder: (button) => IconAction(
        id: '$id.more',
        icon: Symbols.more_horiz_rounded,
        label: 'Options for ${film.title}',
        onPressed: () async {
          final box = button.findRenderObject()! as RenderBox;
          final overlay =
              Overlay.of(button).context.findRenderObject()! as RenderBox;
          final action = await showMenu<VoidCallback>(
            context: button,
            position: RelativeRect.fromRect(
              box.localToGlobal(Offset.zero, ancestor: overlay) & box.size,
              Offset.zero & overlay.size,
            ),
            items: [
              item(
                'up',
                Symbols.arrow_back_rounded,
                'Move left',
                () => _move(i, i - 1),
                enabled: i > 0,
              ),
              item(
                'down',
                Symbols.arrow_forward_rounded,
                'Move right',
                () => _move(i, i + 1),
                enabled: i < _films.length - 1,
              ),
              item(
                'replace',
                Symbols.swap_horiz_rounded,
                'Replace',
                () => unawaited(_replace(i)),
              ),
              item(
                'remove',
                Symbols.remove_circle_rounded,
                'Remove',
                () => _remove(i),
                color: colors.dangerText,
              ),
            ],
          );
          if (mounted) action?.call();
        },
      ),
    );
  }
}

/// A favorite's poster: a long press lifts it, dropping it on another one takes that place
/// (M-PROFILE-05.dragging-to-reorder).
class _Draggable extends StatelessWidget {
  const _Draggable({required this.film, required this.onDrop});

  final ProfileFilmCard film;

  /// The id of the film dropped here.
  final ValueChanged<int> onDrop;

  @override
  Widget build(BuildContext context) => DragTarget<int>(
    onWillAcceptWithDetails: (details) {
      final other = details.data != film.id;
      if (other) unawaited(HapticFeedback.selectionClick());
      return other;
    },
    onAcceptWithDetails: (details) => onDrop(details.data),
    builder: (context, over, _) => LayoutBuilder(
      builder: (context, constraints) {
        Widget poster(double width) => PosterImage(
          posterUrl: tmdbImage(film.posterPath, size: TmdbSize.w185),
          width: width,
        );
        final width = constraints.maxWidth;
        return LongPressDraggable<int>(
          data: film.id,
          feedback: Material(
            type: MaterialType.transparency,
            child: Transform.rotate(angle: -0.035, child: poster(width * 1.06)),
          ),
          childWhenDragging: Opacity(opacity: 0.35, child: poster(width)),
          child: DecoratedBox(
            position: DecorationPosition.foreground,
            decoration: BoxDecoration(
              borderRadius: BorderRadius.circular(SolarisRadius.poster),
              border: over.isEmpty
                  ? null
                  : Border.all(color: context.colors.accentText, width: 2),
            ),
            child: poster(width),
          ),
        );
      },
    ),
  );
}

class _DashedSlot extends CustomPainter {
  const _DashedSlot({required this.color});

  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    final path = Path()
      ..addRRect(
        RRect.fromRectAndRadius(
          (Offset.zero & size).deflate(1),
          const Radius.circular(SolarisRadius.poster),
        ),
      );
    final paint = Paint()
      ..color = color
      ..style = PaintingStyle.stroke
      ..strokeWidth = 2;
    for (final metric in path.computeMetrics()) {
      for (var d = 0.0; d < metric.length; d += 10) {
        canvas.drawPath(metric.extractPath(d, d + 6), paint);
      }
    }
  }

  @override
  bool shouldRepaint(_DashedSlot old) => old.color != color;
}
