import 'dart:async';

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import '../chat/widgets.dart' show ChatAvatar;
import 'data.dart';

/// M-TWINS-01 · a twin's detail as a sheet over the twins (FR-09.3): the match ring, the
/// relation button and Visit cinema, the shared favorites and the films the twin loved that the
/// viewer has not seen, each with a watchlist toggle. Not a twin any more, or hidden: "Nothing
/// here". [relationButton] is the twins page's own, so a change shows on its row too; the
/// sheet draws it again whenever [changes] notifies (the page changed a relation, RR-024).
Future<void> showTwinDetail(
  BuildContext context, {
  required String userId,
  required String username,
  required Listenable changes,
  required Widget Function(api.TwinDetail detail, RelationButtonSize size)
  relationButton,
}) => showSolarisSheet<void>(
  context: context,
  builder: (sheet) => _TwinDetail(
    userId: userId,
    username: username,
    changes: changes,
    relationButton: relationButton,
  ),
);

class _TwinDetail extends StatefulWidget {
  const _TwinDetail({
    required this.userId,
    required this.username,
    required this.changes,
    required this.relationButton,
  });

  final String userId;
  final String username;
  final Listenable changes;
  final Widget Function(api.TwinDetail detail, RelationButtonSize size)
  relationButton;

  @override
  State<_TwinDetail> createState() => _TwinDetailState();
}

class _TwinDetailState extends State<_TwinDetail> {
  static const id = ScreenIds.twinDetail;

  api.TwinDetail? _detail;
  Object? _error;
  bool _started = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_started) {
      _started = true;
      unawaited(_load());
    }
  }

  Future<void> _load() async {
    setState(() => _error = null);
    try {
      final detail = await AppScope.of(context).api.matches
          .twinDetail(userId: widget.userId);
      if (mounted) setState(() => _detail = detail);
    } on Object catch (error) {
      if (mounted) setState(() => _error = error);
    }
  }

  @override
  Widget build(BuildContext context) {
    final detail = _detail;
    final error = _error;
    Widget content;
    if (error != null) {
      content = isNotFound(error)
          ? const EmptyState(
              icon: Symbols.person_off_rounded,
              title: 'Nothing here',
              text: "This page doesn't exist, or it's no longer available.",
            )
          : ErrorState(
              text: failureText(error, "Couldn't load this twin. Try again."),
              onRetry: () => unawaited(_load()),
            );
    } else if (detail == null) {
      content = const Column(
        children: [
          Skeleton.row(),
          SizedBox(height: SolarisSpacing.s3),
          Skeleton.row(),
        ],
      );
    } else {
      content = _body(detail);
    }
    return TestId(
      id,
      child: SolarisBottomSheet(
        title: detail == null ? widget.username : null,
        showClose: true,
        content: content,
      ),
    );
  }

  Widget _body(api.TwinDetail detail) {
    final colors = context.colors;
    final user = detail.user;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Row(
          children: [
            MatchBadge(
              percent: detail.matchPercent,
              kind: MatchBadgeKind.ring,
              size: 96,
            ),
            const SizedBox(width: SolarisSpacing.s4),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Row(
                    children: [
                      Flexible(
                        child: DisplayText(
                          nameOf(user),
                          style: context.type.displayM,
                          maxLines: 2,
                          overflow: TextOverflow.ellipsis,
                        ),
                      ),
                      if (user.verified) ...[
                        const SizedBox(width: SolarisSpacing.s1),
                        BlueTick(size: 20, accountType: user.accountType),
                      ],
                    ],
                  ),
                  Text(
                    '@${user.username}',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: context.type.bodyM.copyWith(
                      color: colors.textTertiary,
                    ),
                  ),
                  Text(
                    bothRatedLine(detail) ??
                        (detail.filmsHidden
                            ? '${detail.matchPercent}% of your taste in common.'
                            : '${sharedFavorites(detail.sharedFavorites.length)}.'),
                    style: context.type.bodyM.copyWith(
                      color: colors.textSecondary,
                    ),
                  ),
                ],
              ),
            ),
          ],
        ),
        const SizedBox(height: SolarisSpacing.s4),
        LayoutBuilder(
          builder: (context, constraints) {
            final stacked = constraints.maxWidth < 330;
            final relation = ListenableBuilder(
              listenable: widget.changes,
              builder: (context, _) => widget.relationButton(
                detail,
                stacked ? RelationButtonSize.l : RelationButtonSize.m,
              ),
            );
            final visit = Button.secondary(
              id: '$id.visit',
              label: 'Visit cinema',
              icon: Symbols.theaters_rounded,
              expand: true,
              onPressed: () {
                Navigator.of(context).pop();
                unawaited(context.push(Paths.cinema(user.username)));
              },
            );
            // Side by side when both labels fit (the frame at 390), else one under the other.
            if (stacked) {
              return Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  relation,
                  const SizedBox(height: SolarisSpacing.s2),
                  visit,
                ],
              );
            }
            return Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Expanded(child: relation),
                const SizedBox(width: SolarisSpacing.s2),
                Expanded(child: visit),
              ],
            );
          },
        ),
        const SizedBox(height: SolarisSpacing.s5),
        if (detail.filmsHidden)
          Text(
            '${user.username} keeps their films private.',
            style: context.type.bodyM.copyWith(color: colors.textSecondary),
          )
        else ...[
          _FilmsHeader(
            'Shared favorites',
            meta:
                '${detail.sharedFavorites.length} ${detail.sharedFavorites.length == 1 ? 'film' : 'films'}',
          ),
          _FilmRow(
            id: '$id.shared',
            films: detail.sharedFavorites,
            empty: 'No shared favorites yet.',
          ),
          const SizedBox(height: SolarisSpacing.s5),
          const _FilmsHeader(
            'Loved by them, not seen by you',
            meta: 'Rated ★★★★ or more',
          ),
          _FilmRow(
            id: '$id.loved-unseen',
            films: detail.lovedUnseen,
            empty: "You've seen everything ${user.username} loved.",
            watchlist: true,
          ),
        ],
      ],
    );
  }
}

class _FilmsHeader extends StatelessWidget {
  const _FilmsHeader(this.title, {required this.meta});

  final String title;
  final String meta;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.only(bottom: SolarisSpacing.s2),
    child: Row(
      crossAxisAlignment: CrossAxisAlignment.end,
      children: [
        Expanded(child: DisplayText(title, style: context.type.displayS)),
        const SizedBox(width: SolarisSpacing.s2),
        Text(
          meta.toUpperCase(),
          style: context.type.monoS.copyWith(
            color: context.colors.textTertiary,
          ),
        ),
      ],
    ),
  );
}

class _FilmRow extends StatelessWidget {
  const _FilmRow({
    required this.id,
    required this.films,
    required this.empty,
    this.watchlist = false,
  });

  final String id;
  final List<api.FilmCard> films;
  final String empty;
  final bool watchlist;

  @override
  Widget build(BuildContext context) {
    if (films.isEmpty) {
      return Text(
        empty,
        style: context.type.bodyM.copyWith(color: context.colors.textTertiary),
      );
    }
    return TestId(
      id,
      child: SizedBox(
        height: SolarisSize.posterSWidth / SolarisSize.posterRatio + 48,
        child: ListView.separated(
          scrollDirection: Axis.horizontal,
          itemCount: films.length,
          separatorBuilder: (_, _) => const SizedBox(width: SolarisSpacing.s2),
          itemBuilder: (context, index) {
            final film = films[index];
            final card = PosterCard(
              filmId: film.id,
              title: film.title,
              year: film.releaseYear,
              posterUrl: tmdbImage(film.posterPath, size: TmdbSize.w185),
              size: PosterSize.s,
              caption: true,
            );
            if (!watchlist) return card;
            return Stack(
              children: [
                card,
                Positioned(top: 0, right: 0, child: _Bookmark(film: film)),
              ],
            );
          },
        ),
      ),
    );
  }
}

/// The watchlist toggle on a poster (FR-08.6).
class _Bookmark extends StatefulWidget {
  const _Bookmark({required this.film});

  final api.FilmCard film;

  @override
  State<_Bookmark> createState() => _BookmarkState();
}

class _BookmarkState extends State<_Bookmark> {
  bool? _saved;
  bool _busy = false;
  bool _started = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_started) return;
    _started = true;
    unawaited(() async {
      try {
        final state = await AppScope.of(context).api.profile
            .filmState(filmId: widget.film.id);
        if (mounted) setState(() => _saved = state.onWatchlist);
      } on Object {
        if (mounted) setState(() => _saved = false);
      }
    }());
  }

  Future<void> _toggle() async {
    final saved = _saved;
    if (saved == null || _busy) return;
    setState(() {
      _busy = true;
      _saved = !saved;
    });
    final profile = AppScope.of(context).api.profile;
    try {
      if (saved) {
        await profile.removeFromWatchlist(filmId: widget.film.id);
      } else {
        await profile.addToWatchlist(filmId: widget.film.id);
      }
    } on Object catch (error) {
      if (!mounted) return;
      setState(() => _saved = saved);
      showToast(
        context,
        failureText(error, "Couldn't change your watchlist. Try again."),
        kind: ToastKind.error,
      );
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final saved = _saved;
    if (saved == null) return const SizedBox.shrink();
    final colors = context.colors;
    return Semantics(
      button: true,
      toggled: saved,
      label: saved
          ? 'Remove ${widget.film.title} from your watchlist'
          : 'Add ${widget.film.title} to your watchlist',
      excludeSemantics: true,
      child: SizedBox.square(
        dimension: SolarisSize.touchMin,
        child: Center(
          child: Material(
            color: saved ? colors.accentFill : colors.surface0,
            shape: const CircleBorder(),
            child: InkWell(
              customBorder: const CircleBorder(),
              onTap: () => unawaited(_toggle()),
              child: SizedBox.square(
                dimension: 36,
                child: Icon(
                  Symbols.bookmark_rounded,
                  fill: saved ? 1 : 0,
                  size: 20,
                  color: saved ? colors.accentOnFill : colors.textPrimary,
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// M-TWINS-02.accepted-matched-moment (copy.md TWINS): "You're matched with {name}", both
/// avatars with the match, Message and Visit cinema.
Future<void> showMatchedMoment(
  BuildContext context, {
  required api.UserCard user,
  required int? percent,
  required VoidCallback onMessage,
}) {
  const id = '${ScreenIds.twins}.matched';
  final me = AppScope.of(context).session.me?.username ?? '?';
  return showSolarisSheet<void>(
    context: context,
    builder: (sheet) {
      final colors = sheet.colors;
      return TestId(
        id,
        child: SolarisBottomSheet(
          content: Column(
            children: [
              SizedBox(
                height: 96,
                width: 180,
                child: Stack(
                  alignment: Alignment.center,
                  children: [
                    Positioned(left: 0, child: Avatar(name: me, size: 84)),
                    Positioned(
                      right: 0,
                      child: ChatAvatar(
                        name: user.username,
                        username: user.username,
                        photoVersion: user.photoVersion,
                        size: 84,
                      ),
                    ),
                    if (percent != null)
                      Container(
                        padding: const EdgeInsets.symmetric(
                          horizontal: SolarisSpacing.s2,
                          vertical: SolarisSpacing.s1,
                        ),
                        decoration: BoxDecoration(
                          color: colors.surface0,
                          borderRadius: BorderRadius.circular(
                            SolarisRadius.full,
                          ),
                          border: Border.all(
                            color: colors.warningText,
                            width: 2,
                          ),
                        ),
                        child: Text('$percent%', style: sheet.type.labelL),
                      ),
                  ],
                ),
              ),
              const SizedBox(height: SolarisSpacing.s3),
              Text(
                'DOUBLE FEATURE',
                style: sheet.type.monoS.copyWith(color: colors.warningText),
              ),
              const SizedBox(height: SolarisSpacing.s2),
              DisplayText(
                "You're matched with ${user.username}",
                style: sheet.type.displayM,
                textAlign: TextAlign.center,
              ),
              const SizedBox(height: SolarisSpacing.s2),
              Text(
                "You can message each other now, and you'll see what ${user.username} shares with matches.",
                textAlign: TextAlign.center,
                style: sheet.type.bodyM.copyWith(color: colors.textSecondary),
              ),
            ],
          ),
          actions: [
            Button(
              id: '$id.message',
              label: 'Message',
              icon: Symbols.chat_bubble_rounded,
              expand: true,
              onPressed: () {
                Navigator.of(sheet).pop();
                onMessage();
              },
            ),
            Button.secondary(
              id: '$id.visit',
              label: 'Visit cinema',
              icon: Symbols.theaters_rounded,
              expand: true,
              onPressed: () {
                Navigator.of(sheet).pop();
                unawaited(context.push(Paths.cinema(user.username)));
              },
            ),
          ],
        ),
      );
    },
  );
}

/// M-TWINS-02.not-enough-ratings-quick-rate: "Rate {n} more films to find your film twins",
/// the progress of the minimum (FR-09.2), and popular films to rate at once (FR-10.4). Every
/// rating asks the twins again ([onRated]).
class QuickRate extends StatefulWidget {
  const QuickRate({
    super.key,
    required this.id,
    required this.needed,
    required this.onRated,
  });

  final String id;
  final int needed;
  final VoidCallback onRated;

  @override
  State<QuickRate> createState() => _QuickRateState();
}

class _QuickRateState extends State<QuickRate> {
  List<api.RecommendedFilm>? _films;
  Object? _error;
  int? _rated;
  final Map<int, double> _mine = {};
  api.RecommendedFilm? _picked;
  bool _saving = false;
  bool _started = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_started) return;
    _started = true;
    unawaited(_load());
  }

  Future<void> _load() async {
    setState(() => _error = null);
    try {
      final answer = await AppScope.of(context).api.recommendations.forYou();
      if (!mounted) return;
      setState(() {
        _films = answer.films;
        _rated = answer.ratings;
      });
    } on Object catch (error) {
      if (mounted) setState(() => _error = error);
    }
  }

  Future<void> _rate(api.RecommendedFilm film, double stars) async {
    if (_saving) return;
    final before = _mine[film.id];
    setState(() {
      _saving = true;
      _mine[film.id] = stars;
    });
    try {
      await AppScope.of(context).api.profile.rate(
        filmId: film.id,
        body: api.RateRequest(stars: stars),
      );
      if (!mounted) return;
      if (before == null) setState(() => _rated = (_rated ?? 0) + 1);
      widget.onRated();
    } on Object catch (error) {
      if (!mounted) return;
      // The rating that is saved, or none.
      setState(() {
        if (before == null) {
          _mine.remove(film.id);
        } else {
          _mine[film.id] = before;
        }
      });
      showToast(
        context,
        failureText(error, "Couldn't save the rating. Try again."),
        kind: ToastKind.error,
      );
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final id = widget.id;
    final rated = _rated;
    final total = rated == null ? null : rated + widget.needed;
    final picked = _picked;
    final films = _films;
    return Column(
      children: [
        Expanded(
          child: ListView(
            padding: const EdgeInsets.all(SolarisSpacing.s4),
            children: [
              TestId(
                '$id.not-enough-ratings',
                child: Container(
                  padding: const EdgeInsets.all(SolarisSpacing.s4),
                  decoration: BoxDecoration(
                    color: colors.surface1,
                    borderRadius: BorderRadius.circular(SolarisRadius.l),
                  ),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        'FIND YOUR FILM TWIN',
                        style: context.type.monoS.copyWith(
                          color: colors.warningText,
                        ),
                      ),
                      const SizedBox(height: SolarisSpacing.s2),
                      DisplayText(
                        'Rate ${widget.needed} more ${widget.needed == 1 ? 'film' : 'films'} to find your film twins',
                        style: context.type.displayM,
                      ),
                      if (total != null && rated != null) ...[
                        const SizedBox(height: SolarisSpacing.s3),
                        Semantics(
                          label: '$rated of $total films rated',
                          excludeSemantics: true,
                          child: Row(
                            children: [
                              for (var step = 0; step < total; step++) ...[
                                if (step > 0) const SizedBox(width: 3),
                                Expanded(
                                  child: Container(
                                    height: 6,
                                    decoration: BoxDecoration(
                                      color: step < rated
                                          ? colors.warningText
                                          : colors.surface3,
                                      borderRadius: BorderRadius.circular(
                                        SolarisRadius.xs,
                                      ),
                                    ),
                                  ),
                                ),
                              ],
                            ],
                          ),
                        ),
                        const SizedBox(height: SolarisSpacing.s2),
                        Text(
                          '$rated / $total rated',
                          style: context.type.monoS.copyWith(
                            color: colors.textSecondary,
                          ),
                        ),
                      ],
                      const SizedBox(height: SolarisSpacing.s3),
                      Text(
                        'Twins are people whose ratings look like yours. Ratings also improve your recommendations.',
                        style: context.type.bodyM.copyWith(
                          color: colors.textSecondary,
                        ),
                      ),
                    ],
                  ),
                ),
              ),
              const SizedBox(height: SolarisSpacing.s4),
              if (_error case final error?)
                ErrorState(
                  id: '$id.films-error',
                  inline: true,
                  text: failureText(
                    error,
                    'Something went wrong. Please try again in a moment.',
                  ),
                  onRetry: () => unawaited(_load()),
                )
              else if (films == null)
                const Skeleton.row()
              else
                GridView.count(
                  crossAxisCount: 3,
                  shrinkWrap: true,
                  physics: const NeverScrollableScrollPhysics(),
                  mainAxisSpacing: SolarisSpacing.s3,
                  crossAxisSpacing: SolarisSpacing.s3,
                  childAspectRatio: 2 / 3,
                  children: [
                    for (final film in films)
                      TestId(
                        '$id.rate.${film.id}',
                        child: Semantics(
                          button: true,
                          selected: picked?.id == film.id,
                          label: _mine.containsKey(film.id)
                              ? 'Rate ${film.title}, rated ${ratingText(_mine[film.id]!)}'
                              : 'Rate ${film.title}',
                          excludeSemantics: true,
                          child: Stack(
                            fit: StackFit.expand,
                            children: [
                              IgnorePointer(
                                child: PosterCard(
                                  filmId: film.id,
                                  title: film.title,
                                  year: film.releaseYear,
                                  posterUrl: tmdbImage(
                                    film.posterPath,
                                    size: TmdbSize.w185,
                                  ),
                                  size: PosterSize.grid,
                                  watched: _mine.containsKey(film.id),
                                  myRating: _mine[film.id],
                                  titleOnPoster: true,
                                ),
                              ),
                              Material(
                                type: MaterialType.transparency,
                                shape: RoundedRectangleBorder(
                                  borderRadius: BorderRadius.circular(
                                    SolarisRadius.poster,
                                  ),
                                  side: picked?.id == film.id
                                      ? BorderSide(
                                          color: colors.accentText,
                                          width: 2,
                                        )
                                      : BorderSide.none,
                                ),
                                child: InkWell(
                                  onTap: () => setState(() => _picked = film),
                                ),
                              ),
                            ],
                          ),
                        ),
                      ),
                  ],
                ),
            ],
          ),
        ),
        if (picked != null)
          TestId(
            '$id.quick-rate',
            child: Container(
              width: double.infinity,
              padding: const EdgeInsets.all(SolarisSpacing.s4),
              decoration: BoxDecoration(
                color: colors.surface3,
                border: Border(top: BorderSide(color: colors.outlineSubtle)),
              ),
              child: SafeArea(
                top: false,
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Text('Rate ${picked.title}', style: context.type.titleM),
                    RatingInput(
                      id: '$id.quick-rate.stars',
                      value: _mine[picked.id],
                      size: RatingInputSize.quick,
                      showValue: false,
                      label: 'Your rating of ${picked.title}',
                      onChanged: _saving
                          ? null
                          : (stars) => unawaited(_rate(picked, stars)),
                    ),
                    Wrap(
                      crossAxisAlignment: WrapCrossAlignment.center,
                      children: [
                        Text(
                          "Tap a star twice for a half · haven't seen it? ",
                          style: context.type.bodyM.copyWith(
                            color: colors.textTertiary,
                          ),
                        ),
                        TextButton(
                          onPressed: () => setState(() => _picked = null),
                          child: const Text('Skip'),
                        ),
                      ],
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
