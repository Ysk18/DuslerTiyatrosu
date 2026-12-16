import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import '../profile/profile_parts.dart' show FilmLink;
import 'diary_format.dart';
import 'diary_widgets.dart';
import 'entry_edit_screen.dart';
import 'log_film_screen.dart';
import 'review_editor_screen.dart';

const _id = ScreenIds.diary;

/// How many months back the month filter offers.
const _filterMonths = 36;

/// The filter: a whole year, or one month of it.
typedef _Month = ({int year, int? month});

/// The filter's title: `November 2026`, or `All of 2026` for a whole year.
String _filterTitle(_Month filter) {
  final month = filter.month;
  return month == null
      ? 'All of ${filter.year}'
      : monthTitle(filter.year, month);
}

enum _Status { loading, ready, hidden, failed }

/// M-DIARY-04 Diary: a cinema's viewings newest first, under month headings, a page of 30 at a
/// time (FR-08.5), optionally only one year or one month of it. The owner logs, edits and deletes entries and
/// writes reviews (FR-08.1, FR-08.3, FR-08.4); visitors only read. Same texts and states as the
/// web's `DiaryTab`; a hidden diary (`404`) reads like a private one (FR-02.5).
class DiaryScreen extends StatefulWidget {
  const DiaryScreen({super.key, this.username, this.today = DateTime.now});

  /// Whose diary; the caller's own without it.
  final String? username;

  /// The clock, for tests.
  final DateTime Function() today;

  @override
  State<DiaryScreen> createState() => _DiaryScreenState();
}

class _DiaryScreenState extends State<DiaryScreen> {
  _Status _status = _Status.loading;
  String? _username;
  bool _own = false;
  _Month? _month;
  final _entries = <DiaryEntryDto>[];
  int _page = 1;
  bool _hasMore = false;
  bool _loadingMore = false;

  /// Counts loads, so an older answer never replaces a newer one.
  int _load = 0;
  bool _started = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_started) {
      _started = true;
      _reload();
    }
  }

  SolarisApi get _api => AppScope.of(context).api;

  Future<void> _reload() async {
    final api = _api;
    final load = ++_load;
    if (_status != _Status.loading) setState(() => _status = _Status.loading);
    try {
      var username = _username;
      if (username == null) {
        final me = await api.auth.me();
        username = widget.username ?? me.username;
        _own = username.toLowerCase() == me.username.toLowerCase();
      }
      final month = _month;
      final page = await api.profile.diary(
        username: username,
        year: month?.year,
        month: month?.month,
        page: 1,
      );
      if (!mounted || load != _load) return;
      setState(() {
        _username = username;
        _entries
          ..clear()
          ..addAll(page.entries);
        _page = 1;
        _hasMore = page.hasMore;
        _status = _Status.ready;
      });
    } on DioException catch (error) {
      if (!mounted || load != _load) return;
      setState(() {
        _username ??= widget.username;
        _status = error.response?.statusCode == 404
            ? _Status.hidden
            : _Status.failed;
      });
    }
  }

  Future<void> _loadMore() async {
    final username = _username;
    if (username == null || _loadingMore) return;
    final api = _api;
    final load = _load;
    setState(() => _loadingMore = true);
    try {
      final page = await api.profile.diary(
        username: username,
        year: _month?.year,
        month: _month?.month,
        page: _page + 1,
      );
      if (!mounted || load != _load) return;
      setState(() {
        _entries.addAll(page.entries);
        _page = page.page;
        _hasMore = page.hasMore;
        _loadingMore = false;
      });
    } on DioException {
      if (!mounted) return;
      setState(() => _loadingMore = false);
      showToast(context, "Couldn't load more. Try again.");
    }
  }

  Future<void> _chooseMonth() async {
    final now = widget.today();
    final chosen = await showModalBottomSheet<({_Month? month})>(
      context: context,
      useRootNavigator: true,
      showDragHandle: true,
      builder: (context) => SafeArea(
        child: ListView(
          children: [
            TestId(
              '$_id.month-all',
              child: ListTile(
                title: const Text('All entries'),
                selected: _month == null,
                onTap: () => Navigator.of(context).pop((month: null)),
              ),
            ),
            for (var back = 0; back < _filterMonths; back++)
              Builder(
                builder: (context) {
                  final day = DateTime(now.year, now.month - back);
                  final month = (year: day.year, month: day.month);
                  final element =
                      'month-${day.year}-${day.month.toString().padLeft(2, '0')}';
                  final tile = TestId(
                    '$_id.$element',
                    child: ListTile(
                      title: Text(monthTitle(day.year, day.month)),
                      selected: _month == month,
                      onTap: () => Navigator.of(context).pop((month: month)),
                    ),
                  );
                  // Each year starts with its whole-year choice (FR-08.5).
                  if (back > 0 && day.month != 12) return tile;
                  final year = (year: day.year, month: null);
                  return Column(
                    crossAxisAlignment: CrossAxisAlignment.stretch,
                    children: [
                      TestId(
                        '$_id.year-${day.year}',
                        child: ListTile(
                          title: Text(_filterTitle(year)),
                          selected: _month == year,
                          onTap: () => Navigator.of(context).pop((month: year)),
                        ),
                      ),
                      tile,
                    ],
                  );
                },
              ),
          ],
        ),
      ),
    );
    if (chosen == null || !mounted || chosen.month == _month) return;
    setState(() => _month = chosen.month);
    await _reload();
  }

  Future<void> _log() async {
    final logged = await Navigator.of(context, rootNavigator: true).push<bool>(
      MaterialPageRoute(
        fullscreenDialog: true,
        builder: (_) => LogFilmScreen(today: widget.today),
      ),
    );
    if (logged != true || !mounted) return;
    showToast(context, 'Logged');
    await _reload();
  }

  Future<void> _edit(DiaryEntryDto entry) async {
    final saved = await Navigator.of(context, rootNavigator: true).push<bool>(
      MaterialPageRoute(
        fullscreenDialog: true,
        builder: (_) => EntryEditScreen(entry: entry, today: widget.today),
      ),
    );
    if (saved != true || !mounted) return;
    showToast(context, 'Saved');
    await _reload();
  }

  Future<void> _review(DiaryEntryDto entry) async {
    final message = await Navigator.of(context, rootNavigator: true)
        .push<String>(
          MaterialPageRoute(
            fullscreenDialog: true,
            builder: (_) => ReviewEditorScreen(entry: entry),
          ),
        );
    if (message == null || !mounted) return;
    showToast(context, message);
    await _reload();
  }

  Future<void> _delete(DiaryEntryDto entry) async {
    final api = _api;
    final confirmed = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('Delete this entry?'),
        content: Text(
          '${entry.film.title}, watched ${watchDate(entry.watchedOn)}, and its '
          'review will be removed from your diary. Your rating for the film '
          'stays.',
        ),
        actions: [
          TestId(
            '$_id.delete-dialog.cancel',
            child: TextButton(
              onPressed: () => Navigator.of(context).pop(false),
              child: const Text('Cancel'),
            ),
          ),
          TestId(
            '$_id.delete-dialog.confirm',
            child: TextButton(
              onPressed: () => Navigator.of(context).pop(true),
              child: const Text('Delete'),
            ),
          ),
        ],
      ),
    );
    if (confirmed != true || !mounted) return;
    try {
      await api.profile.deleteEntry(entryId: entry.id);
      if (!mounted) return;
      showToast(context, 'Entry deleted');
      await _reload();
    } on Exception catch (error) {
      if (!mounted) return;
      showToast(
        context,
        failureText(error, "Couldn't delete the entry. Try again."),
      );
    }
  }

  @override
  Widget build(BuildContext context) {
    final username = _username ?? widget.username;
    final title = _own || widget.username == null
        ? 'My diary'
        : username == null
        ? 'Diary'
        : "$username's diary";
    final month = _month;
    return TestId(
      _id,
      child: Scaffold(
        appBar: AppBar(title: Text(title)),
        floatingActionButton: _own && _status == _Status.ready
            ? TestId(
                '$_id.log',
                child: FloatingActionButton.extended(
                  onPressed: _log,
                  icon: const Icon(Icons.add),
                  label: const Text('Log a film'),
                ),
              )
            : null,
        body: SafeArea(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Padding(
                padding: const EdgeInsets.symmetric(
                  horizontal: SolarisSpacing.s4,
                  vertical: SolarisSpacing.s2,
                ),
                child: Align(
                  alignment: Alignment.centerLeft,
                  child: TestId(
                    '$_id.month',
                    child: OutlinedButton.icon(
                      onPressed: _status == _Status.loading
                          ? null
                          : _chooseMonth,
                      icon: const Icon(Icons.calendar_month_outlined),
                      label: Text(
                        month == null ? 'All entries' : _filterTitle(month),
                      ),
                    ),
                  ),
                ),
              ),
              Expanded(child: _body(username)),
            ],
          ),
        ),
      ),
    );
  }

  Widget _body(String? username) {
    switch (_status) {
      case _Status.loading:
        return Center(
          child: Semantics(
            label: 'Loading…',
            child: const CircularProgressIndicator(),
          ),
        );
      case _Status.hidden:
        return _Message(
          title: '${username ?? 'This user'} keeps this section private.',
        );
      case _Status.failed:
        return _Message(
          title: "Couldn't load this. Check your connection.",
          action: TestId(
            '$_id.retry',
            child: OutlinedButton(
              onPressed: _reload,
              child: const Text('Try again'),
            ),
          ),
        );
      case _Status.ready:
        break;
    }
    final month = _month;
    if (_entries.isEmpty) {
      return month != null
          ? _Message(
              title: month.month == null
                  ? 'No entries in ${month.year}'
                  : 'No entries in ${_filterTitle(month)}',
            )
          : _Message(
              title: 'No diary entries yet',
              text: _own ? 'Log a film and it shows up here.' : null,
            );
    }

    // Month headings between the entries, which come newest first.
    final rows = <Object>[];
    String? heading;
    for (final entry in _entries) {
      final day = DateTime.parse(entry.watchedOn);
      final title = monthTitle(day.year, day.month);
      if (title != heading) {
        heading = title;
        rows.add(title);
      }
      rows.add(entry);
    }
    if (_hasMore) rows.add(const _LoadMoreRow());

    return ListView.builder(
      padding: const EdgeInsets.only(bottom: SolarisSpacing.s16 * 1.5),
      itemCount: rows.length,
      itemBuilder: (context, index) => switch (rows[index]) {
        final String title => _MonthHeading(title: title),
        final DiaryEntryDto entry => _EntryTile(
          entry: entry,
          own: _own,
          onReview: () => _review(entry),
          onEdit: () => _edit(entry),
          onDelete: () => _delete(entry),
        ),
        _ => Padding(
          padding: const EdgeInsets.all(SolarisSpacing.s4),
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
      },
    );
  }
}

class _LoadMoreRow {
  const _LoadMoreRow();
}

class _Message extends StatelessWidget {
  const _Message({required this.title, this.text, this.action});

  final String title;
  final String? text;
  final Widget? action;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return ListView(
      padding: const EdgeInsets.all(SolarisSpacing.s8),
      children: [
        Text(
          title,
          textAlign: TextAlign.center,
          style: theme.textTheme.titleMedium,
        ),
        if (text != null) ...[
          const SizedBox(height: SolarisSpacing.s2),
          Text(
            text!,
            textAlign: TextAlign.center,
            style: theme.textTheme.bodyMedium?.copyWith(
              color: context.palette.textSecondary,
            ),
          ),
        ],
        if (action != null) ...[
          const SizedBox(height: SolarisSpacing.s4),
          Center(child: action),
        ],
      ],
    );
  }
}

class _MonthHeading extends StatelessWidget {
  const _MonthHeading({required this.title});

  final String title;

  @override
  Widget build(BuildContext context) => Semantics(
    header: true,
    child: Padding(
      padding: const EdgeInsets.fromLTRB(
        SolarisSpacing.s4,
        SolarisSpacing.s6,
        SolarisSpacing.s4,
        SolarisSpacing.s2,
      ),
      child: Text(title, style: Theme.of(context).textTheme.titleSmall),
    ),
  );
}

class _EntryTile extends StatelessWidget {
  const _EntryTile({
    required this.entry,
    required this.own,
    required this.onReview,
    required this.onEdit,
    required this.onDelete,
  });

  final DiaryEntryDto entry;
  final bool own;
  final VoidCallback onReview;
  final VoidCallback onEdit;
  final VoidCallback onDelete;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final palette = context.palette;
    final film = entry.film;
    final prefix = '$_id.entry-${entry.id}';
    final rating = entry.rating;
    final review = entry.review;

    Widget action(String element, String text, String label, VoidCallback on) =>
        TestId(
          '$prefix.$element',
          child: Semantics(
            label: '$label: ${film.title}',
            excludeSemantics: true,
            button: true,
            child: TextButton(onPressed: on, child: Text(text)),
          ),
        );

    return TestId(
      prefix,
      child: Padding(
        padding: const EdgeInsets.symmetric(
          horizontal: SolarisSpacing.s4,
          vertical: SolarisSpacing.s2,
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            FilmLink(
              film: film,
              child: Text(
                film.releaseYear == null
                    ? film.title
                    : '${film.title} · ${film.releaseYear}',
                style: theme.textTheme.titleMedium,
              ),
            ),
            const SizedBox(height: SolarisSpacing.s1),
            Wrap(
              spacing: SolarisSpacing.s3,
              runSpacing: SolarisSpacing.s1,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                Text(
                  watchDate(entry.watchedOn),
                  style: theme.textTheme.bodyMedium?.copyWith(
                    color: palette.textSecondary,
                  ),
                ),
                if (rating != null)
                  Semantics(
                    label: '${starsNumber(rating)} stars',
                    excludeSemantics: true,
                    child: Text(
                      starsText(rating),
                      style: theme.textTheme.bodyMedium?.copyWith(
                        color: theme.colorScheme.primary,
                      ),
                    ),
                  ),
                if (entry.rewatch)
                  TestId(
                    '$prefix.rewatch',
                    child: Container(
                      padding: const EdgeInsets.symmetric(
                        horizontal: SolarisSpacing.s2,
                      ),
                      decoration: BoxDecoration(
                        color: palette.surface3,
                        borderRadius: BorderRadius.circular(SolarisRadius.xs),
                      ),
                      child: Text('Rewatch', style: theme.textTheme.labelSmall),
                    ),
                  ),
              ],
            ),
            if (review != null)
              Padding(
                padding: const EdgeInsets.only(top: SolarisSpacing.s2),
                child: ReviewText(
                  text: review.text,
                  spoiler: review.spoiler,
                  idPrefix: prefix,
                  own: own,
                ),
              ),
            if (own)
              Wrap(
                spacing: SolarisSpacing.s1,
                children: [
                  action(
                    'review',
                    review == null ? 'Write review' : 'Edit review',
                    review == null ? 'Write review' : 'Edit review',
                    onReview,
                  ),
                  action('edit', 'Edit', 'Edit entry', onEdit),
                  action('delete', 'Delete', 'Delete entry', onDelete),
                ],
              ),
          ],
        ),
      ),
    );
  }
}
