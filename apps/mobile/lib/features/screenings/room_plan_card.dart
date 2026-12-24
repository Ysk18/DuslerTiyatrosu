import 'dart:async';

import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/live_updates.dart';
import '../../app/paths.dart';
import '../../core/live/live_connection.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'cards.dart';
import 'data.dart';

/// A Movie Night or Film Event card in a room's timeline (M-CHAT-10): the night's or event's
/// own card ([MovieNightCard], [FilmEventCard]), read from the API and read again when the
/// room says it changed. Until it is read, or when it cannot be (gone, offline), a plain card
/// opens the night or the event.
///
/// Test ids: the plain card `<id>.open` ([id] is the message's); the cards' own
/// (`M-NIGHT-08.<night id>`, `M-EVENT-03.<event id>`).
class RoomPlanCard extends StatefulWidget {
  const RoomPlanCard({super.key, required this.id, required this.card});

  final String id;
  final api.RoomCard card;

  @override
  State<RoomPlanCard> createState() => _RoomPlanCardState();
}

class _RoomPlanCardState extends State<RoomPlanCard> with LiveUpdates {
  api.MovieNight? _night;
  api.FilmEvent? _event;
  var _asked = false;

  bool get _isNight => widget.card.type == api.RoomCardKind.movieNight;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_asked) {
      _asked = true;
      unawaited(_load());
    }
  }

  @override
  void onLiveFrame(LiveFrame frame) {
    final type = _isNight
        ? 'screenings.night_updated'
        : 'screenings.event_updated';
    if (frame.type == type && frame.object?['id'] == widget.card.id) {
      unawaited(_load());
    }
  }

  @override
  void onLiveResync() => unawaited(_load());

  Future<void> _load() async {
    final screenings = AppScope.of(context).api.screenings;
    try {
      if (_isNight) {
        final night = await screenings.movieNight(id: widget.card.id);
        if (mounted) setState(() => _night = night);
      } else {
        final event = await screenings.filmEvent(id: widget.card.id);
        if (mounted) setState(() => _event = event);
      }
    } on Object {
      // Gone, hidden or offline: the plain card still opens it (its page says which).
    }
  }

  @override
  Widget build(BuildContext context) {
    final night = _night;
    final event = _event;
    final Widget card;
    if (night != null) {
      card = MovieNightCard(
        night: night,
        onJoin: _join,
        onLeave: () => _act((s) => s.leaveNight(id: widget.card.id)),
      );
    } else if (event != null) {
      card = FilmEventCard(
        event: event,
        onGoing: _going,
        onLeave: () => _act((s) => s.leaveEvent(id: widget.card.id)),
        onTicket: (ticket) => _act(
          (s) => ticket
              ? s.markTicket(id: widget.card.id)
              : s.unmarkTicket(id: widget.card.id),
        ),
      );
    } else {
      card = _PlainCard(
        id: '${widget.id}.open',
        night: _isNight,
        cardId: widget.card.id,
      );
    }
    return card;
  }

  Future<void> _join() async {
    final scope = AppScope.of(context);
    try {
      await scope.api.screenings.joinNight(id: widget.card.id);
    } on Object catch (error) {
      if (mounted) {
        showToast(context, failureText(error), kind: ToastKind.error);
      }
    }
    await _load();
  }

  Future<void> _going() => _act((s) => s.joinEvent(id: widget.card.id));

  /// Sends an event action, says a refusal in the server's words and reads the card again.
  Future<void> _act(
    Future<void> Function(api.ScreeningsClient screenings) action,
  ) async {
    final scope = AppScope.of(context);
    try {
      await action(scope.api.screenings);
    } on Object catch (error) {
      if (mounted) {
        showToast(context, failureText(error), kind: ToastKind.error);
      }
    }
    if (mounted) await _load();
  }
}

class _PlainCard extends StatelessWidget {
  const _PlainCard({
    required this.id,
    required this.night,
    required this.cardId,
  });

  final String id;
  final bool night;
  final String cardId;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final label = night ? 'Movie Night' : 'Film Event';
    return AppLink(
      id: id,
      path: night ? Paths.night(cardId) : Paths.event(cardId),
      label: 'Open the $label',
      child: Container(
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        decoration: BoxDecoration(
          color: colors.surface1,
          borderRadius: BorderRadius.circular(SolarisRadius.ticket),
          border: Border.all(color: colors.outlineStrong),
        ),
        child: Row(
          children: [
            Icon(
              night
                  ? Symbols.live_tv_rounded
                  : Symbols.confirmation_number_rounded,
              color: colors.accentText,
            ),
            const SizedBox(width: SolarisSpacing.s3),
            Expanded(
              child: Text(
                label.toUpperCase(),
                style: type.monoS.copyWith(color: colors.accentText),
              ),
            ),
            Text('Open', style: type.labelL.copyWith(color: colors.accentText)),
            Icon(
              Symbols.chevron_right_rounded,
              size: 20,
              color: colors.accentText,
            ),
          ],
        ),
      ),
    );
  }
}
