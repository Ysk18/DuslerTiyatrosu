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
import '../../design/design.dart';
import '../../safety/report_sheet.dart';
import '../../safety/safety_menu.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'date_time_fields.dart';
import 'film_sheet.dart';
import 'night_screen.dart';
import 'parts.dart';

const _id = ScreenIds.movieNight;

/// M-NIGHT-03: a Movie Night while it is voting, or cancelled: the programme (when voting
/// closes, when the film starts, the time left to vote), the participants with Join / Leave,
/// the candidates with where they came from and my vote, Add a film and Start voting. The
/// creator and room moderators change the times and cancel; others report it.
class NightDetail extends StatefulWidget {
  const NightDetail({super.key, required this.page});

  final NightPage page;

  @override
  State<NightDetail> createState() => _NightDetailState();
}

class _NightDetailState extends State<NightDetail> {
  String? _busy;
  DateTime? _retryAt;

  api.MovieNight get _night => widget.page.night;

  /// Runs [action] with its button busy; [what] null (a sheet with its own busy button) leaves
  /// the screen's buttons as they are.
  Future<void> _run(String? what, Future<void> Function() action) async {
    if (what != null) setState(() => _busy = what);
    try {
      await action();
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      if (failure.status == 404) {
        await widget.page.onChanged();
      } else if (failure.status == 429) {
        setState(() => _retryAt = retryAt(error));
      } else {
        showToast(context, failureText(error), kind: ToastKind.error);
        await widget.page.onChanged();
      }
    } finally {
      if (mounted && what != null) setState(() => _busy = null);
    }
  }

  Future<void> _join() => _run('join', () async {
    await AppScope.of(context).api.screenings.joinNight(id: _night.id);
    await widget.page.onChanged();
  });

  Future<void> _leave() async {
    final last = _night.participantCount <= 1;
    final sure = await showConfirmation(
      context,
      id: '$_id.leave-dialog',
      title: 'Leave this Movie Night?',
      text: last
          ? "You're the last participant, so the Movie Night will be cancelled."
          : 'You can join again until voting closes.',
      confirmLabel: last ? 'Leave and cancel' : 'Leave',
      cancelLabel: 'Stay',
    );
    if (!sure || !mounted) return;
    await _run('leave', () async {
      await AppScope.of(context).api.screenings.leaveNight(id: _night.id);
      await widget.page.onChanged();
    });
  }

  Future<void> _cancel() async {
    final scope = AppScope.of(context);
    // Only the creator may leave a note (BG-SCR-06); a room moderator sends `{}`.
    final creator =
        _night.createdBy != null &&
        _night.createdBy?.id == scope.session.me?.id;
    await _run(null, () async {
      final night = await showCancelSheet<api.MovieNight>(
        context,
        id: '$_id.cancel-dialog',
        title: 'Cancel this Movie Night?',
        text: 'Participants will be told.',
        confirmLabel: 'Cancel night',
        withNote: creator,
        send: (body) =>
            scope.api.screenings.cancelNight(id: _night.id, body: body),
      );
      if (night != null) await widget.page.onChanged(night);
    });
  }

  Future<void> _vote(api.Candidate candidate) =>
      _run('vote-${candidate.film.id}', () async {
        await AppScope.of(context).api.screenings.vote(
          id: _night.id,
          film: candidate.film.id,
          body: api.VoteInput(yes: candidate.myVote != true),
        );
        await widget.page.onChanged();
      });

  Future<void> _addFilm() {
    final scope = AppScope.of(context);
    return showFilmSheet(
      context,
      id: '$_id.add-sheet',
      title: 'Add a film',
      rowPrefix: 'add',
      actionLabel: 'Add',
      taken: {for (final c in _night.candidates) c.film.id},
      note: 'Candidates: ${_night.candidates.length} / $maxCandidates.',
      onChoose: (film) async {
        try {
          await scope.api.screenings.addCandidate(
            id: _night.id,
            body: api.CandidateInput(film: film.id),
          );
        } on DioException catch (error) {
          final failure = ApiError.from(error);
          if (failure.status == 409) return 'Already a candidate.';
          if (failure.message.contains('full') ||
              failure.message.contains('at most')) {
            return 'The list is full (10 films).';
          }
          return failureText(error);
        }
        if (mounted) {
          showToast(context, 'Added ${film.title}', kind: ToastKind.success);
          await widget.page.onChanged();
        }
        return null;
      },
    );
  }

  Future<void> _changeTime() => showSolarisSheet<void>(
    context: context,
    builder: (_) => _ChangeTimeSheet(page: widget.page),
  );

  void _showPeople() => unawaited(
    showSolarisSheet<void>(
      context: context,
      builder: (_) => SolarisBottomSheet(
        id: '$_id.people-sheet',
        title: count(_night.participantCount, 'participant'),
        showClose: true,
        content: PeopleWrap(
          id: '$_id.people-sheet.list',
          users: _night.participants,
          creatorId: _night.createdBy?.id,
          voted: _night.finishedVoterIds.toSet(),
        ),
      ),
    ),
  );

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final night = _night;
    final now = widget.page.now;
    final open = votingOpen(night, now);
    final cancelled = night.state == api.NightState.cancelled;
    final participant = night.me.participant;
    final full = night.candidates.length >= maxCandidates;
    final allVoted =
        night.candidates.isNotEmpty &&
        night.candidates.every((c) => c.myVote != null);
    final manage =
        night.me.canManage &&
        (night.state == api.NightState.voting ||
            night.state == api.NightState.awaitingPick ||
            night.state == api.NightState.scheduled);
    return SolarisScaffold(
      id: _id,
      appBar: SolarisAppBar(
        id: _id,
        title: nightName(night),
        subtitle: widget.page.subtitle,
        actions: [
          if (night.me.canReport)
            SafetyMenuButton(
              id: '$_id.more',
              target: ReportTarget.movieNight(
                id: night.id,
                subtitle: nightName(night),
              ),
            ),
        ],
      ),
      onRefresh: widget.page.onChanged,
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          if (cancelled) ...[
            SolarisBanner.inline(
              id: '$_id.cancelled',
              tone: BannerTone.warning,
              icon: Symbols.event_busy_rounded,
              title: nightCancelText(night),
              text: 'Was ${dayTime(night.startsAt)}',
            ),
            if (nightCancelNote(night) case final note?) ...[
              const SizedBox(height: SolarisSpacing.s3),
              CancelNoteLine(id: '$_id.cancel-note', text: note),
            ],
            const SizedBox(height: SolarisSpacing.s4),
          ] else if (night.timeChanged) ...[
            SolarisBanner.inline(
              id: '$_id.time-changed',
              tone: BannerTone.warning,
              icon: Symbols.update_rounded,
              title: 'Time changed',
              text: [
                'Voting closes ${dayTime(night.votingDeadline)} · starts ${dayTime(night.startsAt)}',
                // The old start, while the server keeps it (BG-SCR-05, UI-082).
                if (night.previousStartsAt case final was?)
                  '(was ${dayTime(was)})',
              ].join(' '),
            ),
            const SizedBox(height: SolarisSpacing.s4),
          ],
          if (!cancelled) ProgrammeTicket(night: night, now: now),
          const SizedBox(height: SolarisSpacing.s4),
          Row(
            children: [
              AvatarRow(users: night.participants),
              const SizedBox(width: SolarisSpacing.s2),
              Expanded(
                child: Semantics(
                  button: true,
                  child: InkWell(
                    onTap: night.participants.isEmpty ? null : _showPeople,
                    child: ConstrainedBox(
                      constraints: const BoxConstraints(
                        minHeight: SolarisSize.touchMin,
                      ),
                      child: Align(
                        alignment: Alignment.centerLeft,
                        child: Text(
                          night.participantCount == 1 && participant
                              ? 'Only you'
                              : count(night.participantCount, 'participant'),
                          style: type.labelL.copyWith(
                            color: colors.textSecondary,
                          ),
                        ),
                      ),
                    ),
                  ),
                ),
              ),
              if (!cancelled && participant && open)
                Button.secondary(
                  id: '$_id.leave',
                  label: 'Leave',
                  loading: _busy == 'leave',
                  onPressed: _busy == null ? () => unawaited(_leave()) : null,
                )
              else if (!cancelled && !participant)
                Button.primary(
                  id: '$_id.join',
                  label: 'Join',
                  icon: Symbols.add_rounded,
                  loading: _busy == 'join',
                  rateLimitedUntil: _retryAt,
                  onPressed: open && _busy == null
                      ? () => unawaited(_join())
                      : null,
                ),
            ],
          ),
          if (!cancelled && !participant && !open)
            Padding(
              padding: const EdgeInsets.only(top: SolarisSpacing.s1),
              child: Text(
                'Joining closed with the vote on ${weekdayTime(night.votingDeadline)}.',
                style: type.bodyM.copyWith(color: colors.textTertiary),
              ),
            ),
          const SizedBox(height: SolarisSpacing.s6),
          SectionTitle(
            'Candidates',
            aside: '${night.candidates.length} of $maxCandidates',
          ),
          if (night.candidates.isEmpty)
            Padding(
              padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s3),
              child: Text(
                'No films yet. Add one to start the vote.',
                style: type.bodyL.copyWith(color: colors.textSecondary),
              ),
            ),
          for (final candidate in night.candidates)
            CandidateTile(
              id: '$_id.candidate-${candidate.film.id}',
              candidate: candidate,
              trailing: participant
                  ? MyVotePill(
                      title: candidate.film.title,
                      vote: candidate.myVote,
                      busy: _busy == 'vote-${candidate.film.id}',
                      onTap: open && !cancelled && _busy == null
                          ? () => unawaited(_vote(candidate))
                          : null,
                    )
                  : null,
            ),
          if (!cancelled && participant && open) ...[
            const SizedBox(height: SolarisSpacing.s4),
            Row(
              children: [
                Expanded(
                  child: Button.secondary(
                    id: '$_id.add-film',
                    label: 'Add a film',
                    icon: Symbols.add_rounded,
                    expand: true,
                    onPressed: full ? null : () => unawaited(_addFilm()),
                  ),
                ),
                const SizedBox(width: SolarisSpacing.s2),
                Expanded(
                  child: Button.primary(
                    id: '$_id.vote',
                    label: allVoted ? 'Change votes' : 'Start voting',
                    icon: Symbols.swipe_rounded,
                    expand: true,
                    onPressed: night.candidates.isEmpty
                        ? null
                        : () => context.push(Paths.nightVote(night.id)),
                  ),
                ),
              ],
            ),
            if (full)
              Padding(
                padding: const EdgeInsets.only(top: SolarisSpacing.s2),
                child: Row(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Icon(
                      Symbols.info_rounded,
                      size: 16,
                      color: colors.textTertiary,
                    ),
                    const SizedBox(width: SolarisSpacing.s1),
                    Expanded(
                      child: Text(
                        'The list is full (10 films). Votes decide from here.',
                        style: type.bodyM.copyWith(color: colors.textTertiary),
                      ),
                    ),
                  ],
                ),
              ),
          ],
          if (manage) ...[
            const SizedBox(height: SolarisSpacing.s8),
            Row(
              children: [
                Expanded(
                  child: Button.ghost(
                    id: '$_id.change-time',
                    label: 'Change times',
                    icon: Symbols.schedule_rounded,
                    expand: true,
                    onPressed: () => unawaited(_changeTime()),
                  ),
                ),
                const SizedBox(width: SolarisSpacing.s2),
                Expanded(
                  child: Button.destructive(
                    id: '$_id.cancel',
                    label: 'Cancel night',
                    expand: true,
                    onPressed: _busy == null
                        ? () => unawaited(_cancel())
                        : null,
                  ),
                ),
              ],
            ),
          ],
          if (widget.page.room != null) ...[
            const SizedBox(height: SolarisSpacing.s6),
            Center(
              child: AppLink(
                id: '$_id.room',
                path: Paths.room(night.room),
                label: 'Open ${widget.page.room!.label}',
                child: Padding(
                  padding: const EdgeInsets.symmetric(
                    vertical: SolarisSpacing.s3,
                  ),
                  child: Text(
                    'Open ${widget.page.room!.label}',
                    style: type.labelL.copyWith(color: colors.accentText),
                  ),
                ),
              ),
            ),
          ],
        ],
      ),
    );
  }
}

/// Change times (M-NIGHT-03, creator and room moderators): the start, and the deadline while
/// the vote is open.
class _ChangeTimeSheet extends StatefulWidget {
  const _ChangeTimeSheet({required this.page});

  final NightPage page;

  @override
  State<_ChangeTimeSheet> createState() => _ChangeTimeSheetState();
}

class _ChangeTimeSheetState extends State<_ChangeTimeSheet> {
  late DateTime _start = widget.page.night.startsAt.toLocal();
  late DateTime _deadline = widget.page.night.votingDeadline.toLocal();
  String? _startError;
  String? _deadlineError;
  String? _formError;
  bool _saving = false;

  bool get _voting => widget.page.night.state == api.NightState.voting;

  Future<void> _save() async {
    final problems = nightTimeProblems(
      start: _start,
      deadline: _voting ? _deadline : null,
      now: DateTime.now(),
    );
    setState(() {
      _startError = problems.start;
      _deadlineError = problems.deadline;
      _formError = null;
    });
    if (problems.start != null || problems.deadline != null) return;
    setState(() => _saving = true);
    try {
      final night = await AppScope.of(context).api.screenings.changeNightTime(
        id: widget.page.night.id,
        body: api.NightTimeChange(
          startsAt: _start,
          votingDeadline: _voting ? _deadline : null,
        ),
      );
      if (!mounted) return;
      Navigator.of(context).pop();
      await widget.page.onChanged(night);
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      final problem = formProblem(failure.message);
      setState(() {
        _saving = false;
        if (failure.status == 400 || failure.status == 422) {
          if (problem.field == 'start') _startError = problem.text;
          if (problem.field == 'deadline') _deadlineError = problem.text;
          if (problem.field != 'start' && problem.field != 'deadline') {
            _formError = problem.text;
          }
        } else {
          _formError = failureText(error);
        }
      });
    }
  }

  @override
  Widget build(BuildContext context) => SolarisBottomSheet(
    id: '$_id.change-time-sheet',
    title: 'Change times',
    showClose: true,
    content: Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        DateTimeFields(
          id: '$_id.change-time-sheet.starts',
          label: 'Film starts',
          value: _start,
          days: nightDays,
          error: _startError,
          onChanged: (value) => setState(() => _start = value),
        ),
        if (_voting) ...[
          const SizedBox(height: SolarisSpacing.s4),
          DateTimeFields(
            id: '$_id.change-time-sheet.deadline',
            label: 'Voting closes',
            value: _deadline,
            days: nightDays,
            error: _deadlineError,
            onChanged: (value) => setState(() => _deadline = value),
          ),
        ],
        if (_formError != null) ...[
          const SizedBox(height: SolarisSpacing.s3),
          Text(
            _formError!,
            style: context.type.bodyM.copyWith(
              color: context.colors.dangerText,
            ),
          ),
        ],
        const SizedBox(height: SolarisSpacing.s3),
        Text(
          'Participants will be told.',
          style: context.type.bodyM.copyWith(
            color: context.colors.textSecondary,
          ),
        ),
      ],
    ),
    actions: [
      Button.primary(
        id: '$_id.change-time-sheet.save',
        label: 'Save times',
        loading: _saving,
        expand: true,
        onPressed: () => unawaited(_save()),
      ),
    ],
  );
}
