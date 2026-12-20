import 'package:dio/dio.dart';
import 'package:flutter/material.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'chat_data.dart';
import 'parts.dart';

/// M-CHAT-08: a room's members by role, longest-standing first (FR-11.16). The owner appoints
/// and demotes room moderators and removes anyone else; a room moderator removes members only
/// (FR-11.5, FR-11.6). Room roles exist only in this room.
class MembersScreen extends StatefulWidget {
  const MembersScreen({super.key, required this.id});

  final String id;

  @override
  State<MembersScreen> createState() => _MembersScreenState();
}

class _MembersScreenState extends State<MembersScreen> {
  static const _id = ScreenIds.members;

  LoadStatus _status = LoadStatus.loading;
  RoomDetails? _room;
  String _me = '';
  List<MemberView> _members = const [];

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_status == LoadStatus.loading && _room == null) _load();
  }

  Future<void> _load() async {
    final api = AppScope.of(context).api;
    setState(() => _status = LoadStatus.loading);
    try {
      final [
        room as RoomDetails,
        me as Me,
        members as List<MemberView>,
      ] = await Future.wait<Object>([
        api.chat.room(room: widget.id),
        api.auth.me(),
        api.chat.members(room: widget.id),
      ]);
      if (!mounted) return;
      setState(() {
        _room = room;
        _me = me.id;
        _members = members;
        _status = LoadStatus.ready;
      });
    } catch (error) {
      if (!mounted) return;
      setState(
        () => _status = statusOf(error) == 404
            ? LoadStatus.notFound
            : LoadStatus.failed,
      );
    }
  }

  /// Reads the list again after a change; a failure keeps the old one.
  Future<void> _reloadMembers() async {
    try {
      final members = await AppScope.of(context).api.chat
          .members(room: widget.id);
      if (mounted) setState(() => _members = members);
    } on DioException {
      // The old list stays.
    }
  }

  Future<void> _setRole(
    ChatUser user,
    RoomRole role, {
    bool undo = true,
  }) async {
    final api = AppScope.of(context).api;
    try {
      await api.chat.setRoomRole(
        room: widget.id,
        user: user.id,
        body: SetRoleRequest(role: role),
      );
      if (!mounted) return;
      await _reloadMembers();
      if (!mounted) return;
      final text = role == RoomRole.moderator
          ? '${user.username} is now a room moderator'
          : '${user.username} is a member again';
      final back = role == RoomRole.moderator
          ? RoomRole.member
          : RoomRole.moderator;
      ScaffoldMessenger.of(context)
        ..hideCurrentSnackBar()
        ..showSnackBar(
          SnackBar(
            content: Text(text),
            action: undo
                ? SnackBarAction(
                    label: 'Undo',
                    onPressed: () => _setRole(user, back, undo: false),
                  )
                : null,
          ),
        );
    } on DioException catch (error) {
      if (!mounted) return;
      showToast(context, errorText(error));
      if (statusOf(error) == 404) await _reloadMembers();
    }
  }

  Future<void> _remove(RoomDetails room, ChatUser user) async {
    final confirmed = await confirmSheet(
      context,
      screenId: '$_id.remove-confirmation',
      title: 'Remove ${user.username} from ${roomName(name: room.name)}?',
      text: "They can't rejoin until a moderator allows it.",
      confirm: 'Remove',
    );
    if (!confirmed || !mounted) return;
    final api = AppScope.of(context).api;
    try {
      await api.chat.removeMember(room: widget.id, user: user.id);
      if (!mounted) return;
      showToast(context, '${user.username} was removed');
    } on DioException catch (error) {
      if (!mounted) return;
      showToast(context, errorText(error));
    }
    await _reloadMembers();
  }

  Future<void> _actions(RoomDetails room, MemberView member) async {
    final user = member.user;
    final action = await showModalBottomSheet<_Action>(
      context: context,
      showDragHandle: true,
      builder: (context) {
        final palette = context.palette;
        final base = '$_id.member.${user.id}';
        return SafeArea(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              if (room.role == RoomRole.owner && member.role == RoomRole.member)
                TestId(
                  '$base.appoint',
                  child: ListTile(
                    leading: const Icon(Icons.shield_outlined),
                    title: const Text('Appoint room moderator'),
                    onTap: () => Navigator.of(context).pop(_Action.appoint),
                  ),
                ),
              if (room.role == RoomRole.owner &&
                  member.role == RoomRole.moderator)
                TestId(
                  '$base.demote',
                  child: ListTile(
                    leading: const Icon(Icons.remove_moderator_outlined),
                    title: const Text('Make a member again'),
                    onTap: () => Navigator.of(context).pop(_Action.demote),
                  ),
                ),
              if (canRemove(room.role, member.role))
                TestId(
                  '$base.remove',
                  child: ListTile(
                    leading: Icon(
                      Icons.person_remove_outlined,
                      color: palette.dangerText,
                    ),
                    title: Text(
                      'Remove from room',
                      style: TextStyle(color: palette.dangerText),
                    ),
                    onTap: () => Navigator.of(context).pop(_Action.remove),
                  ),
                ),
            ],
          ),
        );
      },
    );
    if (!mounted) return;
    switch (action) {
      case _Action.appoint:
        await _setRole(user, RoomRole.moderator);
      case _Action.demote:
        await _setRole(user, RoomRole.member);
      case _Action.remove:
        await _remove(room, user);
      case null:
        break;
    }
  }

  /// Whether the viewer can do anything to [member]: change a role or remove them.
  bool _hasActions(RoomDetails room, MemberView member) =>
      member.user.id != _me &&
      ((room.role == RoomRole.owner && member.role != RoomRole.owner) ||
          canRemove(room.role, member.role));

  @override
  Widget build(BuildContext context) => LoadStates(
    screenId: _id,
    title: 'Members',
    status: _status,
    retry: _load,
    ready: (context) => _screen(_room!),
  );

  Widget _screen(RoomDetails room) {
    List<MemberView> withRole(RoomRole role) =>
        _members.where((m) => m.role == role).toList();
    final groups = [
      ('OWNER', withRole(RoomRole.owner)),
      ('ROOM MODERATORS', withRole(RoomRole.moderator)),
      ('MEMBERS', withRole(RoomRole.member)),
    ];
    return Scaffold(
      appBar: AppBar(title: Text('Members · ${_members.length}')),
      body: RefreshIndicator(
        onRefresh: _reloadMembers,
        child: ListView(
          padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s2),
          children: [
            for (final (title, members) in groups)
              if (members.isNotEmpty) ...[
                _GroupTitle(
                  text: title == 'OWNER' ? title : '$title · ${members.length}',
                ),
                for (final member in members)
                  _MemberRow(
                    id: '$_id.member.${member.user.id}',
                    member: member,
                    me: member.user.id == _me,
                    onActions: _hasActions(room, member)
                        ? () => _actions(room, member)
                        : null,
                  ),
              ],
          ],
        ),
      ),
    );
  }
}

enum _Action { appoint, demote, remove }

class _GroupTitle extends StatelessWidget {
  const _GroupTitle({required this.text});

  final String text;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(
      SolarisSpacing.s4,
      SolarisSpacing.s4,
      SolarisSpacing.s4,
      SolarisSpacing.s2,
    ),
    child: Text(
      text,
      style: Theme.of(context).textTheme.labelMedium
          ?.copyWith(color: context.palette.textTertiary),
    ),
  );
}

class _MemberRow extends StatelessWidget {
  const _MemberRow({
    required this.id,
    required this.member,
    required this.me,
    required this.onActions,
  });

  final String id;
  final MemberView member;
  final bool me;
  final VoidCallback? onActions;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final user = member.user;
    final label = roleLabel(member.role);
    return TestId(
      id,
      child: ListTile(
        leading: ChatAvatar(
          name: user.username,
          person: true,
          size: SolarisSize.avatarM,
        ),
        title: Row(
          children: [
            Flexible(child: ChatUserName(user: user)),
            if (me)
              Text(' (you)', style: TextStyle(color: palette.textSecondary)),
          ],
        ),
        subtitle: label == null
            ? null
            : Text(label, style: TextStyle(color: palette.textSecondary)),
        trailing: onActions == null
            ? null
            : TestId(
                '$id.more',
                child: IconButton(
                  icon: const Icon(Icons.more_vert),
                  tooltip: 'Actions for ${user.username}',
                  onPressed: onActions,
                ),
              ),
      ),
    );
  }
}

/// M-CHAT-08.removed-users: the users removed from a room, 50 at a time, for the owner and room
/// moderators. "Allow to rejoin" lifts the removal; they still need a code or Join (FR-11.5).
class RemovedUsersScreen extends StatefulWidget {
  const RemovedUsersScreen({super.key, required this.id});

  final String id;

  @override
  State<RemovedUsersScreen> createState() => _RemovedUsersScreenState();
}

class _RemovedUsersScreenState extends State<RemovedUsersScreen> {
  static const _id = ScreenIds.removedUsers;

  LoadStatus _status = LoadStatus.loading;
  final _users = <ChatUser>[];
  int _page = 0;
  bool _more = false;
  bool _loadingMore = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_status == LoadStatus.loading && _users.isEmpty) _load();
  }

  Future<void> _load() async {
    final api = AppScope.of(context).api;
    setState(() => _status = LoadStatus.loading);
    try {
      final users = [
        for (final removal in await api.chat.removals(room: widget.id))
          removal.user,
      ];
      if (!mounted) return;
      setState(() {
        _users
          ..clear()
          ..addAll(users);
        _page = 0;
        _more = users.length == ChatLimits.removalsPage;
        _status = LoadStatus.ready;
      });
    } catch (error) {
      if (!mounted) return;
      // Members who are not the owner or a room moderator get 404 as well.
      setState(
        () => _status = statusOf(error) == 404
            ? LoadStatus.notFound
            : LoadStatus.failed,
      );
    }
  }

  Future<void> _loadMore() async {
    if (_loadingMore) return;
    final api = AppScope.of(context).api;
    setState(() => _loadingMore = true);
    try {
      final users = [
        for (final removal in await api.chat.removals(
          room: widget.id,
          page: _page + 1,
        ))
          removal.user,
      ];
      if (!mounted) return;
      setState(() {
        final known = {for (final u in _users) u.id};
        _users.addAll(users.where((u) => !known.contains(u.id)));
        _page += 1;
        _more = users.length == ChatLimits.removalsPage;
      });
    } on DioException catch (error) {
      if (mounted) showToast(context, errorText(error));
    } finally {
      if (mounted) setState(() => _loadingMore = false);
    }
  }

  Future<void> _allow(ChatUser user) async {
    final api = AppScope.of(context).api;
    try {
      await api.chat.liftRemoval(room: widget.id, user: user.id);
      if (!mounted) return;
      setState(() => _users.removeWhere((u) => u.id == user.id));
      showToast(context, '${user.username} can join again');
    } on DioException catch (error) {
      if (mounted) showToast(context, errorText(error));
    }
  }

  @override
  Widget build(BuildContext context) => LoadStates(
    screenId: _id,
    title: 'Removed users',
    status: _status,
    retry: _load,
    ready: (context) => _screen(),
  );

  Widget _screen() {
    final palette = context.palette;
    return Scaffold(
      appBar: AppBar(title: const Text('Removed users')),
      body: _users.isEmpty
          ? const Center(
              child: SingleChildScrollView(
                child: ChatEmpty(
                  screenId: _id,
                  icon: Icons.person_off_outlined,
                  title: 'Nobody was removed',
                  text: 'People removed from this room show up here.',
                ),
              ),
            )
          : ListView(
              padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s2),
              children: [
                _GroupTitle(
                  text: 'REMOVED · ${_users.length}${_more ? '+' : ''}',
                ),
                for (final user in _users)
                  TestId(
                    '$_id.user.${user.id}',
                    child: ListTile(
                      leading: ChatAvatar(
                        name: user.username,
                        person: true,
                        size: SolarisSize.avatarM,
                      ),
                      title: ChatUserName(user: user),
                      trailing: TestId(
                        '$_id.user.${user.id}.allow',
                        child: OutlinedButton(
                          onPressed: () => _allow(user),
                          child: const Text('Allow to rejoin'),
                        ),
                      ),
                    ),
                  ),
                if (_more)
                  Padding(
                    padding: const EdgeInsets.all(SolarisSpacing.s4),
                    child: TestId(
                      '$_id.more',
                      child: TextButton(
                        onPressed: _loadingMore ? null : _loadMore,
                        child: Text(
                          _loadingMore ? 'Loading…' : 'Show more',
                          style: TextStyle(color: palette.textSecondary),
                        ),
                      ),
                    ),
                  ),
              ],
            ),
    );
  }
}
