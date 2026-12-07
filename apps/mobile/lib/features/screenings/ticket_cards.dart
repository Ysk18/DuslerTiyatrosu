import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/screenings/models/film_event.dart';
import '../../app/app_scope.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'screenings_parts.dart';

/// Whether [startsAt]'s day in the phone's time zone is over at [now].
bool dayHasEnded(DateTime startsAt, DateTime now) {
  final start = startsAt.toLocal();
  final nextDay = DateTime(start.year, start.month, start.day + 1);
  return !now.toLocal().isBefore(nextDay);
}

/// Whether [a] and [b] fall on the same day in the phone's time zone.
bool isSameLocalDay(DateTime a, DateTime b) {
  final x = a.toLocal();
  final y = b.toLocal();
  return x.year == y.year && x.month == y.month && x.day == y.day;
}

/// The ticket cards of Home (FR-14.4, `C-TICKET-CARD` on M-HOME-01, the first section): the
/// Film Events the user marked "I have a ticket" for, soonest first. The API returns a card
/// until 36 hours after the start; here a card goes at the end of the event's day in the phone's
/// time zone (design E3). Nothing is shown without tickets, and a failed read hides the section:
/// Home stays useful without it. Home puts it at the top: `const TicketCards()`.
class TicketCards extends StatefulWidget {
  const TicketCards({super.key});

  @override
  State<TicketCards> createState() => _TicketCardsState();
}

class _TicketCardsState extends State<TicketCards> {
  List<FilmEvent> _events = const [];
  bool _started = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_started) return;
    _started = true;
    _load();
  }

  Future<void> _load() async {
    try {
      final events = await AppScope.of(context).api.screenings.tickets();
      if (mounted) setState(() => _events = events);
    } on Object {
      // The section stays hidden.
    }
  }

  @override
  Widget build(BuildContext context) {
    final now = screeningsClock();
    final shown =
        _events.where((event) => !dayHasEnded(event.startsAt, now)).toList()
          ..sort((a, b) => a.startsAt.compareTo(b.startsAt));
    if (shown.isEmpty) return const SizedBox.shrink();
    final text = Theme.of(context).textTheme;
    return Padding(
      // The gap below keeps the next section of Home apart; no tickets, no gap.
      padding: const EdgeInsets.fromLTRB(
        SolarisSpacing.s4,
        0,
        SolarisSpacing.s4,
        SolarisSpacing.s6,
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Text('Tickets', style: text.titleMedium),
          const SizedBox(height: SolarisSpacing.s2),
          for (final event in shown) _TicketCard(event: event, now: now),
        ],
      ),
    );
  }
}

class _TicketCard extends StatelessWidget {
  const _TicketCard({required this.event, required this.now});

  final FilmEvent event;
  final DateTime now;

  @override
  Widget build(BuildContext context) {
    final text = Theme.of(context).textTheme;
    final palette = context.palette;
    final id = 'C-TICKET-CARD.${event.id}';
    final ticketUrl = event.ticketUrl;
    return TestId(
      id,
      child: Card(
        margin: const EdgeInsets.only(bottom: SolarisSpacing.s2),
        child: InkWell(
          onTap: () => context.push('/film-events/${event.id}'),
          child: Padding(
            padding: const EdgeInsets.all(SolarisSpacing.s2),
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Poster(title: event.film.title, path: event.film.posterPath),
                const SizedBox(width: SolarisSpacing.s3),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(event.film.title, style: text.titleSmall),
                      Wrap(
                        spacing: SolarisSpacing.s1,
                        crossAxisAlignment: WrapCrossAlignment.center,
                        children: [
                          if (isSameLocalDay(event.startsAt, now))
                            DecoratedBox(
                              decoration: BoxDecoration(
                                color: palette.surface2,
                                borderRadius: BorderRadius.circular(
                                  SolarisRadius.poster,
                                ),
                              ),
                              child: Padding(
                                padding: const EdgeInsets.symmetric(
                                  horizontal: SolarisSpacing.s1,
                                ),
                                child: Text('Today', style: text.labelSmall),
                              ),
                            ),
                          Text(when(event.startsAt), style: text.bodySmall),
                        ],
                      ),
                      Text(
                        '${event.venueName}, ${event.venueAddress}',
                        style: text.bodySmall?.copyWith(
                          color: palette.textSecondary,
                        ),
                      ),
                    ],
                  ),
                ),
                if (ticketUrl != null)
                  TestId(
                    '$id.ticket-link',
                    child: TextButton(
                      onPressed: () => openLink(context, ticketUrl),
                      child: const Text('Ticket'),
                    ),
                  ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
