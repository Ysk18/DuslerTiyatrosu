import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/app_shell.dart';
import '../../app/live_updates.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/live/live_connection.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import '../catalog/parts.dart' show LoadFailed;
import 'chat_data.dart';
import 'parts.dart';

enum _Tab { rooms, messages }

/// M-CHAT-01: the Rooms tab (FR-11.14, FR-11.16). Rooms and private conversations, each with
/// its unread total; Create, Join code and Discover lead to the other chat screens. Live chat
/// frames reload the list, so the counters, member counts and closed rooms follow. It also
/// reloads whenever the tab is shown again.
class RoomsScreen extends StatefulWidget {
  const RoomsScreen({super.key});

  @override
  State<RoomsScreen> createState() => _RoomsScreenState();
}

class _RoomsScreenState extends State<RoomsScreen> with LiveUpdates {
  static const _id = ScreenIds.rooms;

  /// Frames come in bursts during a Movie Night: the list is read at most every half second.
  static const _reloadEvery = Duration(milliseconds: 500);
  Timer? _reload;

  GoRouter? _router;
  bool _shown = true;

  List<MyRoomView>? _rooms;
  bool _failed = false;
  _Tab _tab = _Tab.rooms;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_router == null) {
      _router = GoRouter.of(context);
      _router!.routerDelegate.addListener(_onRoute);
    }
    if (_rooms == null && !_failed) _load();
  }

  /// Reloads when the user is back on the tab: they read, created, joined or left a room. A
  /// `push` future would miss most of that: it never ends when the pushed screen replaces
  /// itself with the room, and leaving a room goes to the tab directly.
  void _onRoute() {
    if (!mounted) return;
    final shown = _router!.state.matchedLocation == Routes.rooms;
    final back = shown && !_shown;
    _shown = shown;
    if (back) _load();
  }

  @override
  void onLiveFrame(LiveFrame frame) {
    if (!frame.type.startsWith('chat.') || _reload != null) return;
    _reload = Timer(_reloadEvery, () {
      _reload = null;
      if (mounted) _load();
    });
  }

  @override
  void onLiveResync() {
    if (_rooms != null || _failed) _load();
  }

  @override
  void dispose() {
    _reload?.cancel();
    _router?.routerDelegate.removeListener(_onRoute);
    super.dispose();
  }

  Future<void> _load() async {
    final api = AppScope.of(context).api;
    try {
      final rooms = await api.chat.myRooms();
      if (!mounted) return;
      setState(() {
        _rooms = rooms;
        _failed = false;
      });
    } on DioException {
      if (!mounted) return;
      setState(() => _failed = _rooms == null);
    }
  }

  void _open(String location) => unawaited(context.push(location));

  void _retry() {
    setState(() => _failed = false);
    _load();
  }

  @override
  Widget build(BuildContext context) {
    final rooms = _rooms;
    return TestId(
      _id,
      child: Scaffold(
        appBar: AppBar(
          title: const Text('Rooms'),
          actions: const [BellButton(screenId: _id)],
        ),
        body: _failed
            ? LoadFailed(screenId: _id, retry: _retry)
            : rooms == null
            ? const Center(child: CircularProgressIndicator())
            : RefreshIndicator(onRefresh: _load, child: _body(rooms)),
      ),
    );
  }

  Widget _body(List<MyRoomView> all) {
    final rooms = [
      for (final r in all)
        if (r.kind != RoomKind.direct) r,
    ];
    final conversations = [
      for (final r in all)
        if (r.kind == RoomKind.direct) r,
    ];
    int unread(List<MyRoomView> list) =>
        list.fold(0, (sum, room) => sum + room.unread);
    final shown = _tab == _Tab.rooms ? rooms : conversations;

    return ListView(
      physics: const AlwaysScrollableScrollPhysics(),
      padding: const EdgeInsets.only(bottom: SolarisSpacing.s6),
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(
            SolarisSpacing.s4,
            SolarisSpacing.s2,
            SolarisSpacing.s4,
            SolarisSpacing.s3,
          ),
          child: SegmentedButton<_Tab>(
            showSelectedIcon: false,
            segments: [
              ButtonSegment(
                value: _Tab.rooms,
                label: TestId(
                  '$_id.rooms',
                  child: _SegmentLabel('Rooms', unread(rooms)),
                ),
              ),
              ButtonSegment(
                value: _Tab.messages,
                label: TestId(
                  '$_id.messages',
                  child: _SegmentLabel('Messages', unread(conversations)),
                ),
              ),
            ],
            selected: {_tab},
            onSelectionChanged: (selected) =>
                setState(() => _tab = selected.first),
          ),
        ),
        if (_tab == _Tab.rooms)
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: SolarisSpacing.s4),
            child: Wrap(
              spacing: SolarisSpacing.s2,
              runSpacing: SolarisSpacing.s2,
              children: [
                _Action(
                  id: '$_id.create',
                  icon: Icons.add,
                  label: 'Create',
                  onTap: () => _open(Routes.createRoom),
                ),
                _Action(
                  id: '$_id.join-code',
                  icon: Icons.vpn_key_outlined,
                  label: 'Join code',
                  onTap: () => _open(Routes.joinWithCode),
                ),
                _Action(
                  id: '$_id.discover',
                  icon: Icons.travel_explore,
                  label: 'Discover',
                  onTap: () => _open(Routes.discoverRooms),
                ),
              ],
            ),
          ),
        const SizedBox(height: SolarisSpacing.s2),
        if (shown.isEmpty)
          _tab == _Tab.rooms
              // M-CHAT-01.no-rooms-yet
              ? ChatEmpty(
                  screenId: _id,
                  icon: Icons.forum_outlined,
                  title: 'No rooms yet',
                  text: 'Join a public room, use an invite code, or start your own.',
                  action: 'Discover public rooms',
                  actionIcon: Icons.travel_explore,
                  onAction: () => _open(Routes.discoverRooms),
                )
              // M-CHAT-01.no-conversations-yet; the film twins screen adds its link (WBS-9).
              : const ChatEmpty(
                  screenId: _id,
                  icon: Icons.join_inner,
                  title: 'No conversations yet',
                  text: 'You can message people once you are film twins.',
                )
        else
          for (final room in shown)
            _RoomRow(room: room, onTap: () => _open(Routes.roomOf(room.id))),
      ],
    );
  }
}

class _SegmentLabel extends StatelessWidget {
  const _SegmentLabel(this.label, this.unread);

  final String label;
  final int unread;

  @override
  Widget build(BuildContext context) => Row(
    mainAxisSize: MainAxisSize.min,
    children: [
      Text(label),
      if (unread > 0) ...[
        const SizedBox(width: SolarisSpacing.s2),
        Badge(label: Text(unread > 99 ? '99+' : '$unread')),
      ],
    ],
  );
}

class _Action extends StatelessWidget {
  const _Action({
    required this.id,
    required this.icon,
    required this.label,
    required this.onTap,
  });

  final String id;
  final IconData icon;
  final String label;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) => TestId(
    id,
    child: ActionChip(avatar: Icon(icon), label: Text(label), onPressed: onTap),
  );
}

class _RoomRow extends StatelessWidget {
  const _RoomRow({required this.room, required this.onTap});

  final MyRoomView room;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final name = roomName(name: room.name, other: room.other);
    final unread = room.unread > 0;
    final direct = room.kind == RoomKind.direct;
    final kindIcon = switch (room.kind) {
      RoomKind.public => Icons.public,
      RoomKind.private => Icons.lock_outline,
      RoomKind.direct => Icons.person_outline,
    };
    return TestId(
      '${ScreenIds.rooms}.room.${room.id}',
      child: ListTile(
        onTap: onTap,
        leading: ChatAvatar(name: name, person: direct),
        title: direct && room.other != null
            ? ChatUserName(
                user: room.other!,
                style: TextStyle(
                  fontWeight: unread ? FontWeight.w700 : FontWeight.w500,
                ),
              )
            : Text(
                name,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  fontWeight: unread ? FontWeight.w700 : FontWeight.w500,
                ),
              ),
        subtitle: Row(
          children: [
            Icon(
              kindIcon,
              size: SolarisSpacing.s4,
              color: palette.textSecondary,
            ),
            const SizedBox(width: SolarisSpacing.s1),
            Flexible(
              child: Text(
                direct
                    ? kindLabel(room.kind)
                    : '${kindLabel(room.kind)} · ${room.members}/${ChatLimits.roomMembers}',
                overflow: TextOverflow.ellipsis,
              ),
            ),
          ],
        ),
        trailing: unread
            ? TestId(
                '${ScreenIds.rooms}.room.${room.id}.unread',
                child: Semantics(
                  label: '${room.unread} unread',
                  child: ExcludeSemantics(
                    child: Badge(
                      label: Text(room.unread > 99 ? '99+' : '${room.unread}'),
                    ),
                  ),
                ),
              )
            : null,
      ),
    );
  }
}
