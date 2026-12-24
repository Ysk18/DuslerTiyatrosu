import 'dart:async';

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/live_updates.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/live/live_connection.dart';
import '../../core/api/conversations.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'room_sheets.dart';
import 'widgets.dart';

/// M-CHAT-08 · Members (FR-11.5, FR-11.6, FR-03.4): room moderators first, then members, with
/// their role in this room. ⋯ on someone: View cinema, Message (when we are matched), Appoint or
/// Dismiss as room moderator (owner), Remove from room (owner; room moderators remove members).
class MembersScreen extends StatefulWidget {
  const MembersScreen({super.key, required this.roomId});

  final String roomId;

  @override
  State<MembersScreen> createState() => _MembersScreenState();
}

class _MembersScreenState extends State<MembersScreen> with LiveUpdates {
  static const id = ScreenIds.members;

  api.RoomDetails? _room;
  List<api.MemberView>? _members;
  Set<String> _matched = const {};
  String? _me;
  Object? _error;
  var _missing = false;

  /// The members' search (M-CHAT-08); null while it is closed.
  TextEditingController? _search;

  @override
  void dispose() {
    _search?.dispose();
    super.dispose();
  }

  void _toggleSearch() => setState(() {
    final open = _search;
    _search = open == null ? TextEditingController() : null;
    if (open != null) {
      // Its field is still in the tree until this build is done.
      WidgetsBinding.instance.addPostFrameCallback((_) => open.dispose());
    }
  });

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_room == null && _error == null && !_missing) unawaited(_load());
  }

  /// Someone left: when the owner left, `owner` names the new one (BG-CHAT-13, UI-163), so
  /// the roles and my tools are read again without a reload. `chat.room_changed` says that
  /// somebody joined, a role changed, or the room got a new name or description (#466).
  @override
  void onLiveFrame(LiveFrame frame) {
    final data = frame.object;
    if (data == null || data['room'] != widget.roomId || _room == null) return;
    if ((frame.type == 'chat.member_left' && data['user'] != _me) ||
        frame.type == 'chat.room_changed') {
      unawaited(_load());
    }
  }

  Future<void> _load() async {
    final scope = AppScope.of(context);
    final chat = scope.api.chat;
    setState(() => _error = null);
    try {
      final me = scope.session.me ?? await scope.api.auth.me();
      final room = await chat.room(room: widget.roomId);
      final members = await chat.members(room: widget.roomId);
      if (!mounted) return;
      setState(() {
        _me = me.id;
        _room = room;
        _members = members;
      });
      try {
        final matches = await scope.api.matches.matchList();
        if (mounted) {
          setState(
            () =>
                _matched = {for (final match in matches.matches) match.user.id},
          );
        }
      } on Object {
        // Without matches there is no Message action.
      }
    } on Object catch (error) {
      if (!mounted) return;
      setState(() {
        if (isNotFound(error)) {
          _missing = true;
        } else {
          _error = error;
        }
      });
    }
  }

  Future<void> _menu(api.RoomDetails room, api.MemberView member) async {
    final user = member.user;
    final owner = room.role == api.RoomRole.owner;
    final canRemove =
        member.role != api.RoomRole.owner &&
        (owner ||
            (room.role == api.RoomRole.moderator &&
                member.role == api.RoomRole.member));
    final choice = await showMessageMenu(
      context,
      id: id,
      entries: [
        const MenuEntry('cinema', Symbols.person_rounded, 'View cinema'),
        if (_matched.contains(user.id))
          const MenuEntry('message', Symbols.chat_rounded, 'Message'),
        if (owner && member.role == api.RoomRole.member)
          const MenuEntry(
            'appoint',
            Symbols.shield_person_rounded,
            'Appoint room moderator',
          ),
        if (owner && member.role == api.RoomRole.moderator)
          const MenuEntry(
            'dismiss',
            Symbols.remove_moderator_rounded,
            'Dismiss as room moderator',
          ),
        if (canRemove)
          const MenuEntry(
            'remove',
            Symbols.person_remove_rounded,
            'Remove from room',
            danger: true,
          ),
      ],
    );
    if (!mounted || choice == null) return;
    switch (choice) {
      case 'cinema':
        unawaited(context.push(Paths.cinema(user.username)));
      case 'message':
        await _message(user);
      case 'appoint' || 'dismiss':
        await _setRole(
          member,
          choice == 'appoint' ? api.RoomRole.moderator : api.RoomRole.member,
        );
      case 'remove':
        await _remove(room, member);
    }
  }

  Future<void> _message(api.ChatUser user) async {
    try {
      final roomId = await openConversation(AppScope.of(context).api, user.id);
      if (mounted) unawaited(context.push(Paths.room(roomId)));
    } on Object catch (raw) {
      if (mounted) {
        showToast(context, errorText(apiErrorOf(raw)), kind: ToastKind.error);
      }
    }
  }

  Future<void> _setRole(api.MemberView member, api.RoomRole role) async {
    final name = member.user.username;
    try {
      await AppScope.of(context).api.chat.setRoomRole(
        room: widget.roomId,
        user: member.user.id,
        body: api.SetRoleRequest(role: role),
      );
      if (!mounted) return;
      setState(() {
        _members = [
          for (final current in _members ?? const <api.MemberView>[])
            current.user.id == member.user.id
                ? api.MemberView(
                    joinedAt: current.joinedAt,
                    role: role,
                    user: current.user,
                  )
                : current,
        ];
      });
      showToast(
        context,
        role == api.RoomRole.moderator
            ? '$name is now a room moderator'
            : '$name is no longer a room moderator',
      );
    } on Object catch (raw) {
      if (mounted) {
        showToast(context, errorText(apiErrorOf(raw)), kind: ToastKind.error);
      }
    }
  }

  Future<void> _remove(api.RoomDetails room, api.MemberView member) async {
    final name = member.user.username;
    final sure = await showConfirmation(
      context,
      id: '$id.remove',
      title: 'Remove $name from ${roomName(name: room.name)}?',
      text: "They can't rejoin until a moderator allows it.",
      confirmLabel: 'Remove',
      confirmIcon: Symbols.person_remove_rounded,
    );
    if (!sure || !mounted) return;
    try {
      await AppScope.of(context).api.chat
          .removeMember(room: widget.roomId, user: member.user.id);
      if (!mounted) return;
      setState(() {
        _members = _members
            ?.where((current) => current.user.id != member.user.id)
            .toList();
      });
      showToast(context, '$name was removed');
    } on Object catch (raw) {
      if (mounted) {
        showToast(context, errorText(apiErrorOf(raw)), kind: ToastKind.error);
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    if (_missing) return const RoomNotFound(screenId: id);
    final room = _room;
    final members = _members;
    final error = _error;
    final search = _search;
    final query = search?.text.trim().toLowerCase() ?? '';
    final found = [
      for (final member in members ?? const <api.MemberView>[])
        if (member.user.username.toLowerCase().contains(query)) member,
    ];
    return SolarisScaffold(
      id: id,
      appBar: SolarisAppBar(
        id: id,
        actions: [
          if (members != null)
            AppBarAction(
              id: '$id.search',
              icon: Symbols.person_search_rounded,
              label: 'Search members',
              onPressed: _toggleSearch,
            ),
        ],
        title: members == null ? 'Members' : 'Members · ${members.length}',
      ),
      onRefresh: _load,
      body: room == null || members == null
          ? error != null
                ? ErrorState(id: '$id.error', onRetry: () => unawaited(_load()))
                : const RowsLoading()
          : Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                if (search != null)
                  SolarisTextField(
                    id: '$id.search-field',
                    label: 'Search members',
                    hint: 'Search members',
                    kind: TextFieldKind.search,
                    controller: search,
                    autofocus: true,
                    onChanged: (_) => setState(() {}),
                  ),
                ..._group(room, 'Owner', found, api.RoomRole.owner),
                ..._group(
                  room,
                  'Room moderators',
                  found,
                  api.RoomRole.moderator,
                ),
                ..._group(room, 'Members', found, api.RoomRole.member),
                if (found.isEmpty)
                  Padding(
                    padding: const EdgeInsets.only(top: SolarisSpacing.s6),
                    child: Text(
                      'Nothing for "${search?.text.trim() ?? ''}"',
                      textAlign: TextAlign.center,
                      style: context.type.bodyL.copyWith(
                        color: context.colors.textSecondary,
                      ),
                    ),
                  ),
              ],
            ),
    );
  }

  List<Widget> _group(
    api.RoomDetails room,
    String title,
    Iterable<api.MemberView> all,
    api.RoomRole role,
  ) {
    final members = all.where((member) => member.role == role).toList();
    if (members.isEmpty) return const [];
    return [
      SectionLabel(
        role == api.RoomRole.member ? '$title · ${members.length}' : title,
      ),
      for (final member in members)
        _MemberRow(
          member: member,
          me: member.user.id == _me,
          matched: _matched.contains(member.user.id),
          onMore: member.user.id == _me
              ? null
              : () => unawaited(_menu(room, member)),
        ),
    ];
  }
}

class _MemberRow extends StatelessWidget {
  const _MemberRow({
    required this.member,
    required this.me,
    required this.matched,
    required this.onMore,
  });

  final api.MemberView member;
  final bool me;
  final bool matched;
  final VoidCallback? onMore;

  /// "Since 2 Sep" (BG-CHAT-04, M-CHAT-08.on-mert): the role is in the badge; a film twin keeps
  /// "Film twin" in front. Without a readable date, the role as before.
  String _subtitle(String role) {
    final since = sinceText(member.joinedAt);
    if (since == null) return role;
    return matched && member.role == api.RoomRole.member
        ? 'Film twin · $since'
        : since;
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final user = member.user;
    final rowId = '${ScreenIds.members}.member.${user.id.toLowerCase()}';
    final role = switch (member.role) {
      api.RoomRole.owner => 'Room owner',
      api.RoomRole.moderator => 'Room moderator',
      api.RoomRole.member => matched ? 'Film twin' : 'Member',
    };
    final badge = roleBadge(member.role);
    return withTestId(
      rowId,
      Container(
        padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s3),
        decoration: BoxDecoration(
          border: Border(bottom: BorderSide(color: colors.outlineSubtle)),
        ),
        child: Row(
          children: [
            Expanded(
              child: UserLink(
                id: '$rowId.cinema',
                username: user.username,
                label: '${me ? 'You' : user.username}, $role',
                child: Row(
                  children: [
                    ChatAvatar.of(user, size: SolarisSize.touchMin),
                    const SizedBox(width: SolarisSpacing.s3),
                    Expanded(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Row(
                            children: [
                              Flexible(
                                child: Text(
                                  me ? 'You' : user.username,
                                  maxLines: 1,
                                  overflow: TextOverflow.ellipsis,
                                  style: type.titleM,
                                ),
                              ),
                              if (user.verified) ...[
                                const SizedBox(width: SolarisSpacing.s1),
                                BlueTick(
                                  id: '$rowId.verified',
                                  size: 16,
                                  explainFor: user.username,
                                ),
                              ],
                              if (badge != null) ...[
                                const SizedBox(width: SolarisSpacing.s2),
                                RoleBadge(text: badge),
                              ],
                            ],
                          ),
                          Text(
                            _subtitle(role),
                            style: type.bodyM.copyWith(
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
            if (onMore != null)
              withTestId(
                '$rowId.more',
                IconButton(
                  tooltip: 'Actions for ${user.username}',
                  onPressed: onMore,
                  icon: Icon(
                    Symbols.more_vert_rounded,
                    color: colors.textSecondary,
                  ),
                ),
              ),
          ],
        ),
      ),
    );
  }
}

/// M-CHAT-08.removed-users · Removed users (owner and room moderators): "Allow to rejoin"
/// lifts a removal; they still need a code or Join.
class RemovedUsersScreen extends StatefulWidget {
  const RemovedUsersScreen({super.key, required this.roomId});

  final String roomId;

  @override
  State<RemovedUsersScreen> createState() => _RemovedUsersScreenState();
}

class _RemovedUsersScreenState extends State<RemovedUsersScreen> {
  static const id = ScreenIds.removedUsers;

  List<api.RemovalView>? _users;
  String? _me;
  Object? _error;
  var _missing = false;
  final _busy = <String>{};

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_users == null && _error == null && !_missing) unawaited(_load());
  }

  Future<void> _load() async {
    setState(() => _error = null);
    final scope = AppScope.of(context);
    try {
      final users = await scope.api.chat.removals(room: widget.roomId);
      final me = scope.session.me ?? await scope.api.auth.me();
      if (mounted) {
        setState(() {
          _me = me.id;
          _users = users;
        });
      }
    } on Object catch (error) {
      if (!mounted) return;
      setState(() {
        // A member who is not a moderator cannot see the list: the same "not found".
        if (isNotFound(error) || apiErrorOf(error).status == 403) {
          _missing = true;
        } else {
          _error = error;
        }
      });
    }
  }

  Future<void> _allow(api.ChatUser user) async {
    setState(() => _busy.add(user.id));
    try {
      await AppScope.of(context).api.chat
          .liftRemoval(room: widget.roomId, user: user.id);
      if (!mounted) return;
      setState(
        () => _users = _users
            ?.where((current) => current.user.id != user.id)
            .toList(),
      );
      showToast(context, '${user.username} can rejoin');
    } on Object catch (raw) {
      if (mounted) {
        showToast(context, errorText(apiErrorOf(raw)), kind: ToastKind.error);
      }
    } finally {
      if (mounted) setState(() => _busy.remove(user.id));
    }
  }

  @override
  Widget build(BuildContext context) {
    if (_missing) return const RoomNotFound(screenId: id);
    final users = _users;
    final error = _error;
    final type = context.type;
    return SolarisScaffold(
      id: id,
      appBar: const SolarisAppBar(id: id, title: 'Removed users'),
      onRefresh: _load,
      body: users == null
          ? error != null
                ? ErrorState(id: '$id.error', onRetry: () => unawaited(_load()))
                : const RowsLoading()
          : users.isEmpty
          ? Padding(
              padding: const EdgeInsets.only(top: SolarisSpacing.s12),
              child: EmptyState(
                id: '$id.empty',
                icon: Symbols.person_off_rounded,
                title: 'No removed users',
                text: 'People removed from this room appear here until someone allows them back.',
                card: false,
              ),
            )
          : Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                SectionLabel('Removed · ${users.length}'),
                for (final removal in users)
                  Container(
                    padding: const EdgeInsets.symmetric(
                      vertical: SolarisSpacing.s3,
                    ),
                    decoration: BoxDecoration(
                      border: Border(
                        bottom: BorderSide(color: context.colors.outlineSubtle),
                      ),
                    ),
                    child: Row(
                      children: [
                        ChatAvatar.of(removal.user, size: SolarisSize.touchMin),
                        const SizedBox(width: SolarisSpacing.s3),
                        Expanded(
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Text(
                                removal.user.username,
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: type.titleM,
                              ),
                              Text(
                                removedByText(removal, _me),
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: type.bodyM.copyWith(
                                  color: context.colors.textSecondary,
                                ),
                              ),
                            ],
                          ),
                        ),
                        Button.secondary(
                          id: '$id.allow.${removal.user.id.toLowerCase()}',
                          label: 'Allow to rejoin',
                          loading: _busy.contains(removal.user.id),
                          onPressed: _busy.contains(removal.user.id)
                              ? null
                              : () => unawaited(_allow(removal.user)),
                        ),
                      ],
                    ),
                  ),
              ],
            ),
    );
  }
}
