import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/test_id.dart';
import '../../design/design.dart';
import '../../safety/report_sheet.dart';
import '../../safety/safety_menu.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'night_manage.dart';
import 'night_screen.dart';
import 'parts.dart';

/// The streaming platforms of the winner in the user's country (FR-13.8): `null` while they
/// load or when the film page cannot be read.
mixin _Platforms<T extends StatefulWidget> on State<T> {
  List<api.PlatformDto>? platforms;
  String country = 'TR';
  int? _loadedFor;

  void loadPlatforms(api.ScreeningFilm? winner) {
    if (winner == null || _loadedFor == winner.id) return;
    _loadedFor = winner.id;
    final scope = AppScope.of(context);
    country = scope.session.me?.country ?? 'TR';
    // The night carries the platforms in my country (BG-SCR-07); while it has none (details
    // not stored yet, or the contract placeholder) the film page is read, which stores them.
    if (winner.platforms.isNotEmpty) {
      platforms = [
        for (final platform in winner.platforms) platformOf(platform),
      ];
      return;
    }
    unawaited(() async {
      try {
        final page = await scope.api.catalog.film(
          id: winner.id,
          country: country,
        );
        if (mounted) {
          setState(() => platforms = page.details?.platforms ?? const []);
        }
      } on Object {
        if (mounted) setState(() => platforms = const []);
      }
    }());
  }
}

/// M-NIGHT-05: the result of a Movie Night: the winner on the curtain, when it starts, where to
/// watch it and the countdown. Nobody said yes: the creator picks the film and the others wait
/// for them. An ended night stays in the history with its film.
class ResultScreen extends StatefulWidget {
  const ResultScreen({super.key, required this.page});

  final NightPage page;

  @override
  State<ResultScreen> createState() => _ResultScreenState();
}

class _ResultScreenState extends State<ResultScreen>
    with _Platforms<ResultScreen> {
  static const _id = ScreenIds.nightResult;

  int? _chosen;
  bool _picking = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    loadPlatforms(widget.page.night.winner);
  }

  @override
  void didUpdateWidget(ResultScreen old) {
    super.didUpdateWidget(old);
    loadPlatforms(widget.page.night.winner);
  }

  Future<void> _pick() async {
    final film = _chosen;
    if (film == null) return;
    setState(() => _picking = true);
    try {
      await AppScope.of(context).api.screenings.pickFilm(
        id: widget.page.night.id,
        body: api.CandidateInput(film: film),
      );
      if (!mounted) return;
      unawaited(_clearPickNotice());
      await widget.page.onChanged();
    } on DioException catch (error) {
      if (!mounted) return;
      if (ApiError.from(error).status != 404) {
        showToast(context, failureText(error), kind: ToastKind.error);
      }
      await widget.page.onChanged();
    } finally {
      if (mounted) setState(() => _picking = false);
    }
  }

  /// Marks this night's "Pick the film for your Movie Night" notice read once the film is
  /// picked: the notice asked for exactly this (RR-089, like match requests in UI-157).
  Future<void> _clearPickNotice() async {
    final scope = AppScope.of(context);
    final nightId = widget.page.night.id;
    try {
      final unread = await scope.api.notification.listNotifications(
        page: 1,
        unread: true,
      );
      for (final notice in unread.items) {
        if (notice.kind == api.NotificationKind.nightPickNeeded &&
            notice.targetId == nightId) {
          final center = scope.notifications;
          if (center != null) {
            await center.markRead(notice);
          } else {
            await scope.api.notification.markRead(id: notice.id);
          }
        }
      }
    } on Object {
      // The notice stays unread; opening it marks it read.
    }
  }

  @override
  Widget build(BuildContext context) {
    final night = widget.page.night;
    if (night.state == api.NightState.awaitingPick) {
      return night.me.canPick ? _pickScreen(context) : _waiting(context);
    }
    return _result(context);
  }

  List<Widget> _actions(api.MovieNight night) => [
    if (night.me.canReport)
      SafetyMenuButton(
        id: '$_id.more',
        target: ReportTarget.movieNight(
          id: night.id,
          subtitle: nightName(night),
        ),
      ),
  ];

  Widget _result(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final page = widget.page;
    final night = page.night;
    final winner = night.winner;
    final ended = night.state == api.NightState.ended;
    final length = runtime(winner?.runtimeMinutes);
    return SolarisScaffold(
      id: _id,
      appBar: SolarisAppBar(
        id: _id,
        title: nightName(night),
        subtitle: page.subtitle,
        actions: _actions(night),
      ),
      onRefresh: page.onChanged,
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          _Curtain(
            id: '$_id.winner',
            film: winner,
            eyebrow: ended ? 'Movie Night · Ended' : winnerEyebrow(night),
            curtains: true,
          ),
          const SizedBox(height: SolarisSpacing.s4),
          Text(
            [dayTime(night.startsAt), ?length].join(' · '),
            textAlign: TextAlign.center,
            style: type.bodyL.copyWith(color: colors.textSecondary),
          ),
          if (night.timeChanged && !ended) ...[
            const SizedBox(height: SolarisSpacing.s3),
            SolarisBanner.inline(
              id: '$_id.time-changed',
              tone: BannerTone.warning,
              icon: Symbols.update_rounded,
              title: 'Time changed',
              text: 'It starts ${dayTime(night.startsAt)}.',
            ),
          ],
          if (!night.me.participant && !ended) ...[
            const SizedBox(height: SolarisSpacing.s3),
            SolarisBanner.inline(
              id: '$_id.not-joined',
              tone: BannerTone.info,
              title: "You didn't join this Movie Night",
              text:
                  'Joining closed with the vote on ${weekdayTime(night.votingDeadline)}.',
            ),
          ],
          const SizedBox(height: SolarisSpacing.s5),
          if (winner != null && !ended)
            platforms == null
                ? const Skeleton(height: 64)
                : PlatformChips(
                    id: '$_id.where-to-watch',
                    platforms: platforms!,
                    country: country,
                  ),
          const SizedBox(height: SolarisSpacing.s4),
          if (!ended)
            Button.primary(
              id: '$_id.countdown',
              label: 'Countdown',
              icon: Symbols.timer_rounded,
              expand: true,
              onPressed: () => context.push(Paths.nightCountdown(night.id)),
            ),
          const SizedBox(height: SolarisSpacing.s2),
          Button.secondary(
            id: '$_id.room',
            label: page.room == null
                ? 'Open the room'
                : 'Open ${page.room!.label}',
            icon: Symbols.forum_rounded,
            expand: true,
            onPressed: () => openWithBack(context, Paths.room(night.room)),
          ),
          const SizedBox(height: SolarisSpacing.s6),
          SectionTitle(
            ended ? 'Watched' : 'Going',
            aside: count(night.participantCount, 'participant'),
          ),
          PeopleWrap(
            id: '$_id.people',
            users: night.participants,
            creatorId: night.createdBy?.id,
            voted: night.finishedVoterIds.toSet(),
          ),
          NightManage(id: _id, page: page),
        ],
      ),
    );
  }

  Widget _pickScreen(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final night = widget.page.night;
    api.Candidate? chosen;
    for (final c in night.candidates) {
      if (c.film.id == _chosen) chosen = c;
    }
    return SolarisScaffold(
      id: _id,
      appBar: SolarisAppBar(id: _id, title: 'Pick the film'),
      bottomAction: Button.primary(
        id: '$_id.pick-confirm',
        label: chosen == null ? 'Pick a film' : 'Pick ${chosen.film.title}',
        loading: _picking,
        expand: true,
        onPressed: chosen == null ? null : () => unawaited(_pick()),
      ),
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Semantics(
            header: true,
            child: DisplayText('No film got a yes', style: type.displayM),
          ),
          const SizedBox(height: SolarisSpacing.s2),
          Text(
            "As the creator, you pick tonight's film. Everyone gets notified.",
            style: type.bodyL.copyWith(color: colors.textSecondary),
          ),
          const SizedBox(height: SolarisSpacing.s4),
          Semantics(
            label: 'Pick the film',
            child: Column(
              children: [
                for (final c in night.candidates)
                  _PickRow(
                    id: '$_id.pick-${c.film.id}',
                    candidate: c,
                    selected: c.film.id == _chosen,
                    onTap: () => setState(() => _chosen = c.film.id),
                  ),
              ],
            ),
          ),
          NightManage(id: _id, page: widget.page),
        ],
      ),
    );
  }

  Widget _waiting(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final night = widget.page.night;
    final creator = creatorName(night);
    return SolarisScaffold(
      id: _id,
      appBar: SolarisAppBar(
        id: _id,
        title: nightName(night),
        subtitle: widget.page.subtitle,
        actions: _actions(night),
      ),
      onRefresh: widget.page.onChanged,
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          SolarisBanner.inline(
            id: '$_id.waiting',
            tone: BannerTone.info,
            icon: Symbols.hourglass_top_rounded,
            title: 'Waiting for $creator to pick',
            text: 'Nobody said yes. $creator picks the film.',
          ),
          const SizedBox(height: SolarisSpacing.s5),
          SectionTitle(
            'Candidates',
            aside: '${night.candidates.length} of $maxCandidates',
          ),
          for (final c in night.candidates)
            CandidateTile(
              id: '$_id.candidate-${c.film.id}',
              candidate: c,
              trailing: night.me.participant
                  ? MyVotePill(title: c.film.title, vote: c.myVote)
                  : null,
            ),
          const SizedBox(height: SolarisSpacing.s4),
          Text(
            'Starts ${dayTime(night.startsAt)}',
            style: type.bodyM.copyWith(color: colors.textTertiary),
          ),
          NightManage(id: _id, page: widget.page),
        ],
      ),
    );
  }
}

class _PickRow extends StatelessWidget {
  const _PickRow({
    required this.id,
    required this.candidate,
    required this.selected,
    required this.onTap,
  });

  final String id;
  final api.Candidate candidate;
  final bool selected;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final film = candidate.film;
    final source = sourceOf(candidate);
    return TestId(
      id,
      child: Semantics(
        inMutuallyExclusiveGroup: true,
        checked: selected,
        label: film.title,
        excludeSemantics: true,
        child: Material(
          color: selected ? colors.surface2 : Colors.transparent,
          borderRadius: BorderRadius.circular(SolarisRadius.m),
          child: InkWell(
            borderRadius: BorderRadius.circular(SolarisRadius.m),
            onTap: onTap,
            child: Padding(
              padding: const EdgeInsets.all(SolarisSpacing.s2),
              child: Row(
                children: [
                  Icon(
                    selected
                        ? Symbols.radio_button_checked_rounded
                        : Symbols.radio_button_unchecked_rounded,
                    color: selected ? colors.accentText : colors.textTertiary,
                  ),
                  const SizedBox(width: SolarisSpacing.s3),
                  PosterImage(
                    posterUrl: tmdbImage(film.posterPath, size: TmdbSize.w92),
                    width: 40,
                  ),
                  const SizedBox(width: SolarisSpacing.s3),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          film.title,
                          style: type.titleM.copyWith(
                            color: colors.textPrimary,
                          ),
                        ),
                        Text(
                          source.username == null
                              ? source.text
                              : '${source.text} @${source.username}',
                          style: type.bodyM.copyWith(
                            color: colors.textTertiary,
                          ),
                        ),
                      ],
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// The winner between the open curtains (M-NIGHT-05), or without them the film that plays
/// (M-NIGHT-07): its poster, the eyebrow and the title (a link to the film).
class _Curtain extends StatelessWidget {
  const _Curtain({
    required this.id,
    required this.film,
    required this.eyebrow,
    this.curtains = false,
  });

  final String id;
  final api.ScreeningFilm? film;
  final String eyebrow;
  final bool curtains;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final winner = film;
    return TestId(
      id,
      child: Column(
        children: [
          if (winner != null) ...[
            if (curtains) const SizedBox(height: SolarisSpacing.s2 + 12),
            _OpenCurtains(
              shown: curtains,
              child: FilmLink(
                filmId: winner.id,
                title: winner.title,
                child: PosterImage(
                  posterUrl: tmdbImage(winner.posterPath, size: TmdbSize.w342),
                  width: curtains ? _OpenCurtains.posterWidth : 150,
                ),
              ),
            ),
            if (curtains) const SizedBox(height: 12),
          ],
          SizedBox(height: curtains ? SolarisSpacing.s2 : SolarisSpacing.s4),
          Text(
            eyebrow.toUpperCase(),
            semanticsLabel: eyebrow,
            textAlign: TextAlign.center,
            style: type.monoS.copyWith(
              color: colors.accentText,
              fontWeight: FontWeight.w600,
            ),
          ),
          const SizedBox(height: SolarisSpacing.s1),
          if (winner != null)
            FilmLink(
              filmId: winner.id,
              title: winner.title,
              child: DisplayText(
                winner.title,
                style: type.displayL,
                textAlign: TextAlign.center,
              ),
            ),
        ],
      ),
    );
  }
}

/// The curtains beside the winner's poster, from its edges to the screen's. They part when the
/// result opens (600 ms, emphasized); with reduced motion they are open at once.
class _OpenCurtains extends StatelessWidget {
  const _OpenCurtains({required this.shown, required this.child});

  static const double posterWidth = 200;

  /// How far an open curtain covers the poster, and stands out above and below it.
  static const double _over = 20;
  static const double _out = 12;

  final bool shown;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    if (!shown) return child;
    final side = (MediaQuery.sizeOf(context).width - posterWidth) / 2;
    return TweenAnimationBuilder<double>(
      tween: Tween(begin: 0, end: 1),
      duration: MediaQuery.disableAnimationsOf(context)
          ? Duration.zero
          : SolarisMotion.reveal,
      curve: SolarisMotion.emphasized,
      child: child,
      builder: (context, open, poster) {
        final width = side + _over + (posterWidth / 2 - _over) * (1 - open);
        Widget curtain({required bool left}) => Positioned(
          top: -_out,
          bottom: -_out,
          left: left ? -side : null,
          right: left ? null : -side,
          width: width,
          child: IgnorePointer(
            child: ExcludeSemantics(
              child: CustomPaint(
                painter: _CurtainPainter(
                  left: left,
                  fold: context.colors.accentFill,
                  shade: context.colors.surface0,
                ),
              ),
            ),
          ),
        );
        return SizedBox(
          width: posterWidth,
          child: Stack(
            clipBehavior: Clip.none,
            children: [poster!, curtain(left: true), curtain(left: false)],
          ),
        );
      },
    );
  }
}

/// One curtain: folds of 22 dp in four shades of [fold], with the lower inner corner drawn back.
class _CurtainPainter extends CustomPainter {
  const _CurtainPainter({
    required this.left,
    required this.fold,
    required this.shade,
  });

  final bool left;
  final Color fold;
  final Color shade;

  /// The folds from the outer edge: how wide, and how much of [shade] is over the red.
  static const _folds = [(6.0, 0.55), (7.0, 0.16), (3.0, 0.0), (6.0, 0.36)];

  @override
  void paint(Canvas canvas, Size size) {
    if (!left) {
      canvas
        ..translate(size.width, 0)
        ..scale(-1, 1);
    }
    final cloth = RRect.fromRectAndCorners(
      Offset.zero & size,
      bottomRight: const Radius.circular(40),
    );
    canvas
      ..drawShadow(Path()..addRRect(cloth), shade, 8, false)
      ..clipRRect(cloth);
    var x = 0.0;
    while (x < size.width) {
      for (final (width, dark) in _folds) {
        canvas.drawRect(
          Rect.fromLTWH(x, 0, width, size.height),
          Paint()..color = Color.lerp(fold, shade, dark)!,
        );
        x += width;
      }
    }
  }

  @override
  bool shouldRepaint(_CurtainPainter old) =>
      old.left != left || old.fold != fold || old.shade != shade;
}

/// M-NIGHT-06: the film leader counting down to the start; "Everyone presses play at 21:00".
class CountdownScreen extends StatefulWidget {
  const CountdownScreen({super.key, required this.page});

  final NightPage page;

  @override
  State<CountdownScreen> createState() => _CountdownScreenState();
}

class _CountdownScreenState extends State<CountdownScreen>
    with _Platforms<CountdownScreen> {
  static const _id = ScreenIds.nightCountdown;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    loadPlatforms(widget.page.night.winner);
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final night = widget.page.night;
    final title = night.winner?.title ?? nightName(night);
    final platform = platforms == null || platforms!.isEmpty
        ? null
        : platforms!.first.name;
    return SolarisScaffold(
      id: _id,
      appBar: SolarisAppBar(
        id: _id,
        title: nightName(night),
        subtitle: widget.page.subtitle,
      ),
      body: Column(
        children: [
          const SizedBox(height: SolarisSpacing.s6),
          Text(
            '$title · starts ${weekdayTime(night.startsAt)}'.toUpperCase(),
            textAlign: TextAlign.center,
            style: type.monoS.copyWith(
              color: colors.accentText,
              fontWeight: FontWeight.w600,
            ),
          ),
          const SizedBox(height: SolarisSpacing.s6),
          Countdown(
            id: '$_id.countdown',
            target: night.startsAt,
            kind: CountdownKind.large,
            onDone: () => unawaited(widget.page.onChanged()),
          ),
          const SizedBox(height: SolarisSpacing.s6),
          Text(
            platform == null
                ? 'Open the film and pause on the first frame. Everyone presses play at ${clock(night.startsAt)}.'
                : 'Open $platform and pause on the first frame. Everyone presses play at ${clock(night.startsAt)}.',
            textAlign: TextAlign.center,
            style: type.bodyL.copyWith(color: colors.textSecondary),
          ),
          const SizedBox(height: SolarisSpacing.s6),
          if (platforms != null && platforms!.isNotEmpty)
            PlatformChips(
              id: '$_id.where-to-watch',
              platforms: platforms!,
              country: country,
            ),
        ],
      ),
    );
  }
}

/// M-NIGHT-07: the night is playing: the film, since when, where to watch it, and the room's
/// chat, which is the live chat.
class LiveNightScreen extends StatefulWidget {
  const LiveNightScreen({super.key, required this.page});

  final NightPage page;

  @override
  State<LiveNightScreen> createState() => _LiveNightScreenState();
}

class _LiveNightScreenState extends State<LiveNightScreen>
    with _Platforms<LiveNightScreen> {
  static const _id = ScreenIds.liveNight;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    loadPlatforms(widget.page.night.winner);
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final page = widget.page;
    final night = page.night;
    final minutes = page.now.difference(night.startsAt).inMinutes;
    return SolarisScaffold(
      id: _id,
      appBar: SolarisAppBar(
        id: _id,
        title: nightName(night),
        subtitle: page.subtitle,
      ),
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          _Curtain(id: '$_id.film', film: night.winner, eyebrow: 'Now playing'),
          const SizedBox(height: SolarisSpacing.s3),
          Text(
            'Started ${clock(night.startsAt)} · ${minutes < 1 ? 'just now' : '$minutes min in'}',
            textAlign: TextAlign.center,
            style: type.bodyL.copyWith(color: colors.textSecondary),
          ),
          const SizedBox(height: SolarisSpacing.s1),
          Text(
            'Press play together, chat in the room.',
            textAlign: TextAlign.center,
            style: type.bodyM.copyWith(color: colors.textTertiary),
          ),
          const SizedBox(height: SolarisSpacing.s5),
          if (platforms != null && platforms!.isNotEmpty) ...[
            PlatformChips(
              id: '$_id.where-to-watch',
              platforms: platforms!,
              country: country,
            ),
            const SizedBox(height: SolarisSpacing.s4),
          ],
          if (night.me.participant)
            Button.primary(
              id: '$_id.room',
              label: 'Join the night',
              icon: Symbols.play_arrow_rounded,
              expand: true,
              onPressed: () => openWithBack(context, Paths.room(night.room)),
            )
          else ...[
            // Someone who did not join watches from the room (M-NIGHT-08.too-late-to-join,
            // RR-082): no primary Join.
            SolarisBanner.inline(
              id: '$_id.not-joined',
              tone: BannerTone.info,
              title: "You didn't join this Movie Night",
              text:
                  'Joining closed with the vote on ${weekdayTime(night.votingDeadline)}.',
            ),
            const SizedBox(height: SolarisSpacing.s3),
            Button.secondary(
              id: '$_id.room',
              label: 'Open the room',
              icon: Symbols.forum_rounded,
              expand: true,
              onPressed: () => openWithBack(context, Paths.room(night.room)),
            ),
          ],
          const SizedBox(height: SolarisSpacing.s6),
          SectionTitle(
            'Watching',
            aside: count(night.participantCount, 'participant'),
          ),
          PeopleWrap(
            id: '$_id.people',
            users: night.participants,
            creatorId: night.createdBy?.id,
            voted: night.finishedVoterIds.toSet(),
          ),
        ],
      ),
    );
  }
}
