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
import 'diary_parts.dart';
import 'parts.dart';

const _id = ScreenIds.diary;

/// A diary (M-DIARY-04, FR-08.5): entries newest first, grouped by month, filtered by year and
/// month. My own: Log a film, and per entry a ⋮ menu with Edit, Write or Edit review and Delete.
/// Someone else's (when their privacy allows it): read only.
class DiaryScreen extends StatefulWidget {
  const DiaryScreen({super.key, this.username});

  /// `null`: my own diary.
  final String? username;

  @override
  State<DiaryScreen> createState() => _DiaryScreenState();
}

class _DiaryScreenState extends State<DiaryScreen> {
  String? _me;
  String? _username;
  int? _year;
  int? _month;
  Load<List<DiaryEntryDto>> _entries = const Loading();
  bool _hasMore = false;
  int _page = 1;
  bool _more = false;
  bool _started = false;

  /// The diary's own month counts of [_year] (BG-PROF-13), by month; `null` while unknown.
  Map<int, int>? _monthCounts;

  bool get _owner =>
      _me != null && _username != null && sameUser(_me!, _username!);

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_started) return;
    _started = true;
    _year = profileClock().year;
    unawaited(_load());
  }

  Future<void> _load() async {
    try {
      _me ??= await myUsername(context);
    } on DioException catch (error) {
      if (widget.username == null) {
        if (mounted) setState(() => _entries = Failed(ApiError.from(error)));
        return;
      }
    }
    if (!mounted) return;
    final username = _username = widget.username ?? _me!;
    final api = AppScope.of(context).api;
    unawaited(_loadMonths(api, username, _year));
    final result = await load(
      () => api.profile.diary(
        username: username,
        year: _year,
        month: _year == null ? null : _month,
      ),
    );
    if (!mounted) return;
    setState(() {
      _entries = switch (result) {
        Ready(:final data) => Ready(data.entries),
        Hidden() => const Hidden(),
        Failed(:final error) => Failed(error),
        Loading() => const Loading(),
      };
      if (result case Ready(:final data)) {
        _hasMore = data.hasMore;
        _page = data.page;
      }
    });
  }

  /// The month counts at the diary's level (BG-PROF-13), for the month headings: they count
  /// the whole month, also entries on pages not loaded yet. All zero may be the contract
  /// placeholder, so it counts as unknown.
  Future<void> _loadMonths(SolarisApi api, String username, int? year) async {
    if (year == null) {
      if (mounted) setState(() => _monthCounts = null);
      return;
    }
    Map<int, int>? counts;
    try {
      final answer = await api.profile.diaryMonths(
        username: username,
        year: year,
      );
      if (answer.months.any((m) => m.viewings > 0)) {
        counts = {for (final m in answer.months) m.month: m.viewings};
      }
    } on DioException {
      // The headings count the loaded entries.
    }
    if (mounted && _year == year) setState(() => _monthCounts = counts);
  }

  Future<void> _loadMore() async {
    final entries = _entries;
    if (entries is! Ready<List<DiaryEntryDto>>) return;
    setState(() => _more = true);
    try {
      final next = await AppScope.of(context).api.profile.diary(
        username: _username!,
        year: _year,
        month: _year == null ? null : _month,
        page: _page + 1,
      );
      if (!mounted) return;
      setState(() {
        _entries = Ready([...entries.data, ...next.entries]);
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

  void _filter({int? year, int? month, bool allYears = false}) {
    setState(() {
      if (allYears) {
        _year = null;
        _month = null;
      } else {
        _year = year ?? _year ?? profileClock().year;
        _month = month;
      }
      _entries = const Loading();
    });
    unawaited(_load());
  }

  Future<void> _pickYear() async {
    final now = profileClock().year;
    final year = await showSolarisSheet<int>(
      context: context,
      builder: (sheet) => SolarisBottomSheet(
        id: '$_id.year-sheet',
        title: 'Year',
        content: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            for (final y in [0, for (var y = now; y > now - 15; y--) y])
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

  Future<void> _open(String path, {Object? extra}) async {
    await context.push(path, extra: extra);
    if (mounted) await _load();
  }

  Future<void> _delete(DiaryEntryDto entry) => deleteEntry(
    context,
    id: '$_id.delete-dialog',
    entry: entry,
    changed: () async {
      if (mounted) await _load();
    },
  );

  @override
  Widget build(BuildContext context) {
    final entries = _entries;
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
      case Ready(:final data) when data.isEmpty:
        body = _empty(owner);
      case Ready(:final data):
        body = _groups(data, owner);
    }
    return SolarisScaffold(
      id: _id,
      padding: SolarisScaffold.bleed,
      onRefresh: _load,
      appBar: SolarisAppBar(id: _id, title: title),
      floatingActionButton: owner
          ? FloatingActionButton.extended(
              key: const ValueKey('$_id.log'),
              backgroundColor: context.colors.accentFill,
              foregroundColor: context.colors.accentOnFill,
              onPressed: () => unawaited(_open(Paths.logFilm)),
              icon: const Icon(Symbols.add_rounded),
              label: const Text('Log a film'),
            )
          : null,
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
    if (!owner) {
      return EmptyState(
        id: '$_id.empty',
        icon: Symbols.menu_book_rounded,
        title: 'No entries yet',
        text: "${widget.username} hasn't logged any films.",
      );
    }
    if (_year != null && _year != profileClock().year) {
      return EmptyState(
        id: '$_id.empty',
        icon: Symbols.event_busy_rounded,
        title: 'Nothing in $_year',
        text: 'No films logged in $_year.',
        actionLabel: 'Show all years',
        onAction: () => _filter(allYears: true),
      );
    }
    return EmptyState(
      id: '$_id.empty',
      icon: Symbols.movie_rounded,
      title: 'Your first reel',
      text: 'Log a film you saw recently. It only takes a date.',
      actionLabel: 'Log a film',
      onAction: () => unawaited(_open(Paths.logFilm)),
    );
  }

  /// The whole month's entries from the month counts, when they know it.
  int? _monthCount(int year, int month) {
    final counts = _monthCounts;
    if (counts == null || year != _year) return null;
    final n = counts[month];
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
              onReview: () => unawaited(
                _open(
                  Paths.review(entry.film.id),
                  extra: EntryArgs(entry, username: _username!),
                ),
              ),
              onDelete: () => unawaited(_delete(entry)),
            ),
        ],
        if (_hasMore)
          Padding(
            padding: const EdgeInsets.all(SolarisSpacing.s4),
            child: Button.secondary(
              id: '$_id.load-more',
              label: 'Show older entries',
              loading: _more,
              onPressed: _loadMore,
            ),
          ),
        const SizedBox(height: SolarisSpacing.s16),
      ],
    );
  }
}

/// One entry as a film frame: the day, the poster, title and year, the stars and the rewatch
/// mark, and the review below. Mine: tapping it edits it; its ⋮ menu has Edit entry, Write /
/// Edit review and Delete entry (the acceptance suite finds the last two by their labels).
class _EntryRow extends StatelessWidget {
  const _EntryRow({
    required this.entry,
    required this.owner,
    required this.onOpen,
    required this.onReview,
    required this.onDelete,
  });

  final DiaryEntryDto entry;
  final bool owner;
  final VoidCallback onOpen;
  final VoidCallback onReview;
  final VoidCallback onDelete;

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

    return Container(
      padding: const EdgeInsets.only(left: SolarisSpacing.s4),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          // The film strip with the day.
          Container(
            width: 52,
            padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s4),
            decoration: BoxDecoration(
              border: Border(
                left: BorderSide(color: colors.surface2, width: 6),
              ),
            ),
            child: ExcludeSemantics(
              child: Column(
                children: [
                  Text(
                    day.day.toString().padLeft(2, '0'),
                    style: type.displayM.copyWith(fontSize: 26),
                  ),
                  Text(
                    weekdayName(day).toUpperCase(),
                    style: type.monoS.copyWith(color: colors.textTertiary),
                  ),
                ],
              ),
            ),
          ),
          const SizedBox(width: SolarisSpacing.s2),
          Expanded(
            child: Container(
              padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s2),
              decoration: BoxDecoration(
                border: Border(bottom: BorderSide(color: colors.surface2)),
              ),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Row(
                    children: [
                      Expanded(
                        child: Semantics(
                          button: true,
                          label: owner
                              ? 'Edit entry: ${film.title}'
                              : '${film.title}, watched ${longDate(day)}',
                          excludeSemantics: true,
                          onTap: onOpen,
                          child: InkWell(
                            onTap: onOpen,
                            child: Row(
                              children: [
                                PosterImage(
                                  posterUrl: tmdbImage(
                                    film.posterPath,
                                    size: TmdbSize.w185,
                                  ),
                                  width: 48,
                                ),
                                const SizedBox(width: SolarisSpacing.s3),
                                Expanded(
                                  child: Text.rich(
                                    TextSpan(
                                      text: film.title,
                                      style: type.titleM.copyWith(fontSize: 15),
                                      children: [
                                        if (year != null)
                                          TextSpan(
                                            text: ' $year',
                                            style: type.bodyM.copyWith(
                                              color: colors.textTertiary,
                                            ),
                                          ),
                                      ],
                                    ),
                                    maxLines: 2,
                                    overflow: TextOverflow.ellipsis,
                                  ),
                                ),
                              ],
                            ),
                          ),
                        ),
                      ),
                      // UI-071: the row's actions in one ⋮ menu (M-DIARY-04 frames).
                      if (owner)
                        _EntryMenu(
                          id: id,
                          title: film.title,
                          hasReview: review != null,
                          onEdit: onOpen,
                          onReview: onReview,
                          onDelete: onDelete,
                        ),
                    ],
                  ),
                  Padding(
                    padding: const EdgeInsets.only(
                      left: 48 + SolarisSpacing.s3,
                    ),
                    child: Row(
                      children: [
                        if (rating != null)
                          RatingStars(value: rating.toDouble()),
                        if (entry.rewatch) ...[
                          const SizedBox(width: SolarisSpacing.s2),
                          withTestId(
                            '$id.rewatch',
                            Icon(
                              Symbols.replay_rounded,
                              size: 16,
                              color: colors.textSecondary,
                              semanticLabel: 'Rewatch',
                            ),
                          ),
                        ],
                      ],
                    ),
                  ),
                  if (review != null && reviewText != null)
                    Padding(
                      padding: const EdgeInsets.only(
                        left: 48 + SolarisSpacing.s3,
                        top: SolarisSpacing.s1,
                        right: SolarisSpacing.s4,
                      ),
                      // A spoiler stays veiled for visitors until they tap Show; the author
                      // reads it open, labelled Spoiler (M-DIARY-03.entry-detail, UI-074).
                      child: !review.spoiler
                          ? reviewText
                          : owner
                          ? Column(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                SpoilerLabel(id: '$id.spoiler'),
                                const SizedBox(height: SolarisSpacing.s1),
                                reviewText,
                              ],
                            )
                          : SpoilerVeil(
                              id: '$id.show-spoiler',
                              filmTitle: film.title,
                              alignStart: true,
                              child: reviewText,
                            ),
                    ),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }
}

/// The ⋮ of my entry (UI-071): Edit entry, Write / Edit review, Delete entry. The review and
/// delete items carry the film in their labels ("Delete entry: Arrival") for screen readers and
/// the acceptance suite.
class _EntryMenu extends StatelessWidget {
  const _EntryMenu({
    required this.id,
    required this.title,
    required this.hasReview,
    required this.onEdit,
    required this.onReview,
    required this.onDelete,
  });

  final String id;
  final String title;
  final bool hasReview;
  final VoidCallback onEdit;
  final VoidCallback onReview;
  final VoidCallback onDelete;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    PopupMenuItem<VoidCallback> item(
      String element,
      IconData icon,
      String text,
      String label,
      VoidCallback action, {
      Color? color,
    }) => PopupMenuItem(
      value: action,
      child: TestId(
        '$id.$element',
        child: Semantics(
          label: label,
          excludeSemantics: true,
          child: Row(
            children: [
              Icon(icon, size: 20, color: color ?? colors.textSecondary),
              const SizedBox(width: SolarisSpacing.s3),
              Flexible(
                child: Text(text, style: type.bodyL.copyWith(color: color)),
              ),
            ],
          ),
        ),
      ),
    );
    // A labelled button ("More actions: Arrival") that opens the menu at itself, so screen
    // readers and the acceptance suite find it by the film.
    return Builder(
      builder: (button) => IconAction(
        id: '$id.more',
        icon: Symbols.more_vert_rounded,
        label: 'More actions: $title',
        onPressed: () async {
          final box = button.findRenderObject()! as RenderBox;
          final overlay =
              Overlay.of(button).context.findRenderObject()! as RenderBox;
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
              item(
                'edit',
                Symbols.edit_rounded,
                'Edit entry',
                'Edit entry',
                onEdit,
              ),
              item(
                'review',
                hasReview
                    ? Symbols.edit_note_rounded
                    : Symbols.rate_review_rounded,
                hasReview ? 'Edit review' : 'Write review',
                hasReview ? 'Edit review: $title' : 'Write review: $title',
                onReview,
              ),
              item(
                'delete',
                Symbols.delete_rounded,
                'Delete entry',
                'Delete entry: $title',
                onDelete,
                color: colors.dangerText,
              ),
            ],
          );
          action?.call();
        },
      ),
    );
  }
}
