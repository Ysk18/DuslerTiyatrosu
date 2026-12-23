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
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'diary_parts.dart';
import 'entry_editor.dart';
import 'parts.dart';
import 'refresh.dart';

const _id = ScreenIds.diary;

/// The diaries on the navigation stack, see [showMyDiary].
final _diaries = <_DiaryScreenState>{};

/// My diary at [year] ("View in diary"): the open one when it is on top, else a new page.
void showMyDiary(GoRouter router, {required int year}) {
  for (final diary in _diaries) {
    if (diary._owner && diary._onTop) {
      diary._filter(year: year);
      return;
    }
  }
  unawaited(router.push(Paths.diary(), extra: year));
}

/// A diary (M-DIARY-04, FR-08.5): entries newest first, grouped by month, filtered by year and
/// month. My own: Log a film, and per entry its page and a ⋮ menu
/// with Edit, Write or Edit review and Delete.
/// Someone else's (when their privacy allows it): read only.
class DiaryScreen extends StatefulWidget {
  const DiaryScreen({super.key, this.username, this.year});

  /// `null`: my own diary.
  final String? username;

  /// The year it opens at; `null`: this one.
  final int? year;

  @override
  State<DiaryScreen> createState() => _DiaryScreenState();
}

class _DiaryScreenState extends State<DiaryScreen>
    with OnReconnect, ShownAgain {
  String? _me;
  String? _username;
  int? _year;
  int? _month;
  late final _list = PagedList<DiaryEntryDto>(() {
    if (mounted) setState(() {});
  });
  bool _started = false;

  /// The diary's own month counts (BG-PROF-13) by year and month, of the years on screen.
  Map<int, Map<int, int>> _monthCounts = const {};

  /// The year of the first entry, once it was needed; [_noEntries] for a diary without any.
  int? _firstYear;
  static const _noEntries = 0;

  /// An empty year is being compared with the whole diary.
  bool _checking = false;

  bool get _onTop => mounted && (ModalRoute.of(context)?.isCurrent ?? false);

  bool get _owner =>
      _me != null && _username != null && sameUser(_me!, _username!);

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_started) return;
    _started = true;
    _year = widget.year ?? profileClock().year;
    unawaited(_load());
  }

  @override
  void initState() {
    super.initState();
    _diaries.add(this);
    entryRestored.addListener(_reload);
  }

  @override
  void dispose() {
    _diaries.remove(this);
    entryRestored.removeListener(_reload);
    super.dispose();
  }

  void _reload() {
    if (mounted) unawaited(_load());
  }

  @override
  void onShownAgain() => unawaited(_load());

  @override
  void onReconnect() => unawaited(_load());

  /// The entries of the chosen year and month, page by page.
  Future<PageOf<DiaryEntryDto>> Function(int page) _reader() {
    final diary = AppScope.of(context).api.profile;
    final username = _username!;
    final year = _year;
    final month = year == null ? null : _month;
    return (page) async {
      final answer = await diary.diary(
        username: username,
        year: year,
        month: month,
        page: page == 1 ? null : page,
      );
      return (
        items: answer.entries,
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
    final error = await _list.load(_reader(), fresh: fresh);
    if (!mounted) return error;
    if (_list.items case Ready(:final data)) {
      if (data.isEmpty) {
        // Entries may have come or gone since it was asked.
        _firstYear = null;
        if (_year != null && _month == null) await _loadFirstYear();
      } else {
        unawaited(_loadMonths(data));
      }
    }
    return error;
  }

  /// Whether the diary has entries at all, and since when. A failed read leaves it unknown.
  Future<void> _loadFirstYear() async {
    if (_firstYear != null || _checking) return;
    setState(() => _checking = true);
    try {
      final first = await firstDiaryYear(AppScope.of(context).api, _username!);
      _firstYear = first ?? _noEntries;
    } on DioException {
      // The screen then says only what it knows: nothing in this year.
    }
    if (mounted) setState(() => _checking = false);
  }

  /// Pull to refresh: a failure says why, what is loaded stays.
  Future<void> _refresh() async {
    final error = await _load();
    if (error != null && mounted) {
      showToast(context, error.message, kind: ToastKind.error);
    }
  }

  /// The month counts at the diary's level (BG-PROF-13), for the headings of the years of
  /// [entries]: they count the whole month, also entries on pages not loaded yet. All zero may be
  /// the contract placeholder, so it counts as unknown.
  Future<void> _loadMonths(
    List<DiaryEntryDto> entries, {
    bool onlyNew = false,
  }) async {
    final profile = AppScope.of(context).api.profile;
    final username = _username!;
    final years = {for (final e in entries) parseDay(e.watchedOn).year};
    if (onlyNew) years.removeAll(_monthCounts.keys);
    await Future.wait([
      for (final year in years)
        () async {
          final Map<int, int> counts;
          try {
            final answer = await profile.diaryMonths(
              username: username,
              year: year,
            );
            counts = {for (final m in answer.months) m.month: m.viewings};
          } on DioException {
            // The headings count the loaded entries.
            return;
          }
          if (!mounted) return;
          setState(() => _monthCounts = {..._monthCounts, year: counts});
        }(),
    ]);
  }

  Future<void> _loadMore() async {
    final error = await _list.more(_reader());
    if (!mounted) return;
    if (error != null) {
      showToast(context, error.message, kind: ToastKind.error);
    } else if (_list.items case Ready(:final data)) {
      unawaited(_loadMonths(data, onlyNew: true));
    }
  }

  void _filter({int? year, int? month, bool allYears = false}) {
    setState(() {
      if (allYears) {
        _year = null;
        _month = null;
      } else {
        _year = year ?? _year ?? profileClock().year;
        _month = month;
      }
    });
    unawaited(_load(fresh: true));
  }

  Future<void> _pickYear() async {
    await _loadFirstYear();
    if (!mounted) return;
    final first = _firstYear == _noEntries ? null : _firstYear;
    final year = await showSolarisSheet<int>(
      context: context,
      builder: (sheet) => SolarisBottomSheet(
        id: '$_id.year-sheet',
        title: 'Year',
        content: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            for (final y in [0, ...diaryYears(first)])
              EntryRow(
                id: '$_id.year-sheet.year-${y == 0 ? 'all' : y}',
                icon: y == (_year ?? 0)
                    ? Symbols.check_rounded
                    : Symbols.calendar_month_rounded,
                label: y == 0 ? 'All years' : '$y',
                onTap: () => Navigator.of(sheet).pop(y),
              ),
          ],
        ),
      ),
    );
    if (year == null || !mounted) return;
    if (year == 0) {
      _filter(allYears: true);
    } else {
      _filter(year: year);
    }
  }

  /// The diary reads itself again when the opened page is left ([onShownAgain]).
  Future<void> _open(String path, {Object? extra}) =>
      context.push(path, extra: extra);

  Future<void> _delete(DiaryEntryDto entry) async {
    final deleted = await deleteEntry(
      context,
      id: '$_id.delete-dialog',
      entry: entry,
    );
    if (deleted && mounted) await _load();
  }

  /// The log sheet and the edit sheet leave the diary in view, so it reads itself again here.
  Future<void> _log() async {
    final saved = await context.push<Object?>(Paths.logFilm);
    if (saved == true && mounted) await _load();
  }

  Future<void> _edit(DiaryEntryDto entry) async {
    final edited = await showEntryEditor(
      context,
      EntryArgs(entry, username: _username!),
    );
    if (edited != null && mounted) await _load();
  }

  @override
  Widget build(BuildContext context) {
    final entries = _list.items;
    final title = _owner || widget.username == null
        ? 'Diary'
        : "${widget.username}'s diary";
    return switch (entries) {
      Loading() when _username == null => LoadingScreen(id: _id, title: title),
      Hidden() => const HiddenScreen(id: _id),
      Failed() when _username == null => FailedScreen(
        id: _id,
        title: title,
        onRetry: _load,
      ),
      _ => _screen(title, entries),
    };
  }

  Widget _screen(String title, Load<List<DiaryEntryDto>> entries) {
    final owner = _owner;
    final Widget body;
    switch (entries) {
      case Loading() || Hidden():
        body = const Column(
          children: [Skeleton.row(), Skeleton.row(), Skeleton.row()],
        );
      case Failed():
        body = ErrorState(id: '$_id.error-state', inline: true, onRetry: _load);
      // Whether this is an empty year or an empty diary is not known yet.
      case Ready(:final data) when data.isEmpty && _checking && _month == null:
        body = const Column(
          children: [Skeleton.row(), Skeleton.row(), Skeleton.row()],
        );
      case Ready(:final data) when data.isEmpty:
        body = _empty(owner);
      case Ready(:final data):
        body = _groups(data, owner);
    }
    return SolarisScaffold(
      id: _id,
      padding: SolarisScaffold.bleed,
      onRefresh: _refresh,
      appBar: SolarisAppBar(
        id: _id,
        title: title,
        actions: [
          if (owner)
            AppBarAction(
              id: '$_id.log',
              icon: Symbols.add_circle_rounded,
              label: 'Log a film',
              onPressed: () => unawaited(_log()),
            ),
        ],
      ),
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          _filters(),
          const SizedBox(height: SolarisSpacing.s2),
          body,
        ],
      ),
    );
  }

  Widget _filters() {
    final now = profileClock();
    final year = _year ?? now.year;
    final last = year == now.year ? now.month : 12;
    return SizedBox(
      height: SolarisSize.touchMin,
      child: ListView(
        key: const ValueKey('$_id.months'),
        scrollDirection: Axis.horizontal,
        padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4),
        children: [
          SolarisChip(
            id: '$_id.year',
            label: _year == null ? 'All years' : '$_year',
            kind: ChipKind.dropdown,
            onTap: () => unawaited(_pickYear()),
          ),
          const SizedBox(width: SolarisSpacing.s2),
          SolarisChip(
            id: '$_id.month-all',
            label: 'All',
            kind: ChipKind.choice,
            selected: _month == null,
            onTap: () => _filter(year: _year, allYears: _year == null),
          ),
          for (var m = last; m >= 1; m--) ...[
            const SizedBox(width: SolarisSpacing.s2),
            SolarisChip(
              id: '$_id.month-$year-${m.toString().padLeft(2, '0')}',
              label: shortMonth(m),
              kind: ChipKind.choice,
              selected: _year == year && _month == m,
              onTap: () => _filter(year: year, month: m),
            ),
          ],
        ],
      ),
    );
  }

  Widget _empty(bool owner) {
    final month = _month;
    if (month != null && _year != null) {
      return EmptyState(
        id: '$_id.empty',
        icon: Symbols.event_busy_rounded,
        title: 'Nothing in ${monthName(month)}',
        text: 'No films logged in ${monthName(month)} $_year.',
        actionLabel: 'Show all months',
        onAction: () => _filter(year: _year),
      );
    }
    // An empty year: only a diary known to have no entry at all is a first one.
    if (_year != null && _firstYear != _noEntries) {
      return EmptyState(
        id: '$_id.empty',
        icon: Symbols.event_busy_rounded,
        title: 'Nothing in $_year',
        text: 'No films logged in $_year.',
        actionLabel: 'Show all years',
        onAction: () => _filter(allYears: true),
      );
    }
    if (!owner) {
      return EmptyState(
        id: '$_id.empty',
        icon: Symbols.menu_book_rounded,
        title: 'No entries yet',
        text: "${widget.username} hasn't logged any films.",
      );
    }
    return EmptyState(
      id: '$_id.empty',
      icon: Symbols.movie_rounded,
      title: 'Your first reel',
      text: 'Log a film you saw recently. It only takes a date.',
      actionLabel: 'Log a film',
      onAction: () => unawaited(_log()),
    );
  }

  /// The whole month's entries from the month counts, when they know it.
  int? _monthCount(int year, int month) {
    final n = _monthCounts[year]?[month];
    return n == null || n == 0 ? null : n;
  }

  Widget _groups(List<DiaryEntryDto> entries, bool owner) {
    final colors = context.colors;
    final type = context.type;
    final groups = <(int, int), List<DiaryEntryDto>>{};
    for (final entry in entries) {
      final day = parseDay(entry.watchedOn);
      (groups[(day.year, day.month)] ??= []).add(entry);
    }
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        for (final MapEntry(key: (year, month), value: list)
            in groups.entries) ...[
          Padding(
            padding: const EdgeInsets.fromLTRB(
              SolarisSpacing.s4,
              SolarisSpacing.s3,
              SolarisSpacing.s4,
              SolarisSpacing.s1,
            ),
            child: Row(
              children: [
                Expanded(
                  child: Semantics(
                    header: true,
                    child: DisplayText(
                      '${monthName(month)} $year',
                      style: type.displayS,
                    ),
                  ),
                ),
                Text(
                  countOf(
                    _monthCount(year, month) ?? list.length,
                    'entry',
                    'entries',
                  ).toUpperCase(),
                  style: type.monoS.copyWith(
                    color: colors.textTertiary,
                    letterSpacing: 0.9,
                  ),
                ),
              ],
            ),
          ),
          for (final entry in list)
            _EntryRow(
              entry: entry,
              owner: owner,
              onOpen: () => unawaited(
                _open(
                  Paths.diaryEntry(entry.id),
                  extra: EntryArgs(entry, username: _username!),
                ),
              ),
              onEdit: () => unawaited(_edit(entry)),
              onReview: () => unawaited(
                _open(
                  Paths.review(entry.film.id),
                  extra: EntryArgs(entry, username: _username!),
                ),
              ),
              onDelete: () => unawaited(_delete(entry)),
            ),
        ],
        if (_list.hasMore)
          Padding(
            padding: const EdgeInsets.all(SolarisSpacing.s4),
            child: Button.secondary(
              id: '$_id.load-more',
              label: 'Show older entries',
              loading: _list.loadingMore,
              onPressed: _loadMore,
            ),
          ),
        const SizedBox(height: SolarisSpacing.s16),
      ],
    );
  }
}

/// One entry as a film frame (M-DIARY-04): the strip's holes, the day, the poster, the title with
/// the stars and the rewatch and review marks under it, and the start of the review. A tap opens
/// the entry; mine has ⋮ with Edit entry, Write / Edit review and Delete entry.
class _EntryRow extends StatelessWidget {
  const _EntryRow({
    required this.entry,
    required this.owner,
    required this.onOpen,
    required this.onEdit,
    required this.onReview,
    required this.onDelete,
  });

  final DiaryEntryDto entry;
  final bool owner;
  final VoidCallback onOpen;
  final VoidCallback onEdit;
  final VoidCallback onReview;
  final VoidCallback onDelete;

  static const _strip = 12.0;
  static const _day = 36.0;
  static const _poster = 48.0;
  static const _gap = 10.0;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final film = entry.film;
    final day = parseDay(entry.watchedOn);
    final id = '$_id.entry-${entry.id}';
    final review = entry.review;
    final rating = entry.rating;
    final year = film.releaseYear;

    final reviewText = review == null
        ? null
        : withTestId(
            '$id.text',
            Text(
              review.text,
              maxLines: 3,
              overflow: TextOverflow.ellipsis,
              style: type.bodyM.copyWith(color: colors.textSecondary),
            ),
          );
    Widget mark(String element, IconData icon, String label) => withTestId(
      '$id.$element',
      Icon(icon, size: 16, color: colors.textSecondary, semanticLabel: label),
    );

    final details = Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Semantics(
          container: true,
          button: true,
          label: '${film.title}, watched ${longDate(day)}',
          excludeSemantics: true,
          onTap: onOpen,
          child: Text.rich(
            TextSpan(
              text: film.title,
              style: type.titleM.copyWith(fontSize: 15),
              children: [
                if (year != null)
                  TextSpan(
                    text: ' $year',
                    style: type.bodyM.copyWith(color: colors.textTertiary),
                  ),
              ],
            ),
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
          ),
        ),
        const SizedBox(height: 3),
        Wrap(
          spacing: SolarisSpacing.s2,
          crossAxisAlignment: WrapCrossAlignment.center,
          children: [
            if (rating != null)
              RatingStars(value: rating.toDouble())
            else
              Text(
                'No rating',
                style: type.labelM.copyWith(color: colors.textTertiary),
              ),
            if (entry.rewatch)
              mark('rewatch', Symbols.replay_rounded, 'Rewatch'),
            if (review != null)
              mark('has-review', Symbols.notes_rounded, 'Has review'),
          ],
        ),
        if (review != null && reviewText != null) ...[
          const SizedBox(height: SolarisSpacing.s1),
          // A spoiler stays veiled for visitors until they tap Show; the author reads it
          // open, labelled Spoiler (M-DIARY-03.entry-detail, UI-074).
          if (!review.spoiler)
            reviewText
          else if (owner) ...[
            SpoilerLabel(id: '$id.spoiler'),
            const SizedBox(height: SolarisSpacing.s1),
            reviewText,
          ] else
            SpoilerVeil(
              id: '$id.show-spoiler',
              filmTitle: film.title,
              alignStart: true,
              child: reviewText,
            ),
        ],
      ],
    );

    return Padding(
      padding: const EdgeInsets.only(left: SolarisSpacing.s4),
      child: Stack(
        children: [
          Positioned(
            left: 0,
            top: 0,
            bottom: 0,
            width: _strip,
            child: CustomPaint(
              painter: _StripPainter(
                strip: colors.surface1,
                hole: colors.outlineSubtle,
              ),
            ),
          ),
          Positioned(
            left: _strip + _day + _poster + 3 * _gap,
            right: 0,
            bottom: 0,
            child: Container(height: 1, color: colors.surface2),
          ),
          Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Expanded(
                child: InkWell(
                  excludeFromSemantics: true,
                  onTap: onOpen,
                  child: ConstrainedBox(
                    constraints: const BoxConstraints(minHeight: 88),
                    child: Row(
                      crossAxisAlignment: review == null
                          ? CrossAxisAlignment.center
                          : CrossAxisAlignment.start,
                      children: [
                        const SizedBox(width: _strip + _gap, height: 88),
                        SizedBox(
                          width: _day,
                          height: 88,
                          child: ExcludeSemantics(
                            child: FittedBox(
                              fit: BoxFit.scaleDown,
                              child: Column(
                                mainAxisSize: MainAxisSize.min,
                                children: [
                                  Text(
                                    day.day.toString().padLeft(2, '0'),
                                    style: type.displayM.copyWith(fontSize: 26),
                                  ),
                                  Text(
                                    weekdayName(day).toUpperCase(),
                                    style: type.monoS.copyWith(
                                      color: colors.textTertiary,
                                    ),
                                  ),
                                ],
                              ),
                            ),
                          ),
                        ),
                        const SizedBox(width: _gap),
                        Padding(
                          padding: const EdgeInsets.symmetric(
                            vertical: SolarisSpacing.s2,
                          ),
                          child: ExcludeSemantics(
                            child: PosterImage(
                              posterUrl: tmdbImage(
                                film.posterPath,
                                size: TmdbSize.w185,
                              ),
                              width: _poster,
                            ),
                          ),
                        ),
                        const SizedBox(width: _gap),
                        Expanded(
                          child: Padding(
                            padding: const EdgeInsets.symmetric(
                              vertical: SolarisSpacing.s2,
                            ),
                            child: details,
                          ),
                        ),
                      ],
                    ),
                  ),
                ),
              ),
              if (owner)
                Padding(
                  padding: const EdgeInsets.only(top: SolarisSpacing.s2),
                  child: EntryMenu(
                    id: id,
                    title: film.title,
                    hasReview: review != null,
                    onEdit: onEdit,
                    onReview: onReview,
                    onDelete: onDelete,
                  ),
                )
              else
                const SizedBox(width: SolarisSpacing.s4),
            ],
          ),
        ],
      ),
    );
  }
}

/// The edge of a film strip with its holes.
class _StripPainter extends CustomPainter {
  const _StripPainter({required this.strip, required this.hole});

  final Color strip;
  final Color hole;

  @override
  void paint(Canvas canvas, Size size) {
    canvas.drawRRect(
      RRect.fromRectAndRadius(Offset.zero & size, const Radius.circular(3)),
      Paint()..color = strip,
    );
    final paint = Paint()..color = hole;
    for (var y = 5.0; y + 6 <= size.height; y += 16) {
      canvas.drawRect(Rect.fromLTWH(size.width / 2 - 3, y, 6, 6), paint);
    }
  }

  @override
  bool shouldRepaint(_StripPainter old) =>
      old.strip != strip || old.hole != hole;
}
