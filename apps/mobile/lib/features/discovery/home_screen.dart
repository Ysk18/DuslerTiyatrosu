import 'dart:async';

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../app/shell_actions.dart';
import '../../core/test_id.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import '../chat/widgets.dart' show ChatAvatar;
import 'common.dart';

/// Without "my Movie Nights" (an empty or failed answer, also the contract placeholder) Home
/// reads the nights of at most this many rooms.
const _roomsRead = 10;

/// One open Movie Night with its room's name.
typedef _Night = ({api.MovieNight night, String room});

/// M-HOME-01 · Home, the Home tab (FR-10.1, FR-10.4, FR-14.4): the greeting, my tickets, my
/// open Movie Nights, match requests, film twins, For you (or Popular on Solaris with the
/// ratings still needed) and Coming soon. A new account gets three first steps.
class HomeScreen extends StatefulWidget {
  const HomeScreen({super.key});

  @override
  State<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends State<HomeScreen> {
  static const id = ScreenIds.home;

  final DateTime _now = DateTime.now();
  List<api.MyRoomView>? _rooms;
  List<_Night>? _nights;
  List<api.FilmEvent> _tickets = const [];
  bool _ticketsLoaded = false;
  List<api.RequestEntry> _requests = const [];
  api.TwinList? _twins;
  api.RecommendedFilms? _forYou;
  Object? _forYouError;
  api.UpcomingFilmsDto? _soon;
  bool _started = false;

  /// The router, watched so Home reads everything again when it is shown again (UI-041).
  GoRouter? _router;

  /// Another screen covers Home, or another tab is shown.
  var _away = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final router = GoRouter.maybeOf(context);
    if (router != _router) {
      _router?.routerDelegate.removeListener(_routeChanged);
      _router = router?..routerDelegate.addListener(_routeChanged);
    }
    if (_started) return;
    _started = true;
    unawaited(_load());
  }

  @override
  void dispose() {
    _router?.routerDelegate.removeListener(_routeChanged);
    super.dispose();
  }

  /// Back on Home (a request accepted in Film twins, a ticket removed on an event): read
  /// every section again, so nothing stale stays (UI-041).
  void _routeChanged() {
    final router = _router;
    if (router == null ||
        !mounted ||
        router.routerDelegate.currentConfiguration.isEmpty) {
      return;
    }
    final away = router.state.matchedLocation != Paths.home;
    if (_away && !away) unawaited(_load());
    _away = away;
  }

  api.SolarisApi get _api => AppScope.of(context).api;

  /// Reads every section; the answer comes when all have answered (pull to refresh waits).
  Future<void> _load() async {
    final client = _api;
    await Future.wait([
      loadMe(AppScope.of(context)).then((_) => _set(() {})),
      _loadForYou(),
      _loadNights(client),
      client.screenings
          .tickets()
          .then(
            (tickets) => _set(() {
              _tickets = tickets
                  .where((t) => t.cancelled == null || t.startsAt.isAfter(_now))
                  .toList();
              _ticketsLoaded = true;
            }),
          )
          .catchError((Object _) => _set(() => _ticketsLoaded = true)),
      client.matches
          .matchRequests()
          .then((requests) => _set(() => _requests = requests.received))
          .catchError((Object _) {}),
      client.matches
          .twinList()
          .then((twins) => _set(() => _twins = twins))
          .catchError((Object _) {}),
      client.catalog
          .upcoming()
          .then((soon) => _set(() => _soon = soon))
          .catchError((Object _) {}),
    ]);
  }

  void _set(VoidCallback change) {
    if (mounted) setState(change);
  }

  Future<void> _loadForYou() async {
    _set(() => _forYouError = null);
    try {
      final films = await _api.recommendations.forYou();
      _set(() => _forYou = films);
    } on Object catch (error) {
      _set(() => _forYouError = error);
    }
  }

  Future<void> _loadNights(api.SolarisApi client) async {
    List<api.MyRoomView> rooms;
    try {
      rooms = await client.chat.myRooms();
    } on Object {
      rooms = const [];
    }
    _set(() => _rooms = rooms);
    final names = {
      for (final room in rooms) room.id: room.name ?? room.other?.username,
    };
    const open = {
      api.NightState.voting,
      api.NightState.awaitingPick,
      api.NightState.scheduled,
      api.NightState.live,
    };
    // One read across my rooms, in the server's order: live first, then the next deadline or
    // start (BG-SCR-01, UI-010); room names come from the rooms read above.
    try {
      final mine = await client.screenings.myNights();
      final nights = mine.items
          .where((night) => open.contains(night.state))
          .take(3)
          .map((night) => (night: night, room: names[night.room] ?? 'Room'))
          .toList();
      if (nights.isNotEmpty) {
        _set(() => _nights = nights);
        return;
      }
    } on Object {
      // The rooms' own nights below.
    }
    final pages = await Future.wait([
      for (final room in rooms.take(_roomsRead))
        client.screenings
            .roomNights(room: room.id)
            .then<List<_Night>>(
              (page) => [
                for (final night in page.items)
                  (
                    night: night,
                    room: room.name ?? room.other?.username ?? 'Room',
                  ),
              ],
            )
            .catchError((Object _) => <_Night>[]),
    ]);
    final nights =
        pages
            .expand((page) => page)
            // Mine, and open votes of my rooms I can still join (RR-087).
            .where(
              (n) =>
                  open.contains(n.night.state) &&
                  (n.night.me.participant ||
                      votingOpenAt(n.night, DateTime.now())),
            )
            .toList()
          ..sort((a, b) {
            final live = (b.night.state == api.NightState.live ? 1 : 0)
                .compareTo(a.night.state == api.NightState.live ? 1 : 0);
            return live != 0
                ? live
                : a.night.startsAt.compareTo(b.night.startsAt);
          });
    _set(() => _nights = nights.take(3).toList());
  }

  bool get _firstTime =>
      _forYou?.ratings == 0 &&
      (_rooms?.isEmpty ?? false) &&
      _ticketsLoaded &&
      _tickets.isEmpty;

  @override
  Widget build(BuildContext context) {
    final me = AppScope.of(context).session.me;
    final name = me?.username ?? '';
    final colors = context.colors;
    final type = context.type;
    final first = _firstTime;
    // A film is on one shelf only: Coming soon leaves out what For you shows (UI-118).
    final shown = {
      for (final film in _forYou?.films ?? const <api.RecommendedFilm>[])
        film.id,
    };
    final soon = [
      for (final film in _soon?.films ?? const <api.UpcomingFilmDto>[])
        if (!shown.contains(film.id)) film,
    ];
    return SolarisScaffold(
      id: id,
      padding: SolarisScaffold.bleed,
      onRefresh: _load,
      appBar: SolarisAppBar(
        brand: true,
        leading: AppBarLeading.none,
        actions: [
          AppBarAction(
            id: '$id.film-twins',
            icon: Symbols.join_inner_rounded,
            label: 'Film twins',
            onPressed: () => unawaited(context.push(Paths.twins())),
          ),
          NotificationsBell(screenId: id),
        ],
      ),
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Gutter(
            child: first
                ? _Welcome(name: name)
                : Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Eyebrow(
                        '${dayLabel(_now)} · ${countryName(me?.country)}',
                      ),
                      const SizedBox(height: SolarisSpacing.s1),
                      Semantics(
                        header: true,
                        child: DisplayText(
                          '${greeting(_now)}, $name',
                          style: type.displayL.copyWith(
                            color: colors.textPrimary,
                          ),
                        ),
                      ),
                    ],
                  ),
          ),
          if (_tickets.isNotEmpty)
            Gutter(
              child: _Tickets(tickets: _tickets, now: _now),
            ),
          if (!first && (_nights?.isNotEmpty ?? false))
            Gutter(
              child: _Nights(nights: _nights!, now: _now),
            ),
          if (_requests.isNotEmpty)
            Gutter(child: _Requests(received: _requests)),
          if (!first && _twins != null) Gutter(child: _Twins(twins: _twins!)),
          const SizedBox(height: SolarisSpacing.s6),
          _forYouShelf(),
          if (soon.isNotEmpty) ...[
            const SizedBox(height: SolarisSpacing.s6),
            Shelf(
              id: '$id.coming-soon',
              title: 'Coming soon',
              onSeeAll: () => unawaited(context.push(Paths.soon)),
              children: [
                for (final film in soon.take(12))
                  PosterCard(
                    id: '$id.coming-soon.${film.id}',
                    filmId: film.id,
                    title: film.title,
                    posterUrl: tmdbImage(film.posterPath),
                    caption: true,
                    dateTag: switch (calendarDate(film.releaseDate)) {
                      final date? =>
                        '${date.day} ${monthShort(date).toUpperCase()}',
                      null => null,
                    },
                  ),
              ],
            ),
          ],
        ],
      ),
    );
  }

  Widget _forYouShelf() {
    final error = _forYouError;
    if (error != null) {
      return Gutter(
        child: ErrorState(
          id: '$id.for-you.error',
          title: "Couldn't load your films",
          text: failureText(error, 'Check your connection and try again.'),
          onRetry: () => unawaited(_loadForYou()),
        ),
      );
    }
    final recs = _forYou;
    if (recs == null) {
      return const Shelf(title: 'For you', loading: true);
    }
    if (recs.films.isEmpty) return const SizedBox.shrink();
    final personal = recs.source == api.RecommendationSource.personal;
    final needed = recs.ratingsNeeded;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Shelf(
          id: '$id.for-you',
          title: personal ? 'For you' : 'Popular on Solaris',
          children: [
            for (final film in recs.films)
              PosterCard(
                id: '$id.for-you.${film.id}',
                filmId: film.id,
                title: film.title,
                year: film.releaseYear,
                posterUrl: tmdbImage(film.posterPath),
                caption: true,
              ),
          ],
        ),
        if (!personal &&
            recs.reason == api.FallbackReason.tooFewRatings &&
            needed > 0)
          Gutter(
            child: TestId(
              '$id.for-you.hint',
              child: Container(
                margin: const EdgeInsets.only(top: SolarisSpacing.s3),
                padding: const EdgeInsets.all(SolarisSpacing.s3),
                decoration: BoxDecoration(
                  color: context.colors.surface1,
                  borderRadius: BorderRadius.circular(SolarisRadius.l),
                ),
                child: Row(
                  children: [
                    Icon(
                      Symbols.auto_awesome_rounded,
                      color: context.colors.warningText,
                    ),
                    const SizedBox(width: SolarisSpacing.s3),
                    Expanded(
                      child: Text(
                        'Rate $needed more ${needed == 1 ? 'film' : 'films'} '
                        'and this becomes For you.',
                        style: context.type.bodyM.copyWith(
                          color: context.colors.textSecondary,
                        ),
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ),
      ],
    );
  }
}

class _Welcome extends StatelessWidget {
  const _Welcome({required this.name});

  final String name;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final steps = [
      (
        'Rate 10 films',
        'Your ratings find your film twins and pick films for you.',
        'Rate films',
        Paths.search(),
      ),
      (
        'Set up your cinema',
        'Pick the four films that define you.',
        'Set up',
        Paths.profile,
      ),
      (
        'Join a room',
        'Join with an invite code, or find a public room.',
        'Find rooms',
        Paths.discoverRooms,
      ),
    ];
    return TestId(
      '${ScreenIds.home}.welcome',
      child: Container(
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        decoration: BoxDecoration(
          gradient: LinearGradient(
            begin: Alignment.topLeft,
            end: Alignment.bottomRight,
            colors: [colors.accentContainer, colors.surface1],
          ),
          borderRadius: BorderRadius.circular(SolarisRadius.l),
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Eyebrow('Your cinema is open', color: colors.warningText),
            const SizedBox(height: SolarisSpacing.s2),
            Semantics(
              header: true,
              child: DisplayText(
                'Welcome to Solaris, $name',
                style: type.displayL.copyWith(color: colors.textPrimary),
              ),
            ),
            const SizedBox(height: SolarisSpacing.s2),
            Text(
              'Three steps and this Home fills up with nights, twins and films picked for you.',
              style: type.bodyL.copyWith(color: colors.textSecondary),
            ),
            for (final (index, (title, text, action, path)) in steps.indexed)
              Container(
                margin: const EdgeInsets.only(top: SolarisSpacing.s3),
                padding: const EdgeInsets.all(SolarisSpacing.s3),
                decoration: BoxDecoration(
                  color: colors.surface0,
                  borderRadius: BorderRadius.circular(SolarisRadius.m),
                ),
                child: Row(
                  children: [
                    Container(
                      width: 40,
                      height: 40,
                      alignment: Alignment.center,
                      decoration: BoxDecoration(
                        shape: BoxShape.circle,
                        border: Border.all(color: colors.warningText, width: 2),
                      ),
                      child: Text(
                        '${index + 1}',
                        style: type.displayS.copyWith(
                          color: colors.textPrimary,
                        ),
                      ),
                    ),
                    const SizedBox(width: SolarisSpacing.s3),
                    Expanded(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text(
                            title,
                            style: type.titleM.copyWith(
                              color: colors.textPrimary,
                            ),
                          ),
                          Text(
                            text,
                            style: type.bodyM.copyWith(
                              color: colors.textSecondary,
                            ),
                          ),
                        ],
                      ),
                    ),
                    const SizedBox(width: SolarisSpacing.s2),
                    Button(
                      id: '${ScreenIds.home}.welcome.step-${index + 1}',
                      variant: index == 0
                          ? ButtonVariant.primary
                          : ButtonVariant.secondary,
                      label: action,
                      onPressed: () => index == 0 || index == 1
                          ? context.go(path)
                          : unawaited(context.push(path)),
                    ),
                  ],
                ),
              ),
          ],
        ),
      ),
    );
  }
}

class _Tickets extends StatelessWidget {
  const _Tickets({required this.tickets, required this.now});

  final List<api.FilmEvent> tickets;
  final DateTime now;

  @override
  Widget build(BuildContext context) => TestId(
    '${ScreenIds.home}.tickets',
    child: Padding(
      padding: const EdgeInsets.only(top: SolarisSpacing.s6),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          const SectionTitle('Your tickets'),
          for (final ticket in tickets.take(3)) ...[
            TicketCard(
              id: '${ScreenIds.home}.ticket.${ticket.id}',
              eventId: ticket.id,
              eyebrow: sameDay(ticket.startsAt.toLocal(), now)
                  ? 'FILM EVENT · TODAY'
                  : 'FILM EVENT',
              title: ticket.film.title,
              venue: ticket.venueName,
              weekday: weekdayShort(ticket.startsAt.toLocal()).toUpperCase(),
              day: '${ticket.startsAt.toLocal().day}',
              time: clock(ticket.startsAt.toLocal()),
              changed: ticket.changed,
              cancelled: ticket.cancelled != null,
            ),
            const SizedBox(height: SolarisSpacing.s3),
          ],
        ],
      ),
    ),
  );
}

class _Nights extends StatelessWidget {
  const _Nights({required this.nights, required this.now});

  final List<_Night> nights;
  final DateTime now;

  @override
  Widget build(BuildContext context) => TestId(
    '${ScreenIds.home}.nights',
    child: Padding(
      padding: const EdgeInsets.only(top: SolarisSpacing.s6),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          const SectionTitle('Movie Nights'),
          for (final (:night, :room) in nights) ...[
            _card(context, night, room),
            const SizedBox(height: SolarisSpacing.s3),
          ],
        ],
      ),
    ),
  );

  Widget _card(BuildContext context, api.MovieNight night, String room) {
    final start = night.startsAt.toLocal();
    final title = night.title ?? night.winner?.title ?? 'Movie Night';
    final when = '${dayLabel(start)} ${clock(start)}';
    final (state, details, action) = switch (night.state) {
      api.NightState.voting when !night.me.participant => (
        NightCardState.joinable,
        '$room · ${night.participantCount} joined',
        Button(
          id: '${ScreenIds.home}.night.${night.id}.join',
          label: 'Join',
          onPressed: () => unawaited(context.push(Paths.night(night.id))),
        ),
      ),
      api.NightState.voting => (
        NightCardState.voting,
        '$room · ${night.finishedVoters} of ${night.participantCount} voted',
        Button(
          id: '${ScreenIds.home}.night.${night.id}.vote',
          label: 'Vote',
          onPressed: () => unawaited(context.push(Paths.nightVote(night.id))),
        ),
      ),
      api.NightState.live => (
        NightCardState.live,
        // A live night always has `ends_at` (BG-CAT-11): "1 h 12 min left".
        switch (timeLeft(night.endsAt, now)) {
          final left? => '$room · $left left',
          null => '$room · Now playing',
        },
        Button(
          id: '${ScreenIds.home}.night.${night.id}.join-chat',
          label: 'Join chat',
          onPressed: () => unawaited(context.push(Paths.room(night.room))),
        ),
      ),
      api.NightState.awaitingPick => (
        NightCardState.awaitingPick,
        '$room · $when',
        null,
      ),
      _ => (NightCardState.result, '$room · $when', null),
    };
    return NightCard(
      id: '${ScreenIds.home}.night.${night.id}',
      nightId: night.id,
      state: state,
      title: title,
      details: details,
      deadline: night.state == api.NightState.voting
          ? night.votingDeadline.toLocal()
          : null,
      changed: night.timeChanged,
      primaryAction: action,
      compact: true,
    );
  }
}

/// The avatar of a user on a match card: their photo, or the initials (#431).
Widget _photo(api.UserCard user) => ChatAvatar(
  name: user.username,
  username: user.username,
  photoVersion: user.photoVersion,
);

class _Requests extends StatelessWidget {
  const _Requests({required this.received});

  final List<api.RequestEntry> received;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final names = received.take(2).map((r) => r.user.username).toList();
    final more = received.length - names.length;
    final who = names.length == 1
        ? '${names.first} wants'
        : '${names.join(' and ')}${more > 0 ? ' and $more more' : ''} want';
    return TestId(
      '${ScreenIds.home}.match-requests',
      child: Container(
        margin: const EdgeInsets.only(top: SolarisSpacing.s6),
        padding: const EdgeInsets.all(SolarisSpacing.s3),
        decoration: BoxDecoration(
          color: colors.surface1,
          borderRadius: BorderRadius.circular(SolarisRadius.l),
        ),
        child: Row(
          children: [
            _photo(received.first.user),
            const SizedBox(width: SolarisSpacing.s3),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    received.length == 1
                        ? '1 match request'
                        : '${received.length} match requests',
                    style: type.titleM.copyWith(color: colors.textPrimary),
                  ),
                  Text(
                    '$who to be film twins',
                    style: type.bodyM.copyWith(color: colors.textSecondary),
                  ),
                ],
              ),
            ),
            Button(
              id: '${ScreenIds.home}.match-requests.review',
              variant: ButtonVariant.secondary,
              label: 'Review',
              onPressed: () => unawaited(context.push(Paths.twins('requests'))),
            ),
          ],
        ),
      ),
    );
  }
}

class _Twins extends StatelessWidget {
  const _Twins({required this.twins});

  final api.TwinList twins;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    if (twins.status == api.TwinListStatus.tooFewRatings) {
      final needed = twins.ratingsNeeded;
      return Container(
        margin: const EdgeInsets.only(top: SolarisSpacing.s6),
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        decoration: BoxDecoration(
          color: colors.surface1,
          borderRadius: BorderRadius.circular(SolarisRadius.l),
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Eyebrow('Find your film twin', color: colors.warningText),
            const SizedBox(height: SolarisSpacing.s1),
            Text(
              'Rate $needed more ${needed == 1 ? 'film' : 'films'} to find your film twins',
              style: type.titleM.copyWith(color: colors.textPrimary),
            ),
          ],
        ),
      );
    }
    if (twins.status != api.TwinListStatus.ready || twins.twins.isEmpty) {
      return const SizedBox.shrink();
    }
    return TestId(
      '${ScreenIds.home}.twins',
      child: Padding(
        padding: const EdgeInsets.only(top: SolarisSpacing.s6),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            SectionTitle(
              'Film twins',
              trailing: TextAction(
                label: 'See all',
                onTap: () => unawaited(context.push(Paths.twins())),
              ),
            ),
            for (final twin in twins.twins.take(3))
              Padding(
                padding: const EdgeInsets.symmetric(
                  vertical: SolarisSpacing.s1,
                ),
                child: UserChip(
                  username: twin.user.username,
                  avatar: _photo(twin.user),
                  verified: twin.user.verified,
                  matchPercent: twin.matchPercent,
                ),
              ),
          ],
        ),
      ),
    );
  }
}

/// Whether a night's vote is still open at [now] (joins are allowed until the deadline).
/// "1 h 12 min", "8 min": the time from [now] until [end]; null without an end or once past.
String? timeLeft(DateTime? end, DateTime now) {
  if (end == null) return null;
  final minutes = end.difference(now).inMinutes;
  if (minutes < 1) return null;
  final h = minutes ~/ 60;
  final m = minutes % 60;
  if (h == 0) return '$m min';
  return m == 0 ? '$h h' : '$h h $m min';
}

bool votingOpenAt(api.MovieNight night, DateTime now) =>
    night.state == api.NightState.voting && night.votingDeadline.isAfter(now);
