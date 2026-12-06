import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/screenings/models/new_movie_night.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'create_rules.dart';
import 'date_time_field.dart';
import 'screenings_parts.dart';

/// Plan a Movie Night in a room or a private conversation (M-NIGHT-02, FR-13.1, FR-13.2).
class CreateNightScreen extends StatefulWidget {
  const CreateNightScreen({super.key, required this.room});

  final String room;

  @override
  State<CreateNightScreen> createState() => _CreateNightScreenState();
}

class _CreateNightScreenState extends State<CreateNightScreen> {
  final _title = TextEditingController();
  late DateTime _start;
  late DateTime _deadline;
  String? _error;
  bool _sending = false;

  @override
  void initState() {
    super.initState();
    final (start, deadline) = defaultNightTimes(screeningsClock());
    _start = start;
    _deadline = deadline;
  }

  @override
  void dispose() {
    _title.dispose();
    super.dispose();
  }

  Future<void> _create() async {
    final problem = nightTimesProblem(
      start: _start,
      deadline: _deadline,
      now: screeningsClock(),
    );
    if (problem != null) {
      setState(() => _error = problem);
      return;
    }
    setState(() {
      _error = null;
      _sending = true;
    });
    try {
      final night = await AppScope.of(context).api.screenings.createNight(
        body: NewMovieNight(
          room: widget.room,
          title: optionalText(_title.text),
          startsAt: _start.toUtc(),
          votingDeadline: _deadline.toUtc(),
        ),
      );
      if (mounted) context.pushReplacement('/movie-nights/${night.id}');
    } catch (error) {
      if (mounted) {
        setState(() {
          _error = messageOf(error);
          _sending = false;
        });
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    const id = ScreenIds.createNight;
    final hours = _start.difference(_deadline).inHours;
    return TestId(
      id,
      child: Scaffold(
        appBar: AppBar(title: const Text('New Movie Night')),
        body: ListView(
          padding: const EdgeInsets.all(SolarisSpacing.s4),
          children: [
            TestId(
              '$id.title',
              child: TextField(
                controller: _title,
                maxLength: 80,
                decoration: const InputDecoration(
                  labelText: 'Title (optional)',
                ),
              ),
            ),
            DateTimeField(
              id: '$id.starts',
              label: 'Film starts',
              value: _start,
              onChanged: (value) => setState(() => _start = value),
            ),
            const SizedBox(height: SolarisSpacing.s4),
            DateTimeField(
              id: '$id.deadline',
              label: 'Voting closes',
              value: _deadline,
              help: hours > 0
                  ? 'Set to $hours hours before the start. It must be before the start.'
                  : 'It must be before the start.',
              onChanged: (value) => setState(() => _deadline = value),
            ),
            const SizedBox(height: SolarisSpacing.s4),
            Text(
              'We suggest up to 5 films for this group. When someone joins or leaves, '
              'suggestions nobody has voted on are refreshed; voted ones and added films stay. '
              'Up to 10 in total.',
              style: Theme.of(context).textTheme.bodySmall
                  ?.copyWith(color: context.palette.textSecondary),
            ),
            ErrorText(_error),
            const SizedBox(height: SolarisSpacing.s4),
            TestId(
              '$id.create',
              child: FilledButton(
                onPressed: _sending ? null : _create,
                child: const Text('Create Movie Night'),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
