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
import 'film_sheet.dart';
import 'parts.dart';

/// M-EVENT-01: a new Film Event in a room (FR-14.1): the film, the date and time, the venue and
/// its address, optional ticket and festival links (https only, FR-15.3) and a short note.
/// A private conversation has no Film Events; a room the user cannot see is "Nothing here".
class CreateEventScreen extends StatefulWidget {
  const CreateEventScreen({super.key, required this.roomId});

  final String roomId;

  @override
  State<CreateEventScreen> createState() => _CreateEventScreenState();
}

class _CreateEventScreenState extends State<CreateEventScreen> {
  static const _id = ScreenIds.createEvent;

  final _venueName = TextEditingController();
  final _venueAddress = TextEditingController();
  final _ticket = TextEditingController();
  final _festival = TextEditingController();
  final _note = TextEditingController();
  late DateTime _start;
  late final DateTime _initialStart;
  api.FilmCardDto? _film;
  Future<RoomContext>? _room;
  bool _sending = false;
  bool _tried = false;
  Map<EventField, String> _problems = const {};
  String? _formError;
  DateTime? _retryAt;
  bool _gone = false;

  @override
  void initState() {
    super.initState();
    _start = defaultEventStart(DateTime.now());
    _initialStart = _start;
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    _room ??= loadRoom(AppScope.of(context), widget.roomId);
  }

  @override
  void dispose() {
    for (final controller in [
      _venueName,
      _venueAddress,
      _ticket,
      _festival,
      _note,
    ]) {
      controller.dispose();
    }
    super.dispose();
  }

  Map<EventField, String> _check() => eventProblems(
    hasFilm: _film != null,
    start: _start,
    now: DateTime.now(),
    venueName: _venueName.text,
    venueAddress: _venueAddress.text,
    ticket: _ticket.text,
    festival: _festival.text,
  );

  /// Checks again after an edit once Create was tried; redraws anyway, for [_dirty].
  void _recheck() {
    setState(() {
      if (_tried) _problems = _check();
    });
  }

  Future<void> _chooseFilm() => showFilmSheet(
    context,
    id: '$_id.film-sheet',
    title: 'Choose a film',
    rowPrefix: 'result',
    actionLabel: 'Choose',
    onChoose: (film) async {
      setState(() => _film = film);
      _recheck();
      return null;
    },
  );

  Future<void> _create() async {
    final problems = _check();
    setState(() {
      _tried = true;
      _formError = null;
      _problems = problems;
    });
    final film = _film;
    if (problems.isNotEmpty || film == null) return;
    setState(() => _sending = true);
    final scope = AppScope.of(context);
    try {
      final event = await scope.api.screenings.createEvent(
        body: api.NewFilmEvent(
          room: widget.roomId,
          film: film.id,
          startsAt: _start,
          venueName: _venueName.text.trim(),
          venueAddress: _venueAddress.text.trim(),
          ticketUrl: optionalText(_ticket.text),
          festivalUrl: optionalText(_festival.text),
          note: optionalText(_note.text),
        ),
      );
      if (!mounted) return;
      showToast(context, 'Film Event created', kind: ToastKind.success);
      context.replace(Paths.event(event.id));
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
          _problems = {
            ..._problems,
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
            }: problem.text,
          };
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
          return const ScreeningsNotFound(id: _id, title: 'New Film Event');
        }
        final room = snapshot.data;
        final canCreate = room != null && !room.direct;
        return DiscardGuard(
          id: _id,
          dirty: _dirty,
          fallback: Paths.room(widget.roomId),
          child: SolarisScaffold(
            id: _id,
            appBar: SolarisAppBar(
              id: _id,
              leading: AppBarLeading.close,
              title: 'New Film Event',
              subtitle: room?.label,
            ),
            bottomAction: canCreate
                ? Button.primary(
                    id: '$_id.create',
                    label: 'Create Film Event',
                    loading: _sending,
                    loadingLabel: 'Creating',
                    rateLimitedUntil: _retryAt,
                    expand: true,
                    onPressed: () => unawaited(_create()),
                  )
                : null,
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
                : room.direct
                ? SolarisBanner.inline(
                    id: '$_id.direct',
                    tone: BannerTone.info,
                    title: 'Film Events can be created in rooms.',
                    text: 'In a private conversation you can plan a Movie Night instead.',
                  )
                : _form(context),
          ),
        );
      },
    );
  }

  /// Something to lose: a film, a moved time or any typed field (UI-184). Not while it is being
  /// created.
  bool get _dirty =>
      !_sending &&
      (_film != null ||
          _start != _initialStart ||
          [
            _venueName,
            _venueAddress,
            _ticket,
            _festival,
            _note,
          ].any((field) => field.text.trim().isNotEmpty));

  Widget _form(BuildContext context) {
    final gap = const SizedBox(height: SolarisSpacing.s5);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        _FilmChoice(
          film: _film,
          error: _problems[EventField.film],
          onChoose: () => unawaited(_chooseFilm()),
        ),
        gap,
        DateTimeFields(
          id: '$_id.starts',
          label: 'Date and time',
          value: _start,
          days: eventDays,
          error: _problems[EventField.start],
          onChanged: (value) {
            setState(() => _start = value);
            _recheck();
          },
        ),
        gap,
        SolarisTextField(
          id: '$_id.venue-name',
          textInputAction: TextInputAction.next,
          label: 'Venue',
          hint: 'Kadıköy Sineması',
          controller: _venueName,
          maxLength: venueNameMax,
          errorText: _problems[EventField.venueName],
          textCapitalization: TextCapitalization.words,
          onChanged: (_) => _recheck(),
        ),
        gap,
        SolarisTextField(
          id: '$_id.venue-address',
          textInputAction: TextInputAction.next,
          label: 'Address',
          hint: 'Bahariye Cd. 23, Kadıköy',
          controller: _venueAddress,
          maxLength: venueAddressMax,
          errorText: _problems[EventField.venueAddress],
          onChanged: (_) => _recheck(),
        ),
        gap,
        SolarisTextField(
          id: '$_id.ticket-url',
          textInputAction: TextInputAction.next,
          label: 'Ticket link (optional)',
          hint: 'https://',
          controller: _ticket,
          keyboardType: TextInputType.url,
          errorText: _problems[EventField.ticket],
          onChanged: (_) => _recheck(),
        ),
        gap,
        SolarisTextField(
          id: '$_id.festival-url',
          textInputAction: TextInputAction.next,
          label: 'Festival link (optional)',
          hint: 'https://',
          controller: _festival,
          keyboardType: TextInputType.url,
          errorText: _problems[EventField.festival],
          onChanged: (_) => _recheck(),
        ),
        gap,
        SolarisTextField(
          id: '$_id.note',
          onChanged: (_) => setState(() {}),
          label: 'Note (optional)',
          hint: 'Q&A after the film, meet at the door at 19:00',
          controller: _note,
          errorText: _problems[EventField.note],
          kind: TextFieldKind.multiline,
          maxLength: noteMax,
          minLines: 2,
          maxLines: 5,
        ),
        if (_problems[EventField.form] != null || _formError != null) ...[
          const SizedBox(height: SolarisSpacing.s4),
          SolarisBanner.inline(
            id: '$_id.form-error',
            tone: BannerTone.danger,
            title: _problems[EventField.form] ?? _formError!,
          ),
        ],
      ],
    );
  }
}

/// The film of the event: "Choose a film", or the chosen one with Change.
class _FilmChoice extends StatelessWidget {
  const _FilmChoice({required this.film, required this.onChoose, this.error});

  final api.FilmCardDto? film;
  final VoidCallback onChoose;
  final String? error;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    const id = '${ScreenIds.createEvent}.film';
    final chosen = film;
    final box = Material(
      color: colors.surface1,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(SolarisRadius.m),
        side: BorderSide(
          color: error != null ? colors.dangerText : colors.outlineSubtle,
        ),
      ),
      child: InkWell(
        borderRadius: BorderRadius.circular(SolarisRadius.m),
        onTap: onChoose,
        child: Padding(
          padding: const EdgeInsets.all(SolarisSpacing.s3),
          child: Row(
            children: [
              if (chosen != null)
                PosterImage(
                  posterUrl: tmdbImage(chosen.posterPath, size: TmdbSize.w92),
                  width: 40,
                )
              else
                Icon(Symbols.movie_rounded, color: colors.textSecondary),
              const SizedBox(width: SolarisSpacing.s3),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      'Film',
                      style: type.labelM.copyWith(color: colors.textSecondary),
                    ),
                    if (chosen == null)
                      Text(
                        'Choose a film',
                        style: type.titleM.copyWith(color: colors.textPrimary),
                      )
                    else
                      Text.rich(
                        TextSpan(
                          text: chosen.title,
                          children: [
                            if (chosen.releaseYear != null)
                              TextSpan(
                                text: ' ${chosen.releaseYear}',
                                style: type.bodyL.copyWith(
                                  color: colors.textSecondary,
                                ),
                              ),
                          ],
                        ),
                        style: type.titleM.copyWith(color: colors.textPrimary),
                      ),
                  ],
                ),
              ),
              Text(
                chosen == null ? 'Choose' : 'Change',
                style: type.labelL.copyWith(color: colors.accentText),
              ),
            ],
          ),
        ),
      ),
    );
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        TestId(
          id,
          child: Semantics(
            button: true,
            label: chosen == null
                ? 'Choose a film'
                : 'Film: ${chosen.title}. Change',
            excludeSemantics: true,
            child: box,
          ),
        ),
        if (error != null) ...[
          const SizedBox(height: SolarisSpacing.s2),
          TestId(
            '$id-error',
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Icon(Symbols.error_rounded, size: 16, color: colors.dangerText),
                const SizedBox(width: SolarisSpacing.s1),
                Expanded(
                  child: Text(
                    error!,
                    style: type.bodyM.copyWith(color: colors.dangerText),
                  ),
                ),
              ],
            ),
          ),
        ],
      ],
    );
  }
}
