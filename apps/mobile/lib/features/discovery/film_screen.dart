import 'dart:async';

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';
import 'package:url_launcher/url_launcher.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/connection.dart';
import '../../app/data_changes.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../design/design.dart';
import '../chat/widgets.dart' show ChatAvatar;
import '../profile/add_to_list.dart';
import '../profile/data.dart' show FilmRef;
import '../../safety/report_sheet.dart';
import '../../safety/safety_menu.dart';
import '../../theme/solaris_theme.dart';
import 'common.dart';
import 'latest_save.dart';

/// M-FILM-01 · Film page (FR-05.3, FR-05.4, FR-06.1, FR-08.7): poster and title over the
/// backdrop, "Releases in Turkey on …" for an upcoming film (BG-CAT-01), Log / Rate / Watchlist
/// and Add to list, "You watched this 2 times, last on …" (BG-PROF-08), the overview, where to
/// watch in my country grouped as Stream / Rent / Buy (BG-CAT-08), cast, "people who liked this
/// also liked", the Solaris average with its distribution (BG-PROF-17) and the reviews with their
/// authors' names and ticks (BG-PROF-18).
class FilmScreen extends StatefulWidget {
  const FilmScreen({super.key, required this.filmId});

  final int filmId;

  @override
  State<FilmScreen> createState() => _FilmScreenState();
}

class _FilmScreenState extends State<FilmScreen>
    with OnReconnect<FilmScreen>, OnDataChange<FilmScreen> {
  static const id = ScreenIds.film;

  api.FilmPageDto? _page;
  Object? _error;
  api.FilmStateDto _state = const api.FilmStateDto(
    lists: [],
    logged: false,
    onWatchlist: false,
    viewings: 0,
  );
  bool _stateRead = false;
  api.FilmReviewsDto? _reviews;

  /// The pages after the first one.
  List<api.FilmReviewsDto> _older = const [];
  List<api.FilmCard> _alsoLiked = const [];

  /// Authors blocked from this page: their reviews go at once.
  final Set<String> _hiddenAuthors = {};

  /// My state could not be read: the page must not claim "not saved, not rated".
  bool _stateFailed = false;

  /// The reviews and ratings could not be read.
  bool _reviewsFailed = false;
  bool _loadingMore = false;

  /// Content lies under the app bar, which then needs its own background.
  bool _scrolled = false;

  late final _ratingSave = LatestSave<double?>(
    (value) => value == null
        ? _profile.removeRating(filmId: widget.filmId)
        : _profile.rate(
            filmId: widget.filmId,
            body: api.RateRequest(stars: value),
          ),
  );
  late final _watchlistSave = LatestSave<bool>(
    (on) => on
        ? _profile.addToWatchlist(filmId: widget.filmId)
        : _profile.removeFromWatchlist(filmId: widget.filmId),
  );

  api.ProfileClient get _profile => AppScope.of(context).api.profile;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_page == null && _error == null) unawaited(_load());
  }

  @override
  void onReconnect() {
    if (_page == null || _page!.details == null) {
      unawaited(_load());
    } else {
      unawaited(_reloadMine());
    }
  }

  /// A log, an entry changed in my diary, or an author blocked in their cinema.
  @override
  void onDataChanged(Set<DataChange> changes) {
    if (changes.any((change) => change.concernsFilm(widget.filmId))) {
      unawaited(_reloadMine());
    } else if (changes.any((change) => change.kind == DataKind.block)) {
      unawaited(_loadReviews());
    }
  }

  /// Change opens M-SETTINGS-02; back on the film, Where to watch follows the new country
  /// (UI-011).
  Future<void> _changeCountry() async {
    final scope = AppScope.of(context);
    final before = scope.session.me?.country;
    await context.push(Paths.region);
    if (!mounted || scope.session.me?.country == before) return;
    await _load();
  }

  Future<void> _load() async {
    final scope = AppScope.of(context);
    final client = scope.api;
    final country = (await loadMe(scope))?.country ?? 'TR';
    if (!mounted) return;
    setState(() => _error = null);
    try {
      final page = await client.catalog.film(
        id: widget.filmId,
        country: country,
      );
      if (!mounted) return;
      setState(() => _page = page);
    } on Object catch (error) {
      if (mounted) setState(() => _error = error);
      return;
    }
    unawaited(_reloadMine());
    unawaited(
      client.recommendations
          .alsoLiked(filmId: widget.filmId)
          .then((liked) {
            if (mounted) setState(() => _alsoLiked = liked.films);
          })
          .catchError((Object _) {}),
    );
  }

  /// My state (rating, watched, watchlist) and the reviews, which may hold mine.
  Future<void> _reloadMine() => Future.wait([_loadState(), _loadReviews()]);

  Future<void> _loadState() async {
    try {
      final state = await _profile.filmState(filmId: widget.filmId);
      if (!mounted) return;
      setState(() {
        _state = state;
        _stateRead = true;
        _stateFailed = false;
      });
    } on Object {
      // A state read before stays; without one the page says so.
      if (mounted) setState(() => _stateFailed = !_stateRead);
    }
  }

  /// The first page of the reviews, with the average and its bars.
  Future<void> _loadReviews() async {
    try {
      final reviews = await _profile.filmReviews(filmId: widget.filmId);
      if (!mounted) return;
      setState(() {
        _reviews = reviews;
        _older = const [];
        _reviewsFailed = false;
      });
    } on Object {
      if (mounted) setState(() => _reviewsFailed = _reviews == null);
    }
  }

  /// The next page of the reviews (30 each).
  Future<void> _moreReviews() async {
    final first = _reviews;
    if (first == null || _loadingMore) return;
    setState(() => _loadingMore = true);
    try {
      final next = await _profile.filmReviews(
        filmId: widget.filmId,
        page: (_older.lastOrNull?.page ?? first.page) + 1,
      );
      // Read again meanwhile: the pages start over.
      if (mounted && _reviews == first) {
        setState(() => _older = [..._older, next]);
      }
    } on Object {
      if (mounted) {
        showToast(
          context,
          "Couldn't load more. Try again.",
          kind: ToastKind.error,
        );
      }
    } finally {
      if (mounted) setState(() => _loadingMore = false);
    }
  }

  /// [state] with a new watchlist mark and rating; the rest is the server's answer.
  static api.FilmStateDto _copyState(
    api.FilmStateDto state, {
    bool? onWatchlist,
    required num? rating,
  }) => api.FilmStateDto(
    lastEntryId: state.lastEntryId,
    lastWatched: state.lastWatched,
    lists: state.lists,
    logged: state.logged,
    onWatchlist: onWatchlist ?? state.onWatchlist,
    rating: rating,
    viewings: state.viewings,
  );

  Future<void> _rate(double? value) async {
    final before = _state.rating?.toDouble();
    setState(() => _state = _copyState(_state, rating: value));
    final done = await _ratingSave.save(value, saved: before);
    if (done == null || !mounted) return;
    if (done.error case final error?) {
      setState(() => _state = _copyState(_state, rating: done.saved));
      showToast(
        context,
        failureText(error, "Couldn't save your rating. Try again."),
        kind: ToastKind.error,
      );
      return;
    }
    // The average, the count and the bars include it (FR-05.3).
    unawaited(_loadReviews());
    if (done.saved == null && before != null && _hasMyReview) {
      showToast(
        context,
        'Rating removed. Your review stays.',
        actionLabel: 'Undo',
        onAction: () {
          if (mounted) unawaited(_rate(before));
        },
      );
    }
  }

  bool get _hasMyReview {
    final me = AppScope.of(context).session.me?.username;
    return me != null &&
        [
          ?_reviews,
          ..._older,
        ].any((page) => page.reviews.any((review) => review.username == me));
  }

  Future<void> _toggleWatchlist() async {
    final before = _state.onWatchlist;
    void show(bool on) => setState(
      () => _state = _copyState(_state, onWatchlist: on, rating: _state.rating),
    );
    show(!before);
    final done = await _watchlistSave.save(!before, saved: before);
    if (done == null || !mounted) return;
    if (done.error case final error?) {
      show(done.saved);
      showToast(
        context,
        failureText(error, "Couldn't change your watchlist. Try again."),
        kind: ToastKind.error,
      );
      return;
    }
    showToast(
      context,
      done.saved ? 'Added to your watchlist' : 'Removed from your watchlist',
    );
  }

  bool _onScroll(ScrollNotification note) {
    if (note.depth == 0 && note.metrics.axis == Axis.vertical) {
      final scrolled = note.metrics.pixels > _Hero.backdropHeight / 2;
      if (scrolled != _scrolled) setState(() => _scrolled = scrolled);
    }
    return false;
  }

  @override
  Widget build(BuildContext context) {
    final error = _error;
    if (error != null && isNotFound(error)) {
      return const MissingScreen(screenId: ScreenIds.film);
    }
    final page = _page;
    // Around the scaffold, whose own scroll view holds the page.
    return NotificationListener<ScrollNotification>(
      onNotification: _onScroll,
      child: SolarisScaffold(
        id: id,
        padding: SolarisScaffold.bleed.copyWith(top: 0),
        // M-FILM-01 draws the backdrop to the top edge, behind the transparent app bar.
        extendBehindAppBar: page != null,
        appBar: SolarisAppBar(
          transparent: true,
          scrolled: page != null && _scrolled,
        ),
        body: page != null
            ? _body(page)
            : error != null
            ? Gutter(
                child: ErrorState(
                  id: '$id.error',
                  onRetry: () => unawaited(_load()),
                ),
              )
            : const _FilmSkeleton(),
      ),
    );
  }

  Widget _body(api.FilmPageDto page) {
    final film = page.film;
    final details = page.details;
    final me = AppScope.of(context).session.me;
    final reviews = _reviews;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        _Hero(
          film: film,
          backdrop: details?.backdropPath,
          logged: _state.logged,
        ),
        if (film.upcoming && calendarDate(film.releaseDate) != null)
          Gutter(
            child: Padding(
              padding: const EdgeInsets.only(top: SolarisSpacing.s4),
              child: _ReleaseBanner(film: film, saved: _state.onWatchlist),
            ),
          ),
        const SizedBox(height: SolarisSpacing.s4),
        Gutter(
          child: _Actions(
            film: film,
            state: _state,
            onRate: _rate,
            onWatchlist: _toggleWatchlist,
            onLogged: () => unawaited(_reloadMine()),
            // Not out anywhere yet: only the watchlist (M-FILM-01.upcoming).
            released: page.upcoming?.released ?? true,
            unknown: _stateFailed,
            username: me?.username,
          ),
        ),
        if (_stateFailed)
          Gutter(
            child: Padding(
              padding: const EdgeInsets.only(top: SolarisSpacing.s3),
              child: ErrorState(
                id: '$id.my-state.error',
                inline: true,
                onRetry: () => unawaited(_loadState()),
              ),
            ),
          ),
        if (_state.logged)
          Gutter(
            child: Padding(
              padding: const EdgeInsets.only(top: SolarisSpacing.s3),
              child: _MyLogs(state: _state),
            ),
          ),
        if (details == null)
          Gutter(
            child: Padding(
              padding: const EdgeInsets.only(top: SolarisSpacing.s4),
              child: TestId(
                '$id.details-unavailable',
                child: ErrorState(
                  inline: true,
                  title: "Some details didn't load",
                  text: 'The overview, cast and where to watch are missing for now.',
                  onRetry: () => unawaited(_load()),
                ),
              ),
            ),
          )
        else ...[
          if (details.overview.isNotEmpty)
            Gutter(
              child: Padding(
                padding: const EdgeInsets.only(top: SolarisSpacing.s5),
                child: TestId(
                  '$id.overview',
                  child: Text(
                    details.overview,
                    style: context.type.bodyL.copyWith(
                      color: context.colors.textSecondary,
                    ),
                  ),
                ),
              ),
            ),
          if (details.platforms.isNotEmpty)
            Gutter(
              child: _WhereToWatch(
                platforms: details.platforms,
                country: me?.country,
                onChangeCountry: () => unawaited(_changeCountry()),
              ),
            ),
          if (details.cast.isNotEmpty) ...[
            const SizedBox(height: SolarisSpacing.s6),
            _Cast(cast: details.cast),
          ],
        ],
        if (_alsoLiked.isNotEmpty) ...[
          const SizedBox(height: SolarisSpacing.s6),
          Shelf(
            id: '$id.also-liked',
            title: 'People who liked this also liked',
            children: [
              for (final liked in _alsoLiked)
                PosterCard(
                  id: '$id.also-liked.${liked.id}',
                  filmId: liked.id,
                  title: liked.title,
                  year: liked.releaseYear,
                  posterUrl: tmdbImage(liked.posterPath),
                  caption: true,
                ),
            ],
          ),
        ],
        if (_reviewsFailed)
          Gutter(
            child: Padding(
              padding: const EdgeInsets.only(top: SolarisSpacing.s6),
              child: ErrorState(
                id: 'C-FILM-REVIEWS.error',
                inline: true,
                onRetry: () => unawaited(_loadReviews()),
              ),
            ),
          )
        else if (reviews != null)
          Gutter(
            child: _Reviews(
              reviews: reviews,
              older: _older,
              loadingMore: _loadingMore,
              onMore: () => unawaited(_moreReviews()),
              filmTitle: film.title,
              me: me?.username,
              hidden: _hiddenAuthors,
              onHide: (authorId) =>
                  setState(() => _hiddenAuthors.add(authorId)),
            ),
          ),
        const Gutter(child: Attribution(id: '$id.attribution')),
      ],
    );
  }
}

class _FilmSkeleton extends StatelessWidget {
  const _FilmSkeleton();

  @override
  Widget build(BuildContext context) => const Gutter(
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        SizedBox(height: SolarisSpacing.s16),
        Skeleton.poster(width: SolarisSize.posterMWidth),
        SizedBox(height: SolarisSpacing.s4),
        Skeleton(width: 220, height: 32),
        SizedBox(height: SolarisSpacing.s3),
        Skeleton.row(),
        Skeleton.row(),
      ],
    ),
  );
}

/// Backdrop, poster, title, facts and directors.
class _Hero extends StatelessWidget {
  const _Hero({required this.film, this.backdrop, required this.logged});

  final api.FilmInfoDto film;
  final String? backdrop;
  final bool logged;

  /// The backdrop's height under the status bar.
  static const backdropHeight = 180.0;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final backdropUrl = tmdbImage(backdrop, size: TmdbSize.w780);
    final posterUrl = tmdbImage(film.posterPath);
    // The status bar and the app bar over the backdrop (the body extends behind them).
    final top = MediaQuery.paddingOf(context).top;
    final facts = [
      if (film.releaseYear != null) '${film.releaseYear}',
      if (film.runtimeMinutes != null) runtime(film.runtimeMinutes!),
    ].join(' · ');
    return Stack(
      children: [
        Positioned(
          top: 0,
          left: 0,
          right: 0,
          child: SizedBox(
            height: backdropHeight + top,
            child: DecoratedBox(
              decoration: BoxDecoration(
                gradient: LinearGradient(
                  begin: Alignment.topCenter,
                  end: Alignment.bottomCenter,
                  colors: [colors.accentContainer, colors.surface0],
                ),
              ),
              child: backdropUrl == null
                  ? null
                  : Opacity(
                      opacity: 0.45,
                      child: Image.network(
                        backdropUrl,
                        fit: BoxFit.cover,
                        excludeFromSemantics: true,
                        errorBuilder: (_, _, _) => const SizedBox.shrink(),
                        frameBuilder: fadeInImage,
                      ),
                    ),
            ),
          ),
        ),
        Padding(
          padding: EdgeInsets.fromLTRB(
            SolarisSpacing.s4,
            SolarisSpacing.s6 + top,
            SolarisSpacing.s4,
            0,
          ),
          child: Row(
            crossAxisAlignment: CrossAxisAlignment.end,
            children: [
              ExcludeSemantics(
                child: SizedBox(
                  width: SolarisSize.posterMWidth,
                  child: AspectRatio(
                    aspectRatio: SolarisSize.posterRatio,
                    child: ClipRRect(
                      borderRadius: BorderRadius.circular(SolarisRadius.poster),
                      child: Stack(
                        fit: StackFit.expand,
                        children: [
                          ColoredBox(color: colors.surface2),
                          if (posterUrl != null)
                            Image.network(
                              posterUrl,
                              fit: BoxFit.cover,
                              errorBuilder: (_, _, _) =>
                                  const SizedBox.shrink(),
                              frameBuilder: fadeInImage,
                            )
                          else
                            Icon(
                              Symbols.movie_rounded,
                              color: colors.textTertiary,
                              size: 32,
                            ),
                          if (logged)
                            Positioned(
                              top: SolarisSpacing.s2,
                              right: SolarisSpacing.s2,
                              child: Icon(
                                Symbols.check_circle_rounded,
                                fill: 1,
                                size: 22,
                                color: colors.successText,
                              ),
                            ),
                        ],
                      ),
                    ),
                  ),
                ),
              ),
              const SizedBox(width: SolarisSpacing.s4),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    TestId(
                      '${ScreenIds.film}.title',
                      child: Semantics(
                        header: true,
                        child: DisplayText(
                          film.title,
                          style: type.displayL.copyWith(
                            color: colors.textPrimary,
                          ),
                        ),
                      ),
                    ),
                    const SizedBox(height: SolarisSpacing.s1),
                    TestId(
                      '${ScreenIds.film}.facts',
                      child: Text(
                        [
                              facts,
                              if (film.genres.isNotEmpty)
                                film.genres.take(2).join(', '),
                            ]
                            .where((part) => part.isNotEmpty)
                            .join(' · ')
                            .toUpperCase(),
                        style: type.monoS.copyWith(color: colors.textSecondary),
                      ),
                    ),
                    if (film.directors.isNotEmpty) ...[
                      const SizedBox(height: SolarisSpacing.s1),
                      Wrap(
                        crossAxisAlignment: WrapCrossAlignment.center,
                        children: [
                          Text(
                            'Directed by ',
                            style: type.bodyM.copyWith(
                              color: colors.textSecondary,
                            ),
                          ),
                          for (final (index, director)
                              in film.directors.indexed) ...[
                            if (index > 0) Text(', ', style: type.bodyM),
                            PersonLink(
                              id: '${ScreenIds.film}.director.${director.id}',
                              personId: director.id,
                              name: director.name,
                              child: Text(
                                director.name,
                                style: type.bodyM.copyWith(
                                  color: colors.accentText,
                                  decoration: TextDecoration.underline,
                                  decorationColor: colors.accentText,
                                ),
                              ),
                            ),
                          ],
                        ],
                      ),
                    ],
                  ],
                ),
              ),
            ],
          ),
        ),
      ],
    );
  }
}

/// "Releases in Turkey on 12 Dec 2026" under the title of a film that is not out yet (BG-CAT-01,
/// UI-044, M-FILM-01.upcoming); "Releases on … · Worldwide date" when the date is not Turkey's.
class _ReleaseBanner extends StatelessWidget {
  const _ReleaseBanner({required this.film, required this.saved});

  final api.FilmInfoDto film;

  /// On my watchlist: the server reminds me on the day (FR-06.7).
  final bool saved;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final day = calendarDate(film.releaseDate)!;
    final date = shortDate(day);
    return TestId(
      '${ScreenIds.film}.release',
      child: Container(
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        decoration: BoxDecoration(
          color: colors.accentContainer,
          borderRadius: BorderRadius.circular(SolarisRadius.l),
        ),
        child: Row(
          children: [
            Icon(Symbols.event_upcoming_rounded, color: colors.accentText),
            const SizedBox(width: SolarisSpacing.s3),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    film.turkishDate
                        ? 'Releases in Turkey on $date'
                        : 'Releases on $date · Worldwide date',
                    style: type.titleM.copyWith(color: colors.textPrimary),
                  ),
                  if (saved)
                    Text(
                      "On your watchlist · we'll remind you that day",
                      style: type.bodyM.copyWith(color: colors.textSecondary),
                    ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}

/// "You watched this 2 times, last on 3 Nov 2026" (BG-PROF-08, UI-012), opening the last diary
/// entry; "You watched this" while the server does not count the viewings, opening the diary.
class _MyLogs extends StatelessWidget {
  const _MyLogs({required this.state});

  final api.FilmStateDto state;

  static String headline(api.FilmStateDto state) {
    if (state.viewings <= 0) return 'You watched this';
    final times = state.viewings == 1 ? 'once' : '${state.viewings} times';
    final last = calendarDate(state.lastWatched);
    return last == null
        ? 'You watched this $times'
        : 'You watched this $times, last on ${shortDate(last)}';
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final entry = state.lastEntryId;
    final text = headline(state);
    return TestId(
      '${ScreenIds.film}.my-logs',
      child: Semantics(
        button: true,
        label: entry == null
            ? '$text. Open your diary'
            : '$text. Open the entry',
        excludeSemantics: true,
        child: InkWell(
          borderRadius: BorderRadius.circular(SolarisRadius.l),
          onTap: () => unawaited(
            context.push(
              entry == null ? Paths.diary() : Paths.diaryEntry(entry),
            ),
          ),
          child: Container(
            padding: const EdgeInsets.all(SolarisSpacing.s3),
            decoration: BoxDecoration(
              color: colors.surface1,
              borderRadius: BorderRadius.circular(SolarisRadius.l),
            ),
            child: Row(
              children: [
                Icon(Symbols.history_rounded, color: colors.successText),
                const SizedBox(width: SolarisSpacing.s3),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      TestId(
                        '${ScreenIds.film}.my-logs.headline',
                        child: Text(
                          text,
                          style: type.titleM.copyWith(
                            color: colors.textPrimary,
                          ),
                        ),
                      ),
                      const SizedBox(height: SolarisSpacing.s1),
                      Text(
                        'The rating above is your current one. Each diary entry keeps the '
                        'rating you gave that time.',
                        style: type.bodyM.copyWith(color: colors.textSecondary),
                      ),
                    ],
                  ),
                ),
                Icon(Symbols.chevron_right_rounded, color: colors.textTertiary),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

/// Log (primary), Rate, Watchlist and Add to list (FR-08.1, FR-08.2, FR-08.5, FR-08.6).
class _Actions extends StatefulWidget {
  const _Actions({
    required this.film,
    required this.state,
    required this.onRate,
    required this.onWatchlist,
    required this.onLogged,
    required this.released,
    required this.unknown,
    required this.username,
  });

  final api.FilmInfoDto film;
  final api.FilmStateDto state;
  final ValueChanged<double?> onRate;
  final VoidCallback onWatchlist;

  /// Something was written on the Log screen.
  final VoidCallback onLogged;

  /// Whether the film can be logged and rated.
  final bool released;

  /// My rating and watchlist mark could not be read: both buttons wait for Try again.
  final bool unknown;
  final String? username;

  @override
  State<_Actions> createState() => _ActionsState();
}

class _ActionsState extends State<_Actions> {
  bool _rating = false;

  /// The diary's Log screen (M-DIARY-01) with this film already chosen. It may be a
  /// sheet, under which the page stays in view and `OnDataChange` says nothing, so the page
  /// listens for the log itself (RR-021).
  Future<void> _log() async {
    final film = widget.film;
    var written = false;
    final stop = AppScope.of(context).changes?.listen((change) {
      if (change.concernsFilm(film.id)) written = true;
    });
    await context.push<Object?>(
      Paths.logFilm,
      extra: FilmRef(
        id: film.id,
        title: film.title,
        year: film.releaseYear,
        posterPath: film.posterPath,
        director: film.directors.isEmpty ? null : film.directors.first.name,
      ),
    );
    stop?.call();
    if (written && mounted) widget.onLogged();
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final rating = widget.state.rating?.toDouble();
    final onList = widget.state.onWatchlist;
    const film = ScreenIds.film;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        LayoutBuilder(
          builder: (context, constraints) {
            // Dense buttons keep their words and icons down to 320 dp (RR-075); narrower, the
            // icons go.
            final roomy = constraints.maxWidth >= 300;
            final watchlist = Button(
              id: 'C-WATCHLIST-BUTTON.toggle',
              dense: true,
              variant: ButtonVariant.secondary,
              label: onList ? 'On watchlist' : 'Watchlist',
              semanticLabel: onList ? 'On your watchlist' : 'Add to watchlist',
              icon: roomy ? Symbols.bookmark_rounded : null,
              selected: onList,
              expand: true,
              onPressed: widget.unknown ? null : widget.onWatchlist,
            );
            if (!widget.released) return watchlist;
            return Row(
              children: [
                Expanded(
                  flex: 9,
                  child: Button(
                    id: '$film.log-film',
                    dense: true,
                    label: 'Log',
                    icon: Symbols.add_circle_rounded,
                    expand: true,
                    // The diary's Log screen (M-DIARY-01) with this film already chosen.
                    onPressed: () => unawaited(_log()),
                  ),
                ),
                const SizedBox(width: SolarisSpacing.s2),
                Expanded(
                  flex: 8,
                  child: Button(
                    id: '$film.rate',
                    dense: true,
                    variant: ButtonVariant.secondary,
                    label: rating == null ? 'Rate' : stars(rating),
                    semanticLabel: rating == null
                        ? 'Rate ${widget.film.title}'
                        : 'Your rating ${stars(rating)}. Change it',
                    icon: roomy ? Symbols.star_rounded : null,
                    expand: true,
                    onPressed: widget.unknown
                        ? null
                        : () => setState(() => _rating = !_rating),
                  ),
                ),
                const SizedBox(width: SolarisSpacing.s2),
                Expanded(flex: 14, child: watchlist),
              ],
            );
          },
        ),
        if (_rating && widget.released && !widget.unknown) ...[
          const SizedBox(height: SolarisSpacing.s3),
          TestId(
            '$film.rating',
            child: DecoratedBox(
              decoration: BoxDecoration(
                color: colors.surface1,
                borderRadius: BorderRadius.circular(SolarisRadius.l),
              ),
              child: Padding(
                padding: const EdgeInsets.all(SolarisSpacing.s3),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      rating == null ? 'Tap a star to rate' : 'Your rating',
                      style: type.labelM.copyWith(color: colors.textSecondary),
                    ),
                    RatingInput(
                      id: 'C-RATING-CONTROL',
                      value: rating,
                      label: 'Your rating for ${widget.film.title}',
                      onChanged: (value) {
                        widget.onRate(value);
                      },
                    ),
                    if (rating != null)
                      TextAction(
                        id: 'C-RATING-CONTROL.clear',
                        label: 'Clear rating',
                        onTap: () => widget.onRate(null),
                      ),
                  ],
                ),
              ),
            ),
          ),
        ],
        const SizedBox(height: SolarisSpacing.s2),
        TestId(
          '$film.add-to-list',
          child: Semantics(
            button: true,
            label: 'Add ${widget.film.title} to a list',
            excludeSemantics: true,
            child: InkWell(
              borderRadius: BorderRadius.circular(SolarisRadius.l),
              onTap: widget.username == null
                  ? null
                  : () => unawaited(
                      showAddToListSheet(
                        context,
                        filmId: widget.film.id,
                        title: widget.film.title,
                      ),
                    ),
              child: Container(
                constraints: const BoxConstraints(minHeight: 56),
                padding: const EdgeInsets.symmetric(
                  horizontal: SolarisSpacing.s4,
                ),
                decoration: BoxDecoration(
                  border: Border.all(color: colors.outlineStrong),
                  borderRadius: BorderRadius.circular(SolarisRadius.l),
                ),
                child: Row(
                  children: [
                    Icon(
                      Symbols.playlist_add_rounded,
                      color: colors.textPrimary,
                    ),
                    const SizedBox(width: SolarisSpacing.s3),
                    Expanded(
                      child: Text(
                        'Add to list',
                        style: type.titleM.copyWith(color: colors.textPrimary),
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ),
        ),
      ],
    );
  }
}

/// Where to watch in my country (FR-05.4), grouped as drawn: Stream, Rent, Buy (BG-CAT-08; a
/// platform can be in several groups). Each row shows TMDB's logo (the platform's monogram
/// without one), the name and where it opens. A platform whose kinds the server does not say
/// stays under Stream. The heading names the country with Change, which opens Region
/// (M-SETTINGS-02, UI-011).
class _WhereToWatch extends StatelessWidget {
  const _WhereToWatch({
    required this.platforms,
    required this.country,
    required this.onChangeCountry,
  });

  final List<api.PlatformDto> platforms;
  final String? country;
  final VoidCallback onChangeCountry;

  static const _groups = [
    (api.WatchKind.stream, 'Stream'),
    (api.WatchKind.rent, 'Rent'),
    (api.WatchKind.buy, 'Buy'),
  ];

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    return TestId(
      '${ScreenIds.film}.where-to-watch',
      child: Padding(
        padding: const EdgeInsets.only(top: SolarisSpacing.s6),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            SectionTitle(
              'Where to watch',
              trailing: Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Text(
                    countryName(country),
                    style: type.bodyM.copyWith(color: colors.textSecondary),
                  ),
                  const SizedBox(width: SolarisSpacing.s2),
                  TextAction(
                    id: '${ScreenIds.film}.where-to-watch.change',
                    label: 'Change',
                    onTap: onChangeCountry,
                  ),
                ],
              ),
            ),
            for (final (kind, label) in _groups)
              if (platforms
                      .where((platform) => _offers(platform, kind))
                      .toList()
                  case final offered when offered.isNotEmpty) ...[
                Padding(
                  padding: const EdgeInsets.only(top: SolarisSpacing.s2),
                  child: Eyebrow(label),
                ),
                for (final platform in offered)
                  _PlatformRow(platform: platform, kind: kind),
              ],
            const SizedBox(height: SolarisSpacing.s2),
            Text(
              'Data by JustWatch',
              style: type.monoS.copyWith(color: colors.textTertiary),
            ),
          ],
        ),
      ),
    );
  }

  static bool _offers(api.PlatformDto platform, api.WatchKind kind) =>
      platform.kinds.isEmpty
      ? kind == api.WatchKind.stream
      : platform.kinds.contains(kind);
}

/// One platform in a group: logo or monogram, the name, "Opens in {name}"; it opens the
/// platform's search for the film. The Stream row keeps `M-FILM-01.platform.<key>`; Rent and Buy
/// rows add the kind (`M-FILM-01.platform.prime-video.rent`).
class _PlatformRow extends StatelessWidget {
  const _PlatformRow({required this.platform, required this.kind});

  final api.PlatformDto platform;
  final api.WatchKind kind;

  /// The two letters of a platform's tile ("PV" for Prime Video) when TMDB has no logo.
  static String monogram(String name) {
    final words = name
        .replaceAll(RegExp(r'[^\p{L}\p{N}\s+]', unicode: true), '')
        .split(RegExp(r'\s+'))
        .where((word) => word.isNotEmpty)
        .toList();
    if (words.isEmpty) return '?';
    if (words.length == 1) {
      return words.single.characters.take(2).toString().toUpperCase();
    }
    return (words[0].characters.first + words[1].characters.first)
        .toUpperCase();
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final logo = tmdbImage(platform.logoPath, size: TmdbSize.w92);
    // Test ids are kebab case: `prime_video` becomes `prime-video`.
    final key = platform.key.replaceAll('_', '-');
    final fallback = Center(
      child: Text(
        monogram(platform.name),
        style: type.labelM.copyWith(color: colors.textPrimary),
      ),
    );
    return TestId(
      kind == api.WatchKind.stream
          ? '${ScreenIds.film}.platform.$key'
          : '${ScreenIds.film}.platform.$key.${kind.value}',
      child: Semantics(
        link: true,
        label: 'Watch on ${platform.name}',
        excludeSemantics: true,
        child: InkWell(
          onTap: () {
            final uri = Uri.tryParse(platform.searchUrl);
            if (uri != null && uri.scheme == 'https') {
              unawaited(launchUrl(uri, mode: LaunchMode.externalApplication));
            }
          },
          child: Container(
            constraints: const BoxConstraints(minHeight: 56),
            padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s2),
            decoration: BoxDecoration(
              border: Border(bottom: BorderSide(color: colors.outlineSubtle)),
            ),
            child: Row(
              children: [
                ClipRRect(
                  borderRadius: BorderRadius.circular(SolarisRadius.m),
                  child: Container(
                    width: 40,
                    height: 40,
                    color: colors.surface2,
                    child: logo == null
                        ? fallback
                        : Image.network(
                            logo,
                            fit: BoxFit.cover,
                            excludeFromSemantics: true,
                            errorBuilder: (_, _, _) => fallback,
                          ),
                  ),
                ),
                const SizedBox(width: SolarisSpacing.s3),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        platform.name,
                        style: type.titleM.copyWith(color: colors.textPrimary),
                      ),
                      Text(
                        'Opens in ${platform.name}',
                        style: type.bodyM.copyWith(color: colors.textSecondary),
                      ),
                    ],
                  ),
                ),
                Icon(
                  Symbols.open_in_new_rounded,
                  size: 20,
                  color: colors.textSecondary,
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

class _Cast extends StatelessWidget {
  const _Cast({required this.cast});

  final List<api.CastMemberDto> cast;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        const Gutter(child: SectionTitle('Cast')),
        SizedBox(
          height: 150,
          child: ListView.separated(
            scrollDirection: Axis.horizontal,
            padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4),
            itemCount: cast.length,
            separatorBuilder: (_, _) =>
                const SizedBox(width: SolarisSpacing.s3),
            itemBuilder: (context, index) {
              final person = cast[index];
              final photo = tmdbImage(person.profilePath, size: TmdbSize.w185);
              return PersonLink(
                id: '${ScreenIds.film}.cast.${person.id}',
                personId: person.id,
                name: person.name,
                child: SizedBox(
                  width: 88,
                  child: Column(
                    children: [
                      Avatar(
                        name: person.name,
                        photoUrl: photo,
                        size: SolarisSize.avatarL,
                      ),
                      const SizedBox(height: SolarisSpacing.s2),
                      Text(
                        person.name,
                        maxLines: 2,
                        overflow: TextOverflow.ellipsis,
                        textAlign: TextAlign.center,
                        style: type.labelM.copyWith(color: colors.textPrimary),
                      ),
                      if (person.character != null)
                        Text(
                          person.character!,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          textAlign: TextAlign.center,
                          style: type.monoS.copyWith(
                            color: colors.textTertiary,
                          ),
                        ),
                    ],
                  ),
                ),
              );
            },
          ),
        ),
      ],
    );
  }
}

/// C-FILM-REVIEWS: the Solaris average with the half-star distribution when the server gives
/// it (BG-PROF-17), and the reviews, newest first (FR-08.7), each with its author's display name
/// and tick (BG-PROF-18; "@username" without a name) and Report / Block by the author's id.
class _Reviews extends StatelessWidget {
  const _Reviews({
    required this.reviews,
    required this.older,
    required this.loadingMore,
    required this.onMore,
    required this.filmTitle,
    required this.me,
    required this.hidden,
    required this.onHide,
  });

  /// The first page, with the average.
  final api.FilmReviewsDto reviews;
  final List<api.FilmReviewsDto> older;
  final bool loadingMore;
  final VoidCallback onMore;
  final String filmTitle;
  final String? me;

  /// Author ids whose reviews are left out (blocked here).
  final Set<String> hidden;
  final ValueChanged<String> onHide;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final average = reviews.averageRating;
    // A new review shifts the pages: each one once.
    final seen = <String>{};
    final shown = [
      for (final page in [reviews, ...older])
        for (final review in page.reviews)
          if (!hidden.contains(review.authorId) && seen.add(review.id)) review,
    ];
    final distribution = [...reviews.ratingDistribution]
      ..sort((a, b) => a.stars.compareTo(b.stars));
    final highest = distribution.fold<int>(
      0,
      (most, bucket) => bucket.ratings > most ? bucket.ratings : most,
    );
    return TestId(
      'C-FILM-REVIEWS',
      child: Padding(
        padding: const EdgeInsets.only(top: SolarisSpacing.s6),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            const SectionTitle('Ratings'),
            TestId(
              'C-FILM-REVIEWS.average',
              child: Semantics(
                label: average == null
                    ? 'No ratings yet'
                    : 'Solaris average ${stars(average)} from ${reviews.ratingCount} ratings',
                excludeSemantics: true,
                child: Row(
                  crossAxisAlignment: CrossAxisAlignment.end,
                  children: [
                    DisplayText(
                      average == null ? '–' : average.toStringAsFixed(1),
                      style: type.displayXl.copyWith(color: colors.textPrimary),
                    ),
                    const SizedBox(width: SolarisSpacing.s3),
                    Padding(
                      padding: const EdgeInsets.only(bottom: SolarisSpacing.s2),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          const Eyebrow('Solaris avg'),
                          Eyebrow(
                            '${reviews.ratingCount} '
                            '${reviews.ratingCount == 1 ? 'rating' : 'ratings'}',
                          ),
                        ],
                      ),
                    ),
                    if (average != null && highest > 0) ...[
                      const SizedBox(width: SolarisSpacing.s3),
                      Expanded(
                        child: _Distribution(
                          buckets: distribution,
                          highest: highest,
                        ),
                      ),
                    ],
                  ],
                ),
              ),
            ),
            const SizedBox(height: SolarisSpacing.s6),
            SectionTitle('Reviews', trailing: const Eyebrow('Newest first')),
            if (shown.isEmpty)
              Text(
                'No reviews yet.',
                style: type.bodyM.copyWith(color: colors.textSecondary),
              ),
            for (final review in shown) ...[
              ReviewCard(
                id: 'C-FILM-REVIEWS.review-${review.id}',
                username: review.username,
                displayName: review.displayName,
                avatar: ChatAvatar(
                  name: review.displayName ?? review.username,
                  username: review.username,
                  photoVersion: review.photoVersion,
                  size: ReviewCard.avatarSize,
                ),
                verified: review.verified,
                rating: review.rating?.toDouble(),
                text: review.text,
                spoiler: review.spoiler,
                filmTitle: filmTitle,
                time: _watched(review.watchedOn),
                menu: review.username == me
                    ? null
                    : SafetyMenuButton(
                        id: '${ScreenIds.film}.review.${review.id}.more',
                        target: ReportTarget.review(
                          id: review.id,
                          subtitle: 'Review by @${review.username}',
                          author: (
                            id: review.authorId,
                            username: review.username,
                          ),
                        ),
                        onBlocked: () => onHide(review.authorId),
                      ),
              ),
              if (review.username == me)
                TextAction(
                  id: 'C-FILM-REVIEWS.review-${review.id}.edit-in-diary',
                  label: 'Edit in your diary',
                  icon: Symbols.chevron_right_rounded,
                  onTap: () => unawaited(context.push(Paths.diary())),
                ),
              const SizedBox(height: SolarisSpacing.s3),
            ],
            if ((older.lastOrNull ?? reviews).hasMore)
              Button.secondary(
                id: 'C-FILM-REVIEWS.load-more',
                label: 'Load more',
                loading: loadingMore,
                onPressed: onMore,
              ),
          ],
        ),
      ),
    );
  }

  static String? _watched(String? iso) {
    final date = calendarDate(iso);
    return date == null ? null : 'Watched ${shortDate(date)}';
  }
}

/// Ten half-star bars, 0.5 to 5 stars, each as tall as its share of the busiest step
/// (BG-PROF-17, M-FILM-01 "Solaris average with a half-star distribution"), with "½ ★ → ★★★★★"
/// under them.
class _Distribution extends StatelessWidget {
  const _Distribution({required this.buckets, required this.highest});

  final List<api.RatingBucketDto> buckets;
  final int highest;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return TestId(
      'C-FILM-REVIEWS.distribution',
      child: Semantics(
        label: [
          for (final bucket in buckets)
            '${stars(bucket.stars)} stars: ${bucket.ratings}',
        ].join(', '),
        excludeSemantics: true,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            SizedBox(
              height: 48,
              child: Row(
                crossAxisAlignment: CrossAxisAlignment.end,
                children: [
                  for (final (index, bucket) in buckets.indexed) ...[
                    if (index > 0) const SizedBox(width: 2),
                    Expanded(
                      child: FractionallySizedBox(
                        heightFactor: (bucket.ratings / highest).clamp(
                          0.08,
                          1.0,
                        ),
                        child: DecoratedBox(
                          decoration: BoxDecoration(
                            color: colors.surface3,
                            borderRadius: const BorderRadius.vertical(
                              top: Radius.circular(SolarisRadius.xs),
                            ),
                          ),
                        ),
                      ),
                    ),
                  ],
                ],
              ),
            ),
            const SizedBox(height: SolarisSpacing.s1),
            Align(
              alignment: Alignment.centerRight,
              child: Text(
                '½ ★ → ★★★★★',
                style: context.type.monoS.copyWith(color: colors.textTertiary),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
