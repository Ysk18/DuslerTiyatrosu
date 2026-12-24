import 'dart:async';
import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'common.dart';

/// The pick turns among this many films at the head of the list.
const _pickedFrom = 10;

/// The film of the day from For you: another one every day of the viewer's calendar, the same
/// all day while the list stays the same. The web counts alike (`home/pickOfDay.ts`).
T? pickOfDay<T>(List<T> films, DateTime now) {
  if (films.isEmpty) return null;
  final local = now.toLocal();
  final day =
      DateTime.utc(local.year, local.month, local.day).millisecondsSinceEpoch ~/
      Duration.millisecondsPerDay;
  return films[day % math.min(films.length, _pickedFrom)];
}

/// The least height of the pick, on a phone and from 600 dp.
double _height(BuildContext context) =>
    MediaQuery.sizeOf(context).width < 600 ? 248 : 340;

/// The place of the pick while For you is read, so the page does not jump.
class HomePickSkeleton extends StatelessWidget {
  const HomePickSkeleton({super.key});

  @override
  Widget build(BuildContext context) => ClipRRect(
    borderRadius: BorderRadius.circular(SolarisRadius.l),
    child: Skeleton(width: double.infinity, height: _height(context)),
  );
}

/// M-HOME-01.pick: "Today's pick for you", one film of For you over its picture, with its page
/// and my watchlist. [personal]: the list is mine; on the popular films of a new taste it says
/// "Today's pick" only. The picture, the director and the runtime come with [page], the film
/// page's answer; until then, and without them, the poster stands behind the title.
class HomePick extends StatelessWidget {
  const HomePick({
    super.key,
    required this.film,
    required this.personal,
    required this.page,
    required this.onWatchlist,
    required this.onToggleWatchlist,
  });

  static const id = '${ScreenIds.home}.pick';

  final api.RecommendedFilm film;
  final bool personal;
  final api.FilmPageDto? page;
  final bool onWatchlist;

  /// `null` while a change is being saved.
  final VoidCallback? onToggleWatchlist;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final picture =
        tmdbImage(page?.details?.backdropPath, size: TmdbSize.w780) ??
        tmdbImage(film.posterPath, size: TmdbSize.w500);
    return TestId(
      id,
      child: Container(
        clipBehavior: Clip.antiAlias,
        constraints: BoxConstraints(minHeight: _height(context)),
        decoration: BoxDecoration(
          color: colors.surface1,
          borderRadius: BorderRadius.circular(SolarisRadius.l),
        ),
        child: Stack(
          alignment: AlignmentDirectional.bottomStart,
          children: [
            if (picture != null)
              Positioned.fill(
                child: Image.network(
                  picture,
                  key: ValueKey(picture),
                  fit: BoxFit.cover,
                  alignment: const Alignment(0, -0.5),
                  excludeFromSemantics: true,
                  errorBuilder: (_, _, _) => const SizedBox.shrink(),
                  frameBuilder: fadeInImage,
                ),
              ),
            // The words stay readable over any picture, also with large text: the shade is as
            // high as they are and fades out above them.
            Padding(
              padding: const EdgeInsets.only(top: SolarisSpacing.s2),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  _Shade(
                    from: 0.75,
                    to: 0,
                    child: const SizedBox(
                      width: double.infinity,
                      height: SolarisSpacing.s8 * 2,
                    ),
                  ),
                  _Shade(
                    from: 1,
                    to: 0.75,
                    child: Padding(
                      padding: const EdgeInsets.fromLTRB(
                        SolarisSpacing.s4,
                        0,
                        SolarisSpacing.s4,
                        SolarisSpacing.s4,
                      ),
                      child: _words(context),
                    ),
                  ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }

  Widget _words(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final info = page?.film;
    final directors = info?.directors.map((person) => person.name).join(', ');
    final facts = [
      if (film.releaseYear case final year?) '$year',
      if (directors != null && directors.isNotEmpty) directors,
      if (info?.runtimeMinutes case final minutes?) '$minutes min',
    ].join(' · ');
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      mainAxisSize: MainAxisSize.min,
      children: [
        Eyebrow(
          personal ? "Today's pick for you" : "Today's pick",
          color: colors.warningText,
        ),
        const SizedBox(height: SolarisSpacing.s2),
        Semantics(
          header: true,
          child: DisplayText(
            film.title,
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: type.displayL.copyWith(color: colors.textPrimary),
          ),
        ),
        if (facts.isNotEmpty) ...[
          const SizedBox(height: SolarisSpacing.s1),
          Text(
            facts,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: type.bodyM.copyWith(color: colors.textSecondary),
          ),
        ],
        const SizedBox(height: SolarisSpacing.s3),
        Wrap(
          spacing: SolarisSpacing.s2,
          runSpacing: SolarisSpacing.s2,
          children: [
            Button.primary(
              id: '$id.film',
              label: 'See film',
              onPressed: () => unawaited(context.push(Paths.film(film.id))),
            ),
            Button.secondary(
              id: '$id.watchlist',
              icon: Symbols.bookmark_rounded,
              label: onWatchlist ? 'On watchlist' : 'Watchlist',
              selected: onWatchlist,
              onPressed: onToggleWatchlist,
            ),
          ],
        ),
      ],
    );
  }
}

/// The page's colour over the picture, from [from] at the bottom to [to] at the top.
class _Shade extends StatelessWidget {
  const _Shade({required this.from, required this.to, required this.child});

  final double from;
  final double to;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    final color = context.colors.surface0;
    return SizedBox(
      width: double.infinity,
      child: DecoratedBox(
        decoration: BoxDecoration(
          gradient: LinearGradient(
            begin: Alignment.bottomCenter,
            end: Alignment.topCenter,
            colors: [
              color.withValues(alpha: from),
              color.withValues(alpha: to),
            ],
          ),
        ),
        child: child,
      ),
    );
  }
}
