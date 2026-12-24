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
import '../../design/design.dart';
import '../../safety/safety.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'on_return.dart';
import 'widgets.dart';

/// M-CHAT-07 · Room info (FR-11.5–FR-11.7, FR-02.8): the room's tile, name, kind, size and
/// description; Members; Invite codes and Removed users for the owner and room moderators;
/// Edit (name and description) for the owner; Leave room (naming the next owner, or saying the
/// room closes) and Report room.
class RoomInfoScreen extends StatefulWidget {
  const RoomInfoScreen({super.key, required this.roomId});

  final String roomId;

  @override
  State<RoomInfoScreen> createState() => _RoomInfoScreenState();
}

class _RoomInfoScreenState extends State<RoomInfoScreen>
    with LiveUpdates, OnReturn {
  static const id = ScreenIds.roomInfo;

  api.RoomDetails? _room;
  List<api.MemberView>? _members;
  int? _invites;
  int? _removed;
  String? _me;
  Object? _error;
  var _missing = false;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_room == null && _error == null && !_missing) unawaited(_load());
  }

  /// Roles, codes and removals change on the pages this one opens; the next owner with them.
  @override
  void onReturn() {
    if (_room != null) unawaited(_load());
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
      final members = await chat
          .members(room: widget.roomId)
          .catchError((Object _) => <api.MemberView>[]);
      if (!mounted) return;
      setState(() {
        _me = me.id;
        _room = room;
        _members = members;
      });
      if (canModerate(room.role)) {
        unawaited(
          chat
              .invites(room: widget.roomId)
              .then((list) {
                if (mounted) setState(() => _invites = list.length);
              })
              .catchError((Object _) {}),
        );
        unawaited(
          chat
              .removals(room: widget.roomId)
              .then((list) {
                if (mounted) setState(() => _removed = list.length);
              })
              .catchError((Object _) {}),
        );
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

  /// Who owns the room after me, with their role here: the server says (`successor`,
  /// BG-CHAT-05; its role comes from the member list); without it the list is read the way the
  /// server does (the longest-standing room moderator, else the longest-standing member). For a
  /// public room the server takes only a verified member (design D18), which the list cannot tell.
  ({api.ChatUser user, api.RoomRole role})? get _successor {
    final others = (_members ?? const <api.MemberView>[])
        .where((member) => member.user.id != _me)
        .toList();
    final named = _room?.successor;
    if (named != null) {
      final role = others
          .where((member) => member.user.id == named.id)
          .firstOrNull
          ?.role;
      return (user: named, role: role ?? api.RoomRole.member);
    }
    final next =
        others
            .where((member) => member.role == api.RoomRole.moderator)
            .firstOrNull ??
        others.firstOrNull;
    return next == null ? null : (user: next.user, role: next.role);
  }

  Future<void> _leave(api.RoomDetails room) async {
    final name = roomName(name: room.name);
    final successor = _successor;
    final last =
        (_members?.length ?? room.members) <= 1 && room.successor == null;
    final String text;
    if (last) {
      text = 'The room will be closed.';
    } else if (room.role == api.RoomRole.owner && successor != null) {
      text = successor.role == api.RoomRole.moderator
          ? '${successor.user.username} becomes the owner: the room moderator who has been '
                'here longest.'
          : '${successor.user.username} becomes the owner.';
    } else if (room.kind == api.RoomKind.public) {
      text = 'You can join again from Discover.';
    } else {
      text = 'You need a new invite code to come back.';
    }
    final sure = await showConfirmation(
      context,
      id: '$id.leave',
      title: 'Leave $name?',
      text: text,
      confirmLabel: last ? 'Leave and close' : 'Leave room',
      confirmIcon: Symbols.logout_rounded,
    );
    if (!sure || !mounted) return;
    try {
      await AppScope.of(context).api.chat.leaveRoom(room: widget.roomId);
      if (mounted) context.go(Paths.rooms);
    } on Object catch (raw) {
      if (!mounted) return;
      final error = apiErrorOf(raw);
      if (error.status == 404) {
        context.go(Paths.rooms);
      } else {
        showToast(context, errorText(error), kind: ToastKind.error);
      }
    }
  }

  var _muting = false;

  /// "Mute counters" (BG-CHAT-12, M-CHAT-07.owner): my unread count of this room stays out of
  /// every total (the Rooms badge, the tabs); live messages still arrive.
  Future<void> _mute(api.RoomDetails room) async {
    final scope = AppScope.of(context);
    final next = !room.muted;
    setState(() => _muting = true);
    try {
      await setRoomMuted(scope.api, room.id, next);
      if (!mounted) return;
      setState(() => _room = withMuted(_room ?? room, next));
      unawaited(scope.badges?.refresh());
    } on Object catch (raw) {
      if (mounted) {
        showToast(context, errorText(apiErrorOf(raw)), kind: ToastKind.error);
      }
    } finally {
      if (mounted) setState(() => _muting = false);
    }
  }

  Future<void> _edit(api.RoomDetails room) async {
    final edited = await showSolarisSheet<api.RoomDetails>(
      context: context,
      builder: (sheet) => _EditRoom(room: room),
    );
    if (edited != null && mounted) {
      setState(() => _room = edited);
      showToast(context, 'Room updated');
    }
  }

  Future<void> _report(api.RoomDetails room) => showReportSheet(
    context,
    ReportTarget.room(
      id: room.id,
      subtitle: roomName(name: room.name),
    ),
  );

  @override
  Widget build(BuildContext context) {
    if (_missing) return const RoomNotFound(screenId: id);
    final room = _room;
    final error = _error;
    final colors = context.colors;
    final type = context.type;
    return SolarisScaffold(
      id: id,
      appBar: SolarisAppBar(
        id: id,
        title: 'Room info',
        trailing: room != null && room.role == api.RoomRole.owner
            ? Button(
                id: '$id.edit',
                label: 'Edit',
                onPressed: () => unawaited(_edit(room)),
              )
            : null,
      ),
      onRefresh: _load,
      body: room == null
          ? error != null
                ? ErrorState(id: '$id.error', onRetry: () => unawaited(_load()))
                : const RowsLoading()
          : Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Center(
                  child: RoomTile(name: roomName(name: room.name), size: 72),
                ),
                const SizedBox(height: SolarisSpacing.s3),
                Semantics(
                  header: true,
                  child: DisplayText(
                    roomName(name: room.name),
                    style: type.displayM,
                    textAlign: TextAlign.center,
                  ),
                ),
                const SizedBox(height: SolarisSpacing.s1),
                Row(
                  mainAxisAlignment: MainAxisAlignment.center,
                  children: [
                    KindIcon(kind: room.kind, size: 14),
                    const SizedBox(width: SolarisSpacing.s1),
                    Text(
                      '${roomMeta(room.kind, room.members)} members',
                      style: type.bodyM.copyWith(color: colors.textSecondary),
                    ),
                  ],
                ),
                if (room.description case final description?
                    when description.trim().isNotEmpty) ...[
                  const SizedBox(height: SolarisSpacing.s1),
                  Text(
                    description,
                    textAlign: TextAlign.center,
                    style: type.bodyM.copyWith(color: colors.textSecondary),
                  ),
                ],
                const SizedBox(height: SolarisSpacing.s6),
                RowGroup(
                  children: [
                    InfoRow(
                      id: '$id.members',
                      icon: Symbols.group_rounded,
                      label: 'Members',
                      value: '${_members?.length ?? room.members}',
                      onTap: () =>
                          unawaited(context.push(Paths.roomMembers(room.id))),
                    ),
                    if (canModerate(room.role)) ...[
                      InfoRow(
                        id: '$id.invites',
                        icon: Symbols.key_rounded,
                        label: 'Invite codes',
                        value: _invites == null ? null : '$_invites active',
                        onTap: () =>
                            unawaited(context.push(Paths.roomInvites(room.id))),
                      ),
                      InfoRow(
                        id: '$id.removed',
                        icon: Symbols.person_off_rounded,
                        label: 'Removed users',
                        value: _removed == null ? null : '$_removed',
                        onTap: () => unawaited(
                          context.push(Paths.removedUsers(room.id)),
                        ),
                      ),
                    ],
                    InfoRow(
                      id: '$id.mute',
                      icon: Symbols.notifications_off_rounded,
                      label: 'Mute counters',
                      value: room.muted ? 'On' : 'Off',
                      chevron: false,
                      onTap: _muting ? null : () => unawaited(_mute(room)),
                    ),
                  ],
                ),
                const SizedBox(height: SolarisSpacing.s4),
                RowGroup(
                  children: [
                    InfoRow(
                      id: '$id.leave',
                      icon: Symbols.logout_rounded,
                      label: 'Leave room',
                      danger: true,
                      onTap: () => unawaited(_leave(room)),
                    ),
                    InfoRow(
                      id: '$id.report',
                      icon: Symbols.flag_rounded,
                      label: 'Report room',
                      chevron: false,
                      onTap: () => unawaited(_report(room)),
                    ),
                  ],
                ),
              ],
            ),
    );
  }
}

/// Edit room: name and description (owner only).
class _EditRoom extends StatefulWidget {
  const _EditRoom({required this.room});

  final api.RoomDetails room;

  @override
  State<_EditRoom> createState() => _EditRoomState();
}

class _EditRoomState extends State<_EditRoom> {
  static const id = '${ScreenIds.roomInfo}.edit-room';

  late final _name = TextEditingController(text: widget.room.name ?? '');
  late final _description = TextEditingController(
    text: widget.room.description ?? '',
  );
  var _saving = false;
  String? _nameError;
  String? _error;

  @override
  void dispose() {
    _name.dispose();
    _description.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    final name = _name.text.trim();
    if (name.isEmpty) {
      setState(() => _nameError = 'Give the room a name.');
      return;
    }
    setState(() {
      _saving = true;
      _nameError = null;
      _error = null;
    });
    final description = _description.text.trim();
    try {
      final room = await AppScope.of(context).api.chat.editRoom(
        room: widget.room.id,
        body: api.EditRoomRequest(
          name: name,
          description: description.isEmpty ? null : description,
        ),
      );
      if (mounted) Navigator.of(context).pop(room);
    } on Object catch (raw) {
      if (!mounted) return;
      final error = apiErrorOf(raw);
      setState(() {
        if (error.status == 422) {
          final refused = refusedRoomText(
            error,
            name: name,
            description: description,
          );
          if (refused.name) {
            _nameError = refused.text;
          } else {
            _error = refused.text;
          }
        } else {
          _error = errorText(error);
        }
      });
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  @override
  Widget build(BuildContext context) => SolarisBottomSheet(
    id: id,
    title: 'Edit room',
    content: Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        SolarisTextField(
          id: '$id.name',
          label: 'Room name',
          controller: _name,
          maxLength: roomNameLimit,
          errorText: _nameError,
        ),
        const SizedBox(height: SolarisSpacing.s3),
        SolarisTextField(
          id: '$id.description',
          label: 'Description (optional)',
          controller: _description,
          kind: TextFieldKind.multiline,
          maxLength: 300,
          minLines: 2,
          maxLines: 4,
          errorText: _error,
        ),
      ],
    ),
    actions: [
      Button(
        id: '$id.save',
        label: 'Save',
        loading: _saving,
        onPressed: _saving ? null : () => unawaited(_save()),
        expand: true,
      ),
      Button.secondary(
        id: '$id.cancel',
        label: 'Cancel',
        onPressed: () => Navigator.of(context).pop(),
        expand: true,
      ),
    ],
  );
}
