import 'dart:math' as math;

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'diary_format.dart';

const _id = ScreenIds.stats;

/// How far back the year picker goes; an older year given by the caller still opens.
const _pickerYears = 25;

/// Height of the tallest column.
const _barHeight = SolarisSpacing.s16 * 2;

enum _Status { loading, ready, hidden, failed }

/// A cinema's statistics for one year (FR-08.8), with the same content, texts and states as the
/// web's `StatsTab` (W-STATS-01): films, viewings, time watched, viewings per month, ratings, top
/// genres and directors. Statistics have their own privacy level (FR-02.3): hidden ones answer
/// `404` and read like private ones. The design has no app frame for this page (M-PROFILE-02 only
/// links to the web), so its id `M-STATS-01` is the app's own.
class StatsScreen extends StatefulWidget {
  const StatsScreen({
    super.key,
    this.username,
    this.year,
    this.today = DateTime.now,
  });

  /// Whose statistics; the caller's own without it.
  final String? username;

  /// The year shown first; this year without it.
  final int? year;

  /// The clock, for tests.
  final DateTime Function() today;

  @override
  State<StatsScreen> createState() => _StatsScreenState();
}

class _StatsScreenState extends State<StatsScreen> {
  late final int _thisYear = widget.today().year;
  late int _year = widget.year ?? _thisYear;
  _Status _status = _Status.loading;
  String? _username;
  bool _own = false;
  YearStatsDto? _stats;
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

  Future<void> _reload() async {
    final api = AppScope.of(context).api;
    final load = ++_load;
    final year = _year;
    if (_status != _Status.loading) setState(() => _status = _Status.loading);
    try {
      var username = _username;
      if (username == null) {
        final me = await api.auth.me();
        username = widget.username ?? me.username;
        _own = username.toLowerCase() == me.username.toLowerCase();
      }
      final stats = await api.profile.stats(username: username, year: year);
      if (!mounted || load != _load) return;
      setState(() {
        _username = username;
        _stats = stats;
        _status = _Status.ready;
      });
    } on DioException catch (error) {
      if (!mounted || load != _load) return;
      setState(
        () => _status = error.response?.statusCode == 404
            ? _Status.hidden
            : _Status.failed,
      );
    }
  }

  void _choose(int year) {
    if (year == _year) return;
    setState(() => _year = year);
    _reload();
  }

  Future<void> _pickYear() async {
    final years = [for (var n = 0; n < _pickerYears; n++) _thisYear - n];
    if (!years.contains(_year)) years.add(_year);
    years.sort((a, b) => b.compareTo(a));
    final chosen = await showModalBottomSheet<int>(
      context: context,
      showDragHandle: true,
      builder: (context) => SafeArea(
        child: ListView(
          children: [
            for (final year in years)
              TestId(
                '$_id.year-$year',
                child: ListTile(
                  title: Text('$year'),
                  selected: year == _year,
                  onTap: () => Navigator.of(context).pop(year),
                ),
              ),
          ],
        ),
      ),
    );
    if (chosen != null && mounted) _choose(chosen);
  }

  @override
  Widget build(BuildContext context) {
    final username = _username ?? widget.username;
    final own = _own || widget.username == null;
    final theme = Theme.of(context);
    return TestId(
      _id,
      child: Scaffold(
        appBar: AppBar(title: const Text('Statistics')),
        body: SafeArea(
          child: ListView(
            padding: const EdgeInsets.all(SolarisSpacing.s4),
            children: [
              Text(
                own
                    ? 'Your $_year in film'
                    : '${username ?? ''}’s $_year in film',
                style: theme.textTheme.titleLarge,
              ),
              const SizedBox(height: SolarisSpacing.s2),
              Row(
                children: [
                  TestId(
                    '$_id.previous-year',
                    child: IconButton(
                      tooltip: 'Previous year',
                      onPressed: _year <= 1 ? null : () => _choose(_year - 1),
                      icon: const Icon(Icons.chevron_left),
                    ),
                  ),
                  TestId(
                    '$_id.year',
                    child: OutlinedButton(
                      onPressed: _pickYear,
                      child: Semantics(
                        label: 'Year $_year',
                        excludeSemantics: true,
                        child: Text('$_year'),
                      ),
                    ),
                  ),
                  TestId(
                    '$_id.next-year',
                    child: IconButton(
                      tooltip: 'Next year',
                      onPressed: _year >= _thisYear
                          ? null
                          : () => _choose(_year + 1),
                      icon: const Icon(Icons.chevron_right),
                    ),
                  ),
                ],
              ),
              const SizedBox(height: SolarisSpacing.s4),
              ..._body(username, own),
            ],
          ),
        ),
      ),
    );
  }

  List<Widget> _body(String? username, bool own) {
    final stats = _stats;
    switch (_status) {
      case _Status.loading:
        return [
          Center(
            child: Semantics(
              label: 'Loading…',
              child: const CircularProgressIndicator(),
            ),
          ),
        ];
      case _Status.hidden:
        return [
          _Message(
            title: '${username ?? 'This user'} keeps their statistics private.',
          ),
        ];
      case _Status.failed:
        return [
          _Message(title: "Couldn't load this. Check your connection."),
          Center(
            child: TestId(
              '$_id.retry',
              child: OutlinedButton(
                onPressed: _reload,
                child: const Text('Try again'),
              ),
            ),
          ),
        ];
      case _Status.ready:
        if (stats == null) return const [];
        if (stats.viewings == 0) {
          return [
            _Message(
              title: 'No films logged in ${stats.year}',
              text: own
                  ? 'Log a film with a watch date in this year and it counts '
                        'here.'
                  : null,
            ),
          ];
        }
        return [_YearFigures(stats: stats)];
    }
  }
}

class _Message extends StatelessWidget {
  const _Message({required this.title, this.text});

  final String title;
  final String? text;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s8),
      child: Column(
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
        ],
      ),
    );
  }
}

class _YearFigures extends StatelessWidget {
  const _YearFigures({required this.stats});

  final YearStatsDto stats;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final secondary = theme.textTheme.bodyMedium?.copyWith(
      color: context.palette.textSecondary,
    );
    final lowerBound = stats.viewingsWithoutRuntime > 0;
    final noRatings = stats.ratings.every((rating) => rating.films == 0);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Wrap(
          spacing: SolarisSpacing.s3,
          runSpacing: SolarisSpacing.s3,
          children: [
            _Figure(term: 'Films', value: grouped(stats.films)),
            _Figure(term: 'Viewings', value: grouped(stats.viewings)),
            _Figure(
              term: 'Time watched',
              value:
                  '${lowerBound ? 'at least ' : ''}${duration(stats.minutesWatched)}',
            ),
          ],
        ),
        if (lowerBound)
          Padding(
            padding: const EdgeInsets.only(top: SolarisSpacing.s2),
            child: Text(
              '${counted(stats.viewingsWithoutRuntime, 'viewing has', 'viewings have')} '
              'no known runtime.',
              style: secondary,
            ),
          ),
        _Section(
          title: 'Viewings per month',
          child: _Columns(
            bars: [
              for (final month in stats.perMonth)
                _Bar(
                  value: month.viewings,
                  label: monthName(month.month).substring(0, 1),
                  text:
                      '${monthName(month.month)}: ${counted(month.viewings, 'viewing', 'viewings')}',
                ),
            ],
          ),
        ),
        _Section(
          title: 'Ratings',
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              if (noRatings)
                Text('None of these films has a rating yet.', style: secondary)
              else
                _Columns(
                  bars: [
                    for (final rating in stats.ratings)
                      _Bar(
                        value: rating.films,
                        label: starLabel(rating.stars),
                        text:
                            '${starsNumber(rating.stars)} ${rating.stars == 1 ? 'star' : 'stars'}: '
                            '${counted(rating.films, 'film', 'films')}',
                      ),
                  ],
                ),
              if (stats.unratedFilms > 0)
                Padding(
                  padding: const EdgeInsets.only(top: SolarisSpacing.s2),
                  child: Text(
                    'Not rated: ${counted(stats.unratedFilms, 'film', 'films')}',
                    style: secondary,
                  ),
                ),
            ],
          ),
        ),
        _Section(
          title: 'Top genres',
          child: _Ranking(
            rows: [for (final genre in stats.genres) (genre.name, genre.films)],
            empty: 'No genres known for these films.',
          ),
        ),
        _Section(
          title: 'Top directors',
          child: _Ranking(
            rows: [
              for (final director in stats.directors)
                (director.name, director.films),
            ],
            empty: 'No directors known for these films.',
          ),
        ),
      ],
    );
  }
}

class _Figure extends StatelessWidget {
  const _Figure({required this.term, required this.value});

  final String term;
  final String value;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final palette = context.palette;
    return Container(
      constraints: const BoxConstraints(minWidth: SolarisSize.posterMWidth),
      padding: const EdgeInsets.all(SolarisSpacing.s3),
      decoration: BoxDecoration(
        border: Border.all(color: palette.outlineSubtle),
        borderRadius: BorderRadius.circular(SolarisRadius.m),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        mainAxisSize: MainAxisSize.min,
        children: [
          Text(value, style: theme.textTheme.titleLarge),
          Text(
            term.toUpperCase(),
            style: theme.textTheme.labelSmall?.copyWith(
              color: palette.textSecondary,
            ),
          ),
        ],
      ),
    );
  }
}

class _Section extends StatelessWidget {
  const _Section({required this.title, required this.child});

  final String title;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Padding(
      padding: const EdgeInsets.only(top: SolarisSpacing.s8),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Semantics(
            header: true,
            child: Text(
              title.toUpperCase(),
              style: theme.textTheme.labelMedium?.copyWith(
                color: context.palette.textSecondary,
              ),
            ),
          ),
          const SizedBox(height: SolarisSpacing.s3),
          child,
        ],
      ),
    );
  }
}

class _Bar {
  const _Bar({required this.value, required this.label, required this.text});

  final int value;

  /// Under the column.
  final String label;

  /// The whole column in words, for screen readers.
  final String text;
}

/// A column chart: each column is read as its sentence ("January: 2 viewings"); the drawing is
/// hidden from screen readers.
class _Columns extends StatelessWidget {
  const _Columns({required this.bars});

  final List<_Bar> bars;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final small = theme.textTheme.labelSmall;
    final top = bars.fold(0, (most, bar) => math.max(most, bar.value));
    return Row(
      crossAxisAlignment: CrossAxisAlignment.end,
      children: [
        for (final bar in bars)
          Expanded(
            child: Semantics(
              container: true,
              label: bar.text,
              excludeSemantics: true,
              child: Padding(
                padding: const EdgeInsets.symmetric(
                  horizontal: SolarisSpacing.s1 / 2,
                ),
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    if (bar.value > 0)
                      FittedBox(
                        fit: BoxFit.scaleDown,
                        child: Text(grouped(bar.value), style: small),
                      ),
                    Container(
                      height: top > 0 ? bar.value / top * _barHeight : 0,
                      decoration: BoxDecoration(
                        color: theme.colorScheme.primary,
                        borderRadius: const BorderRadius.vertical(
                          top: Radius.circular(SolarisRadius.xs),
                        ),
                      ),
                    ),
                    Divider(height: 1, color: context.palette.outlineSubtle),
                    FittedBox(
                      fit: BoxFit.scaleDown,
                      child: Text(
                        bar.label,
                        style: small?.copyWith(
                          color: context.palette.textSecondary,
                        ),
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ),
      ],
    );
  }
}

/// Names with their film counts as bars, most films first (as the API sends them).
class _Ranking extends StatelessWidget {
  const _Ranking({required this.rows, required this.empty});

  final List<(String, int)> rows;
  final String empty;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final palette = context.palette;
    if (rows.isEmpty) {
      return Text(
        empty,
        style: theme.textTheme.bodyMedium?.copyWith(
          color: palette.textSecondary,
        ),
      );
    }
    final top = rows.fold(0, (most, row) => math.max(most, row.$2));
    return Column(
      children: [
        for (final (name, films) in rows)
          Padding(
            padding: const EdgeInsets.only(bottom: SolarisSpacing.s2),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Row(
                  children: [
                    Expanded(
                      child: Text(
                        name,
                        overflow: TextOverflow.ellipsis,
                        style: theme.textTheme.bodyMedium,
                      ),
                    ),
                    const SizedBox(width: SolarisSpacing.s3),
                    Text(
                      counted(films, 'film', 'films'),
                      style: theme.textTheme.bodyMedium?.copyWith(
                        color: palette.textSecondary,
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: SolarisSpacing.s1),
                ExcludeSemantics(
                  child: ClipRRect(
                    borderRadius: BorderRadius.circular(SolarisRadius.full),
                    child: LinearProgressIndicator(
                      value: top > 0 ? films / top : 0,
                      color: theme.colorScheme.primary,
                      backgroundColor: palette.surface2,
                    ),
                  ),
                ),
              ],
            ),
          ),
      ],
    );
  }
}
