import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/routes.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';

/// A film on a shelf; For you films also carry the user's own predicted rating.
class ShelfFilm {
  const ShelfFilm({
    required this.id,
    required this.title,
    this.releaseYear,
    this.posterPath,
    this.predictedRating,
  });

  ShelfFilm.recommended(RecommendedFilm film)
    : this(
        id: film.id,
        title: film.title,
        releaseYear: film.releaseYear,
        posterPath: film.posterPath,
        predictedRating: film.predictedRating,
      );

  ShelfFilm.card(FilmCard film)
    : this(
        id: film.id,
        title: film.title,
        releaseYear: film.releaseYear,
        posterPath: film.posterPath,
      );

  final int id;
  final String title;
  final int? releaseYear;
  final String? posterPath;
  final num? predictedRating;
}

/// A titled row of poster tiles (M-HOME-01): the title in capitals, an optional [chip] next to
/// it, [hint] between the title and the row. Swiped sideways; no arrows on phones.
/// Every tile opens its film page; so does the title when it names one ([titleFilm]).
class Shelf extends StatelessWidget {
  const Shelf({
    super.key,
    required this.id,
    required this.title,
    required this.films,
    this.chip,
    this.hint,
    this.titleFilm,
  });

  /// The shelf's test id (`M-HOME-01.for-you`).
  final String id;
  final String title;
  final List<ShelfFilm> films;
  final String? chip;
  final Widget? hint;

  /// The TMDB id of the film the title names.
  final int? titleFilm;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final palette = context.palette;
    const side = EdgeInsets.symmetric(horizontal: SolarisSpacing.s4);
    return TestId(
      id,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Padding(
            padding: side,
            child: Wrap(
              crossAxisAlignment: WrapCrossAlignment.center,
              spacing: SolarisSpacing.s3,
              runSpacing: SolarisSpacing.s1,
              children: [
                _Title(title, film: titleFilm),
                if (chip != null)
                  Container(
                    padding: const EdgeInsets.symmetric(
                      horizontal: SolarisSpacing.s2,
                      vertical: SolarisSpacing.s1,
                    ),
                    decoration: BoxDecoration(
                      border: Border.all(color: palette.outlineStrong),
                      borderRadius: BorderRadius.circular(SolarisRadius.l),
                    ),
                    child: Text(
                      chip!.toUpperCase(),
                      style: text.labelSmall?.copyWith(
                        color: palette.textSecondary,
                      ),
                    ),
                  ),
              ],
            ),
          ),
          if (hint != null)
            Padding(
              padding: const EdgeInsets.fromLTRB(
                SolarisSpacing.s4,
                SolarisSpacing.s3,
                SolarisSpacing.s4,
                0,
              ),
              child: hint,
            ),
          const SizedBox(height: SolarisSpacing.s3),
          SizedBox(
            height:
                SolarisSize.posterMWidth / SolarisSize.posterRatio +
                SolarisSpacing.s8,
            child: ListView.separated(
              scrollDirection: Axis.horizontal,
              padding: side,
              itemCount: films.length,
              separatorBuilder: (context, index) =>
                  const SizedBox(width: SolarisSpacing.s3),
              itemBuilder: (context, index) {
                final film = films[index];
                // The tile carries the film's id (`M-FILM-01.also-liked.<id>`).
                return TestId('$id.${film.id}', child: _FilmTile(film));
              },
            ),
          ),
        ],
      ),
    );
  }
}

class _Title extends StatelessWidget {
  const _Title(this.title, {this.film});

  final String title;
  final int? film;

  @override
  Widget build(BuildContext context) {
    final film = this.film;
    final open = film == null
        ? null
        : () => context.push<void>(Routes.filmOf(film));
    return Semantics(
      header: true,
      button: open == null ? null : true,
      label: title,
      onTap: open,
      excludeSemantics: true,
      child: InkWell(
        onTap: open,
        child: Text(
          title.toUpperCase(),
          style: Theme.of(context).textTheme.headlineMedium,
        ),
      ),
    );
  }
}

/// A poster with the title under it, opening the film page. Its label is the title, year and, on For you, the
/// prediction in words; "FOR YOU 4.6★" on the poster is for the eye only.
class _FilmTile extends StatelessWidget {
  const _FilmTile(this.film);

  final ShelfFilm film;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final predicted = film.predictedRating?.toStringAsFixed(1);
    final name = film.releaseYear == null
        ? film.title
        : '${film.title} (${film.releaseYear})';
    final label = predicted == null
        ? name
        : '$name, your predicted rating $predicted stars';
    final tile = SizedBox(
      width: SolarisSize.posterMWidth,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Semantics(
            label: label,
            image: true,
            excludeSemantics: true,
            child: Stack(
              children: [
                _Poster(film),
                if (predicted != null)
                  Positioned(
                    left: 0,
                    right: 0,
                    bottom: 0,
                    child: _Prediction(predicted),
                  ),
              ],
            ),
          ),
          const SizedBox(height: SolarisSpacing.s1),
          ExcludeSemantics(
            child: Text(
              film.title,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: text.labelLarge,
            ),
          ),
        ],
      ),
    );
    return Semantics(
      button: true,
      child: InkWell(
        onTap: () => context.push<void>(Routes.filmOf(film.id)),
        borderRadius: BorderRadius.circular(SolarisRadius.poster),
        child: tile,
      ),
    );
  }
}

class _Prediction extends StatelessWidget {
  const _Prediction(this.value);

  final String value;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return DecoratedBox(
      decoration: BoxDecoration(
        gradient: palette.scrimPoster,
        borderRadius: const BorderRadius.vertical(
          bottom: Radius.circular(SolarisRadius.poster),
        ),
      ),
      child: Padding(
        padding: const EdgeInsets.fromLTRB(
          SolarisSpacing.s1,
          SolarisSpacing.s4,
          SolarisSpacing.s1,
          SolarisSpacing.s1,
        ),
        child: Text(
          'FOR YOU $value★',
          style: Theme.of(context).textTheme.labelSmall
              ?.copyWith(color: palette.textPrimary),
        ),
      ),
    );
  }
}

class _Poster extends StatelessWidget {
  const _Poster(this.film);

  final ShelfFilm film;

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
      child: SizedBox(
        width: SolarisSize.posterMWidth,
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
      ),
    );
  }
}
