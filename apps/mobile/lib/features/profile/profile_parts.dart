import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/profile/models/profile_film_card.dart';
import '../../api/generated/profile/models/review_dto.dart';
import '../../app/routes.dart';
import '../../core/api/api_error.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';

/// The text of a read that failed for a reason other than "not found".
const couldNotLoad = "Couldn't load this. Check your connection.";

/// Whether a failed call means the thing is hidden or gone. The API answers `404` for "does not
/// exist" and "you may not see it" alike (FR-02.5); the screens never tell the two apart.
bool isNotFound(Object error) =>
    error is DioException && error.response?.statusCode == 404;

/// What to show when a write failed: the server's reason for a refusal it explains (`422`,
/// `409`), else [generic] (the design's text, `copy.md`).
String failureText(Object error, String generic) {
  if (error is DioException) {
    final failure = ApiError.from(error);
    if (failure.code == 'validation' || failure.code == 'conflict') {
      return failure.message;
    }
    if (failure.code == 'rate_limited') {
      return 'Too many changes at once. Wait a moment and try again.';
    }
  }
  return generic;
}

/// A short confirmation at the bottom of the screen (`C-TOAST`).
void showToast(BuildContext context, String text) {
  ScaffoldMessenger.of(context)
    ..hideCurrentSnackBar()
    ..showSnackBar(SnackBar(content: Text(text)));
}

/// A red line for a refused action, read out by screen readers.
class ErrorLine extends StatelessWidget {
  const ErrorLine(this.message, {super.key});

  final String? message;

  @override
  Widget build(BuildContext context) {
    final text = message;
    if (text == null) return const SizedBox.shrink();
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s2),
      child: Semantics(
        liveRegion: true,
        child: Text(text, style: TextStyle(color: context.palette.dangerText)),
      ),
    );
  }
}

/// Asks to confirm a destructive step; `true` when confirmed.
Future<bool> confirm(
  BuildContext context, {
  required String id,
  required String title,
  required String text,
  required String action,
  String cancel = 'Cancel',
}) async {
  final answer = await showDialog<bool>(
    context: context,
    builder: (context) => TestId(
      id,
      child: AlertDialog(
        title: Text(title),
        content: Text(text),
        actions: [
          TestId(
            '$id.cancel',
            child: TextButton(
              onPressed: () => Navigator.of(context).pop(false),
              child: Text(cancel),
            ),
          ),
          TestId(
            '$id.confirm',
            child: FilledButton(
              style: FilledButton.styleFrom(
                backgroundColor: context.palette.dangerContainer,
                foregroundColor: context.palette.dangerText,
              ),
              onPressed: () => Navigator.of(context).pop(true),
              child: Text(action),
            ),
          ),
        ],
      ),
    ),
  );
  return answer ?? false;
}

/// Moves the item at [index] by [step] (-1 up, +1 down) and returns the new list.
List<T> moved<T>(List<T> items, int index, int step) {
  final target = index + step;
  if (target < 0 || target >= items.length) return items;
  final next = [...items];
  final item = next[index];
  next[index] = next[target];
  next[target] = item;
  return next;
}

const _months = [
  'Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', //
  'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec',
];

/// A watch date (`YYYY-MM-DD`, no time zone) as "2 Nov 2026".
String watchDate(String day) {
  final parts = day.split('-');
  if (parts.length != 3) return day;
  final month = int.tryParse(parts[1]);
  final date = int.tryParse(parts[2]);
  if (month == null || date == null || month < 1 || month > 12) return day;
  return '$date ${_months[month - 1]} ${parts[0]}';
}

/// A rating in stars (0.5–5) without a needless ".0".
String starsText(num rating) =>
    rating == rating.roundToDouble() ? '${rating.round()}' : '$rating';

/// One page of a profile list and whether more follow (30 per page on the server).
class PageOf<T> {
  const PageOf(this.items, {required this.hasMore});

  final List<T> items;
  final bool hasMore;
}

/// A paged profile section: loading, private or missing ([hiddenText]), failed with Try again,
/// empty, or its items with "Load more". Give it a new key to read it again from page 1.
class PagedSection<T> extends StatefulWidget {
  const PagedSection({
    super.key,
    required this.screen,
    required this.fetch,
    required this.hiddenText,
    required this.empty,
    required this.builder,
  });

  /// The screen's test id; the controls inside use `<screen>.<element>`.
  final String screen;
  final Future<PageOf<T>> Function(int page) fetch;
  final String hiddenText;
  final Widget empty;
  final Widget Function(BuildContext context, List<T> items) builder;

  @override
  State<PagedSection<T>> createState() => _PagedSectionState<T>();
}

enum _Status { loading, hidden, failed, ready }

class _PagedSectionState<T> extends State<PagedSection<T>> {
  var _status = _Status.loading;
  var _items = <T>[];
  var _page = 0;
  var _hasMore = false;
  var _loadingMore = false;

  @override
  void initState() {
    super.initState();
    _loadFirst();
  }

  Future<void> _loadFirst() async {
    setState(() => _status = _Status.loading);
    try {
      final page = await widget.fetch(1);
      if (!mounted) return;
      setState(() {
        _items = [...page.items];
        _page = 1;
        _hasMore = page.hasMore;
        _status = _Status.ready;
      });
    } catch (error) {
      if (!mounted) return;
      setState(
        () => _status = isNotFound(error) ? _Status.hidden : _Status.failed,
      );
    }
  }

  Future<void> _loadMore() async {
    if (_loadingMore || !_hasMore) return;
    setState(() => _loadingMore = true);
    try {
      final page = await widget.fetch(_page + 1);
      if (!mounted) return;
      setState(() {
        _items = [..._items, ...page.items];
        _page += 1;
        _hasMore = page.hasMore;
      });
    } catch (_) {
      // The loaded pages stay, and so does the button, so the user can try again.
    } finally {
      if (mounted) setState(() => _loadingMore = false);
    }
  }

  @override
  Widget build(BuildContext context) => switch (_status) {
    _Status.loading => const LoadingLine(),
    _Status.hidden => TestId(
      '${widget.screen}.section-private',
      child: EmptyState(title: widget.hiddenText),
    ),
    _Status.failed => FailedLoad(
      id: '${widget.screen}.try-again',
      retry: _loadFirst,
    ),
    _Status.ready when _items.isEmpty => widget.empty,
    _Status.ready => Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        widget.builder(context, _items),
        if (_hasMore)
          Padding(
            padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s4),
            child: Center(
              child: TestId(
                '${widget.screen}.load-more',
                child: OutlinedButton(
                  onPressed: _loadingMore ? null : _loadMore,
                  child: Text(_loadingMore ? 'Loading…' : 'Load more'),
                ),
              ),
            ),
          ),
      ],
    ),
  };
}

/// "Loading…" while a read is on its way.
class LoadingLine extends StatelessWidget {
  const LoadingLine({super.key});

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s10),
    child: Center(
      child: Semantics(
        liveRegion: true,
        child: Text(
          'Loading…',
          style: TextStyle(color: context.palette.textSecondary),
        ),
      ),
    ),
  );
}

/// A read that failed (not "not found"): the reason and Try again.
class FailedLoad extends StatelessWidget {
  const FailedLoad({super.key, required this.id, required this.retry});

  /// Test id of the Try again button.
  final String id;
  final VoidCallback retry;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s10),
    child: Column(
      children: [
        const Text(couldNotLoad, textAlign: TextAlign.center),
        const SizedBox(height: SolarisSpacing.s2),
        TestId(
          id,
          child: OutlinedButton(
            onPressed: retry,
            child: const Text('Try again'),
          ),
        ),
      ],
    ),
  );
}

/// A section with nothing in it, or one its owner keeps private.
class EmptyState extends StatelessWidget {
  const EmptyState({super.key, required this.title, this.text});

  final String title;
  final String? text;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context).textTheme;
    final more = text;
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s10),
      child: Column(
        children: [
          Text(title, style: theme.titleSmall, textAlign: TextAlign.center),
          if (more != null) ...[
            const SizedBox(height: SolarisSpacing.s1),
            Text(
              more,
              textAlign: TextAlign.center,
              style: theme.bodyMedium?.copyWith(
                color: context.palette.textSecondary,
              ),
            ),
          ],
        ],
      ),
    );
  }
}

/// A film poster from TMDB's image CDN (never stored by us, NFR-29), or the title on a frame
/// when there is none.
class ProfilePoster extends StatelessWidget {
  const ProfilePoster({super.key, required this.film, required this.width});

  final ProfileFilmCard film;
  final double width;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final path = film.posterPath;
    final fallback = Container(
      color: palette.surface2,
      alignment: Alignment.center,
      padding: const EdgeInsets.all(SolarisSpacing.s1),
      child: Text(
        film.title,
        textAlign: TextAlign.center,
        overflow: TextOverflow.fade,
        style: Theme.of(context).textTheme.labelSmall,
      ),
    );
    return Semantics(
      label: film.title,
      image: true,
      excludeSemantics: true,
      child: ClipRRect(
        borderRadius: BorderRadius.circular(SolarisRadius.poster),
        child: SizedBox(
          width: width,
          height: width / SolarisSize.posterRatio,
          child: path == null
              ? fallback
              : Image.network(
                  'https://image.tmdb.org/t/p/w185$path',
                  fit: BoxFit.cover,
                  errorBuilder: (context, error, stack) => fallback,
                ),
        ),
      ),
    );
  }
}

/// Opens the film page (M-FILM-01) from a film's poster and title (C-POSTER-CARD). A screen reader
/// hears one button, "Winter Sleep, 2014".
class FilmLink extends StatelessWidget {
  const FilmLink({super.key, required this.film, required this.child});

  final ProfileFilmCard film;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    final year = film.releaseYear;
    void open() => context.push<void>(Routes.filmOf(film.id));
    return Semantics(
      button: true,
      label: year == null ? film.title : '${film.title}, $year',
      onTap: open,
      excludeSemantics: true,
      child: InkWell(
        onTap: open,
        borderRadius: BorderRadius.circular(SolarisRadius.poster),
        child: child,
      ),
    );
  }
}

/// The title and year under a poster, on one line.
class FilmCaption extends StatelessWidget {
  const FilmCaption({super.key, required this.film});

  final ProfileFilmCard film;

  @override
  Widget build(BuildContext context) {
    final year = film.releaseYear;
    return Padding(
      padding: const EdgeInsets.only(top: SolarisSpacing.s1),
      child: Text(
        year == null ? film.title : '${film.title} · $year',
        maxLines: 1,
        overflow: TextOverflow.ellipsis,
        style: Theme.of(context).textTheme.bodySmall,
      ),
    );
  }
}

/// A rating in stars, read by screen readers as "4.5 stars".
class Stars extends StatelessWidget {
  const Stars({super.key, required this.rating});

  final num rating;

  @override
  Widget build(BuildContext context) => Semantics(
    label: '${starsText(rating)} stars',
    excludeSemantics: true,
    child: Text(
      '★ ${starsText(rating)}',
      style: SolarisText.monoS.copyWith(color: context.palette.accentText),
    ),
  );
}

/// Posters in a grid of three columns that grows with wider screens.
class PosterGrid extends StatelessWidget {
  const PosterGrid({super.key, required this.count, required this.tile});

  final int count;
  final Widget Function(BuildContext context, int index, double width) tile;

  @override
  Widget build(BuildContext context) => LayoutBuilder(
    builder: (context, constraints) {
      const gap = SolarisSpacing.s3;
      final columns = constraints.maxWidth >= SolarisBreakpoints.tablet ? 6 : 3;
      final width = (constraints.maxWidth - gap * (columns - 1)) / columns;
      return Wrap(
        spacing: gap,
        runSpacing: SolarisSpacing.s4,
        children: [
          for (var index = 0; index < count; index++)
            SizedBox(width: width, child: tile(context, index, width)),
        ],
      );
    },
  );
}

/// A review (FR-08.3). A spoiler stays veiled until the reader chooses to show it; its author
/// ([own]) reads it at once.
class ReviewText extends StatefulWidget {
  const ReviewText({
    super.key,
    required this.id,
    required this.review,
    this.own = false,
  });

  /// Test id prefix of the entry the review belongs to.
  final String id;
  final ReviewDto review;

  /// The reader wrote it: no veil.
  final bool own;

  @override
  State<ReviewText> createState() => _ReviewTextState();
}

class _ReviewTextState extends State<ReviewText> {
  bool _revealed = false;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    if (widget.own || !widget.review.spoiler || _revealed) {
      return Text(widget.review.text);
    }
    return Container(
      padding: const EdgeInsets.symmetric(
        horizontal: SolarisSpacing.s3,
        vertical: SolarisSpacing.s2,
      ),
      decoration: BoxDecoration(
        color: palette.spoilerVeil,
        borderRadius: BorderRadius.circular(SolarisRadius.s),
      ),
      child: Wrap(
        spacing: SolarisSpacing.s3,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: [
          Text(
            'Contains spoilers',
            style: TextStyle(color: palette.spoilerText),
          ),
          TestId(
            '${widget.id}.show-spoiler',
            child: TextButton(
              onPressed: () => setState(() => _revealed = true),
              child: const Text('Show spoiler'),
            ),
          ),
        ],
      ),
    );
  }
}
