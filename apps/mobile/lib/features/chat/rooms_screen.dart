import 'dart:async';

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/app_shell.dart' show countedUnread;
import '../../app/live_updates.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../app/shell_actions.dart';
import '../../core/live/live_connection.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'widgets.dart';

/// M-CHAT-01 · Rooms tab (FR-11.14, FR-11.16): my rooms and my private conversations, each tab
/// with its unread total; Create, Join code and Discover; a row opens the room. The tab's badge
/// in the bottom navigation is the unread total of both.
class RoomsScreen extends StatefulWidget {
  const RoomsScreen({super.key, this.messages = false});

  /// Opens on the Messages side (private conversations).
  final bool messages;

  @override
  State<RoomsScreen> createState() => _RoomsScreenState();
}

enum _Tab { rooms, messages }

class _RoomsScreenState extends State<RoomsScreen> with LiveUpdates {
  static const id = ScreenIds.rooms;

  List<api.MyRoomView>? _rooms;
  String? _me;

  /// The titles of the films that last messages are spoilers about, asked once each.
  final _films = <int, String>{};
  final _asked = <int>{};
  Object? _error;
  late var _tab = widget.messages ? _Tab.messages : _Tab.rooms;
  var _loading = false;

  /// The side was chosen (by the route or a tap): the first load no longer picks it (UI-148).
  late var _tabChosen = widget.messages;

  /// The router, watched so the list reloads when it is shown again.
  GoRouter? _router;

  /// Another screen covers the list, or another tab is shown.
  var _away = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final router = GoRouter.maybeOf(context);
    if (router != _router) {
      _router?.routerDelegate.removeListener(_routeChanged);
      _router = router?..routerDelegate.addListener(_routeChanged);
    }
    if (_rooms == null && _error == null && !_loading) unawaited(_load());
  }

  @override
  void dispose() {
    _router?.routerDelegate.removeListener(_routeChanged);
    super.dispose();
  }

  /// Reloads when the list is shown again: after a room was created, joined or left. Waiting for
  /// the pushed screen is not enough: the room replaces the screen that created or joined it
  /// (`pushReplacement`), and go_router never completes the replaced screen's push.
  void _routeChanged() {
    final router = _router;
    if (router == null ||
        !mounted ||
        router.routerDelegate.currentConfiguration.isEmpty) {
      return;
    }
    final away = router.state.matchedLocation != Paths.rooms;
    if (_away && !away) unawaited(_load());
    _away = away;
  }

  Future<void> _load() async {
    _loading = true;
    final scope = AppScope.of(context);
    try {
      final rooms = await scope.api.chat.myRooms();
      final me =
          scope.session.me?.id ??
          await scope.api.auth
              .me()
              .then<String?>((me) => me.id)
              .catchError((Object _) => null);
      if (!mounted) return;
      _askFilms(rooms);
      setState(() {
        _me = me;
        _rooms = rooms;
        _error = null;
        if (!_tabChosen) {
          _tabChosen = true;
          _tab = _firstTab(rooms);
        }
      });
      scope.badges?.rooms = countedUnread(rooms);
    } on Object catch (error) {
      if (mounted) setState(() => _error = error);
    } finally {
      _loading = false;
    }
  }

  /// Loads the titles of the films that last messages are spoilers about ("Spoiler · Aftersun").
  void _askFilms(List<api.MyRoomView> rooms) {
    final catalog = AppScope.of(context).api.catalog;
    for (final room in rooms) {
      final film = room.lastMessage?.spoiler?.film;
      if (film == null || !_asked.add(film)) continue;
      unawaited(
        catalog
            .film(id: film)
            .then((page) {
              if (mounted) setState(() => _films[film] = page.film.title);
            })
            .catchError((Object _) {}),
      );
    }
  }

  @override
  void onLiveFrame(LiveFrame frame) {
    if (frame.type.startsWith('chat.')) unawaited(_load());
  }

  @override
  void onLiveResync() => unawaited(_load());

  /// Opens [path]; the list reloads when it is shown again ([_routeChanged]).
  Future<void> _open(String path) => context.push(path);

  @override
  Widget build(BuildContext context) {
    final rooms = _rooms;
    final error = _error;
    return SolarisScaffold(
      id: id,
      appBar: SolarisAppBar(
        id: id,
        title: 'Rooms',
        leading: AppBarLeading.none,
        actions: const [NotificationsBell(screenId: id)],
      ),
      onRefresh: _load,
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          _Tabs(
            tab: _tab,
            rooms: _unread(rooms, direct: false),
            messages: _unread(rooms, direct: true),
            onChanged: (tab) => setState(() {
              _tab = tab;
              _tabChosen = true;
            }),
          ),
          const SizedBox(height: SolarisSpacing.s3),
          if (_tab == _Tab.rooms) ...[
            Row(
              children: [
                Expanded(
                  child: _Action(
                    id: '$id.create',
                    icon: Symbols.add_rounded,
                    label: 'Create',
                    onTap: () => unawaited(_open(Paths.createRoom)),
                  ),
                ),
                const SizedBox(width: SolarisSpacing.s2),
                Expanded(
                  child: _Action(
                    id: '$id.join-code',
                    icon: Symbols.key_rounded,
                    label: 'Join code',
                    onTap: () => unawaited(_open(Paths.joinWithCode)),
                  ),
                ),
                const SizedBox(width: SolarisSpacing.s2),
                Expanded(
                  child: _Action(
                    id: '$id.discover',
                    icon: Symbols.travel_explore_rounded,
                    label: 'Discover',
                    accent: true,
                    onTap: () => unawaited(_open(Paths.discoverRooms)),
                  ),
                ),
              ],
            ),
            const SizedBox(height: SolarisSpacing.s2),
          ],
          if (rooms != null)
            ..._list(rooms)
          else if (error != null)
            ErrorState(id: '$id.error', onRetry: () => unawaited(_load()))
          else
            const RowsLoading(),
        ],
      ),
    );
  }

  /// The side to open on (UI-148): Messages when there are conversations but no rooms, or
  /// unread messages only in conversations; Rooms otherwise.
  static _Tab _firstTab(List<api.MyRoomView> all) {
    bool isDirect(api.MyRoomView room) => room.kind == api.RoomKind.direct;
    final rooms = all.where((room) => !isDirect(room));
    final direct = all.where(isDirect);
    if (direct.isEmpty) return _Tab.rooms;
    if (rooms.isEmpty) return _Tab.messages;
    final roomsUnread = countedUnread(rooms);
    final directUnread = countedUnread(direct);
    return roomsUnread == 0 && directUnread > 0 ? _Tab.messages : _Tab.rooms;
  }

  /// The tab's total: muted rooms stay out (BG-CHAT-12).
  int _unread(List<api.MyRoomView>? rooms, {required bool direct}) =>
      countedUnread(
        (rooms ?? const []).where(
          (room) => (room.kind == api.RoomKind.direct) == direct,
        ),
      );

  List<Widget> _list(List<api.MyRoomView> all) {
    final direct = _tab == _Tab.messages;
    final rooms = all
        .where((room) => (room.kind == api.RoomKind.direct) == direct)
        .toList();
    if (rooms.isEmpty) {
      return [
        const SizedBox(height: SolarisSpacing.s8),
        if (direct)
          EmptyState(
            id: '$id.empty',
            icon: Symbols.join_inner_rounded,
            title: 'No conversations yet',
            text: 'You can message people once you are film twins.',
            actionLabel: 'Find your film twin',
            onAction: () => unawaited(_open(Paths.twins())),
            card: false,
          )
        else
          EmptyState(
            id: '$id.empty',
            icon: Symbols.forum_rounded,
            title: 'No rooms yet',
            text: 'Join a public room, use an invite code, or start your own.',
            actionLabel: 'Discover public rooms',
            onAction: () => unawaited(_open(Paths.discoverRooms)),
            card: false,
          ),
      ];
    }
    return [
      for (final room in rooms)
        _RoomRow(
          room: room,
          me: _me,
          spoilerFilm: switch (room.lastMessage?.spoiler?.film) {
            final int film => _films[film],
            null => null,
          },
          onTap: () => unawaited(_open(Paths.room(room.id))),
        ),
    ];
  }
}

/// The Rooms / Messages switch, each side with its unread total.
class _Tabs extends StatelessWidget {
  const _Tabs({
    required this.tab,
    required this.rooms,
    required this.messages,
    required this.onChanged,
  });

  final _Tab tab;
  final int rooms;
  final int messages;
  final ValueChanged<_Tab> onChanged;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    Widget side(_Tab value, String label, int count) {
      final on = tab == value;
      return Expanded(
        child: withTestId(
          'M-CHAT-01.tab.${value.name}',
          Semantics(
            selected: on,
            button: true,
            label: count > 0 ? '$label, $count unread' : label,
            excludeSemantics: true,
            child: Material(
              color: on ? colors.surface3 : Colors.transparent,
              borderRadius: BorderRadius.circular(SolarisRadius.m),
              child: InkWell(
                borderRadius: BorderRadius.circular(SolarisRadius.m),
                onTap: () => onChanged(value),
                child: SizedBox(
                  height: SolarisSize.touchMin - 4,
                  child: Row(
                    mainAxisAlignment: MainAxisAlignment.center,
                    children: [
                      Text(
                        label,
                        style: context.type.labelL.copyWith(
                          color: on ? colors.textPrimary : colors.textSecondary,
                        ),
                      ),
                      if (count > 0) ...[
                        const SizedBox(width: SolarisSpacing.s2),
                        UnreadPill(count: count),
                      ],
                    ],
                  ),
                ),
              ),
            ),
          ),
        ),
      );
    }

    return Container(
      padding: const EdgeInsets.all(SolarisSpacing.s1),
      decoration: BoxDecoration(
        color: colors.surface1,
        borderRadius: BorderRadius.circular(SolarisRadius.l),
      ),
      child: Row(
        children: [
          side(_Tab.rooms, 'Rooms', rooms),
          const SizedBox(width: SolarisSpacing.s1),
          side(_Tab.messages, 'Messages', messages),
        ],
      ),
    );
  }
}

/// Create, Join code and Discover: outlined buttons in one row.
class _Action extends StatelessWidget {
  const _Action({
    required this.id,
    required this.icon,
    required this.label,
    required this.onTap,
    this.accent = false,
  });

  final String id;
  final IconData icon;
  final String label;
  final VoidCallback onTap;
  final bool accent;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return withTestId(
      id,
      Semantics(
        button: true,
        label: label,
        excludeSemantics: true,
        child: Material(
          color: Colors.transparent,
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(SolarisRadius.m),
            side: BorderSide(
              color: accent ? colors.accentText : colors.outlineStrong,
              width: accent ? 2 : 1,
            ),
          ),
          child: InkWell(
            borderRadius: BorderRadius.circular(SolarisRadius.m),
            onTap: onTap,
            child: SizedBox(
              height: SolarisSize.touchMin,
              child: Padding(
                padding: const EdgeInsets.symmetric(
                  horizontal: SolarisSpacing.s2,
                ),
                child: FittedBox(
                  fit: BoxFit.scaleDown,
                  child: Row(
                    children: [
                      Icon(icon, size: 18, color: colors.textPrimary),
                      const SizedBox(width: SolarisSpacing.s1 + 2),
                      Text(label, style: context.type.labelL),
                    ],
                  ),
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// One room or conversation: tile, kind and name, the last message and its time (or the
/// room's size, or the other person), the unread count; a muted room's count is grey.
class _RoomRow extends StatelessWidget {
  const _RoomRow({
    required this.room,
    required this.me,
    required this.spoilerFilm,
    required this.onTap,
  });

  final api.MyRoomView room;
  final String? me;
  final String? spoilerFilm;
  final VoidCallback onTap;

  /// The last message (BG-CHAT-10, UI-036): "{author | You}: {preview}", "Spoiler · {film}",
  /// "Message deleted" or the card's kind. In a conversation the other person's lines carry
  /// no name.
  InlineSpan _lastLine(BuildContext context, api.LastMessageView last) {
    final colors = context.colors;
    final author = last.author;
    final mine = author != null && author.id == me;
    final who = mine
        ? 'You: '
        : room.kind != api.RoomKind.direct && author != null
        ? '${author.username}: '
        : '';
    final List<InlineSpan> body = switch (last.kind) {
      api.ItemKind.deleted => [
        const TextSpan(
          text: 'Message deleted',
          style: TextStyle(fontStyle: FontStyle.italic),
        ),
      ],
      api.ItemKind.card => [
        TextSpan(
          text: last.card?.type == api.RoomCardKind.filmEvent
              ? 'Film Event'
              : 'Movie Night',
        ),
      ],
      api.ItemKind.text when last.spoiler != null => [
        TextSpan(
          text: 'Spoiler',
          style: TextStyle(color: colors.spoilerText),
        ),
        if (spoilerFilm != null) TextSpan(text: ' · $spoilerFilm'),
      ],
      api.ItemKind.text => [TextSpan(text: last.preview ?? '')],
    };
    return TextSpan(
      children: [
        TextSpan(text: who),
        ...body,
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final name = roomName(name: room.name, other: room.other);
    final muted = room.muted;
    final unread = room.unread > 0;
    final loud = unread && !muted;
    final direct = room.kind == api.RoomKind.direct;
    final other = room.other;
    final last = room.lastMessage;
    final lastAt = last == null ? null : DateTime.tryParse(last.createdAt);
    final subtitle = direct
        ? '@${other?.username ?? name}'
        : [
            roomMeta(room.kind, room.members),
            if (room.role == api.RoomRole.owner) 'Owner',
            if (room.role == api.RoomRole.moderator) 'Room mod',
          ].join(' · ');
    final subtitleStyle = type.bodyM.copyWith(
      color: loud ? colors.textPrimary : colors.textSecondary,
    );
    final rowId = 'M-CHAT-01.room.${room.id}';
    final counter = unread
        ? UnreadPill(id: '$rowId.unread', count: room.unread, muted: muted)
        : null;
    return withTestId(
      rowId,
      Semantics(
        button: true,
        label: [
          name,
          if (muted) 'muted',
          if (unread) '${room.unread} unread',
        ].join(', '),
        child: InkWell(
          onTap: onTap,
          child: Container(
            constraints: const BoxConstraints(minHeight: 72),
            padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s3),
            decoration: BoxDecoration(
              border: Border(bottom: BorderSide(color: colors.outlineSubtle)),
            ),
            child: Row(
              children: [
                RoomAvatar(kind: room.kind, name: name, other: other),
                const SizedBox(width: SolarisSpacing.s3),
                Expanded(
                  child: ExcludeSemantics(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Row(
                          children: [
                            KindIcon(kind: room.kind, size: 14),
                            const SizedBox(width: SolarisSpacing.s1),
                            Flexible(
                              child: Text(
                                name,
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: (loud ? type.titleM : type.bodyL)
                                    .copyWith(color: colors.textPrimary),
                              ),
                            ),
                            if (other?.verified ?? false) ...[
                              const SizedBox(width: SolarisSpacing.s1),
                              const BlueTick(size: 16),
                            ],
                            if (muted) ...[
                              const SizedBox(width: SolarisSpacing.s1),
                              withTestId(
                                '$rowId.muted',
                                Icon(
                                  Symbols.notifications_off_rounded,
                                  size: 14,
                                  color: colors.textTertiary,
                                ),
                              ),
                            ],
                          ],
                        ),
                        const SizedBox(height: 2),
                        if (last != null)
                          Text.rich(
                            _lastLine(context, last),
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: subtitleStyle,
                          )
                        else
                          Text(
                            subtitle,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: subtitleStyle,
                          ),
                      ],
                    ),
                  ),
                ),
                if (lastAt != null) ...[
                  const SizedBox(width: SolarisSpacing.s2),
                  Column(
                    crossAxisAlignment: CrossAxisAlignment.end,
                    children: [
                      ExcludeSemantics(
                        child: Text(
                          listTime(lastAt.toLocal()),
                          style: type.labelM.copyWith(
                            color: loud
                                ? colors.accentText
                                : colors.textTertiary,
                          ),
                        ),
                      ),
                      if (counter != null) ...[
                        const SizedBox(height: SolarisSpacing.s1),
                        counter,
                      ],
                    ],
                  ),
                ] else if (counter != null) ...[
                  const SizedBox(width: SolarisSpacing.s2),
                  counter,
                ],
              ],
            ),
          ),
        ),
      ),
    );
  }
}
