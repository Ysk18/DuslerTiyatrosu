import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import '../catalog/parts.dart' show LoadFailed;
import 'chat_data.dart';
import 'parts.dart';

/// M-CHAT-02: public rooms, most members first; the search covers names and descriptions
/// (FR-11.2). A room opens its preview (M-CHAT-03).
class DiscoverScreen extends StatefulWidget {
  const DiscoverScreen({super.key});

  @override
  State<DiscoverScreen> createState() => _DiscoverScreenState();
}

class _DiscoverScreenState extends State<DiscoverScreen> {
  static const _id = ScreenIds.discoverRooms;

  final _search = TextEditingController();
  Timer? _debounce;

  /// Answers to an older query are dropped.
  int _query = 0;
  final _rooms = <PublicRoomView>[];
  int _page = 1;
  bool _more = false;
  bool _loading = true;
  bool _failed = false;
  bool _loadingMore = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_query == 0) _load();
  }

  @override
  void dispose() {
    _debounce?.cancel();
    _search.dispose();
    super.dispose();
  }

  Future<void> _load() async {
    final query = ++_query;
    final api = AppScope.of(context).api;
    final text = _search.text.trim();
    setState(() {
      _loading = true;
      _failed = false;
    });
    try {
      final rooms = await api.chat.publicRooms(
        search: text.isEmpty ? null : text,
      );
      if (!mounted || query != _query) return;
      setState(() {
        _rooms
          ..clear()
          ..addAll(rooms);
        _page = 1;
        _more = rooms.length == ChatLimits.publicRoomsPage;
        _loading = false;
      });
    } on DioException {
      if (!mounted || query != _query) return;
      setState(() {
        _loading = false;
        _failed = true;
      });
    }
  }

  Future<void> _loadMore() async {
    if (_loadingMore || !_more) return;
    final query = _query;
    final api = AppScope.of(context).api;
    final text = _search.text.trim();
    setState(() => _loadingMore = true);
    try {
      final rooms = await api.chat.publicRooms(
        search: text.isEmpty ? null : text,
        page: _page + 1,
      );
      if (!mounted || query != _query) return;
      setState(() {
        final known = {for (final r in _rooms) r.id};
        _rooms.addAll(rooms.where((r) => !known.contains(r.id)));
        _page += 1;
        _more = rooms.length == ChatLimits.publicRoomsPage;
      });
    } on DioException {
      if (mounted) showToast(context, "Couldn't load more rooms. Try again.");
    } finally {
      if (mounted) setState(() => _loadingMore = false);
    }
  }

  void _onSearch(String _) {
    _debounce?.cancel();
    _debounce = Timer(const Duration(milliseconds: 300), _load);
  }

  @override
  Widget build(BuildContext context) => TestId(
    _id,
    child: Scaffold(
      appBar: AppBar(title: const Text('Public rooms')),
      body: Column(
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(
              SolarisSpacing.s4,
              SolarisSpacing.s2,
              SolarisSpacing.s4,
              SolarisSpacing.s2,
            ),
            child: TestId(
              '$_id.search',
              child: TextField(
                controller: _search,
                onChanged: _onSearch,
                textInputAction: TextInputAction.search,
                inputFormatters: [
                  LengthLimitingTextInputFormatter(ChatLimits.searchMax),
                ],
                decoration: const InputDecoration(
                  prefixIcon: Icon(Icons.search),
                  hintText: 'Search rooms',
                ),
              ),
            ),
          ),
          Expanded(child: _list()),
        ],
      ),
    ),
  );

  Widget _list() {
    if (_failed) return LoadFailed(screenId: _id, retry: _load);
    if (_loading && _rooms.isEmpty) {
      return const Center(child: CircularProgressIndicator());
    }
    if (_rooms.isEmpty) {
      // M-CHAT-02.no-public-rooms-found
      return const Align(
        alignment: Alignment.topCenter,
        child: ChatEmpty(
          screenId: _id,
          icon: Icons.travel_explore,
          title: 'No public rooms found',
          text: 'Try another word, or start your own room.',
        ),
      );
    }
    return NotificationListener<ScrollNotification>(
      onNotification: (scroll) {
        if (scroll.metrics.extentAfter < 300) _loadMore();
        return false;
      },
      child: ListView.builder(
        itemCount: _rooms.length + (_more ? 1 : 0),
        itemBuilder: (context, index) {
          if (index == _rooms.length) {
            return const Padding(
              padding: EdgeInsets.all(SolarisSpacing.s4),
              child: Center(child: CircularProgressIndicator()),
            );
          }
          final room = _rooms[index];
          return _PublicRoomRow(
            room: room,
            onTap: () => showRoomPreview(context, room),
          );
        },
      ),
    );
  }
}

class _PublicRoomRow extends StatelessWidget {
  const _PublicRoomRow({required this.room, required this.onTap});

  final PublicRoomView room;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final full = room.members >= ChatLimits.roomMembers;
    final owner = room.owner;
    return TestId(
      '${ScreenIds.discoverRooms}.room.${room.id}',
      child: ListTile(
        onTap: onTap,
        isThreeLine: room.description != null,
        leading: ChatAvatar(name: room.name),
        title: Text(room.name, overflow: TextOverflow.ellipsis),
        subtitle: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            if (owner != null) ChatUserName(user: owner),
            if (room.description != null)
              Text(
                room.description!,
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
              ),
          ],
        ),
        trailing: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          crossAxisAlignment: CrossAxisAlignment.end,
          children: [
            Text(
              '${room.members} / ${ChatLimits.roomMembers}',
              style: SolarisText.monoS.copyWith(
                color: full ? palette.textSecondary : palette.textPrimary,
              ),
            ),
            if (full)
              Text(
                'FULL',
                style: SolarisText.monoS.copyWith(color: palette.warningText),
              ),
          ],
        ),
      ),
    );
  }
}

/// M-CHAT-03: a public room before joining it, without its messages (FR-11.2, FR-11.4).
/// Join opens the room and says "You joined the room".
Future<void> showRoomPreview(BuildContext context, PublicRoomView room) =>
    showModalBottomSheet<void>(
      context: context,
      showDragHandle: true,
      isScrollControlled: true,
      builder: (_) => _RoomPreview(room: room, parent: context),
    );

class _RoomPreview extends StatefulWidget {
  const _RoomPreview({required this.room, required this.parent});

  final PublicRoomView room;

  /// The screen under the sheet: it opens the room after the sheet closes.
  final BuildContext parent;

  @override
  State<_RoomPreview> createState() => _RoomPreviewState();
}

class _RoomPreviewState extends State<_RoomPreview> {
  static const _id = ScreenIds.roomPreview;

  bool _joining = false;
  String? _error;

  Future<void> _join() async {
    final api = AppScope.of(context).api;
    setState(() {
      _joining = true;
      _error = null;
    });
    try {
      final membership = await api.chat.joinPublicRoom(room: widget.room.id);
      if (!mounted) return;
      final parent = widget.parent;
      Navigator.of(context).pop();
      if (!parent.mounted) return;
      showToast(parent, 'You joined the room');
      // The room replaces Discover: Back goes to the Rooms tab.
      parent.pushReplacement(Routes.roomOf(membership.room));
    } on DioException catch (error) {
      if (!mounted) return;
      setState(() {
        _joining = false;
        _error = joinErrorText(error);
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final theme = Theme.of(context).textTheme;
    final room = widget.room;
    final full = room.members >= ChatLimits.roomMembers;
    final owner = room.owner;
    return TestId(
      _id,
      child: SafeArea(
        child: Padding(
          padding: const EdgeInsets.fromLTRB(
            SolarisSpacing.s4,
            0,
            SolarisSpacing.s4,
            SolarisSpacing.s4,
          ),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Row(
                children: [
                  ChatAvatar(name: room.name, size: SolarisSize.avatarL / 1.5),
                  const SizedBox(width: SolarisSpacing.s3),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(room.name, style: theme.titleLarge),
                        if (owner != null)
                          ChatUserName(
                            user: owner,
                            style: theme.bodyMedium?.copyWith(
                              color: palette.textSecondary,
                            ),
                          ),
                      ],
                    ),
                  ),
                ],
              ),
              if (room.description != null) ...[
                const SizedBox(height: SolarisSpacing.s3),
                Text(room.description!, style: theme.bodyLarge),
              ],
              const SizedBox(height: SolarisSpacing.s3),
              Row(
                children: [
                  Icon(
                    Icons.group_outlined,
                    size: SolarisSpacing.s4,
                    color: palette.textSecondary,
                  ),
                  const SizedBox(width: SolarisSpacing.s1),
                  Text(
                    '${room.members} / ${ChatLimits.roomMembers} members',
                    style: theme.bodyMedium?.copyWith(
                      color: palette.textSecondary,
                    ),
                  ),
                ],
              ),
              if (_error != null) ...[
                const SizedBox(height: SolarisSpacing.s3),
                Text(
                  _error!,
                  style: theme.bodyMedium?.copyWith(color: palette.dangerText),
                ),
              ],
              const SizedBox(height: SolarisSpacing.s5),
              TestId(
                '$_id.join',
                child: FilledButton(
                  onPressed: full || _joining ? null : _join,
                  child: Text(full ? 'This room is full' : 'Join room'),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
