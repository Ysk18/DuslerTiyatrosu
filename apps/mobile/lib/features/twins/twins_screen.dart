import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/live_updates.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/live/live_connection.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import 'relation_button.dart';
import 'twin_detail_sheet.dart';
import 'twin_widgets.dart';

const _failedText = 'Something went wrong. Please try again in a moment.';

/// The tabs of Film twins, in their order on screen.
enum TwinsTab {
  twins,
  requests,
  matches;

  /// The tab named by `?tab=` in the address, as on the web (`/twins?tab=requests`); Twins for
  /// a missing or unknown value.
  static TwinsTab fromQuery(String? value) => switch (value) {
    'requests' => TwinsTab.requests,
    'matches' => TwinsTab.matches,
    _ => TwinsTab.twins,
  };
}

/// Film twins (M-TWINS-02, WBS-9.3): the Twins, Requests and Matches tabs. Same lists, texts and
/// rules as the web page (#94); hidden users never come from the API (SEC-REC-04). While it is
/// open, match notices read the requests and matches again (UI-182).
class TwinsScreen extends StatefulWidget {
  const TwinsScreen({super.key, this.initialTab = TwinsTab.twins});

  /// The tab shown first: a match notification opens Requests or Matches (`/twins?tab=…`).
  final TwinsTab initialTab;

  @override
  State<TwinsScreen> createState() => _TwinsScreenState();
}

class _TwinsScreenState extends State<TwinsScreen> with LiveUpdates {
  TwinList? _twins;
  MatchRequests? _requests;
  MatchList? _matches;
  bool _loadFailed = false;

  /// Relations changed on this screen, by user id: the twin list is computed from the model and
  /// is not read again after every button.
  final _changed = <String, Relation>{};

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_twins == null && !_loadFailed) _load();
  }

  SolarisApi get _api => AppScope.of(context).api;

  Future<void> _load() async {
    final api = _api;
    try {
      final answers = await Future.wait([
        api.matches.twinList(),
        api.matches.matchRequests(),
        api.matches.matchList(),
      ]);
      if (!mounted) return;
      setState(() {
        _twins = answers[0] as TwinList;
        _requests = answers[1] as MatchRequests;
        _matches = answers[2] as MatchList;
        _loadFailed = false;
      });
    } on DioException {
      if (mounted) setState(() => _loadFailed = true);
    }
  }

  /// Counts reloads, so an older answer never replaces a newer one.
  int _reloads = 0;

  /// After a button: requests and matches are read again, and every twin row takes its relation
  /// from them (a 409 or a change on another device included). The twin list keeps its order.
  Future<void> _reloadRelations() async {
    final api = _api;
    final reload = ++_reloads;
    try {
      final answers = await Future.wait([
        api.matches.matchRequests(),
        api.matches.matchList(),
      ]);
      if (!mounted || reload != _reloads) return;
      final requests = answers[0] as MatchRequests;
      final matches = answers[1] as MatchList;
      setState(() {
        _requests = requests;
        _matches = matches;
        _changed
          ..clear()
          ..addAll(_relationsFrom(requests, matches));
      });
    } on DioException {
      // The lists stay as they were; the next visit reads them again.
    }
  }

  /// Every twin's relation from the request and match lists; anyone in none of them is `none`.
  Map<String, Relation> _relationsFrom(
    MatchRequests requests,
    MatchList matches,
  ) => {
    for (final twin in _twins?.twins ?? const <TwinCard>[])
      twin.user.id: Relation.none,
    for (final entry in requests.sent) entry.user.id: Relation.requestSent,
    for (final entry in requests.received)
      entry.user.id: Relation.requestReceived,
    for (final entry in matches.matches) entry.user.id: Relation.matched,
  };

  /// A match request, its withdrawal or a match reached this user (`match_*` notices, and
  /// `notification.deleted`, which a withdrawn request's notice sends): read the lists again.
  @override
  void onLiveFrame(LiveFrame frame) {
    if (_requests != null && isMatchFrame(frame)) _reloadRelations();
  }

  @override
  void onLiveResync() {
    if (_requests != null) _reloadRelations();
  }

  void _relationChanged(UserCard user, Relation relation) {
    setState(() => _changed[user.id] = relation);
    _reloadRelations();
  }

  @override
  Widget build(BuildContext context) {
    final waiting = _requests?.received.length ?? 0;
    return TestId(
      ScreenIds.twins,
      child: DefaultTabController(
        length: TwinsTab.values.length,
        initialIndex: widget.initialTab.index,
        child: Scaffold(
          appBar: AppBar(
            title: const Text('Film twins'),
            bottom: TabBar(
              tabs: [
                Tab(
                  child: TestId(
                    '${ScreenIds.twins}.tab.twins',
                    child: const Text('Twins'),
                  ),
                ),
                Tab(
                  child: TestId(
                    '${ScreenIds.twins}.tab.requests',
                    child: Semantics(
                      label: waiting == 0
                          ? 'Requests'
                          : 'Requests, $waiting waiting',
                      excludeSemantics: true,
                      child: Badge(
                        isLabelVisible: waiting > 0,
                        label: Text('$waiting'),
                        child: const Text('Requests'),
                      ),
                    ),
                  ),
                ),
                Tab(
                  child: TestId(
                    '${ScreenIds.twins}.tab.matches',
                    child: const Text('Matches'),
                  ),
                ),
              ],
            ),
          ),
          body: _body(),
        ),
      ),
    );
  }

  Widget _body() {
    if (_loadFailed) return const _Message(title: _failedText);
    final twins = _twins;
    final requests = _requests;
    final matches = _matches;
    if (twins == null || requests == null || matches == null) {
      return const Center(child: CircularProgressIndicator());
    }
    return TabBarView(
      children: [
        _twinsTab(twins),
        _requestsTab(requests),
        _matchesTab(matches),
      ],
    );
  }

  /// M-TWINS-02.twins, with the gate when the viewer has too few ratings
  /// (M-TWINS-02.not-enough-ratings; rating from here waits for profile's rating route).
  Widget _twinsTab(TwinList list) {
    switch (list.status) {
      case TwinListStatus.tooFewRatings:
        final films = list.ratingsNeeded == 1 ? 'film' : 'films';
        return _Message(
          id: '${ScreenIds.twins}.not-enough-ratings',
          title:
              'Rate ${list.ratingsNeeded} more $films to find your film twins',
        );
      case TwinListStatus.unavailable:
        return const _Message(
          title:
              'Film twins are being worked out. Check back in a little while.',
        );
      case TwinListStatus.ready:
        break;
    }
    if (list.twins.isEmpty) {
      return const _Message(
        title: 'No film twins yet',
        text: 'Keep rating films; new twins show up as the community grows.',
      );
    }
    return ListView(
      padding: const EdgeInsets.symmetric(vertical: 8),
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 0, 16, 8),
          child: Text(
            'Your closest matches by taste.',
            style: Theme.of(context).textTheme.bodySmall
                ?.copyWith(color: context.palette.textSecondary),
          ),
        ),
        for (final twin in list.twins) _twinRow(twin),
      ],
    );
  }

  Widget _twinRow(TwinCard twin) {
    final relation = _changed[twin.user.id] ?? twin.relation;
    return _UserRow(
      key: ValueKey('twin-${twin.user.id}'),
      user: twin.user,
      subtitle: sharedText(twin.sharedFavoritesCount),
      badge: MatchBadge(percent: twin.matchPercent),
      relation: relation,
      onChanged: (next) => _relationChanged(twin.user, next),
      id: '${ScreenIds.twins}.twin',
      onTap: () => showTwinDetail(
        context,
        userId: twin.user.id,
        onChanged: (next) => _relationChanged(twin.user, next),
      ),
    );
  }

  /// Opens [user]'s cinema (UI-029: every person leads there, M-PROFILE-01).
  void _openCinema(UserCard user) =>
      unawaited(context.push(Routes.cinema(user.username)));

  /// M-TWINS-02.requests and M-TWINS-02.no-requests.
  Widget _requestsTab(MatchRequests requests) {
    if (requests.received.isEmpty && requests.sent.isEmpty) {
      return _Message(
        id: '${ScreenIds.twins}.no-requests',
        title: 'No requests',
        text: 'When someone sends you a match request, it shows up here.',
      );
    }
    return ListView(
      padding: const EdgeInsets.symmetric(vertical: 8),
      children: [
        const _Section('Received'),
        if (requests.received.isEmpty) const _None(),
        for (final entry in requests.received)
          _UserRow(
            key: ValueKey('received-${entry.user.id}'),
            user: entry.user,
            relation: Relation.requestReceived,
            onChanged: (next) => _relationChanged(entry.user, next),
            id: '${ScreenIds.twins}.person.${entry.user.id}',
            onTap: () => _openCinema(entry.user),
          ),
        const _Section('Sent'),
        if (requests.sent.isEmpty)
          const _None(text: "You haven't sent any match requests."),
        for (final entry in requests.sent)
          _UserRow(
            key: ValueKey('sent-${entry.user.id}'),
            user: entry.user,
            relation: Relation.requestSent,
            onChanged: (next) => _relationChanged(entry.user, next),
            id: '${ScreenIds.twins}.person.${entry.user.id}',
            onTap: () => _openCinema(entry.user),
          ),
      ],
    );
  }

  /// M-TWINS-02.matches. Messaging a match comes with chat's private messages (T-11).
  Widget _matchesTab(MatchList list) {
    if (list.matches.isEmpty) {
      return const _Message(title: "You don't have any matches yet.");
    }
    return ListView(
      padding: const EdgeInsets.symmetric(vertical: 8),
      children: [
        for (final entry in list.matches)
          _UserRow(
            key: ValueKey('match-${entry.user.id}'),
            user: entry.user,
            relation: Relation.matched,
            onChanged: (next) => _relationChanged(entry.user, next),
            id: '${ScreenIds.twins}.person.${entry.user.id}',
            onTap: () => _openCinema(entry.user),
          ),
      ],
    );
  }
}

/// One user in a list: avatar, name with tick, an optional line and badge, and the relation
/// button.
class _UserRow extends StatelessWidget {
  const _UserRow({
    super.key,
    required this.user,
    required this.relation,
    required this.onChanged,
    this.subtitle,
    this.badge,
    this.onTap,
    this.id,
  });

  final UserCard user;
  final Relation relation;
  final ValueChanged<Relation> onChanged;
  final String? subtitle;
  final Widget? badge;
  final VoidCallback? onTap;

  /// The row's test id (`M-TWINS-02.twin`), or none.
  final String? id;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context).textTheme;
    final row = InkWell(
      onTap: onTap,
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 10),
        child: Row(
          children: [
            UserAvatar(user: user),
            const SizedBox(width: 12),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  UserName(user: user, style: theme.titleMedium),
                  if (subtitle case final line?)
                    Text(
                      line,
                      style: theme.bodySmall?.copyWith(
                        color: context.palette.textSecondary,
                      ),
                    ),
                  if (badge case final pill?)
                    Padding(
                      padding: const EdgeInsets.only(top: 4),
                      child: pill,
                    ),
                ],
              ),
            ),
            const SizedBox(width: 8),
            // Flexible, so a long failure message wraps instead of overflowing the row.
            Flexible(
              child: RelationButton(
                user: user,
                relation: relation,
                onChanged: onChanged,
              ),
            ),
          ],
        ),
      ),
    );
    return switch (id) {
      final id? => TestId(id, child: row),
      null => row,
    };
  }
}

class _Section extends StatelessWidget {
  const _Section(this.title);

  final String title;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(16, 12, 16, 4),
    child: Text(title, style: Theme.of(context).textTheme.titleSmall),
  );
}

class _None extends StatelessWidget {
  const _None({this.text = 'None yet.'});

  final String text;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 4),
    child: Text(
      text,
      style: Theme.of(context).textTheme.bodyMedium
          ?.copyWith(color: context.palette.textSecondary),
    ),
  );
}

/// A whole tab's message: a gate, an empty list or a failure.
class _Message extends StatelessWidget {
  const _Message({required this.title, this.text, this.id});

  final String title;
  final String? text;

  /// The message's test id, for the states a test checks.
  final String? id;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context).textTheme;
    final message = Center(
      child: Padding(
        padding: const EdgeInsets.all(24),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(title, textAlign: TextAlign.center, style: theme.titleMedium),
            if (text case final line?) ...[
              const SizedBox(height: 8),
              Text(
                line,
                textAlign: TextAlign.center,
                style: theme.bodyMedium?.copyWith(
                  color: context.palette.textSecondary,
                ),
              ),
            ],
          ],
        ),
      ),
    );
    return switch (id) {
      final id? => TestId(id, child: message),
      null => message,
    };
  }
}

/// Opens Film twins from Home's app bar, until M-HOME-01's requests and twins section is built
/// (Home has the For you shelves so far).
class FilmTwinsButton extends StatelessWidget {
  const FilmTwinsButton({super.key});

  @override
  Widget build(BuildContext context) => TestId(
    '${ScreenIds.home}.film-twins',
    child: IconButton(
      icon: const Icon(Icons.people_outline),
      tooltip: 'Film twins',
      onPressed: () => context.push(Routes.twins),
    ),
  );
}

/// Whether [frame] can change a request or a match of this user: a `match_*` notice arriving,
/// or notices deleted (a withdrawn request's notice is; the frame does not say which kind, and
/// reading the lists again is cheap).
bool isMatchFrame(LiveFrame frame) => switch (frame.type) {
  'notification.created' || 'notification.updated' => switch (frame.object) {
    {'notification': {'kind': final String kind}} => kind.startsWith('match_'),
    _ => false,
  },
  'notification.deleted' => true,
  _ => false,
};
