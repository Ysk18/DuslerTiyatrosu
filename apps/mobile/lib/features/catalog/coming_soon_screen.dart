import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'parts.dart';
import 'tmdb.dart';

const _monthNames = [
  'January', 'February', 'March', 'April', 'May', 'June', //
  'July', 'August', 'September', 'October', 'November', 'December',
];

/// A `YYYY-MM-DD` date from the API as calendar parts. Read as a calendar day, never as a
/// moment, so no time zone moves it. `null` when malformed.
class ReleaseDay {
  const ReleaseDay._(this.year, this.month, this.day);

  final int year;
  final int month;
  final int day;

  static ReleaseDay? parse(String value) {
    final match = RegExp(r'^(\d{4})-(\d{2})-(\d{2})$').firstMatch(value);
    if (match == null) return null;
    final month = int.parse(match[2]!);
    final day = int.parse(match[3]!);
    if (month < 1 || month > 12 || day < 1 || day > 31) return null;
    return ReleaseDay._(int.parse(match[1]!), month, day);
  }

  String get _short => _monthNames[month - 1].substring(0, 3);

  /// `NOVEMBER 2026`, the heading of a month group.
  String get monthHeading => '${_monthNames[month - 1].toUpperCase()} $year';

  /// `04` and `DEC` on the date tile.
  String get tileDay => day.toString().padLeft(2, '0');
  String get tileMonth => _short.toUpperCase();

  /// `4 Dec 2026`
  String get full => '$day $_short $year';
}

enum _Status { loading, ok, error }

class _Month {
  _Month(this.heading);

  final String heading;
  final films = <UpcomingFilmDto>[];
}

/// Films in the API's order (nearest first) under one heading per month.
List<_Month> _byMonth(List<UpcomingFilmDto> films) {
  final months = <_Month>[];
  for (final film in films) {
    final heading =
        ReleaseDay.parse(film.releaseDate)?.monthHeading ?? 'DATE TO BE SET';
    if (months.isEmpty || months.last.heading != heading) {
      months.add(_Month(heading));
    }
    months.last.films.add(film);
  }
  return months;
}

/// M-SOON-01: films released from today on, nearest first, grouped by month (FR-06.2–FR-06.5).
/// A film without a Turkish date shows its primary date with a WORLDWIDE DATE label (FR-06.3).
/// Genre chips filter (FR-06.4); the next 20 load when the end comes near.
class ComingSoonScreen extends StatefulWidget {
  const ComingSoonScreen({super.key});

  @override
  State<ComingSoonScreen> createState() => _ComingSoonScreenState();
}

class _ComingSoonScreenState extends State<ComingSoonScreen> {
  static const _id = ScreenIds.comingSoon;

  _Status _status = _Status.loading;
  List<GenreDto> _genres = const [];
  int? _genre;
  List<UpcomingFilmDto> _films = const [];
  int _page = 1;
  bool _hasMore = false;
  bool _loadingMore = false;
  bool _moreFailed = false;
  int _request = 0;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_request == 0) {
      _loadGenres();
      _load();
    }
  }

  Future<void> _loadGenres() async {
    try {
      final genres = await AppScope.of(context).api.catalog.genres();
      if (mounted) setState(() => _genres = genres);
    } on DioException {
      // The chips stay at All; the wall still works.
    }
  }

  Future<void> _load() async {
    final request = ++_request;
    setState(() {
      _status = _Status.loading;
      _moreFailed = false;
    });
    try {
      final page = await AppScope.of(context).api.catalog
          .upcoming(genre: _genre);
      if (!mounted || request != _request) return;
      setState(() {
        _films = page.films;
        _page = page.page;
        _hasMore = page.hasMore;
        _status = _Status.ok;
      });
    } on DioException {
      if (mounted && request == _request) {
        setState(() => _status = _Status.error);
      }
    }
  }

  Future<void> _loadMore() async {
    if (_loadingMore || !_hasMore || _moreFailed) return;
    final request = _request;
    setState(() => _loadingMore = true);
    try {
      final page = await AppScope.of(context).api.catalog
          .upcoming(genre: _genre, page: _page + 1);
      if (!mounted || request != _request) return;
      setState(() {
        _films = [..._films, ...page.films];
        _page = page.page;
        _hasMore = page.hasMore;
      });
    } on DioException {
      if (mounted && request == _request) setState(() => _moreFailed = true);
    } finally {
      if (mounted) setState(() => _loadingMore = false);
    }
  }

  void _choose(int? genre) {
    if (genre == _genre) return;
    setState(() => _genre = genre);
    _load();
  }

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return TestId(
      _id,
      child: Scaffold(
        appBar: AppBar(
          title: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(
                'COMING SOON',
                style: SolarisText.displayS.copyWith(
                  color: palette.textPrimary,
                ),
              ),
              Text(
                'Release dates for Turkey',
                style: Theme.of(context).textTheme.bodySmall
                    ?.copyWith(color: palette.textTertiary),
              ),
            ],
          ),
        ),
        body: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            _GenreChips(genres: _genres, selected: _genre, choose: _choose),
            Expanded(child: _body()),
          ],
        ),
      ),
    );
  }

  Widget _body() {
    switch (_status) {
      case _Status.loading:
        return const Center(child: CircularProgressIndicator());
      case _Status.error:
        return LoadFailed(screenId: _id, retry: _load);
      case _Status.ok:
        if (_films.isEmpty) return _empty();
        final months = _byMonth(_films);
        return ListView.builder(
          padding: const EdgeInsets.fromLTRB(
            SolarisSpacing.s4,
            SolarisSpacing.s2,
            SolarisSpacing.s4,
            SolarisSpacing.s6,
          ),
          itemCount: months.length + 1,
          itemBuilder: (context, index) => index < months.length
              ? _MonthGroup(month: months[index])
              : _footer(),
        );
    }
  }

  /// Built only when the end of the list comes near, so building it asks for the next page.
  Widget _footer() {
    final palette = context.palette;
    final text = Theme.of(context).textTheme;
    final Widget state;
    if (_moreFailed) {
      state = Column(
        children: [
          Text(
            'Couldn’t load more films.',
            style: text.bodyMedium?.copyWith(color: palette.textSecondary),
          ),
          const SizedBox(height: SolarisSpacing.s2),
          TestId(
            '$_id.load-more-again',
            child: OutlinedButton(
              onPressed: () {
                setState(() => _moreFailed = false);
                _loadMore();
              },
              child: const Text('Try again'),
            ),
          ),
        ],
      );
    } else if (_hasMore) {
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) _loadMore();
      });
      state = Row(
        mainAxisAlignment: MainAxisAlignment.center,
        children: [
          const SizedBox.square(
            dimension: SolarisSpacing.s5,
            child: CircularProgressIndicator(strokeWidth: 2),
          ),
          const SizedBox(width: SolarisSpacing.s3),
          Flexible(
            child: Text(
              'Loading more releases',
              style: text.bodyMedium?.copyWith(color: palette.textSecondary),
            ),
          ),
        ],
      );
    } else {
      state = Text(
        "That's everything announced so far.",
        style: text.bodyMedium?.copyWith(color: palette.textTertiary),
        textAlign: TextAlign.center,
      );
    }
    return Padding(
      padding: const EdgeInsets.only(top: SolarisSpacing.s4),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          state,
          const SizedBox(height: SolarisSpacing.s6),
          const TmdbAttribution(screenId: ScreenIds.comingSoon),
        ],
      ),
    );
  }

  Widget _empty() {
    final palette = context.palette;
    final text = Theme.of(context).textTheme;
    final name = _genres
        .where((g) => g.id == _genre)
        .map((g) => g.name.toLowerCase())
        .firstOrNull;
    final children = _genre == null
        ? [
            Text(
              'Nothing announced yet',
              style: text.titleLarge,
              textAlign: TextAlign.center,
            ),
          ]
        : [
            Text(
              'No ${name ?? 'films in this genre'} coming soon',
              style: text.titleLarge,
              textAlign: TextAlign.center,
            ),
            const SizedBox(height: SolarisSpacing.s2),
            Text(
              'Nothing in this genre is announced yet.',
              style: text.bodyMedium?.copyWith(color: palette.textSecondary),
              textAlign: TextAlign.center,
            ),
            const SizedBox(height: SolarisSpacing.s4),
            TestId(
              '$_id.show-all',
              child: OutlinedButton(
                onPressed: () => _choose(null),
                child: const Text('Show all genres'),
              ),
            ),
          ];
    return Padding(
      padding: const EdgeInsets.all(SolarisSpacing.s6),
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: children,
      ),
    );
  }
}

class _GenreChips extends StatelessWidget {
  const _GenreChips({
    required this.genres,
    required this.selected,
    required this.choose,
  });

  final List<GenreDto> genres;
  final int? selected;
  final ValueChanged<int?> choose;

  @override
  Widget build(BuildContext context) {
    Widget chip(int? id, String label) => Padding(
      padding: const EdgeInsets.only(right: SolarisSpacing.s2),
      child: TestId(
        '${ScreenIds.comingSoon}.genre-${id ?? 'all'}',
        child: ChoiceChip(
          label: Text(label),
          selected: selected == id,
          onSelected: (_) => choose(id),
        ),
      ),
    );
    return Semantics(
      label: 'Genre',
      container: true,
      child: SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        padding: const EdgeInsets.symmetric(
          horizontal: SolarisSpacing.s4,
          vertical: SolarisSpacing.s2,
        ),
        child: Row(
          children: [
            chip(null, 'All'),
            for (final genre in genres) chip(genre.id, genre.name),
          ],
        ),
      ),
    );
  }
}

class _MonthGroup extends StatelessWidget {
  const _MonthGroup({required this.month});

  final _Month month;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final count = month.films.length;
    final rows = <Widget>[];
    for (var i = 0; i < month.films.length; i += 2) {
      rows.add(
        Padding(
          padding: const EdgeInsets.only(bottom: SolarisSpacing.s5),
          child: Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Expanded(child: _FilmTile(film: month.films[i])),
              const SizedBox(width: SolarisSpacing.s3),
              Expanded(
                child: i + 1 < month.films.length
                    ? _FilmTile(film: month.films[i + 1])
                    : const SizedBox.shrink(),
              ),
            ],
          ),
        ),
      );
    }
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Semantics(
          header: true,
          child: Container(
            margin: const EdgeInsets.only(
              top: SolarisSpacing.s2,
              bottom: SolarisSpacing.s3,
            ),
            padding: const EdgeInsets.symmetric(
              horizontal: SolarisSpacing.s3,
              vertical: SolarisSpacing.s2,
            ),
            decoration: BoxDecoration(
              color: palette.surface1,
              borderRadius: BorderRadius.circular(SolarisRadius.s),
              border: Border.symmetric(
                horizontal: BorderSide(color: palette.textPrimary, width: 2),
              ),
            ),
            child: Row(
              children: [
                Expanded(
                  child: Text(
                    month.heading,
                    style: SolarisText.displayS.copyWith(
                      color: palette.textPrimary,
                    ),
                  ),
                ),
                Text(
                  count == 1 ? '1 FILM' : '$count FILMS',
                  style: SolarisText.monoS.copyWith(
                    color: palette.textSecondary,
                  ),
                ),
              ],
            ),
          ),
        ),
        ...rows,
      ],
    );
  }
}

class _FilmTile extends StatelessWidget {
  const _FilmTile({required this.film});

  final UpcomingFilmDto film;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final text = Theme.of(context).textTheme;
    final day = ReleaseDay.parse(film.releaseDate);
    final url = tmdbImage(film.posterPath, 'w342');
    final placeholder = Container(
      color: palette.surface2,
      alignment: Alignment.center,
      child: Icon(Icons.movie_outlined, color: palette.textTertiary),
    );
    final prefix = '${ScreenIds.comingSoon}.film-${film.id}';
    return TestId(
      prefix,
      child: InkWell(
        onTap: () => context.push(Routes.filmOf(film.id)),
        borderRadius: BorderRadius.circular(SolarisRadius.poster),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            if (day != null)
              ExcludeSemantics(
                child: Container(
                  padding: const EdgeInsets.symmetric(
                    horizontal: SolarisSpacing.s2,
                    vertical: SolarisSpacing.s1,
                  ),
                  decoration: BoxDecoration(
                    color: palette.surface0,
                    borderRadius: BorderRadius.circular(SolarisRadius.xs),
                    border: Border.all(
                      color: film.turkishDate
                          ? palette.textPrimary
                          : palette.outlineStrong,
                      width: 2,
                    ),
                  ),
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    crossAxisAlignment: CrossAxisAlignment.baseline,
                    textBaseline: TextBaseline.alphabetic,
                    children: [
                      Text(
                        day.tileDay,
                        style: SolarisText.displayS.copyWith(
                          color: palette.textPrimary,
                        ),
                      ),
                      const SizedBox(width: SolarisSpacing.s1),
                      Text(
                        day.tileMonth,
                        style: SolarisText.monoS.copyWith(
                          color: palette.textPrimary,
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            const SizedBox(height: SolarisSpacing.s2),
            ClipRRect(
              borderRadius: BorderRadius.circular(SolarisRadius.poster),
              child: AspectRatio(
                aspectRatio: SolarisSize.posterRatio,
                child: url == null
                    ? placeholder
                    : Image.network(
                        url,
                        fit: BoxFit.cover,
                        semanticLabel: '${film.title} poster',
                        errorBuilder: (context, error, stack) => placeholder,
                      ),
              ),
            ),
            const SizedBox(height: SolarisSpacing.s2),
            Text(film.title, style: text.titleMedium),
            if (film.genres.isNotEmpty)
              Text(
                film.genres.join(' · '),
                style: text.bodySmall?.copyWith(color: palette.textTertiary),
              ),
            const SizedBox(height: SolarisSpacing.s1),
            Wrap(
              spacing: SolarisSpacing.s2,
              runSpacing: SolarisSpacing.s1,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                Text(
                  day?.full ?? film.releaseDate,
                  style: text.bodySmall?.copyWith(color: palette.textSecondary),
                ),
                if (!film.turkishDate)
                  TestId(
                    '$prefix.worldwide',
                    child: Container(
                      padding: const EdgeInsets.symmetric(
                        horizontal: SolarisSpacing.s1,
                      ),
                      decoration: BoxDecoration(
                        border: Border.all(color: palette.outlineStrong),
                        borderRadius: BorderRadius.circular(SolarisRadius.xs),
                      ),
                      child: Text(
                        'WORLDWIDE DATE',
                        style: SolarisText.monoS.copyWith(
                          color: palette.textSecondary,
                        ),
                      ),
                    ),
                  ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}
