import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import '../safety/report_sheet.dart';
import '../safety/safety_menu.dart';
import 'diary_format.dart';
import 'diary_screen.dart';
import 'diary_widgets.dart';

enum _Status { loading, ready, hidden, failed }

/// The film page's Solaris rating and reviews (M-FILM-01, FR-08.7), like the web's
/// `FilmReviews`: the average of the current ratings with their count, then the reviews the
/// viewer may see, newest first, 30 at a time. The watch date, rating and rewatch mark of a
/// review are diary data and come only when the author's diary is visible, so each may be
/// missing. A spoiler review stays veiled until shown (FR-08.3); the viewer's own review is
/// marked and leads to their diary, where it is edited.
///
/// Every review the viewer did not write has a ⋯ with "Report review" (M-FILM-01.review-menu,
/// FR-02.8); it is left out until the viewer is known, so it never shows on their own.
///
/// It is a column without its own scrolling, for the film page's scroll view. The film page
/// decides where an author's name leads ([onOpenCinema]).
class FilmReviews extends StatefulWidget {
  const FilmReviews({
    super.key,
    required this.filmId,
    this.unreleased = false,
    this.onOpenCinema,
  });

  /// The component's test id; inside it `C-FILM-REVIEWS.review-<id>.author`,
  /// `.review-<id>.show-spoiler`, `.review-<id>.edit-in-diary`, `.review-<id>.more` (with
  /// `.more.report`), `.load-more`, `.retry`.
  static const id = 'C-FILM-REVIEWS';

  final int filmId;

  /// The film is not out yet: nobody can log or review it.
  final bool unreleased;

  /// Opens the cinema of a review's author; without it the name is plain text.
  final ValueChanged<String>? onOpenCinema;

  @override
  State<FilmReviews> createState() => _FilmReviewsState();
}

class _FilmReviewsState extends State<FilmReviews> {
  _Status _status = _Status.loading;
  FilmReviewsDto? _first;
  final _reviews = <FilmReviewDto>[];
  int _page = 1;
  bool _hasMore = false;
  bool _loadingMore = false;
  String? _me;
  int _load = 0;
  bool _started = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_started) {
      _started = true;
      _reload();
      _loadMe();
    }
  }

  @override
  void didUpdateWidget(FilmReviews old) {
    super.didUpdateWidget(old);
    if (old.filmId != widget.filmId) _reload();
  }

  /// Who is looking, to mark their own review. Without an answer no review is marked.
  Future<void> _loadMe() async {
    try {
      final me = await AppScope.of(context).api.auth.me();
      if (mounted) setState(() => _me = me.username.toLowerCase());
    } on DioException {
      // Nothing is marked as the viewer's own.
    }
  }

  Future<void> _reload() async {
    final api = AppScope.of(context).api;
    final load = ++_load;
    if (_status != _Status.loading) setState(() => _status = _Status.loading);
    try {
      final page = await api.profile.filmReviews(filmId: widget.filmId);
      if (!mounted || load != _load) return;
      setState(() {
        _first = page;
        _reviews
          ..clear()
          ..addAll(page.reviews);
        _page = page.page;
        _hasMore = page.hasMore;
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

  Future<void> _loadMore() async {
    final api = AppScope.of(context).api;
    final load = _load;
    setState(() => _loadingMore = true);
    try {
      final page = await api.profile.filmReviews(
        filmId: widget.filmId,
        page: _page + 1,
      );
      if (!mounted || load != _load) return;
      setState(() {
        _reviews.addAll(page.reviews);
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

  void _openDiary() {
    Navigator.of(
      context,
      rootNavigator: true,
    ).push(MaterialPageRoute<void>(builder: (_) => const DiaryScreen()));
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return TestId(
      FilmReviews.id,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: [
          Padding(
            padding: const EdgeInsets.all(SolarisSpacing.s4),
            child: Semantics(
              header: true,
              child: Text('Reviews', style: theme.textTheme.headlineSmall),
            ),
          ),
          ..._content(context),
        ],
      ),
    );
  }

  List<Widget> _content(BuildContext context) {
    final first = _first;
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
          const _Message(title: 'Reviews are not available for this film.'),
        ];
      case _Status.failed:
        return [
          const _Message(title: "Couldn't load this. Check your connection."),
          Center(
            child: TestId(
              '${FilmReviews.id}.retry',
              child: OutlinedButton(
                onPressed: _reload,
                child: const Text('Try again'),
              ),
            ),
          ),
        ];
      case _Status.ready:
        if (first == null) return const [];
        return [
          _Average(average: first.averageRating, count: first.ratingCount),
          if (_reviews.isEmpty)
            _Message(
              title: 'No reviews yet',
              text: widget.unreleased
                  ? 'Reviews can be written once it is out.'
                  : 'Log the film and write the first one.',
            )
          else
            for (final review in _reviews)
              _ReviewItem(
                review: review,
                own: _me != null && _me == review.username.toLowerCase(),
                reportable: _me != null && _me != review.username.toLowerCase(),
                onOpenCinema: widget.onOpenCinema,
                onOpenDiary: _openDiary,
              ),
          if (_hasMore)
            Padding(
              padding: const EdgeInsets.all(SolarisSpacing.s4),
              child: Center(
                child: TestId(
                  '${FilmReviews.id}.load-more',
                  child: OutlinedButton(
                    onPressed: _loadingMore ? null : _loadMore,
                    child: Text(_loadingMore ? 'Loading…' : 'Load more'),
                  ),
                ),
              ),
            ),
        ];
    }
  }
}

/// An average with at most two decimals and no trailing zeros: `4.25`, `4.5`, `3`.
String _average(num value) {
  final fixed = value.toStringAsFixed(2);
  return fixed.contains('.')
      ? fixed.replaceFirst(RegExp(r'\.?0+$'), '')
      : fixed;
}

/// "Solaris average": the mean of every current rating except suspended raters' (FR-08.7).
class _Average extends StatelessWidget {
  const _Average({required this.average, required this.count});

  final num? average;
  final int count;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final palette = context.palette;
    final value = average;
    final ratings = count == 1 ? '1 rating' : '${grouped(count)} ratings';
    return Container(
      margin: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4),
      padding: const EdgeInsets.symmetric(
        horizontal: SolarisSpacing.s4,
        vertical: SolarisSpacing.s3,
      ),
      decoration: BoxDecoration(
        color: palette.surface1,
        border: Border.all(color: palette.outlineSubtle),
        borderRadius: BorderRadius.circular(SolarisRadius.m),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            'Solaris average'.toUpperCase(),
            style: theme.textTheme.labelMedium?.copyWith(
              color: palette.textSecondary,
            ),
          ),
          if (value == null)
            Text('No ratings yet', style: theme.textTheme.titleMedium)
          else
            TestId(
              '${FilmReviews.id}.average',
              child: Semantics(
                label: '${_average(value)} stars out of 5, from $ratings',
                excludeSemantics: true,
                child: Wrap(
                  spacing: SolarisSpacing.s2,
                  crossAxisAlignment: WrapCrossAlignment.end,
                  children: [
                    Text(
                      '★',
                      style: theme.textTheme.headlineSmall?.copyWith(
                        color: theme.colorScheme.primary,
                      ),
                    ),
                    Text(
                      _average(value),
                      style: theme.textTheme.headlineMedium,
                    ),
                    Text(
                      ratings,
                      style: theme.textTheme.bodyMedium?.copyWith(
                        color: palette.textSecondary,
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

class _ReviewItem extends StatelessWidget {
  const _ReviewItem({
    required this.review,
    required this.own,
    required this.reportable,
    required this.onOpenCinema,
    required this.onOpenDiary,
  });

  final FilmReviewDto review;
  final bool own;

  /// Someone else's review: it gets the ⋯ with Report.
  final bool reportable;
  final ValueChanged<String>? onOpenCinema;
  final VoidCallback onOpenDiary;

  @override
  Widget build(BuildContext context) {
    final prefix = '${FilmReviews.id}.review-${review.id}';
    return Padding(
      padding: const EdgeInsets.fromLTRB(
        SolarisSpacing.s4,
        SolarisSpacing.s4,
        SolarisSpacing.s4,
        0,
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Expanded(child: _header(context, prefix)),
              // M-FILM-01.review-menu: Block needs the author's user id, which the review
              // does not carry yet; the author is blocked from their cinema meanwhile.
              if (reportable)
                SafetyMenuButton(
                  id: '$prefix.more',
                  target: ReportTarget.review(
                    id: review.id,
                    subtitle: 'Review by @${review.username}',
                  ),
                ),
            ],
          ),
          const SizedBox(height: SolarisSpacing.s2),
          ReviewText(
            text: review.text,
            spoiler: review.spoiler,
            idPrefix: prefix,
          ),
          if (own)
            TestId(
              '$prefix.edit-in-diary',
              child: TextButton(
                onPressed: onOpenDiary,
                child: const Text('Edit in your diary'),
              ),
            ),
          const Divider(),
        ],
      ),
    );
  }

  /// The author, the "Your review" mark, the rating, the watch date and the rewatch mark.
  Widget _header(BuildContext context, String prefix) {
    final theme = Theme.of(context);
    final palette = context.palette;
    final rating = review.rating;
    final watchedOn = review.watchedOn;
    final open = onOpenCinema;
    final author = Text(
      review.username,
      style: theme.textTheme.titleSmall?.copyWith(
        color: open == null ? null : palette.accentText,
      ),
    );
    return Wrap(
      spacing: SolarisSpacing.s3,
      runSpacing: SolarisSpacing.s1,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: [
        TestId(
          '$prefix.author',
          child: open == null
              ? author
              : Semantics(
                  link: true,
                  label: "${review.username}'s cinema",
                  excludeSemantics: true,
                  child: InkWell(
                    onTap: () => open(review.username),
                    child: ConstrainedBox(
                      constraints: const BoxConstraints(
                        minHeight: SolarisSize.touchMin,
                      ),
                      child: Align(widthFactor: 1, child: author),
                    ),
                  ),
                ),
        ),
        if (own)
          Container(
            padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s2),
            decoration: BoxDecoration(
              color: palette.accentContainer,
              borderRadius: BorderRadius.circular(SolarisRadius.xs),
            ),
            child: Text('Your review', style: theme.textTheme.labelSmall),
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
        if (watchedOn != null)
          Text(
            'Watched ${watchDate(watchedOn)}',
            style: theme.textTheme.bodyMedium?.copyWith(
              color: palette.textSecondary,
            ),
          ),
        if (review.rewatch == true)
          Container(
            padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s2),
            decoration: BoxDecoration(
              color: palette.surface3,
              borderRadius: BorderRadius.circular(SolarisRadius.xs),
            ),
            child: Text('Rewatch', style: theme.textTheme.labelSmall),
          ),
      ],
    );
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
      padding: const EdgeInsets.all(SolarisSpacing.s6),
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
