import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/live_updates.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/live/live_connection.dart';
import '../../core/test_id.dart';
import '../../design/design.dart';
import '../../safety/report_sheet.dart';
import '../../safety/safety_menu.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'date_time_fields.dart';
import 'parts.dart';

const _id = ScreenIds.filmEvent;

/// M-EVENT-02: a Film Event (FR-14.2–FR-14.4): the film, the date, the venue, the ticket and
/// festival links (they open outside the app; Solaris sells nothing), the note, who is going,
/// Going / Leave and "I have a ticket", which puts a ticket card on Home. The creator and room
/// moderators edit and cancel it; others report it. Changes arrive live with a banner.
class EventScreen extends StatefulWidget {
  const EventScreen({super.key, required this.eventId});

  final String eventId;

  @override
  State<EventScreen> createState() => _EventScreenState();
}

class _EventScreenState extends State<EventScreen>
    with LiveUpdates<EventScreen> {
  api.FilmEvent? _event;
  RoomContext? _room;
  Object? _error;
  String? _busy;
  DateTime? _retryAt;
  bool _started = false;
  Timer? _clock;

  /// What changed while the page was open; before that only the old start is known.
  bool _newTime = false;
  bool _newVenue = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_started) {
      _started = true;
      unawaited(_load());
      // The start and the end of the event change the page (M-EVENT-03.already-started).
      _clock = Timer.periodic(const Duration(seconds: 30), (_) {
        if (mounted) setState(() {});
      });
    }
  }

  @override
  void dispose() {
    _clock?.cancel();
    super.dispose();
  }

  void _show(api.FilmEvent event) {
    final before = _event;
    if (before != null) {
      if (before.startsAt != event.startsAt) _newTime = true;
      if (before.venueName != event.venueName ||
          before.venueAddress != event.venueAddress) {
        _newVenue = true;
      }
    }
    _event = event;
  }

  @override
  void onLiveFrame(LiveFrame frame) {
    if (frame.type == 'screenings.event_updated' &&
        frame.object?['id'] == widget.eventId) {
      unawaited(_load());
    }
  }

  @override
  void onLiveResync() => unawaited(_load());

  /// Reads the event. With [asked] (a pull to refresh, my own action) a failure is said; an
  /// event that is gone for me is "Nothing here", also when it was on the screen.
  Future<void> _load({bool asked = false}) async {
    final scope = AppScope.of(context);
    try {
      final event = await scope.api.screenings.filmEvent(id: widget.eventId);
      if (!mounted) return;
      setState(() {
        _show(event);
        _error = null;
      });
      if (_room == null) {
        try {
          final room = await loadRoom(scope, event.room);
          if (mounted) setState(() => _room = room);
        } on Object {
          // The event still shows without the room's name.
        }
      }
    } on Object catch (error) {
      if (!mounted) return;
      setState(() {
        _error = error;
        if (isNotFound(error)) _event = null;
      });
      if (asked && _event != null) {
        showToast(context, failureText(error), kind: ToastKind.error);
      }
    }
  }

  Future<void> _run(
    String what,
    Future<void> Function(api.ScreeningsClient screenings) action, {
    String? done,
  }) async {
    final screenings = AppScope.of(context).api.screenings;
    setState(() => _busy = what);
    try {
      await action(screenings);
      if (!mounted) return;
      if (done != null) showToast(context, done, kind: ToastKind.success);
      await _load(asked: true);
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      if (failure.status == 429) {
        setState(() => _retryAt = retryAt(error));
      } else if (failure.status != 404) {
        showToast(context, failureText(error), kind: ToastKind.error);
      }
      await _load(asked: true);
    } finally {
      if (mounted) setState(() => _busy = null);
    }
  }

  Future<void> _cancel(api.FilmEvent event) async {
    final scope = AppScope.of(context);
    // Only the creator may leave a note (BG-SCR-06); a room moderator sends `{}`.
    final creator =
        event.createdBy != null && event.createdBy?.id == scope.session.me?.id;
    // The sheet's own button shows the sending.
    try {
      final cancelled = await showCancelSheet<api.FilmEvent>(
        context,
        id: '$_id.cancel-dialog',
        title: 'Cancel this event?',
        text: 'Participants will be told, and ticket cards are removed.',
        confirmLabel: 'Cancel event',
        withNote: creator,
        send: (body) =>
            scope.api.screenings.cancelEvent(id: event.id, body: body),
      );
      if (mounted && cancelled != null) setState(() => _show(cancelled));
    } on DioException catch (error) {
      if (!mounted) return;
      if (ApiError.from(error).status != 404) {
        showToast(context, failureText(error), kind: ToastKind.error);
      }
      await _load(asked: true);
    } finally {
      if (mounted) setState(() => _busy = null);
    }
  }

  Future<void> _edit(api.FilmEvent event) => showSolarisSheet<void>(
    context: context,
    builder: (_) => _EditSheet(
      event: event,
      onSaved: (fresh) => setState(() => _show(fresh)),
    ),
  );

  /// "Time changed to Fri 20 Nov, 21:00 · Venue changed just now." (copy.md, M-EVENT-02). For a
  /// change from before the page was opened the server only keeps the old start, so without one
  /// it may be the venue, a link or the note.
  String _changeTitle(api.FilmEvent event) {
    final changes = [
      if (_newTime || event.previousStartsAt != null)
        'Time changed to ${dayTime(event.startsAt)}',
      if (_newVenue) 'Venue changed just now',
    ];
    return changes.isEmpty
        ? 'This event was changed'
        : '${changes.join(' · ')}.';
  }

  void _showPeople(api.FilmEvent event) => unawaited(
    showSolarisSheet<void>(
      context: context,
      builder: (_) => SolarisBottomSheet(
        id: '$_id.people-sheet',
        title: '${event.goingCount} going',
        showClose: true,
        content: PeopleWrap(
          id: '$_id.people-sheet.list',
          users: event.going,
          creatorId: event.createdBy?.id,
        ),
      ),
    ),
  );

  @override
  Widget build(BuildContext context) {
    final event = _event;
    final error = _error;
    if (event == null) {
      if (error != null && isNotFound(error)) {
        return const ScreeningsNotFound(id: _id, title: 'Film Event');
      }
      return SolarisScaffold(
        id: _id,
        appBar: const SolarisAppBar(id: _id, title: 'Film Event'),
        body: error == null
            ? const ScreeningsSkeleton()
            : ErrorState(
                id: '$_id.error',
                inline: true,
                text: failureText(error),
                onRetry: () {
                  setState(() => _error = null);
                  unawaited(_load());
                },
              ),
      );
    }
    return _page(context, event);
  }

  Widget _page(BuildContext context, api.FilmEvent event) {
    final colors = context.colors;
    final type = context.type;
    final now = DateTime.now();
    final cancelled = event.cancelled != null;
    final started = hasStarted(event, now);
    final past = isPast(event, now);
    final me = AppScope.of(context).session.me?.username;
    final ticket = event.ticketUrl;
    final festival = event.festivalUrl;
    final note = event.note;
    final film = event.film;
    final manage = event.me.canManage && !cancelled && !started;
    return SolarisScaffold(
      id: _id,
      appBar: SolarisAppBar(
        id: _id,
        title: 'Film Event',
        subtitle: _room?.label,
        actions: [
          if (event.me.canReport)
            SafetyMenuButton(
              id: '$_id.more',
              target: ReportTarget.filmEvent(
                id: event.id,
                subtitle: '${film.title} at ${event.venueName}',
              ),
            ),
        ],
      ),
      onRefresh: () => _load(asked: true),
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          if (cancelled) ...[
            SolarisBanner.inline(
              id: '$_id.cancelled',
              tone: BannerTone.danger,
              icon: Symbols.event_busy_rounded,
              title: 'This event was cancelled.',
              text: [
                // The one who cancelled reads about themselves as "You" (copy.md, RR-084).
                event.cancelled == api.EventCancelReason.creator &&
                        event.createdBy?.id ==
                            AppScope.of(context).session.me?.id
                    ? 'You cancelled it.'
                    : '${eventCanceller(event)} cancelled it.',
                if (event.me.hasTicket)
                  'Your ticket card was removed from Home.',
              ].join(' '),
            ),
            if (eventCancelNote(event) case final note?) ...[
              const SizedBox(height: SolarisSpacing.s3),
              CancelNoteLine(id: '$_id.cancel-note', text: note),
            ],
            const SizedBox(height: SolarisSpacing.s4),
          ] else if (event.changed && !past) ...[
            SolarisBanner.inline(
              id: '$_id.changed',
              tone: BannerTone.warning,
              icon: Symbols.update_rounded,
              title: _changeTitle(event),
              text: [
                'It is now ${dayTime(event.startsAt)} at ${event.venueName}.',
                // The old start, while the server keeps it (BG-SCR-05, UI-082).
                if (event.previousStartsAt case final was?)
                  'Was ${dayTime(was)}.',
              ].join(' '),
            ),
            const SizedBox(height: SolarisSpacing.s4),
          ],
          Row(
            children: [
              FilmLink(
                filmId: film.id,
                title: film.title,
                child: PosterImage(
                  posterUrl: tmdbImage(film.posterPath, size: TmdbSize.w185),
                  width: 72,
                ),
              ),
              const SizedBox(width: SolarisSpacing.s4),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    MonoLabel(
                      cancelled
                          ? 'Film Event · Cancelled'
                          : past
                          ? 'Film Event · Past'
                          : started
                          ? 'Film Event · Started'
                          : 'Film Event',
                      color: cancelled || past
                          ? colors.textSecondary
                          : colors.accentText,
                    ),
                    const SizedBox(height: SolarisSpacing.s1),
                    FilmLink(
                      filmId: film.id,
                      title: film.title,
                      child: DisplayText(
                        film.title,
                        style: type.displayM.copyWith(
                          decoration: cancelled
                              ? TextDecoration.lineThrough
                              : null,
                        ),
                      ),
                    ),
                    if (film.releaseYear != null || film.runtimeMinutes != null)
                      Text(
                        [
                          if (film.releaseYear != null) '${film.releaseYear}',
                          ?runtime(film.runtimeMinutes),
                        ].join(' · '),
                        style: type.bodyM.copyWith(color: colors.textSecondary),
                      ),
                  ],
                ),
              ),
            ],
          ),
          const SizedBox(height: SolarisSpacing.s5),
          Container(
            decoration: BoxDecoration(
              color: colors.surface1,
              borderRadius: BorderRadius.circular(SolarisRadius.m),
            ),
            child: Column(
              children: [
                _Fact(
                  id: '$_id.when',
                  icon: Symbols.event_rounded,
                  title: dayTime(event.startsAt),
                  text: 'Your time zone: ${timeZoneName()}',
                ),
                _Fact(
                  id: '$_id.venue',
                  icon: Symbols.place_rounded,
                  title: event.venueName,
                  text: event.venueAddress,
                ),
                if (ticket != null && !cancelled)
                  _Fact(
                    id: '$_id.ticket-link',
                    icon: Symbols.confirmation_number_rounded,
                    title: 'Tickets',
                    text: Uri.tryParse(ticket)?.host ?? ticket,
                    onTap: () => unawaited(openOutside(ticket)),
                  ),
                if (festival != null && !cancelled)
                  _Fact(
                    id: '$_id.festival-link',
                    icon: Symbols.festival_rounded,
                    title: 'Festival page',
                    text: Uri.tryParse(festival)?.host ?? festival,
                    onTap: () => unawaited(openOutside(festival)),
                  ),
              ],
            ),
          ),
          if (note != null && note.trim().isNotEmpty) ...[
            const SizedBox(height: SolarisSpacing.s4),
            TestId(
              '$_id.note',
              child: Text(
                note,
                style: type.bodyL.copyWith(color: colors.textPrimary),
              ),
            ),
          ],
          const SizedBox(height: SolarisSpacing.s5),
          if (!cancelled && event.me.going && !past) ...[
            _TicketSwitch(
              value: event.me.hasTicket,
              busy: _busy == 'ticket',
              onChanged: (on) => unawaited(
                _run(
                  'ticket',
                  (s) => on
                      ? s.markTicket(id: event.id)
                      : s.unmarkTicket(id: event.id),
                  done: on
                      ? 'Ticket card added to Home'
                      : 'Ticket card removed from Home',
                ),
              ),
            ),
            const SizedBox(height: SolarisSpacing.s3),
          ],
          if (!cancelled)
            Row(
              children: [
                AvatarRow(users: event.going, max: 4),
                const SizedBox(width: SolarisSpacing.s2),
                Expanded(
                  child: Semantics(
                    button: event.going.isNotEmpty,
                    child: InkWell(
                      onTap: event.going.isEmpty
                          ? null
                          : () => _showPeople(event),
                      child: ConstrainedBox(
                        constraints: const BoxConstraints(
                          minHeight: SolarisSize.touchMin,
                        ),
                        child: Align(
                          alignment: Alignment.centerLeft,
                          child: Text(
                            event.goingCount == 0
                                ? 'Nobody is going yet'
                                : goingText(event, me),
                            style: type.labelL.copyWith(
                              color: colors.textSecondary,
                            ),
                          ),
                        ),
                      ),
                    ),
                  ),
                ),
                if (!cancelled && event.me.going && !started)
                  Button.secondary(
                    id: '$_id.not-going',
                    label: 'Leave',
                    loading: _busy == 'leave',
                    onPressed: _busy == null
                        ? () => unawaited(
                            _run('leave', (s) => s.leaveEvent(id: event.id)),
                          )
                        : null,
                  ),
              ],
            ),
          if (!cancelled && !event.me.going && !past) ...[
            const SizedBox(height: SolarisSpacing.s3),
            Button.primary(
              id: '$_id.going',
              label: 'Going',
              icon: Symbols.check_rounded,
              expand: true,
              loading: _busy == 'going',
              rateLimitedUntil: _retryAt,
              disabledReason: started ? 'This event has started.' : null,
              onPressed: started || _busy != null
                  ? null
                  : () => unawaited(
                      _run('going', (s) => s.joinEvent(id: event.id)),
                    ),
            ),
          ],
          if (manage) ...[
            const SizedBox(height: SolarisSpacing.s8),
            Row(
              children: [
                Expanded(
                  child: Button.ghost(
                    id: '$_id.edit',
                    label: 'Edit',
                    icon: Symbols.edit_rounded,
                    expand: true,
                    onPressed: () => unawaited(_edit(event)),
                  ),
                ),
                const SizedBox(width: SolarisSpacing.s2),
                Expanded(
                  child: Button.destructive(
                    id: '$_id.cancel',
                    label: 'Cancel event',
                    expand: true,
                    onPressed: _busy == null
                        ? () => unawaited(_cancel(event))
                        : null,
                  ),
                ),
              ],
            ),
          ],
          if (_room != null) ...[
            const SizedBox(height: SolarisSpacing.s6),
            Center(
              child: AppLink(
                id: '$_id.room',
                path: Paths.room(event.room),
                label: 'Open ${_room!.label}',
                child: Padding(
                  padding: const EdgeInsets.symmetric(
                    vertical: SolarisSpacing.s3,
                  ),
                  child: Text(
                    'Open ${_room!.label}',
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

/// A fact of the event: the date, the venue, a link that opens outside the app.
class _Fact extends StatelessWidget {
  const _Fact({
    required this.id,
    required this.icon,
    required this.title,
    required this.text,
    this.onTap,
  });

  final String id;
  final IconData icon;
  final String title;
  final String text;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final row = Padding(
      padding: const EdgeInsets.symmetric(
        horizontal: SolarisSpacing.s4,
        vertical: SolarisSpacing.s3,
      ),
      child: Row(
        children: [
          Icon(icon, size: 22, color: colors.textSecondary),
          const SizedBox(width: SolarisSpacing.s3),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  title,
                  style: type.titleM.copyWith(color: colors.textPrimary),
                ),
                Text(
                  text,
                  style: type.bodyM.copyWith(color: colors.textSecondary),
                ),
              ],
            ),
          ),
          if (onTap != null)
            Icon(
              Symbols.open_in_new_rounded,
              size: 18,
              color: colors.textTertiary,
            ),
        ],
      ),
    );
    return TestId(
      id,
      child: onTap == null
          ? Semantics(container: true, child: row)
          : Semantics(
              link: true,
              label: '$title, $text, opens outside the app',
              excludeSemantics: true,
              child: InkWell(onTap: onTap, child: row),
            ),
    );
  }
}

/// "I have a ticket": a ticket card on Home until the end of the event's day (FR-14.4).
class _TicketSwitch extends StatelessWidget {
  const _TicketSwitch({
    required this.value,
    required this.busy,
    required this.onChanged,
  });

  final bool value;
  final bool busy;
  final ValueChanged<bool> onChanged;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    void toggle() {
      if (!busy) onChanged(!value);
    }

    return TestId(
      '$_id.ticket',
      child: Semantics(
        toggled: value,
        label: 'I have a ticket',
        hint: 'Shows a ticket card on Home until the end of the day',
        excludeSemantics: true,
        onTap: toggle,
        child: Material(
          color: value ? colors.successContainer : colors.surface1,
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(SolarisRadius.m),
            side: BorderSide(
              color: value ? colors.successText : colors.outlineSubtle,
            ),
          ),
          child: InkWell(
            borderRadius: BorderRadius.circular(SolarisRadius.m),
            onTap: toggle,
            child: Padding(
              padding: const EdgeInsets.symmetric(
                horizontal: SolarisSpacing.s4,
                vertical: SolarisSpacing.s3,
              ),
              child: Row(
                children: [
                  Icon(
                    Symbols.confirmation_number_rounded,
                    color: value ? colors.successText : colors.textSecondary,
                  ),
                  const SizedBox(width: SolarisSpacing.s3),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          'I have a ticket',
                          style: type.titleM.copyWith(
                            color: colors.textPrimary,
                          ),
                        ),
                        Text(
                          'Shows a ticket card on Home until the end of the day',
                          style: type.bodyM.copyWith(
                            color: colors.textSecondary,
                          ),
                        ),
                      ],
                    ),
                  ),
                  ExcludeSemantics(
                    child: Switch(
                      value: value,
                      onChanged: busy ? null : onChanged,
                      activeTrackColor: colors.successText,
                      activeThumbColor: colors.textPrimary,
                      inactiveTrackColor: colors.surface3,
                      inactiveThumbColor: colors.textPrimary,
                      trackOutlineColor: WidgetStatePropertyAll(
                        colors.outlineSubtle,
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// Edit (creator, room moderators): the time, the venue, the links and the note.
class _EditSheet extends StatefulWidget {
  const _EditSheet({required this.event, required this.onSaved});

  final api.FilmEvent event;
  final ValueChanged<api.FilmEvent> onSaved;

  @override
  State<_EditSheet> createState() => _EditSheetState();
}

class _EditSheetState extends State<_EditSheet> {
  late DateTime _start = widget.event.startsAt.toLocal();
  late final _venueName = TextEditingController(text: widget.event.venueName);
  late final _venueAddress = TextEditingController(
    text: widget.event.venueAddress,
  );
  late final _ticket = TextEditingController(text: widget.event.ticketUrl);
  late final _festival = TextEditingController(text: widget.event.festivalUrl);
  late final _note = TextEditingController(text: widget.event.note);
  Map<EventField, String> _problems = const {};
  bool _saving = false;

  @override
  void dispose() {
    for (final c in [_venueName, _venueAddress, _ticket, _festival, _note]) {
      c.dispose();
    }
    super.dispose();
  }

  Future<void> _save() async {
    final problems = eventProblems(
      hasFilm: true,
      start: _start,
      now: DateTime.now(),
      venueName: _venueName.text,
      venueAddress: _venueAddress.text,
      ticket: _ticket.text,
      festival: _festival.text,
    );
    setState(() => _problems = problems);
    if (problems.isNotEmpty) return;
    setState(() => _saving = true);
    try {
      final fresh = await AppScope.of(context).api.screenings.changeEvent(
        id: widget.event.id,
        body: api.FilmEventChange(
          startsAt: _start,
          venueName: _venueName.text.trim(),
          venueAddress: _venueAddress.text.trim(),
          ticketUrl: optionalText(_ticket.text),
          festivalUrl: optionalText(_festival.text),
          note: optionalText(_note.text),
        ),
      );
      if (!mounted) return;
      widget.onSaved(fresh);
      Navigator.of(context).pop();
      showToast(context, 'Event updated', kind: ToastKind.success);
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      final problem = formProblem(failure.message);
      setState(() {
        _saving = false;
        _problems = {
          switch (problem.field) {
            'start' => EventField.start,
            'link' => linkField(
              failure.message,
              ticket: _ticket.text,
              festival: _festival.text,
              venueName: _venueName.text,
              venueAddress: _venueAddress.text,
              note: _note.text,
            ),
            _ => EventField.form,
          }: failure.status == 400 || failure.status == 422
              ? problem.text
              : failureText(error),
        };
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    const gap = SizedBox(height: SolarisSpacing.s4);
    const sheet = '$_id.edit-sheet';
    // SR-24 (#440): only the creator changes the texts and links; a room moderator moves the
    // event.
    final texts = widget.event.me.canEditTexts;
    return SolarisBottomSheet(
      id: sheet,
      title: 'Edit the event',
      showClose: true,
      content: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          if (!texts) ...[
            TestId(
              '$sheet.creator-only',
              child: Text(
                'Only the creator can change the venue, the links and the note.',
                style: context.type.bodyM.copyWith(
                  color: context.colors.textSecondary,
                ),
              ),
            ),
            gap,
          ],
          DateTimeFields(
            id: '$sheet.starts',
            label: 'Date and time',
            value: _start,
            days: eventDays,
            error: _problems[EventField.start],
            onChanged: (value) => setState(() => _start = value),
          ),
          gap,
          SolarisTextField(
            id: '$sheet.venue-name',
            readOnly: !texts,
            label: 'Venue',
            controller: _venueName,
            maxLength: venueNameMax,
            errorText: _problems[EventField.venueName],
          ),
          gap,
          SolarisTextField(
            id: '$sheet.venue-address',
            readOnly: !texts,
            label: 'Address',
            controller: _venueAddress,
            maxLength: venueAddressMax,
            errorText: _problems[EventField.venueAddress],
          ),
          gap,
          SolarisTextField(
            id: '$sheet.ticket-url',
            readOnly: !texts,
            label: 'Ticket link (optional)',
            controller: _ticket,
            keyboardType: TextInputType.url,
            errorText: _problems[EventField.ticket],
          ),
          gap,
          SolarisTextField(
            id: '$sheet.festival-url',
            readOnly: !texts,
            label: 'Festival link (optional)',
            controller: _festival,
            keyboardType: TextInputType.url,
            errorText: _problems[EventField.festival],
          ),
          gap,
          SolarisTextField(
            id: '$sheet.note',
            readOnly: !texts,
            label: 'Note (optional)',
            controller: _note,
            errorText: _problems[EventField.note],
            kind: TextFieldKind.multiline,
            maxLength: noteMax,
            minLines: 2,
            maxLines: 5,
          ),
          if (_problems[EventField.form] != null) ...[
            gap,
            Text(
              _problems[EventField.form]!,
              style: context.type.bodyM.copyWith(
                color: context.colors.dangerText,
              ),
            ),
          ],
          gap,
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
          id: '$sheet.save',
          label: 'Save changes',
          loading: _saving,
          expand: true,
          onPressed: () => unawaited(_save()),
        ),
      ],
    );
  }
}
