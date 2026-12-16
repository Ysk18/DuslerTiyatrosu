import 'package:flutter/material.dart';

import '../../api/generated/screenings/models/cancel_input.dart';
import '../../api/generated/screenings/models/event_cancel_reason.dart';
import '../../api/generated/screenings/models/film_event.dart';
import '../../app/app_scope.dart';
import '../../app/live_updates.dart';
import '../../app/screen_ids.dart';
import '../../core/live/live_connection.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'screenings_parts.dart';
import '../safety/report_sheet.dart';
import '../safety/safety_menu.dart';

const _cancelReasons = {
  EventCancelReason.creator: 'This event was cancelled.',
  EventCancelReason.roomModerator:
      'This event was cancelled by a room moderator.',
  EventCancelReason.roomClosed:
      'This event was cancelled: the room was closed.',
  EventCancelReason.moderation: 'This event was removed by a moderator.',
};

/// A Film Event (T-14, M-EVENT-02): film, venue, links, who is going, the ticket mark, cancel.
class FilmEventScreen extends StatefulWidget {
  const FilmEventScreen({super.key, required this.id});

  final String id;

  @override
  State<FilmEventScreen> createState() => _FilmEventScreenState();
}

class _FilmEventScreenState extends State<FilmEventScreen> with LiveUpdates {
  FilmEvent? _event;
  bool _missing = false;
  String? _error;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_event == null && !_missing) _load();
  }

  /// J3: the room says this event changed; reload it.
  @override
  void onLiveFrame(LiveFrame frame) {
    if (frame.type == 'screenings.event_updated' &&
        frame.object?['id'] == widget.id) {
      _load();
    }
  }

  /// The connection opened again: a frame may have been missed.
  @override
  void onLiveResync() => _load();

  Future<void> _load() async {
    try {
      final event = await AppScope.of(context).api.screenings
          .filmEvent(id: widget.id);
      if (mounted) setState(() => _event = event);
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
    const id = ScreenIds.filmEvent;
    final event = _event;
    if (_missing || event == null) {
      return TestId(
        id,
        child: Scaffold(
          appBar: AppBar(),
          body: Center(
            child: Text(
              _missing
                  ? 'This Film Event is not available.'
                  : (_error ?? 'Loading…'),
            ),
          ),
        ),
      );
    }
    final text = Theme.of(context).textTheme;
    final palette = context.palette;
    final api = AppScope.of(context).api.screenings;
    final started = !event.startsAt.isAfter(screeningsClock());
    final open = !started && event.cancelled == null;
    return TestId(
      id,
      child: Scaffold(
        appBar: AppBar(
          title: const Text('Film Event'),
          actions: [
            // Report only, for members who do not manage it: never on one's own, also once
            // it is closed and nobody manages it (FR-02.11).
            if (event.me.canReport && !event.me.canManage)
              SafetyMenuButton(
                id: '${ScreenIds.filmEvent}.more',
                target: ReportTarget.filmEvent(
                  id: event.id,
                  subtitle: '${event.film.title} at ${event.venueName}',
                ),
              ),
          ],
        ),
        body: ListView(
          padding: const EdgeInsets.all(SolarisSpacing.s4),
          children: [
            Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Poster(
                  title: event.film.title,
                  path: event.film.posterPath,
                  width: SolarisSize.posterMWidth,
                ),
                const SizedBox(width: SolarisSpacing.s4),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(event.film.title, style: text.titleLarge),
                      Text(
                        filmFacts(
                          event.film.releaseYear,
                          event.film.runtimeMinutes,
                        ),
                      ),
                      Text(when(event.startsAt), style: text.titleSmall),
                      if (event.changed)
                        Text(
                          'Changed',
                          style: TextStyle(color: palette.warningText),
                        ),
                      const SizedBox(height: SolarisSpacing.s2),
                      Text(event.venueName, style: text.titleSmall),
                      Text(event.venueAddress),
                    ],
                  ),
                ),
              ],
            ),
            if (event.note != null) ...[
              const SizedBox(height: SolarisSpacing.s3),
              Text(event.note!),
            ],
            const SizedBox(height: SolarisSpacing.s3),
            Wrap(
              spacing: SolarisSpacing.s2,
              children: [
                if (event.ticketUrl != null)
                  TestId(
                    '$id.ticket-link',
                    child: OutlinedButton.icon(
                      onPressed: () => openLink(context, event.ticketUrl!),
                      icon: const Icon(Icons.open_in_new, size: 16),
                      label: const Text('Tickets'),
                    ),
                  ),
                if (event.festivalUrl != null)
                  TestId(
                    '$id.festival-link',
                    child: OutlinedButton.icon(
                      onPressed: () => openLink(context, event.festivalUrl!),
                      icon: const Icon(Icons.open_in_new, size: 16),
                      label: const Text('Festival page'),
                    ),
                  ),
              ],
            ),
            if (event.cancelled != null) Text(_cancelReasons[event.cancelled]!),
            if (started && event.cancelled == null)
              const Text('This event has started.'),
            ErrorText(_error),
            const SizedBox(height: SolarisSpacing.s3),
            Text('${event.goingCount} going', style: text.titleSmall),
            Wrap(
              spacing: SolarisSpacing.s2,
              children: [for (final user in event.going) UserChip(user)],
            ),
            if (open && !event.me.going)
              TestId(
                '$id.going',
                child: FilledButton(
                  onPressed: () => _act(() => api.joinEvent(id: event.id)),
                  child: const Text('Going'),
                ),
              ),
            if (open && event.me.going) ...[
              TestId(
                '$id.ticket',
                child: SwitchListTile(
                  contentPadding: EdgeInsets.zero,
                  title: const Text('I have a ticket'),
                  value: event.me.hasTicket,
                  onChanged: (mark) => _act(
                    () => mark
                        ? api.markTicket(id: event.id)
                        : api.unmarkTicket(id: event.id),
                  ),
                ),
              ),
              TestId(
                '$id.not-going',
                child: OutlinedButton(
                  onPressed: () => _act(() => api.leaveEvent(id: event.id)),
                  child: const Text('Not going'),
                ),
              ),
            ],
            if (open && event.me.canManage) ...[
              const Divider(height: SolarisSpacing.s8),
              TestId(
                '$id.cancel',
                child: OutlinedButton(
                  style: OutlinedButton.styleFrom(
                    foregroundColor: palette.dangerText,
                  ),
                  onPressed: () async {
                    if (!await confirm(
                      context,
                      id: '$id.cancel-dialog',
                      title: 'Cancel this event?',
                      text: 'Participants will be told, and ticket cards are removed.',
                      action: 'Cancel event',
                    )) {
                      return;
                    }
                    try {
                      final cancelled = await api.cancelEvent(
                        id: event.id,
                        body: const CancelInput(),
                      );
                      if (mounted) setState(() => _event = cancelled);
                    } catch (error) {
                      if (mounted) setState(() => _error = messageOf(error));
                    }
                  },
                  child: const Text('Cancel event'),
                ),
              ),
            ],
          ],
        ),
      ),
    );
  }
}
