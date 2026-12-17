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
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'date_time_fields.dart';
import 'parts.dart';

/// M-NIGHT-02: a new Movie Night in a room or a private conversation (FR-13.1): an optional
/// title, when the film starts and when voting closes (the evening before by default), the
/// programme they make, and Create. A room the user cannot see is "Nothing here".
class CreateNightScreen extends StatefulWidget {
  const CreateNightScreen({super.key, required this.roomId});

  final String roomId;

  @override
  State<CreateNightScreen> createState() => _CreateNightScreenState();
}

class _CreateNightScreenState extends State<CreateNightScreen> {
  static const _id = ScreenIds.createNight;

  final _title = TextEditingController();
  late DateTime _start;
  late DateTime _deadline;
  late final DateTime _initialStart;
  bool _deadlineTouched = false;
  Future<RoomContext>? _room;
  bool _sending = false;
  bool _tried = false;
  String? _startError;
  String? _deadlineError;
  String? _formError;
  DateTime? _retryAt;
  bool _gone = false;

  @override
  void initState() {
    super.initState();
    _start = defaultStart(DateTime.now());
    _initialStart = _start;
    _deadline = defaultDeadline(_start);
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _room ??= loadRoom(AppScope.of(context), widget.roomId);
  }

  @override
  void dispose() {
    _title.dispose();
    super.dispose();
  }

  void _check() {
    final problems = nightTimeProblems(
      start: _start,
      deadline: _deadline,
      now: DateTime.now(),
    );
    _startError = problems.start;
    _deadlineError = problems.deadline;
  }

  void _setStart(DateTime value) => setState(() {
    _start = value;
    if (!_deadlineTouched) _deadline = defaultDeadline(value);
    if (_tried) _check();
  });

  void _setDeadline(DateTime value) => setState(() {
    _deadline = value;
    _deadlineTouched = true;
    if (_tried) _check();
  });

  Future<void> _create() async {
    setState(() {
      _tried = true;
      _formError = null;
      _check();
    });
    if (_startError != null || _deadlineError != null) return;
    setState(() => _sending = true);
    final scope = AppScope.of(context);
    try {
      final night = await scope.api.screenings.createNight(
        body: api.NewMovieNight(
          room: widget.roomId,
          title: optionalText(_title.text),
          startsAt: _start,
          votingDeadline: _deadline,
        ),
      );
      if (!mounted) return;
      showToast(context, 'Movie Night created', kind: ToastKind.success);
      context.replace(Paths.night(night.id));
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      setState(() {
        _sending = false;
        if (failure.status == 404) {
          _gone = true;
        } else if (failure.status == 429) {
          _retryAt = retryAt(error);
        } else if (failure.status == 400 || failure.status == 422) {
          final problem = formProblem(failure.message);
          switch (problem.field) {
            case 'start':
              _startError = problem.text;
            case 'deadline':
              _deadlineError = problem.text;
            default:
              _formError = problem.text;
          }
        } else {
          _formError = failureText(error);
        }
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    if (_gone) return const ScreeningsNotFound(id: _id);
    return FutureBuilder<RoomContext>(
      future: _room,
      builder: (context, snapshot) {
        final error = snapshot.error;
        if (error != null && isNotFound(error)) {
          return const ScreeningsNotFound(id: _id, title: 'New Movie Night');
        }
        final room = snapshot.data;
        return DiscardGuard(
          id: _id,
          dirty: _dirty,
          fallback: Paths.room(widget.roomId),
          child: SolarisScaffold(
            id: _id,
            appBar: SolarisAppBar(
              id: _id,
              leading: AppBarLeading.close,
              title: 'New Movie Night',
              subtitle: room?.label,
            ),
            bottomAction: room == null
                ? null
                : Button.primary(
                    id: '$_id.create',
                    label: 'Create Movie Night',
                    loading: _sending,
                    loadingLabel: 'Creating',
                    rateLimitedUntil: _retryAt,
                    expand: true,
                    onPressed: () => unawaited(_create()),
                  ),
            body: error != null
                ? ErrorState(
                    id: '$_id.error',
                    inline: true,
                    text: failureText(error),
                    onRetry: () => setState(
                      () =>
                          _room = loadRoom(AppScope.of(context), widget.roomId),
                    ),
                  )
                : room == null
                ? const ScreeningsSkeleton()
                : _form(context, room),
          ),
        );
      },
    );
  }

  /// Something to lose: a title or a moved time (UI-184). Not while it is being created.
  bool get _dirty =>
      !_sending &&
      (_title.text.trim().isNotEmpty ||
          _deadlineTouched ||
          _start != _initialStart);

  Widget _form(BuildContext context, RoomContext room) {
    final colors = context.colors;
    final type = context.type;
    final hours = _start.difference(_deadline).inHours;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        SolarisTextField(
          id: '$_id.title',
          label: 'Title (optional)',
          hint: room.direct && room.other != null
              ? 'Movie night with ${room.other}'
              : 'Friday Kaurismäki?',
          controller: _title,
          maxLength: titleMax,
          textCapitalization: TextCapitalization.sentences,
          textInputAction: TextInputAction.done,
          onChanged: (_) => setState(() {}),
        ),
        const SizedBox(height: SolarisSpacing.s5),
        DateTimeFields(
          id: '$_id.starts',
          label: 'Film starts',
          value: _start,
          days: nightDays,
          error: _startError,
          onChanged: _setStart,
        ),
        const SizedBox(height: SolarisSpacing.s5),
        DateTimeFields(
          id: '$_id.deadline',
          label: 'Voting closes',
          value: _deadline,
          days: nightDays,
          error: _deadlineError,
          help: hours > 0
              ? 'Set to ${count(hours, 'hour')} before the start. It must be before the start.'
              : 'It must be before the start.',
          onChanged: _setDeadline,
        ),
        const SizedBox(height: SolarisSpacing.s5),
        TestId(
          '$_id.programme',
          child: Container(
            padding: const EdgeInsets.all(SolarisSpacing.s4),
            decoration: BoxDecoration(
              color: colors.surface2,
              borderRadius: BorderRadius.circular(SolarisRadius.ticket),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                MonoLabel('Programme', color: colors.accentText),
                const SizedBox(height: SolarisSpacing.s2),
                _summary(
                  context,
                  Symbols.how_to_vote_rounded,
                  'Voting closes ',
                  weekdayTime(_deadline),
                ),
                const SizedBox(height: SolarisSpacing.s1),
                _summary(
                  context,
                  Symbols.movie_rounded,
                  'Film starts ',
                  weekdayTime(_start),
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: SolarisSpacing.s4),
        Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Icon(
              room.direct ? Symbols.lock_rounded : Symbols.auto_awesome_rounded,
              size: 18,
              color: colors.textTertiary,
            ),
            const SizedBox(width: SolarisSpacing.s2),
            Expanded(
              child: Text(
                room.direct
                    ? (room.other == null
                          ? 'Only the two of you can see and join this Movie Night.'
                          : 'Only you and ${room.other} can see and join this Movie Night.')
                    : 'We suggest up to 5 films for this group. When someone joins or leaves, '
                          'suggestions nobody has voted on are refreshed; voted ones and added '
                          'films stay. Up to 10 in total.',
                style: type.bodyM.copyWith(color: colors.textSecondary),
              ),
            ),
          ],
        ),
        if (_formError != null) ...[
          const SizedBox(height: SolarisSpacing.s4),
          SolarisBanner.inline(
            id: '$_id.form-error',
            tone: BannerTone.danger,
            title: _formError!,
          ),
        ],
      ],
    );
  }

  Widget _summary(
    BuildContext context,
    IconData icon,
    String label,
    String value,
  ) => Row(
    children: [
      Icon(icon, size: 18, color: context.colors.textSecondary),
      const SizedBox(width: SolarisSpacing.s2),
      Expanded(
        child: Text.rich(
          TextSpan(
            text: label,
            children: [
              TextSpan(
                text: value,
                style: const TextStyle(fontWeight: FontWeight.w700),
              ),
            ],
          ),
          style: context.type.bodyL.copyWith(color: context.colors.textPrimary),
        ),
      ),
    ],
  );
}
