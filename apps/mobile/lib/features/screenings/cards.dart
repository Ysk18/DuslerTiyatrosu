import 'dart:async';

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../design/design.dart';
import 'data.dart';
import 'night_manage.dart';
import 'parts.dart';

/// M-NIGHT-08: a Movie Night in a room's timeline, C-NIGHT-CARD filled from the API's
/// [api.MovieNight]. The card opens the night; its buttons are Vote (Change votes once
/// every film has one) and Leave for a participant while the vote is open, Join for someone else, and "Open" once a film is chosen. [onJoin] joins the
/// night (the room calls `PUT /api/movie-nights/{id}/participation` and reloads).
///
/// Test ids: `M-NIGHT-08.<night id>`, its buttons `.vote`, `.leave`, `.join`, `.open`.
class MovieNightCard extends StatelessWidget {
  const MovieNightCard({
    super.key,
    required this.night,
    this.onJoin,
    this.onLeave,
    this.compact = false,
    this.now,
  });

  final api.MovieNight night;

  /// Joins the night; without it the card calls the API, and the room hears the change live.
  final Future<void> Function()? onJoin;

  /// Leaves the night; without it the card calls the API.
  final Future<void> Function()? onLeave;
  final bool compact;

  /// The time the card is drawn at; tests give one.
  final DateTime? now;

  Future<void> _join(BuildContext context) =>
      _send(context, (s) => s.joinNight(id: night.id));

  Future<void> _leave(BuildContext context, String id) async {
    final sure = await confirmLeaveNight(
      context,
      id: '$id.leave-dialog',
      night: night,
    );
    if (!sure || !context.mounted) return;
    await (onLeave ??
        () => _send(context, (s) => s.leaveNight(id: night.id)))();
  }

  @override
  Widget build(BuildContext context) {
    final at = now ?? DateTime.now();
    final id = 'M-NIGHT-08.${night.id}';
    final open = votingOpen(night, at);
    final participant = night.me.participant;
    final state = switch (night.state) {
      api.NightState.voting when !participant && open =>
        NightCardState.joinable,
      api.NightState.voting => NightCardState.voting,
      api.NightState.awaitingPick => NightCardState.awaitingPick,
      api.NightState.scheduled => NightCardState.result,
      api.NightState.live => NightCardState.live,
      api.NightState.ended => NightCardState.ended,
      api.NightState.cancelled => NightCardState.cancelled,
    };
    final winner = night.winner;
    final films = winner == null
        ? night.candidates.map((c) => c.film).toList()
        : [winner];
    Widget? primary;
    Widget? secondary;
    String? disabledReason;
    switch (night.state) {
      case api.NightState.voting when open && participant:
        final allVoted =
            night.candidates.isNotEmpty &&
            night.candidates.every((c) => c.myVote != null);
        // Votes are changed in the candidate list (M-NIGHT-08.6-of-7-voted).
        primary = allVoted
            ? Button.secondary(
                id: '$id.vote',
                label: 'Change votes',
                icon: Symbols.swipe_rounded,
                onPressed: () => context.push(Paths.night(night.id)),
              )
            : Button.primary(
                id: '$id.vote',
                label: 'Vote',
                icon: Symbols.how_to_vote_rounded,
                onPressed: () => context.push(Paths.nightVote(night.id)),
              );
        secondary = Button.secondary(
          id: '$id.leave',
          label: 'Leave',
          onPressed: () => unawaited(_leave(context, id)),
        );
      case api.NightState.voting when open:
        primary = Button.primary(
          id: '$id.join',
          label: 'Join',
          onPressed: () => unawaited((onJoin ?? () => _join(context))()),
        );
      case api.NightState.voting when participant:
        disabledReason = 'Voting has closed.';
      case api.NightState.awaitingPick when night.me.canPick:
        primary = Button.primary(
          id: '$id.open',
          label: 'Pick the film',
          onPressed: () => context.push(Paths.night(night.id)),
        );
      // Someone who did not join, once the vote closed (M-NIGHT-08.too-late-to-join, RR-025).
      case api.NightState.voting ||
              api.NightState.awaitingPick ||
              api.NightState.scheduled ||
              api.NightState.live
          when !participant:
        primary = Button.primary(
          id: '$id.join',
          label: 'Join',
          onPressed: null,
        );
        disabledReason =
            'Joining closed with the vote on ${weekdayTime(night.votingDeadline)}.';
      case api.NightState.cancelled:
        disabledReason = nightCancelText(night);
      default:
        break;
    }
    final details = switch (night.state) {
      api.NightState.scheduled || api.NightState.live =>
        '${winner?.title ?? ''} · ${dayTime(night.startsAt)}',
      api.NightState.cancelled => dayTime(night.startsAt),
      _ =>
        '${count(night.candidates.length, 'film')} · Starts ${dayTime(night.startsAt)}',
    };
    // A moved night says when it was, while the server keeps it (BG-SCR-05, UI-082).
    final was = night.previousStartsAt;
    final moved =
        night.timeChanged &&
        was != null &&
        night.state != api.NightState.cancelled;
    final note = nightCancelNote(night);
    return NightCard(
      id: id,
      nightId: night.id,
      state: state,
      title: nightName(night),
      details: moved ? '$details (was ${dayTime(was)})' : details,
      deadline: night.state == api.NightState.voting && open
          ? night.votingDeadline
          : (night.state == api.NightState.scheduled ? night.startsAt : null),
      deadlinePrefix: night.state == api.NightState.scheduled
          ? 'Starts in'
          : 'Closes in',
      progress: night.state == api.NightState.voting
          ? '${night.finishedVoters} of ${night.participantCount} voted'
          : null,
      people: night.participants.map((p) => p.username).toList(),
      posterUrls: films
          .take(4)
          .map((film) => tmdbImage(film.posterPath, size: TmdbSize.w342))
          .toList(),
      primaryAction: primary,
      secondaryAction: secondary,
      changed: night.timeChanged,
      disabledReason: disabledReason,
      note: note == null
          ? null
          : CancelNoteLine(id: '$id.cancel-note', text: note),
      compact: compact,
    );
  }
}

/// M-EVENT-03: a Film Event in a room's timeline, C-EVENT-CARD filled from [api.FilmEvent].
/// The card opens the event; its button is Going ([onGoing]) until I go, and Tickets opens
/// the ticket site. Once I go it says "You're going" and offers I have a ticket ([onTicket])
/// and Leave ([onLeave]) until the event starts (M-EVENT-03.im-going, RR-025). A cancelled
/// event says who cancelled it; a started one disables Going.
///
/// Test ids: `M-EVENT-03.<event id>`, its buttons `.going`, `.tickets`, `.ticket`, `.leave`.
class FilmEventCard extends StatelessWidget {
  const FilmEventCard({
    super.key,
    required this.event,
    this.onGoing,
    this.onLeave,
    this.onTicket,
    this.now,
  });

  final api.FilmEvent event;

  /// Marks me going; without it the card calls the API, and the room hears the change live.
  final Future<void> Function()? onGoing;

  /// Takes me off the list; without it the card calls the API.
  final Future<void> Function()? onLeave;

  /// Marks (`true`) or unmarks my ticket; without it the card calls the API.
  final Future<void> Function(bool ticket)? onTicket;
  final DateTime? now;

  Future<void> _going(BuildContext context) =>
      _send(context, (s) => s.joinEvent(id: event.id));

  Future<void> _leave(BuildContext context) =>
      _send(context, (s) => s.leaveEvent(id: event.id));

  Future<void> _ticket(BuildContext context, bool ticket) => _send(
    context,
    (s) => ticket ? s.markTicket(id: event.id) : s.unmarkTicket(id: event.id),
  );

  @override
  Widget build(BuildContext context) {
    final at = now ?? DateTime.now();
    final id = 'M-EVENT-03.${event.id}';
    final cancelled = event.cancelled != null;
    final started = hasStarted(event, at);
    final state = cancelled
        ? EventCardState.cancelled
        : isPast(event, at)
        ? EventCardState.past
        : started
        ? EventCardState.started
        : event.changed
        ? EventCardState.changed
        : event.me.hasTicket
        ? EventCardState.ticket
        : event.me.going
        ? EventCardState.going
        : EventCardState.upcoming;
    final ticket = event.ticketUrl;
    final local = event.startsAt.toLocal();
    // Going, before the start: the frame's "You're going" with I have a ticket and Leave.
    final mine = !cancelled && !started && event.me.going;
    final hasTicket = event.me.hasTicket;
    final ticketsLink = cancelled || ticket == null || isPast(event, at)
        ? null
        : Button.secondary(
            id: '$id.tickets',
            label: 'Tickets',
            icon: Symbols.open_in_new_rounded,
            onPressed: () => openOutside(ticket),
          );
    return EventCard(
      id: id,
      eventId: event.id,
      state: state,
      eyebrow: mine ? "Film Event · You're going" : 'Film Event',
      title: event.film.title,
      venue: event.venueName,
      weekday: weekday(event.startsAt),
      day: '${local.day}',
      time: stubTime(event.startsAt),
      posterUrl: tmdbImage(event.film.posterPath, size: TmdbSize.w342),
      going: cancelled
          ? const []
          : event.going.map((user) => user.username).toList(),
      goingText: cancelled || event.goingCount == 0
          ? null
          : '${event.goingCount} going',
      links: mine && ticketsLink != null ? [ticketsLink] : const [],
      primaryAction: mine
          ? Button.secondary(
              id: '$id.ticket',
              label: 'I have a ticket',
              icon: hasTicket
                  ? Symbols.check_rounded
                  : Symbols.confirmation_number_rounded,
              semanticLabel: hasTicket
                  ? 'I have a ticket, on. Remove the ticket card from Home'
                  : 'I have a ticket. Adds a ticket card to Home',
              onPressed: () => unawaited(
                (onTicket ?? (value) => _ticket(context, value))(!hasTicket),
              ),
            )
          : cancelled || started || event.me.going
          ? null
          : Button.primary(
              id: '$id.going',
              label: 'Going',
              onPressed: () => unawaited((onGoing ?? () => _going(context))()),
            ),
      secondaryAction: mine
          ? Button.secondary(
              id: '$id.leave',
              label: 'Leave',
              onPressed: () => unawaited((onLeave ?? () => _leave(context))()),
            )
          : ticketsLink,
      note: switch (eventCancelNote(event)) {
        final note? => CancelNoteLine(id: '$id.cancel-note', text: note),
        null => null,
      },
      disabledReason: cancelled
          ? eventCancelText(event)
          : started && !isPast(event, at)
          ? 'This event has started.'
          : null,
    );
  }
}

/// Sends a card's action; a refusal shows as a toast in the server's words.
Future<void> _send(
  BuildContext context,
  Future<void> Function(api.ScreeningsClient screenings) action,
) async {
  final scope = AppScope.of(context);
  try {
    await action(scope.api.screenings);
  } on Object catch (error) {
    if (context.mounted) {
      showToast(context, failureText(error), kind: ToastKind.error);
    }
  }
}
