import 'dart:async';

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/live_updates.dart';
import '../../app/notification_center.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/api/conversations.dart';
import '../../core/live/live_connection.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import '../chat/widgets.dart' show ChatAvatar;
import 'data.dart';
import 'twin_sheets.dart';

/// M-TWINS-02 · Film twins (FR-09.2–FR-09.4, FR-10.4): the twins (best match first, at most
/// 20), the match requests and the matches as tabs (`?tab=requests|matches`). A twin's row opens
/// its detail sheet (M-TWINS-01). With too few ratings the Twins tab rates popular films
/// instead. Decline and Withdraw ask first; a match shows the matched moment. A match
/// notification reloads the lists (UI-182).
class TwinsScreen extends StatefulWidget {
  const TwinsScreen({super.key, this.tab});

  /// `requests` or `matches`; anything else is the Twins tab.
  final String? tab;

  @override
  State<TwinsScreen> createState() => _TwinsScreenState();
}

enum _Tab { twins, requests, matches }

class _TwinsScreenState extends State<TwinsScreen> with LiveUpdates {
  static const id = ScreenIds.twins;

  late _Tab _tab = switch (widget.tab) {
    'requests' => _Tab.requests,
    'matches' => _Tab.matches,
    _ => _Tab.twins,
  };

  api.TwinList? _twins;
  api.MatchRequests? _requests;
  api.MatchList? _matches;
  Object? _error;
  bool _loading = true;
  bool _started = false;

  /// Relations changed here, by user id.
  final Map<String, api.Relation> _changed = {};
  final Map<String, String> _errors = {};
  String? _busy;

  api.SolarisApi get _api => AppScope.of(context).api;

  /// Ticks on every change of this page, so the twin sheet (its own route, which this page's
  /// rebuild does not reach) redraws its relation button too (RR-024).
  final _changes = ValueNotifier<int>(0);

  @override
  void setState(VoidCallback fn) {
    super.setState(fn);
    _changes.value++;
  }

  @override
  void dispose() {
    _changes.dispose();
    super.dispose();
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_started) {
      _started = true;
      unawaited(_load());
    }
  }

  @override
  void onLiveFrame(LiveFrame frame) {
    final update = NotificationUpdate.of(frame);
    if (update is NotificationsDeleted) unawaited(_load(quiet: true));
    if (update is NotificationArrived) {
      final kind = update.notification.kind;
      if (kind == api.NotificationKind.matchRequested ||
          kind == api.NotificationKind.matchApproved) {
        unawaited(_load(quiet: true));
      }
    }
  }

  @override
  void onLiveResync() => unawaited(_load(quiet: true));

  /// Reads the three lists. [quiet] keeps them on the screen; [asked] (a pull to refresh) also
  /// says when it failed.
  Future<void> _load({bool quiet = false, bool asked = false}) async {
    if (!quiet) {
      setState(() {
        _loading = true;
        _error = null;
      });
    }
    try {
      final results = await Future.wait([
        _api.matches.twinList(),
        _api.matches.matchRequests(),
        _api.matches.matchList(),
      ]);
      if (!mounted) return;
      setState(() {
        _twins = results[0] as api.TwinList;
        _requests = results[1] as api.MatchRequests;
        _matches = results[2] as api.MatchList;
        _changed.clear();
        _error = null;
        _loading = false;
      });
    } on Object catch (error) {
      if (!mounted) return;
      setState(() {
        if (!quiet || _twins == null) _error = error;
        _loading = false;
      });
      if (asked && _twins != null) {
        showToast(
          context,
          failureText(
            error,
            'Something went wrong. Please try again in a moment.',
          ),
          kind: ToastKind.error,
        );
      }
    }
  }

  int? _percentOf(String userId) => _twins?.twins
      .where((twin) => twin.user.id == userId)
      .map((twin) => twin.matchPercent)
      .firstOrNull;

  api.Relation _relationOf(String userId, api.Relation fallback) =>
      _changed[userId] ?? fallback;

  /// The toast for an answer to a request that was withdrawn in the meantime (UI-182).
  static const _goneText = 'This request is no longer available.';

  /// Runs [call] for [user]'s relation button. With [answering] (Accept, Decline), a `404` means
  /// the request was withdrawn in the meantime (UI-182): a toast says so, the row leaves the
  /// lists and they are read again, instead of an error under the row.
  Future<void> _run(
    api.UserCard user,
    Future<api.Relation> Function() call, {
    bool answering = false,
  }) async {
    setState(() {
      _busy = user.id;
      _errors.remove(user.id);
    });
    try {
      final next = await call();
      if (!mounted) return;
      setState(() => _changed[user.id] = next);
      _moved(user, next);
      if (next == api.Relation.matched) {
        await showMatchedMoment(
          context,
          user: user,
          percent: _percentOf(user.id),
          onMessage: () => unawaited(_message(user)),
        );
      }
    } on Object catch (error) {
      if (!mounted) return;
      if (answering && isNotFound(error)) {
        showToast(context, _goneText, kind: ToastKind.info);
        setState(() => _changed[user.id] = api.Relation.none);
        _moved(user, api.Relation.none);
        unawaited(_load(quiet: true));
      } else {
        setState(() => _errors[user.id] = relationError(error, user.username));
      }
    } finally {
      if (mounted) setState(() => _busy = null);
    }
  }

  /// Moves [user] between the Requests and Matches lists after a change here.
  void _moved(api.UserCard user, api.Relation relation) {
    final requests = _requests;
    final matches = _matches;
    setState(() {
      if (requests != null) {
        _requests = api.MatchRequests(
          received: requests.received
              .where((e) => e.user.id != user.id)
              .toList(),
          sent: [
            if (relation == api.Relation.requestSent)
              api.RequestEntry(sentAt: DateTime.now(), user: user),
            ...requests.sent.where((e) => e.user.id != user.id),
          ],
        );
      }
      if (matches != null && relation == api.Relation.matched) {
        _matches = api.MatchList(
          matches: [
            api.MatchEntry(matchedAt: DateTime.now(), user: user),
            ...matches.matches.where((e) => e.user.id != user.id),
          ],
        );
      }
    });
  }

  void _send(api.UserCard user) => unawaited(
    _run(user, () async {
      final answer = await _api.matches.sendRequest(
        body: api.NewMatchRequest(userId: user.id),
      );
      return answer.outcome == api.MatchRequestResult.matched
          ? api.Relation.matched
          : api.Relation.requestSent;
    }),
  );

  void _accept(api.UserCard user) => unawaited(
    _run(user, () async {
      await _api.matches.approveRequest(userId: user.id);
      unawaited(_clearNotice(user.id));
      return api.Relation.matched;
    }, answering: true),
  );

  Future<void> _withdraw(api.UserCard user) async {
    final yes = await showConfirmation(
      context,
      id: '$id.withdraw-confirmation',
      title: 'Withdraw your request?',
      text:
          "${user.username} won't be told. You can send a new request any time.",
      confirmLabel: 'Withdraw',
      cancelLabel: 'Keep request',
      cancelElement: 'keep',
      destructive: false,
    );
    if (!yes || !mounted) return;
    await _run(user, () async {
      await _api.matches.withdrawRequest(userId: user.id);
      return api.Relation.none;
    });
  }

  Future<void> _decline(api.UserCard user) async {
    final yes = await showConfirmation(
      context,
      id: '$id.decline-confirmation',
      title: "Decline ${user.username}'s request?",
      text:
          "${user.username} won't be told. You can still send them a request later.",
      confirmLabel: 'Decline',
      cancelLabel: 'Keep request',
      cancelElement: 'keep',
      destructive: false,
    );
    if (!yes || !mounted) return;
    await _run(user, () async {
      await _api.matches.declineRequest(userId: user.id);
      unawaited(_clearNotice(user.id));
      return api.Relation.none;
    }, answering: true);
  }

  /// Marks the "Match request from {name}" notice read once it is answered here (UI-157).
  Future<void> _clearNotice(String userId) async {
    final client = _api;
    final center = AppScope.of(context).notifications;
    try {
      final unread = await client.notification.listNotifications(
        page: 1,
        unread: true,
      );
      for (final notice in unread.items) {
        if (notice.kind == api.NotificationKind.matchRequested &&
            notice.actor?.id == userId) {
          if (center != null) {
            await center.markRead(notice);
          } else {
            await client.notification.markRead(id: notice.id);
          }
        }
      }
    } on Object {
      // The notice stays unread; opening it marks it read.
    }
  }

  Future<void> _message(api.UserCard user) async {
    try {
      final room = await openConversation(_api, user.id);
      if (mounted) unawaited(context.push(Paths.chat(room)));
    } on Object catch (error) {
      if (!mounted) return;
      showToast(
        context,
        isNotFound(error)
            ? "${user.username} isn't available."
            : failureText(error, "Couldn't open the conversation. Try again."),
        kind: ToastKind.error,
      );
    }
  }

  RelationButton _button(
    api.UserCard user,
    api.Relation fallback, {
    RelationButtonSize size = RelationButtonSize.s,
    int? percent,
  }) => RelationButton(
    relation: _relationOf(user.id, fallback),
    name: user.username,
    size: size,
    // In a row only Accept is red (M-TWINS-02.twins).
    quiet:
        size == RelationButtonSize.s ||
        (percent != null && percent < lowMatchPercent),
    busy: _busy == user.id,
    error: _errors[user.id],
    onSend: () => _send(user),
    onWithdraw: () => unawaited(_withdraw(user)),
    onAccept: () => _accept(user),
    onDecline: () => unawaited(_decline(user)),
    onMessage: () => unawaited(_message(user)),
  );

  Future<void> _openDetail(api.TwinCard twin) => showTwinDetail(
    context,
    userId: twin.user.id,
    username: twin.user.username,
    changes: _changes,
    relationButton: (detail, size) => _button(
      detail.user,
      detail.relation,
      size: size,
      percent: detail.matchPercent,
    ),
  );

  void _pick(_Tab tab) {
    if (tab == _tab) return;
    setState(() => _tab = tab);
  }

  @override
  Widget build(BuildContext context) {
    final waiting = _requests?.received.length ?? 0;
    return SolarisScaffold(
      id: id,
      scrollable: false,
      padding: EdgeInsets.zero,
      appBar: const SolarisAppBar(title: 'Film twins'),
      onRefresh: () => _load(quiet: true, asked: true),
      body: Column(
        children: [
          SolarisTabs(
            id: '$id.tab',
            tabs: [
              const TabItem('twins', 'Twins'),
              TabItem(
                'requests',
                'Requests',
                badge: waiting,
                badgeLabel: '$waiting waiting',
              ),
              const TabItem('matches', 'Matches'),
            ],
            selected: _tab.name,
            onSelect: (value) => _pick(_Tab.values.byName(value)),
          ),
          Expanded(child: _content()),
        ],
      ),
    );
  }

  Widget _content() {
    final error = _error;
    if (_loading && _twins == null) {
      return ListView(
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        children: const [
          Skeleton.row(),
          SizedBox(height: SolarisSpacing.s3),
          Skeleton.row(),
          SizedBox(height: SolarisSpacing.s3),
          Skeleton.row(),
        ],
      );
    }
    if (error != null) {
      return ListView(
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        children: [
          ErrorState(
            id: '$id.error',
            text: failureText(
              error,
              "Couldn't load your film twins. Check your connection and try again.",
            ),
            onRetry: () => unawaited(_load()),
          ),
        ],
      );
    }
    return switch (_tab) {
      _Tab.twins => _twinsTab(),
      _Tab.requests => _requestsTab(),
      _Tab.matches => _matchesTab(),
    };
  }

  Widget _twinsTab() {
    final list = _twins!;
    if (list.status == api.TwinListStatus.tooFewRatings) {
      return QuickRate(
        id: id,
        needed: list.ratingsNeeded,
        onRated: () => unawaited(_load(quiet: true)),
      );
    }
    if (list.status == api.TwinListStatus.unavailable) {
      return ListView(
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        children: const [
          EmptyState(
            id: '$id.unavailable',
            icon: Symbols.cloud_off_rounded,
            title: 'Film twins are resting',
            text: "We can't work out your film twins right now. Try again in a little while.",
          ),
        ],
      );
    }
    return ListView(
      padding: const EdgeInsets.only(bottom: SolarisSpacing.s8),
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(
            SolarisSpacing.s4,
            SolarisSpacing.s3,
            SolarisSpacing.s4,
            SolarisSpacing.s1,
          ),
          child: Text(
            'Your 20 closest matches, by taste. Updated daily.',
            style: context.type.bodyM.copyWith(
              color: context.colors.textSecondary,
            ),
          ),
        ),
        if (list.twins.isEmpty)
          const Gutter(
            child: EmptyState(
              id: '$id.no-twins',
              icon: Symbols.group_rounded,
              title: 'No film twins yet',
              text: "Nobody's ratings are close enough to yours yet. Keep rating films.",
            ),
          ),
        for (final twin in list.twins)
          _PersonRow(
            user: twin.user,
            subtitle: sharedFavorites(twin.sharedFavoritesCount),
            percent: twin.matchPercent,
            testId: '$id.twin',
            onTap: () => unawaited(_openDetail(twin)),
            action: _button(
              twin.user,
              twin.relation,
              percent: twin.matchPercent,
            ),
          ),
      ],
    );
  }

  Widget _requestsTab() {
    final requests = _requests!;
    if (requests.received.isEmpty && requests.sent.isEmpty) {
      return ListView(
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        children: const [
          EmptyState(
            id: '$id.no-requests',
            icon: Symbols.mark_email_read_rounded,
            title: 'No requests',
            text: 'When someone sends you a match request, it shows up here.',
          ),
        ],
      );
    }
    return ListView(
      padding: const EdgeInsets.only(bottom: SolarisSpacing.s8),
      children: [
        if (requests.received.isNotEmpty) ...[
          const _Heading('Received', meta: 'Newest first'),
          for (final entry in requests.received)
            _PersonRow(
              user: entry.user,
              subtitle: 'Sent ${sentAgo(entry.sentAt)}',
              percent: entry.matchPercent ?? _percentOf(entry.user.id),
              onTap: () => context.push(Paths.cinema(entry.user.username)),
              action: _button(entry.user, api.Relation.requestReceived),
            ),
        ],
        if (requests.sent.isNotEmpty) ...[
          const _Heading('Sent'),
          for (final entry in requests.sent)
            _PersonRow(
              user: entry.user,
              subtitle: 'Sent ${sentAgo(entry.sentAt)}',
              percent: entry.matchPercent ?? _percentOf(entry.user.id),
              onTap: () => context.push(Paths.cinema(entry.user.username)),
              action: _button(entry.user, api.Relation.requestSent),
            ),
        ],
      ],
    );
  }

  Widget _matchesTab() {
    final matches = _matches!.matches;
    if (matches.isEmpty) {
      return ListView(
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        children: const [
          EmptyState(
            id: '$id.no-matches',
            icon: Symbols.favorite_rounded,
            title: 'No matches yet',
            text:
                'When you and a twin both approve, you can message each other.',
          ),
        ],
      );
    }
    return ListView(
      padding: const EdgeInsets.only(bottom: SolarisSpacing.s8),
      children: [
        for (final entry in matches)
          _PersonRow(
            user: entry.user,
            subtitle: 'Matched ${shortDate(entry.matchedAt)}',
            percent: entry.matchPercent ?? _percentOf(entry.user.id),
            onTap: () => context.push(Paths.cinema(entry.user.username)),
            action: _button(entry.user, api.Relation.matched),
          ),
      ],
    );
  }
}

class _Heading extends StatelessWidget {
  const _Heading(this.text, {this.meta});

  final String text;
  final String? meta;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(
      SolarisSpacing.s4,
      SolarisSpacing.s5,
      SolarisSpacing.s4,
      SolarisSpacing.s1,
    ),
    child: Row(
      children: [
        Expanded(child: DisplayText(text, style: context.type.displayS)),
        if (meta != null)
          Text(
            meta!.toUpperCase(),
            style: context.type.monoS.copyWith(
              color: context.colors.textTertiary,
            ),
          ),
      ],
    ),
  );
}

/// Below this match a twin is still listed, with a quieter Send request (UI-168): the twins
/// design draws no low-match case, and a 1% match is hardly a film twin.
const lowMatchPercent = 10;

/// A person on the twins page: avatar, name (with the blue tick), a line under it, the match
/// and the relation button. [onTap] opens the twin's detail, or the cinema off the Twins tab.
class _PersonRow extends StatelessWidget {
  const _PersonRow({
    required this.user,
    required this.subtitle,
    required this.percent,
    required this.onTap,
    required this.action,
    this.testId,
  });

  final api.UserCard user;
  final String subtitle;
  final int? percent;
  final VoidCallback onTap;
  final Widget action;
  final String? testId;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    // The display name, else the username; with a display name the handle leads the
    // subtitle, "@deniz · 4 shared favorites" (BG-SOC-02, as the web).
    final name = nameOf(user);
    final line = withHandle(user, subtitle);
    final tick = user.verified ? ', ${verifiedAs(user.accountType)}' : '';
    final row = Semantics(
      button: true,
      label: '$name$tick, $line',
      excludeSemantics: true,
      child: InkWell(
        onTap: onTap,
        child: ConstrainedBox(
          constraints: const BoxConstraints(minHeight: 72),
          child: Row(
            children: [
              ChatAvatar(
                name: name,
                username: user.username,
                photoVersion: user.photoVersion,
                size: 48,
              ),
              const SizedBox(width: SolarisSpacing.s3),
              Expanded(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      children: [
                        Flexible(
                          child: Text(
                            name,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: context.type.titleM,
                          ),
                        ),
                        if (user.verified) ...[
                          const SizedBox(width: SolarisSpacing.s1),
                          BlueTick(size: 16, accountType: user.accountType),
                        ],
                      ],
                    ),
                    Text(
                      line,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: context.type.bodyM.copyWith(
                        color: colors.textSecondary,
                      ),
                    ),
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    );
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4),
      decoration: BoxDecoration(
        border: Border(bottom: BorderSide(color: colors.outlineSubtle)),
      ),
      child: Row(
        children: [
          Expanded(child: withTestId(testId, row)),
          if (percent != null) ...[
            const SizedBox(width: SolarisSpacing.s2),
            MatchBadge(percent: percent!),
          ],
          const SizedBox(width: SolarisSpacing.s2),
          action,
        ],
      ),
    );
  }
}
