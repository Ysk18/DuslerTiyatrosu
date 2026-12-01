import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';

const _id = '${ScreenIds.home}.for-you';
const _failedText = 'Something went wrong. Please try again in a moment.';

/// The For you shelf of Home (M-HOME-01, WBS-10.3, FR-10.1, UC-10.1): films the user has not
/// watched, best first. With too few ratings it is "Popular on Solaris" with a hint to rate more,
/// and while the engine cannot answer it is popular films without the hint (FR-10.4,
/// M-HOME-01.few-ratings-fallback). An empty list shows no shelf. Same states and texts as the
/// web shelf.
class ForYouShelf extends StatefulWidget {
  const ForYouShelf({super.key});

  @override
  State<ForYouShelf> createState() => _ForYouShelfState();
}

class _ForYouShelfState extends State<ForYouShelf> {
  RecommendedFilms? _list;
  bool _loadFailed = false;
  bool _started = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_started) {
      _started = true;
      _load();
    }
  }

  Future<void> _load() async {
    final api = AppScope.of(context).api;
    try {
      final list = await api.recommendations.forYou();
      if (mounted) setState(() => _list = list);
    } on DioException {
      if (mounted) setState(() => _loadFailed = true);
    }
  }

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final palette = context.palette;
    if (_loadFailed) {
      return Padding(
        padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4),
        child: Text(
          _failedText,
          style: text.bodyMedium?.copyWith(color: palette.textSecondary),
        ),
      );
    }
    final list = _list;
    if (list == null || list.films.isEmpty) return const SizedBox.shrink();
    final personal = list.source == RecommendationSource.personal;
    return TestId(
      _id,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4),
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.baseline,
              textBaseline: TextBaseline.alphabetic,
              children: [
                Text(
                  personal ? 'For you' : 'Popular on Solaris',
                  style: text.titleLarge,
                ),
                if (personal) ...[
                  const SizedBox(width: SolarisSpacing.s3),
                  Text(
                    'Not watched yet',
                    style: text.bodySmall?.copyWith(
                      color: palette.textSecondary,
                    ),
                  ),
                ],
              ],
            ),
          ),
          if (list.reason == FallbackReason.tooFewRatings)
            TestId(
              '$_id.hint',
              child: Padding(
                padding: const EdgeInsets.fromLTRB(
                  SolarisSpacing.s4,
                  SolarisSpacing.s1,
                  SolarisSpacing.s4,
                  0,
                ),
                child: Text(
                  'Rate a few more films and this becomes For you.',
                  style: text.bodySmall?.copyWith(color: palette.textSecondary),
                ),
              ),
            ),
          const SizedBox(height: SolarisSpacing.s3),
          SizedBox(
            height:
                SolarisSize.posterMWidth / SolarisSize.posterRatio +
                SolarisSpacing.s8,
            child: ListView.separated(
              scrollDirection: Axis.horizontal,
              padding: const EdgeInsets.symmetric(
                horizontal: SolarisSpacing.s4,
              ),
              itemCount: list.films.length,
              separatorBuilder: (context, index) =>
                  const SizedBox(width: SolarisSpacing.s3),
              itemBuilder: (context, index) {
                final film = list.films[index];
                return _FilmTile(
                  FilmCard(
                    id: film.id,
                    title: film.title,
                    releaseYear: film.releaseYear,
                    posterPath: film.posterPath,
                  ),
                );
              },
            ),
          ),
        ],
      ),
    );
  }
}

/// A poster with the title under it; the poster's label is the title and year.
class _FilmTile extends StatelessWidget {
  const _FilmTile(this.film);

  final FilmCard film;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final label = film.releaseYear == null
        ? film.title
        : '${film.title} (${film.releaseYear})';
    return SizedBox(
      width: SolarisSize.posterMWidth,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Semantics(
            label: label,
            image: true,
            excludeSemantics: true,
            child: _Poster(film),
          ),
          const SizedBox(height: SolarisSpacing.s1),
          ExcludeSemantics(
            child: Text(
              film.title,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: text.bodySmall,
            ),
          ),
        ],
      ),
    );
  }
}

class _Poster extends StatelessWidget {
  const _Poster(this.film);

  final FilmCard film;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final fallback = Container(
      color: palette.surface2,
      alignment: Alignment.center,
      padding: const EdgeInsets.all(SolarisSpacing.s1),
      child: Text(
        film.title,
        textAlign: TextAlign.center,
        style: Theme.of(context).textTheme.labelSmall
            ?.copyWith(color: palette.textSecondary),
      ),
    );
    final path = film.posterPath;
    return ClipRRect(
      borderRadius: BorderRadius.circular(SolarisRadius.poster),
      child: AspectRatio(
        aspectRatio: SolarisSize.posterRatio,
        child: path == null
            ? fallback
            : Image.network(
                'https://image.tmdb.org/t/p/w185$path',
                fit: BoxFit.cover,
                errorBuilder: (context, error, stack) => fallback,
              ),
      ),
    );
  }
}
