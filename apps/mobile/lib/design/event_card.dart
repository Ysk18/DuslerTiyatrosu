import 'package:flutter/material.dart';

import '../app/paths.dart';
import '../theme/solaris_theme.dart';
import 'links.dart';
import 'ticket_card.dart';
import 'user_chip.dart';

/// The states of C-EVENT-CARD.
enum EventCardState {
  upcoming,
  going,
  ticket,
  changed,
  cancelled,
  past,
  started,
}

/// C-EVENT-CARD: a Film Event in a room's timeline; the card opens the event (M-EVENT-02).
///
/// The head is the ticket (poster, eyebrow, title, venue, date stub), then the event's
/// [links] (Tickets, the venue's page), the people going and up to two actions. A started
/// event disables Going with [disabledReason] ("This event has started"); a card with nothing
/// else under the head (a cancelled event) still shows its reason ("Cancelled by deniz").
class EventCard extends StatelessWidget {
  const EventCard({
    super.key,
    this.id,
    required this.eventId,
    required this.state,
    required this.title,
    this.eyebrow = 'Film Event',
    this.venue,
    required this.weekday,
    required this.day,
    required this.time,
    this.posterUrl,
    this.links = const [],
    this.going = const [],
    this.goingText,
    this.primaryAction,
    this.secondaryAction,
    this.disabledReason,
    this.note,
  });

  final String? id;
  final String eventId;
  final EventCardState state;
  final String title;
  final String eyebrow;
  final String? venue;
  final String weekday;
  final String day;
  final String time;
  final String? posterUrl;

  /// Small secondary buttons ("Tickets ↗", "!f Istanbul ↗").
  final List<Widget> links;
  final List<String> going;

  /// "1 going · Ece".
  final String? goingText;
  final Widget? primaryAction;
  final Widget? secondaryAction;
  final String? disabledReason;

  /// The card's last line: a cancelled event's quoted note (M-EVENT-03.event-cancelled).
  final Widget? note;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final cancelled = state == EventCardState.cancelled;
    final past = state == EventCardState.past;
    final placeholder = ColoredBox(color: colors.surface3);
    final poster = ClipRRect(
      borderRadius: BorderRadius.circular(SolarisRadius.poster),
      child: SizedBox(
        width: 52,
        height: 78,
        child: posterUrl == null
            ? placeholder
            : Image.network(
                posterUrl!,
                fit: BoxFit.cover,
                errorBuilder: (_, _, _) => placeholder,
              ),
      ),
    );
    final actions = [?primaryAction, ?secondaryAction];
    final highlighted = !cancelled && !past;
    final card = Container(
      clipBehavior: Clip.antiAlias,
      decoration: BoxDecoration(
        color: colors.surface2,
        borderRadius: BorderRadius.circular(SolarisRadius.l),
        border: Border.all(
          color: highlighted ? colors.accentText : colors.outlineSubtle,
          width: highlighted ? 1.5 : 1,
        ),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: [
          TicketCard(
            eyebrow: switch (state) {
              EventCardState.cancelled => '$eyebrow · Cancelled',
              EventCardState.changed => '$eyebrow · Time changed',
              EventCardState.past => '$eyebrow · Past',
              _ => eyebrow,
            },
            title: title,
            venue: venue,
            weekday: weekday,
            day: day,
            time: time,
            changed: state == EventCardState.changed,
            cancelled: cancelled,
            notchColor: colors.surface0,
            leading: poster,
          ),
          if (links.isNotEmpty ||
              going.isNotEmpty ||
              actions.isNotEmpty ||
              disabledReason != null ||
              note != null)
            Padding(
              padding: const EdgeInsets.fromLTRB(
                SolarisSpacing.s4,
                SolarisSpacing.s3,
                SolarisSpacing.s4,
                SolarisSpacing.s4,
              ),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                mainAxisSize: MainAxisSize.min,
                children: [
                  if (links.isNotEmpty)
                    Wrap(
                      spacing: SolarisSpacing.s2,
                      runSpacing: SolarisSpacing.s2,
                      children: links,
                    ),
                  if (going.isNotEmpty || goingText != null) ...[
                    const SizedBox(height: SolarisSpacing.s3),
                    Row(
                      children: [
                        for (final name in going.take(3))
                          Padding(
                            padding: const EdgeInsets.only(
                              right: SolarisSpacing.s1,
                            ),
                            child: Avatar(name: name, size: 24),
                          ),
                        const SizedBox(width: SolarisSpacing.s1),
                        Expanded(
                          child: Text(
                            goingText ?? '${going.length} going',
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: type.labelM.copyWith(
                              color: colors.textSecondary,
                            ),
                          ),
                        ),
                      ],
                    ),
                  ],
                  if (actions.isNotEmpty) ...[
                    const SizedBox(height: SolarisSpacing.s3),
                    Row(
                      children: [
                        // The first action gets the room; "Leave" or "Tickets" only its own
                        // width.
                        Expanded(child: actions.first),
                        if (actions.length > 1) ...[
                          const SizedBox(width: SolarisSpacing.s2),
                          actions.last,
                        ],
                      ],
                    ),
                  ],
                  if (disabledReason != null) ...[
                    if (links.isNotEmpty ||
                        going.isNotEmpty ||
                        actions.isNotEmpty)
                      const SizedBox(height: SolarisSpacing.s2),
                    Text(
                      disabledReason!,
                      style: type.labelM.copyWith(color: colors.textTertiary),
                    ),
                  ],
                  if (note != null) ...[
                    const SizedBox(height: SolarisSpacing.s3),
                    note!,
                  ],
                ],
              ),
            ),
        ],
      ),
    );
    return AppLink(
      id: id,
      path: Paths.event(eventId),
      label:
          'Film Event: $title, $weekday $day $time${venue == null ? '' : ', $venue'}',
      keepChildSemantics: true,
      child: card,
    );
  }
}
