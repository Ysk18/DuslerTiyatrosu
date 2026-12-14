import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/catalog/models/film_card_dto.dart';
import '../../api/generated/screenings/models/new_film_event.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'create_rules.dart';
import 'date_time_field.dart';
import 'screenings_parts.dart';

/// Invite the room to an in-person screening (M-EVENT-01, FR-14.1). Solaris does not sell
/// tickets; the links open the festival or ticket site.
class CreateEventScreen extends StatefulWidget {
  const CreateEventScreen({super.key, required this.room});

  final String room;

  @override
  State<CreateEventScreen> createState() => _CreateEventScreenState();
}

class _CreateEventScreenState extends State<CreateEventScreen> {
  final _venueName = TextEditingController();
  final _venueAddress = TextEditingController();
  final _festivalUrl = TextEditingController();
  final _ticketUrl = TextEditingController();
  final _note = TextEditingController();
  late DateTime _start;
  FilmCardDto? _film;
  String? _error;
  bool _sending = false;

  @override
  void initState() {
    super.initState();
    _start = defaultEventTime(screeningsClock());
  }

  @override
  void dispose() {
    for (final controller in [
      _venueName,
      _venueAddress,
      _festivalUrl,
      _ticketUrl,
      _note,
    ]) {
      controller.dispose();
    }
    super.dispose();
  }

  Future<void> _create() async {
    final film = _film;
    final problem = eventProblem(
      hasFilm: film != null,
      start: _start,
      now: screeningsClock(),
      venueName: _venueName.text,
      venueAddress: _venueAddress.text,
      links: [_festivalUrl.text, _ticketUrl.text],
    );
    if (problem != null || film == null) {
      setState(() => _error = problem);
      return;
    }
    setState(() {
      _error = null;
      _sending = true;
    });
    try {
      final event = await AppScope.of(context).api.screenings.createEvent(
        body: NewFilmEvent(
          room: widget.room,
          film: film.id,
          startsAt: _start.toUtc(),
          venueName: _venueName.text.trim(),
          venueAddress: _venueAddress.text.trim(),
          festivalUrl: optionalText(_festivalUrl.text),
          ticketUrl: optionalText(_ticketUrl.text),
          note: optionalText(_note.text),
        ),
      );
      if (mounted) context.pushReplacement('/film-events/${event.id}');
    } catch (error) {
      if (mounted) {
        setState(() {
          _error = messageOf(error);
          _sending = false;
        });
      }
    }
  }

  Widget _field(
    String element,
    TextEditingController controller,
    String label, {
    int? maxLength,
    TextInputType? keyboard,
    int maxLines = 1,
  }) => TestId(
    '${ScreenIds.createEvent}.$element',
    child: TextField(
      controller: controller,
      maxLength: maxLength,
      maxLines: maxLines,
      keyboardType: keyboard,
      decoration: InputDecoration(labelText: label),
    ),
  );

  @override
  Widget build(BuildContext context) {
    const id = ScreenIds.createEvent;
    final film = _film;
    return TestId(
      id,
      child: Scaffold(
        appBar: AppBar(title: const Text('New Film Event')),
        body: ListView(
          padding: const EdgeInsets.all(SolarisSpacing.s4),
          children: [
            Text(
              'Solaris does not sell tickets; the links open the festival or ticket site.',
              style: Theme.of(context).textTheme.bodySmall
                  ?.copyWith(color: context.palette.textSecondary),
            ),
            const SizedBox(height: SolarisSpacing.s3),
            TestId(
              '$id.film',
              child: OutlinedButton.icon(
                icon: const Icon(Icons.movie_outlined),
                label: Text(
                  film == null
                      ? 'Choose a film'
                      : film.releaseYear == null
                      ? film.title
                      : '${film.title} (${film.releaseYear})',
                ),
                onPressed: () async {
                  final chosen = await pickFilm(context, id: '$id.film-sheet');
                  if (chosen != null) setState(() => _film = chosen);
                },
              ),
            ),
            const SizedBox(height: SolarisSpacing.s3),
            DateTimeField(
              id: '$id.starts',
              label: 'Date and time',
              value: _start,
              onChanged: (value) => setState(() => _start = value),
            ),
            const SizedBox(height: SolarisSpacing.s3),
            _field('venue-name', _venueName, 'Venue name', maxLength: 100),
            _field(
              'venue-address',
              _venueAddress,
              'Venue address',
              maxLength: 200,
            ),
            _field(
              'festival-url',
              _festivalUrl,
              'Festival link (optional)',
              keyboard: TextInputType.url,
            ),
            _field(
              'ticket-url',
              _ticketUrl,
              'Ticket link (optional)',
              keyboard: TextInputType.url,
            ),
            _field(
              'note',
              _note,
              'Note (optional)',
              maxLength: 500,
              maxLines: 3,
            ),
            ErrorText(_error),
            TestId(
              '$id.create',
              child: FilledButton(
                onPressed: _sending ? null : _create,
                child: const Text('Create Film Event'),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
