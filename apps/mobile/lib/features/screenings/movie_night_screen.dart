import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/catalog/models/platform_dto.dart';
import '../../api/generated/screenings/models/cancel_input.dart';
import '../../api/generated/screenings/models/candidate.dart';
import '../../api/generated/screenings/models/candidate_input.dart';
import '../../api/generated/screenings/models/candidate_source.dart';
import '../../api/generated/screenings/models/movie_night.dart';
import '../../api/generated/screenings/models/night_cancel_reason.dart';
import '../../api/generated/screenings/models/night_state.dart';
import '../../api/generated/screenings/models/night_time_change.dart';
import '../../api/generated/screenings/models/screening_film.dart';
import '../../app/app_scope.dart';
import '../../app/live_updates.dart';
import '../../app/screen_ids.dart';
import '../../core/live/live_connection.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'create_rules.dart';
import 'date_time_field.dart';
import 'screenings_parts.dart';
import '../safety/report_sheet.dart';
import '../safety/safety_menu.dart';

const _cancelReasons = {
  NightCancelReason.creator: 'Cancelled by its creator.',
  NightCancelReason.roomModerator: 'Cancelled by a room moderator.',
  NightCancelReason.noParticipants: 'Cancelled: every participant left.',
  NightCancelReason.noFilm: 'Cancelled: no film was picked before the start.',
  NightCancelReason.roomClosed: 'Cancelled: the room was closed.',
  NightCancelReason.moderation: 'Removed by a moderator.',
};

/// A Movie Night (T-13): the detail while voting is open (M-NIGHT-03), the pick when nobody
/// said yes and the result with the countdown once a film is chosen (M-NIGHT-05).
class MovieNightScreen extends StatefulWidget {
  const MovieNightScreen({super.key, required this.id});

  final String id;

  @override
  State<MovieNightScreen> createState() => _MovieNightScreenState();
}

class _MovieNightScreenState extends State<MovieNightScreen> with LiveUpdates {
  MovieNight? _night;
  bool _missing = false;
  String? _error;
  ScreeningFilm? _chosen;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_night == null && !_missing) _load();
  }

  /// J3: the room says this night changed; reload it.
  @override
  void onLiveFrame(LiveFrame frame) {
    if (frame.type == 'screenings.night_updated' &&
        frame.object?['id'] == widget.id) {
      _load();
    }
  }

  /// The connection opened again: a frame may have been missed.
  @override
  void onLiveResync() => _load();

  Future<void> _load() async {
    try {
      final night = await AppScope.of(context).api.screenings
          .movieNight(id: widget.id);
      if (mounted) setState(() => _night = night);
    } catch (error) {
      if (!mounted) return;
      setState(() {
        if (isNotFound(error)) {
          _missing = true;
        } else {
          _error = messageOf(error);
        }
      });
    }
  }

  /// Runs [call] and reloads the night; a refusal shows its reason.
  Future<void> _act(Future<void> Function() call) async {
    setState(() => _error = null);
    try {
      await call();
      await _load();
    } catch (error) {
      if (mounted) setState(() => _error = messageOf(error));
    }
  }

  @override
  Widget build(BuildContext context) {
    final night = _night;
    if (_missing) {
      return _Bare(
        id: ScreenIds.movieNight,
        text: 'This Movie Night is not available.',
      );
    }
    if (night == null) {
      return _Bare(id: ScreenIds.movieNight, text: _error ?? 'Loading…');
    }
    final decided = const {
      NightState.awaitingPick,
      NightState.scheduled,
      NightState.live,
      NightState.ended,
    }.contains(night.state);
    final id = decided ? ScreenIds.nightResult : ScreenIds.movieNight;
    return TestId(
      id,
      child: Scaffold(
        appBar: AppBar(
          title: const Text('Movie Night'),
          actions: [
            // Report only, for members who do not manage it: never on one's own, also once
            // it is closed and nobody manages it (FR-02.11).
            if (night.me.canReport && !night.me.canManage)
              SafetyMenuButton(
                id: '${ScreenIds.movieNight}.more',
                target: ReportTarget.movieNight(
                  id: night.id,
                  // An untitled night is told apart by its start (#211 review).
                  subtitle:
                      night.title ?? 'Movie Night, ${when(night.startsAt)}',
                ),
              ),
          ],
        ),
        body: ListView(
          padding: const EdgeInsets.all(SolarisSpacing.s4),
          children: [
            _header(context, night),
            if (night.cancelled != null) ...[
              const SizedBox(height: SolarisSpacing.s3),
              Text(_cancelReasons[night.cancelled]!),
            ],
            ErrorText(_error),
            if (night.state == NightState.voting) ..._voting(context, night),
            if (night.state == NightState.awaitingPick)
              ..._pick(context, night),
            if (night.winner != null &&
                night.state != NightState.awaitingPick &&
                night.state != NightState.cancelled)
              _Result(night: night, winner: night.winner!),
            const SizedBox(height: SolarisSpacing.s4),
            ..._people(context, night),
            ..._manage(context, night),
          ],
        ),
      ),
    );
  }

  Widget _header(BuildContext context, MovieNight night) {
    final text = Theme.of(context).textTheme;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(night.title ?? 'Movie Night', style: text.headlineSmall),
        Text('Starts ${when(night.startsAt)}', style: text.bodyMedium),
        if (night.timeChanged)
          Text(
            'Time changed',
            style: TextStyle(color: context.palette.warningText),
          ),
      ],
    );
  }

  List<Widget> _voting(BuildContext context, MovieNight night) {
    final left = timeLeft(night.votingDeadline, screeningsClock());
    final open = left != null;
    final mayVote = open && night.me.participant;
    final api = AppScope.of(context).api.screenings;
    return [
      const SizedBox(height: SolarisSpacing.s3),
      Text(
        open
            ? '${night.finishedVoters} of ${night.participantCount} voted · voting closes in $left'
            : 'Voting has closed.',
      ),
      for (final candidate in night.candidates) _CandidateTile(candidate),
      if (mayVote)
        Wrap(
          spacing: SolarisSpacing.s2,
          children: [
            TestId(
              '${ScreenIds.movieNight}.vote',
              child: FilledButton.icon(
                onPressed: () async {
                  await context.push('/movie-nights/${night.id}/vote');
                  await _load();
                },
                icon: const Icon(Icons.swipe),
                label: const Text('Vote'),
              ),
            ),
            TestId(
              '${ScreenIds.movieNight}.add-film',
              child: OutlinedButton(
                onPressed: () async {
                  final film = await pickFilm(
                    context,
                    id: '${ScreenIds.movieNight}.add-film-sheet',
                  );
                  if (film == null) return;
                  await _act(
                    () => api.addCandidate(
                      id: night.id,
                      body: CandidateInput(film: film.id),
                    ),
                  );
                },
                child: const Text('Add a film'),
              ),
            ),
          ],
        ),
    ];
  }

  List<Widget> _pick(BuildContext context, MovieNight night) {
    final creator = night.createdBy?.username ?? night.createdByName;
    final chosen = _chosen;
    final api = AppScope.of(context).api.screenings;
    return [
      const SizedBox(height: SolarisSpacing.s3),
      Text('Nobody said yes. $creator picks the film.'),
      if (night.me.canPick) ...[
        RadioGroup<int>(
          groupValue: chosen?.id,
          onChanged: (id) => setState(
            () => _chosen = night.candidates
                .map((c) => c.film)
                .firstWhere((film) => film.id == id),
          ),
          child: Column(
            children: [
              for (final candidate in night.candidates)
                TestId(
                  '${ScreenIds.nightResult}.pick-${candidate.film.id}',
                  child: RadioListTile<int>(
                    value: candidate.film.id,
                    title: Text(candidate.film.title),
                    subtitle: Text(
                      filmFacts(
                        candidate.film.releaseYear,
                        candidate.film.runtimeMinutes,
                      ),
                    ),
                  ),
                ),
            ],
          ),
        ),
        TestId(
          '${ScreenIds.nightResult}.pick-confirm',
          child: FilledButton(
            onPressed: chosen == null
                ? null
                : () => _act(
                    () => api.pickFilm(
                      id: night.id,
                      body: CandidateInput(film: chosen.id),
                    ),
                  ),
            child: Text(
              chosen == null ? 'Pick a film' : 'Pick ${chosen.title}',
            ),
          ),
        ),
      ],
    ];
  }

  List<Widget> _people(BuildContext context, MovieNight night) {
    final open =
        night.state == NightState.voting &&
        timeLeft(night.votingDeadline, screeningsClock()) != null;
    final api = AppScope.of(context).api.screenings;
    final count = night.participantCount;
    return [
      Text(
        count == 1 ? '1 participant' : '$count participants',
        style: Theme.of(context).textTheme.titleSmall,
      ),
      Wrap(
        spacing: SolarisSpacing.s2,
        children: [for (final user in night.participants) UserChip(user)],
      ),
      if (open && !night.me.participant)
        TestId(
          '${ScreenIds.movieNight}.join',
          child: FilledButton(
            onPressed: () => _act(() => api.joinNight(id: night.id)),
            child: const Text('Join'),
          ),
        ),
      if (open && night.me.participant)
        TestId(
          '${ScreenIds.movieNight}.leave',
          child: OutlinedButton(
            onPressed: () async {
              if (count == 1 &&
                  !await confirm(
                    context,
                    id: '${ScreenIds.movieNight}.leave-dialog',
                    title: 'Leave this Movie Night?',
                    text: "You're the last one, so it will be cancelled.",
                    action: 'Leave',
                  )) {
                return;
              }
              await _act(() => api.leaveNight(id: night.id));
            },
            child: const Text('Leave'),
          ),
        ),
    ];
  }

  List<Widget> _manage(BuildContext context, MovieNight night) {
    final changeable = const {
      NightState.voting,
      NightState.awaitingPick,
      NightState.scheduled,
    }.contains(night.state);
    if (!night.me.canManage || !changeable) return const [];
    final api = AppScope.of(context).api.screenings;
    return [
      const Divider(height: SolarisSpacing.s8),
      TestId(
        '${ScreenIds.movieNight}.change-time',
        child: OutlinedButton(
          onPressed: () async {
            final changed = await showModalBottomSheet<MovieNight>(
              context: context,
              isScrollControlled: true,
              builder: (_) =>
                  _ChangeTimeSheet(night: night, scope: AppScope.of(context)),
            );
            if (changed != null && mounted) setState(() => _night = changed);
          },
          child: const Text('Change time'),
        ),
      ),
      const SizedBox(height: SolarisSpacing.s2),
      TestId(
        '${ScreenIds.movieNight}.cancel',
        child: OutlinedButton(
          style: OutlinedButton.styleFrom(
            foregroundColor: context.palette.dangerText,
          ),
          onPressed: () async {
            if (!await confirm(
              context,
              id: '${ScreenIds.movieNight}.cancel-dialog',
              title: 'Cancel this Movie Night?',
              text: 'Participants will be told.',
              action: 'Cancel night',
            )) {
              return;
            }
            setState(() => _error = null);
            try {
              final cancelled = await api.cancelNight(
                id: night.id,
                body: const CancelInput(),
              );
              if (mounted) setState(() => _night = cancelled);
            } catch (error) {
              if (mounted) setState(() => _error = messageOf(error));
            }
          },
          child: const Text('Cancel night'),
        ),
      ),
    ];
  }
}

class _CandidateTile extends StatelessWidget {
  const _CandidateTile(this.candidate);

  final Candidate candidate;

  @override
  Widget build(BuildContext context) {
    final film = candidate.film;
    final source = candidate.source == CandidateSource.suggested
        ? 'Suggested for the group'
        : 'Added by ${candidate.addedBy?.username ?? candidate.addedByName ?? 'a participant'}';
    final vote = candidate.myVote;
    return TestId(
      '${ScreenIds.movieNight}.candidate-${film.id}',
      child: ListTile(
        contentPadding: EdgeInsets.zero,
        leading: Poster(
          title: film.title,
          path: film.posterPath,
          width: SolarisSpacing.s10,
        ),
        title: Text(film.title),
        subtitle: Text(
          '${filmFacts(film.releaseYear, film.runtimeMinutes)}\n$source',
        ),
        isThreeLine: true,
        trailing: vote == null
            ? null
            : Icon(
                vote ? Icons.check_circle : Icons.cancel,
                semanticLabel: vote ? 'You said yes' : 'You said no',
                color: vote
                    ? context.palette.successText
                    : context.palette.warningText,
              ),
      ),
    );
  }
}

/// FR-13.8, FR-13.9: the winner, the countdown and where to watch it.
class _Result extends StatefulWidget {
  const _Result({required this.night, required this.winner});

  final MovieNight night;
  final ScreeningFilm winner;

  @override
  State<_Result> createState() => _ResultState();
}

class _ResultState extends State<_Result> {
  List<PlatformDto> _platforms = const [];

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    AppScope.of(context).api.catalog
        .film(id: widget.winner.id)
        .then((page) {
          if (mounted) {
            setState(() => _platforms = page.details?.platforms ?? const []);
          }
        })
        .catchError((Object _) {});
  }

  @override
  Widget build(BuildContext context) {
    final night = widget.night;
    final winner = widget.winner;
    final text = Theme.of(context).textTheme;
    final left = timeLeft(night.startsAt, screeningsClock());
    return Padding(
      padding: const EdgeInsets.only(top: SolarisSpacing.s4),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Poster(
            title: winner.title,
            path: winner.posterPath,
            width: SolarisSize.posterMWidth,
          ),
          const SizedBox(width: SolarisSpacing.s4),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  night.state == NightState.ended
                      ? 'WATCHED'
                      : 'THE VOTES ARE IN',
                  style: text.labelSmall,
                ),
                Text(winner.title, style: text.titleLarge),
                Text(filmFacts(winner.releaseYear, winner.runtimeMinutes)),
                if (night.state == NightState.scheduled && left != null)
                  Semantics(
                    label: 'Starts in $left',
                    child: Text('Starts in $left', style: text.titleMedium),
                  ),
                if (night.state == NightState.live)
                  Text(
                    'Now playing',
                    style: text.titleMedium?.copyWith(
                      color: context.palette.accentText,
                    ),
                  ),
                if (night.state == NightState.ended) const Text('Ended'),
                if (night.state != NightState.ended && _platforms.isNotEmpty)
                  Wrap(
                    spacing: SolarisSpacing.s2,
                    children: [
                      for (final platform in _platforms)
                        TestId(
                          '${ScreenIds.nightResult}.platform-${platform.key.replaceAll('_', '-')}',
                          child: OutlinedButton.icon(
                            onPressed: () =>
                                openLink(context, platform.searchUrl),
                            icon: const Icon(Icons.open_in_new, size: 16),
                            label: Text(platform.name),
                          ),
                        ),
                    ],
                  ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

/// A screen with only a line of text (loading, not available).
class _Bare extends StatelessWidget {
  const _Bare({required this.id, required this.text});

  final String id;
  final String text;

  @override
  Widget build(BuildContext context) => TestId(
    id,
    child: Scaffold(
      appBar: AppBar(),
      body: Center(child: Text(text)),
    ),
  );
}

/// N6: the creator or a room moderator moves the start (and, while voting is open, the
/// deadline). The sheet answers the changed night.
class _ChangeTimeSheet extends StatefulWidget {
  const _ChangeTimeSheet({required this.night, required this.scope});

  final MovieNight night;
  final AppScope scope;

  @override
  State<_ChangeTimeSheet> createState() => _ChangeTimeSheetState();
}

class _ChangeTimeSheetState extends State<_ChangeTimeSheet> {
  late DateTime _start = widget.night.startsAt;
  late DateTime _deadline = widget.night.votingDeadline;
  String? _error;

  bool get _voting => widget.night.state == NightState.voting;

  Future<void> _save() async {
    final problem = nightTimesProblem(
      start: _start,
      deadline: _voting ? _deadline : null,
      now: screeningsClock(),
    );
    if (problem != null) {
      setState(() => _error = problem);
      return;
    }
    try {
      final changed = await widget.scope.api.screenings.changeNightTime(
        id: widget.night.id,
        body: NightTimeChange(
          startsAt: _start.toUtc(),
          votingDeadline: _voting ? _deadline.toUtc() : null,
        ),
      );
      if (mounted) Navigator.of(context).pop(changed);
    } catch (error) {
      if (mounted) setState(() => _error = messageOf(error));
    }
  }

  @override
  Widget build(BuildContext context) {
    const id = '${ScreenIds.movieNight}.change-time-sheet';
    return TestId(
      id,
      child: Padding(
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            DateTimeField(
              id: '$id.starts',
              label: 'Film starts',
              value: _start,
              onChanged: (value) => setState(() => _start = value),
            ),
            if (_voting) ...[
              const SizedBox(height: SolarisSpacing.s3),
              DateTimeField(
                id: '$id.deadline',
                label: 'Voting closes',
                value: _deadline,
                onChanged: (value) => setState(() => _deadline = value),
              ),
            ],
            ErrorText(_error),
            const SizedBox(height: SolarisSpacing.s3),
            TestId(
              '$id.save',
              child: FilledButton(
                onPressed: _save,
                child: const Text('Save time'),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
