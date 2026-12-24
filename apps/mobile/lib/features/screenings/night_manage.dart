import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../core/api/api_error.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'date_time_fields.dart';
import 'night_screen.dart';
import 'parts.dart';

/// Change times and Cancel night, for the creator and room moderators until the night is live
/// (M-NIGHT-03, M-NIGHT-08.cancelled): while voting, while the creator picks and once the film
/// is chosen. Draws nothing for anyone else.
class NightManage extends StatelessWidget {
  const NightManage({super.key, required this.id, required this.page});

  /// The screen's id: the buttons are `<id>.change-time` and `<id>.cancel`.
  final String id;
  final NightPage page;

  Future<void> _cancel(BuildContext context) async {
    final scope = AppScope.of(context);
    final night = page.night;
    // Only the creator may leave a note (BG-SCR-06); a room moderator sends `{}`.
    final creator =
        night.createdBy != null && night.createdBy?.id == scope.session.me?.id;
    try {
      final fresh = await showCancelSheet<api.MovieNight>(
        context,
        id: '$id.cancel-dialog',
        title: 'Cancel this Movie Night?',
        text: 'Participants will be told.',
        confirmLabel: 'Cancel night',
        withNote: creator,
        send: (body) =>
            scope.api.screenings.cancelNight(id: night.id, body: body),
      );
      if (fresh != null && context.mounted) await page.onChanged(fresh);
    } on DioException catch (error) {
      if (!context.mounted) return;
      if (ApiError.from(error).status != 404) {
        showToast(context, failureText(error), kind: ToastKind.error);
      }
      await page.onChanged();
    }
  }

  @override
  Widget build(BuildContext context) {
    final night = page.night;
    final open =
        night.state == api.NightState.voting ||
        night.state == api.NightState.awaitingPick ||
        night.state == api.NightState.scheduled;
    if (!night.me.canManage || !open) return const SizedBox.shrink();
    return Padding(
      padding: const EdgeInsets.only(top: SolarisSpacing.s8),
      child: Row(
        children: [
          Expanded(
            child: Button.ghost(
              id: '$id.change-time',
              label: 'Change times',
              icon: Symbols.schedule_rounded,
              expand: true,
              onPressed: () => unawaited(
                showSolarisSheet<void>(
                  context: context,
                  builder: (_) => _ChangeTimeSheet(id: id, page: page),
                ),
              ),
            ),
          ),
          const SizedBox(width: SolarisSpacing.s2),
          Expanded(
            child: Button.destructive(
              id: '$id.cancel',
              label: 'Cancel night',
              expand: true,
              onPressed: () => unawaited(_cancel(context)),
            ),
          ),
        ],
      ),
    );
  }
}

/// Asks before leaving [night]; the last participant is told that it will be cancelled.
Future<bool> confirmLeaveNight(
  BuildContext context, {
  required String id,
  required api.MovieNight night,
}) {
  final last = night.participantCount <= 1;
  return showConfirmation(
    context,
    id: id,
    title: 'Leave this Movie Night?',
    text: last
        ? "You're the last participant, so the Movie Night will be cancelled."
        : 'You can join again until voting closes.',
    confirmLabel: last ? 'Leave and cancel' : 'Leave',
    cancelLabel: 'Stay',
  );
}

/// Change times (M-NIGHT-03, creator and room moderators): the start, and the deadline while
/// the vote is open.
class _ChangeTimeSheet extends StatefulWidget {
  const _ChangeTimeSheet({required this.id, required this.page});

  final String id;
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
    id: '${widget.id}.change-time-sheet',
    title: 'Change times',
    showClose: true,
    content: Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        DateTimeFields(
          id: '${widget.id}.change-time-sheet.starts',
          label: 'Film starts',
          value: _start,
          days: nightDays,
          error: _startError,
          onChanged: (value) => setState(() => _start = value),
        ),
        if (_voting) ...[
          const SizedBox(height: SolarisSpacing.s4),
          DateTimeFields(
            id: '${widget.id}.change-time-sheet.deadline',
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
        id: '${widget.id}.change-time-sheet.save',
        label: 'Save times',
        loading: _saving,
        expand: true,
        onPressed: () => unawaited(_save()),
      ),
    ],
  );
}
