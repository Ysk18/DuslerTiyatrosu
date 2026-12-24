import 'dart:async';

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/connection.dart';
import '../../app/live_updates.dart';
import '../../app/notification_center.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../app/shell_actions.dart';
import '../../core/live/live_connection.dart';
import '../../core/test_id.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import '../chat/widgets.dart' show ChatAvatar;
import 'common.dart';
import 'film_states.dart';
import 'home_pick.dart';

/// Without "my Movie Nights" (an empty or failed answer, also the contract placeholder) Home
/// reads the nights of at most this many rooms.
const _roomsRead = 10;

/// One open Movie Night with its room's name.
typedef _Night = ({api.MovieNight night, String room});

/// The parts of Home read on their own: one that fails says so and offers Try again.
enum _Part { nights, tickets, requests, twins, soon }

/// M-HOME-01 · Home, the Home tab (FR-10.1, FR-10.4, FR-14.4): today's pick from For you, my
/// open Movie Nights, my tickets, match requests, film twins, For you (or Popular on Solaris with the
/// ratings still needed) and Coming soon. A new account gets three first steps.
class HomeScreen extends StatefulWidget {
  const HomeScreen({super.key});

  @override
  State<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends State<HomeScreen>
    with OnReconnect<HomeScreen>, LiveUpdates<HomeScreen> {
  static const id = ScreenIds.home;

  /// The moment Home shows: the film of the day, "TODAY", whether a vote is still open. Moved
  /// on every minute, on return and with every read.
  DateTime _now = discoveryClock();
  Timer? _minute;

  /// Reads the plans once for the events that come together.
  Timer? _news;
  AppLifecycleListener? _lifecycle;

  /// What could not be read and has nothing older to show.
  final _failed = <_Part>{};
  late final _states = FilmStates((ids) => _api.profile.filmStates(ids: ids))
    ..addListener(_statesChanged);
  List<api.MyRoomView>? _rooms;
  List<_Night>? _nights;
  List<api.FilmEvent>? _tickets;
  List<api.RequestEntry>? _requests;
  api.TwinList? _twins;
  api.RecommendedFilms? _forYou;
  Object? _forYouError;

  /// The film pages of the picks shown, for their picture; each is read once.
  final _pages = <int, api.FilmPageDto>{};
  final _pagesAsked = <int>{};
  bool _savingPick = false;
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
    _minute = Timer.periodic(const Duration(minutes: 1), (_) => _tick());
    _lifecycle = AppLifecycleListener(onResume: () => unawaited(_load()));
    unawaited(_load());
  }

  void _tick() {
    // Nothing to draw under another screen or tab; Home reads the clock when it is back.
    if (_away) return;
    final before = _pick?.id;
    _set(() => _now = discoveryClock());
    // Another day, another film; a failed read waits for the next read of Home.
    if (_pick?.id != before) unawaited(_loadPick());
  }

  void _statesChanged() => _set(() {});

  /// A night went live or was decided, an event changed, a match request came: the cards say it
  /// while Home is open.
  @override
  void onLiveFrame(LiveFrame frame) {
    if (frame.type != 'screenings.night_updated' &&
        frame.type != 'screenings.event_updated' &&
        NotificationUpdate.of(frame) is! NotificationArrived) {
      return;
    }
    _news ??= Timer(const Duration(seconds: 1), () {
      _news = null;
      // Covered, Home reads everything when it is back.
      if (!_away) unawaited(Future.wait(_loadPlans(_api)));
    });
  }

  @override
  void onReconnect() => unawaited(_load());

  @override
  void dispose() {
    _router?.routerDelegate.removeListener(_routeChanged);
    _minute?.cancel();
    _news?.cancel();
    _lifecycle?.dispose();
    _states.dispose();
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
    _set(() => _now = discoveryClock());
    await Future.wait([
      loadMe(AppScope.of(context)).then((_) => _set(() {})),
      _loadForYou(),
      ..._loadPlans(client),
      _part(_Part.twins, _twins != null, () async {
        final twins = await client.matches.twinList();
        _set(() => _twins = twins);
      }),
      _part(_Part.soon, _soon != null, () async {
        final soon = await client.catalog.upcoming();
        _set(() => _soon = soon);
        await _states.refresh();
        await _states.want(soon.films.map((film) => film.id));
      }),
    ]);
  }

  /// My nights, tickets and match requests.
  List<Future<void>> _loadPlans(api.SolarisApi client) => [
    _part(_Part.nights, _nights != null, () => _loadNights(client)),
    _part(_Part.tickets, _tickets != null, () async {
      final tickets = await client.screenings.tickets();
      _set(
        () => _tickets = tickets
            .where((t) => t.cancelled == null || t.startsAt.isAfter(_now))
            .toList(),
      );
    }),
    _part(_Part.requests, _requests != null, () async {
      final requests = await client.matches.matchRequests();
      _set(() => _requests = requests.received);
    }),
  ];

  /// Reads one part. What was read before stays when it fails ([shown]); a part never read says
  /// that it failed.
  Future<void> _part(
    _Part part,
    bool shown,
    Future<void> Function() read,
  ) async {
    try {
      await read();
      _set(() => _failed.remove(part));
    } on Object {
      if (!shown) _set(() => _failed.add(part));
    }
  }

  void _set(VoidCallback change) {
    if (mounted) setState(change);
  }

  Future<void> _loadForYou() async {
    _set(() => _forYouError = null);
    try {
      final films = await _api.recommendations.forYou();
      _set(() => _forYou = films);
      await _loadPick();
    } on Object catch (error) {
      _set(() => _forYouError = error);
    }
  }

  /// The film of the day, from For you.
  api.RecommendedFilm? get _pick =>
      pickOfDay(_forYou?.films ?? const <api.RecommendedFilm>[], _now);

  /// Reads the pick's film page and whether it is on my watchlist. Without them the pick shows
  /// its poster; the next read of Home asks again.
  Future<void> _loadPick() async {
    final film = _pick;
    if (!mounted || film == null || _firstTime) return;
    unawaited(_states.want([film.id]));
    if (!_pagesAsked.add(film.id)) return;
    try {
      final page = await _api.catalog.film(id: film.id);
      _set(() => _pages[film.id] = page);
    } on Object {
      _pagesAsked.remove(film.id);
    }
  }

  Future<void> _togglePick(api.RecommendedFilm film) async {
    final adding = !(_states[film.id]?.onWatchlist ?? false);
    _set(() => _savingPick = true);
    _states.setOnWatchlist(film.id, adding);
    try {
      if (adding) {
        await _api.profile.addToWatchlist(filmId: film.id);
      } else {
        await _api.profile.removeFromWatchlist(filmId: film.id);
      }
      if (mounted) {
        showToast(
          context,
          adding ? 'Added to your watchlist' : 'Removed from your watchlist',
        );
      }
    } on Object catch (error) {
      if (!mounted) return;
      _states.setOnWatchlist(film.id, !adding);
      showToast(
        context,
        failureText(error, "Couldn't change your watchlist. Try again."),
        kind: ToastKind.error,
      );
    } finally {
      _set(() => _savingPick = false);
    }
  }

  Future<void> _loadNights(api.SolarisApi client) async {
    List<api.MyRoomView> rooms;
    Object? roomsError;
    try {
      rooms = await client.chat.myRooms();
      _set(() => _rooms = rooms);
    } on Object catch (error) {
      rooms = const [];
      roomsError = error;
    }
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
      if (roomsError != null) rethrow;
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
                      votingOpenAt(n.night, discoveryClock())),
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
      (_tickets?.isEmpty ?? false);

  /// Not known yet whether there is a pick: For you is on its way or, without ratings, whether
  /// this is a new account, which gets its first steps.
  bool get _pickUndecided {
    if (_forYouError != null) return false;
    final recs = _forYou;
    if (recs == null) return true;
    return recs.ratings == 0 &&
        ((_rooms == null && !_failed.contains(_Part.nights)) ||
            (_tickets == null && !_failed.contains(_Part.tickets)));
  }

  @override
  Widget build(BuildContext context) {
    final me = AppScope.of(context).session.me;
    final name = me?.username ?? '';
    final first = _firstTime;
    final pick = _pick;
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
          if (first)
            Gutter(child: _Welcome(name: name))
          else if (_pickUndecided)
            const Gutter(child: HomePickSkeleton())
          else if (pick != null)
            Gutter(
              child: HomePick(
                film: pick,
                personal: _forYou?.source == api.RecommendationSource.personal,
                page: _pages[pick.id],
                onWatchlist: _states[pick.id]?.onWatchlist ?? false,
                onToggleWatchlist: _savingPick
                    ? null
                    : () => unawaited(_togglePick(pick)),
              ),
            ),
          if (!first && (_nights?.isNotEmpty ?? false))
            Gutter(
              child: _Nights(nights: _nights!, now: _now),
            ),
          if (_tickets case final tickets? when tickets.isNotEmpty)
            Gutter(
              child: _Tickets(tickets: tickets, now: _now),
            ),
          if (_requests case final requests? when requests.isNotEmpty)
            Gutter(child: _Requests(received: requests)),
          if (!first && _twins != null) Gutter(child: _Twins(twins: _twins!)),
          if (_failed.isNotEmpty)
            Gutter(
              child: Padding(
                padding: const EdgeInsets.only(top: SolarisSpacing.s6),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    // One missing part is named; several share one Try again.
                    if (_failed.length == 1)
                      SectionTitle(switch (_failed.single) {
                        _Part.nights => 'Movie Nights',
                        _Part.tickets => 'Your tickets',
                        _Part.requests => 'Match requests',
                        _Part.twins => 'Film twins',
                        _Part.soon => 'Coming soon',
                      }),
                    ErrorState(
                      id: '$id.error',
                      inline: true,
                      onRetry: () => unawaited(_load()),
                    ),
                  ],
                ),
              ),
            ),
          const SizedBox(height: SolarisSpacing.s6),
          _forYouShelf(),
          if (soon.isNotEmpty) ...[
            const SizedBox(height: SolarisSpacing.s6),
            Shelf(
              id: '$id.coming-soon',
              title: 'Coming soon',
              subtitle: soon.take(12).every((film) => film.turkishDate)
                  ? 'Turkish dates'
                  : null,
              onSeeAll: () => unawaited(context.push(Paths.soon)),
              children: [
                for (final film in soon.take(12))
                  PosterCard(
                    id: '$id.coming-soon.${film.id}',
                    filmId: film.id,
                    title: film.title,
                    posterUrl: tmdbImage(film.posterPath),
                    caption: true,
                    onWatchlist: _states[film.id]?.onWatchlist ?? false,
                    captionDetail: (_states[film.id]?.onWatchlist ?? false)
                        ? 'FROM YOUR WATCHLIST'
                        : null,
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
          trailingText: personal ? 'Not watched yet' : null,
          children: [
            for (final film in recs.films)
              PosterCard(
                id: '$id.for-you.${film.id}',
                filmId: film.id,
                title: film.title,
                year: film.releaseYear,
                posterUrl: tmdbImage(film.posterPath),
                caption: true,
                overlayLabel: switch (film.predictedRating) {
                  final predicted? when personal =>
                    'FOR YOU ${stars(predicted)}★',
                  _ => null,
                },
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
              // With very large text the words need the poster's place.
              leading: MediaQuery.textScalerOf(context).scale(1) > 1.5
                  ? null
                  : PosterImage(
                      posterUrl: tmdbImage(
                        ticket.film.posterPath,
                        size: TmdbSize.w154,
                      ),
                      width: 48,
                    ),
              venue: ticket.venueName,
              weekday: weekdayShort(ticket.startsAt.toLocal()).toUpperCase(),
              day: '${ticket.startsAt.toLocal().day}',
              // The month too unless it is within the week (MOB-034).
              time: switch (ticket.startsAt.toLocal()) {
                final at when at.difference(now).inDays < 6 => clock(at),
                final at => '${monthShort(at).toUpperCase()} ${clock(at)}',
              },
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
      api.NightState.voting
          when !night.me.participant && votingOpenAt(night, now) =>
        (
          NightCardState.joinable,
          '$room · ${night.participantCount} joined',
          Button(
            id: '${ScreenIds.home}.night.${night.id}.join',
            label: 'Join',
            onPressed: () => unawaited(context.push(Paths.night(night.id))),
          ),
        ),
      // The deadline has passed and the server has not closed the vote yet.
      api.NightState.voting when !votingOpenAt(night, now) => (
        NightCardState.awaitingPick,
        '$room · Voting has closed.',
        null,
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
      eyebrow: night.state != api.NightState.voting
          ? null
          : state == NightCardState.voting
          ? 'Vote now · closes ${_closes(night.votingDeadline.toLocal())}'
          : 'Movie Night',
      changed: night.timeChanged,
      primaryAction: action,
      // The films in the vote until one is chosen, then that one.
      posterUrls: [
        for (final film
            in night.winner == null
                ? night.candidates.map((candidate) => candidate.film)
                : [night.winner!])
          ?tmdbImage(film.posterPath, size: TmdbSize.w154),
      ],
      compact: true,
    );
  }

  /// "Thu 23:00"; with the date when it is a week away or more.
  String _closes(DateTime at) => at.difference(now).inDays < 6
      ? '${weekdayShort(at)} ${clock(at)}'
      : '${dayLabel(at)} ${clock(at)}';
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
            Container(
              padding: const EdgeInsets.symmetric(
                horizontal: SolarisSpacing.s3,
              ),
              decoration: BoxDecoration(
                color: colors.surface1,
                borderRadius: BorderRadius.circular(SolarisRadius.l),
              ),
              child: Column(
                children: [
                  for (final (index, twin) in twins.twins.take(3).indexed) ...[
                    if (index > 0)
                      Divider(height: 1, color: colors.outlineSubtle),
                    Padding(
                      padding: const EdgeInsets.symmetric(
                        vertical: SolarisSpacing.s2,
                      ),
                      child: UserChip(
                        username: twin.user.username,
                        avatar: _photo(twin.user),
                        verified: twin.user.verified,
                        matchPercent: twin.matchPercent,
                        fill: true,
                      ),
                    ),
                  ],
                ],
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
