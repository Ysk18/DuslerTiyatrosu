import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import '../safety/report_sheet.dart';
import 'chat_data.dart';
import 'parts.dart';

/// M-CHAT-07: a room's details, the way to its members, removed users and invite codes, and
/// leaving it (FR-11.6, FR-11.7). The owner edits the name and the description here.
class RoomInfoScreen extends StatefulWidget {
  const RoomInfoScreen({super.key, required this.id});

  final String id;

  @override
  State<RoomInfoScreen> createState() => _RoomInfoScreenState();
}

class _RoomInfoScreenState extends State<RoomInfoScreen> {
  static const _id = ScreenIds.roomInfo;

  LoadStatus _status = LoadStatus.loading;
  RoomDetails? _room;
  String _me = '';
  List<MemberView> _members = const [];

  /// Shown only to the owner and room moderators; `null` while unknown.
  int? _invites;
  int? _removed;
  bool _leaving = false;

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
      unawaited(_loadCounts(room));
    } catch (error) {
      if (!mounted) return;
      setState(
        () => _status = statusOf(error) == 404
            ? LoadStatus.notFound
            : LoadStatus.failed,
      );
    }
  }

  /// The numbers on the Invite codes and Removed users rows. A failure leaves the row without a
  /// number: the screen behind it says what went wrong.
  Future<void> _loadCounts(RoomDetails room) async {
    if (!_moderates(room)) return;
    final api = AppScope.of(context).api;
    try {
      final removed = await api.chat.removals(room: room.id);
      if (mounted) setState(() => _removed = removed.length);
    } on DioException {
      // No number.
    }
    if (room.kind != RoomKind.private || !mounted) return;
    try {
      final invites = await api.chat.invites(room: room.id);
      if (mounted) setState(() => _invites = invites.length);
    } on DioException {
      // No number.
    }
  }

  static bool _moderates(RoomDetails room) =>
      room.role == RoomRole.owner || room.role == RoomRole.moderator;

  /// Opens [location] and reads the room again when the user comes back: they may have removed
  /// people, made codes or changed roles there.
  Future<void> _open(String location) async {
    await context.push(location);
    if (mounted) await _load();
  }

  Future<void> _leave(RoomDetails room) async {
    final name = roomName(name: room.name);
    final last = _members.every((m) => m.user.id == _me);
    final confirmed = await confirmSheet(
      context,
      screenId: '$_id.leave-confirmation',
      title: 'Leave $name?',
      text: leaveText(room.role, _members, _me),
      confirm: last ? 'Leave and close' : 'Leave room',
    );
    if (!confirmed || !mounted) return;
    final api = AppScope.of(context).api;
    setState(() => _leaving = true);
    try {
      await api.chat.leaveRoom(room: room.id);
      if (mounted) context.go(Routes.rooms);
    } on DioException catch (error) {
      if (!mounted) return;
      setState(() => _leaving = false);
      showToast(context, errorText(error));
    }
  }

  Future<void> _edit(RoomDetails room) async {
    final saved = await showModalBottomSheet<RoomDetails>(
      context: context,
      isScrollControlled: true,
      showDragHandle: true,
      builder: (_) => _EditRoomSheet(room: room),
    );
    if (saved != null && mounted) setState(() => _room = saved);
  }

  @override
  Widget build(BuildContext context) => LoadStates(
    screenId: _id,
    title: 'Room info',
    status: _status,
    retry: _load,
    ready: (context) => _screen(_room!),
  );

  Widget _screen(RoomDetails room) {
    final direct = room.kind == RoomKind.direct;
    final owner = room.role == RoomRole.owner && !direct;
    final moderates = _moderates(room) && !direct;
    final removed = _removed;
    return Scaffold(
      appBar: AppBar(
        title: const Text('Room info'),
        actions: [
          if (owner)
            TestId(
              '$_id.edit',
              child: TextButton(
                onPressed: () => _edit(room),
                child: const Text('Edit'),
              ),
            ),
        ],
      ),
      body: ListView(
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        children: [
          _Header(room: room, members: _members.length),
          const SizedBox(height: SolarisSpacing.s6),
          if (!direct)
            _Group(
              children: [
                _Row(
                  id: '$_id.members',
                  icon: Icons.group_outlined,
                  label: 'Members',
                  value: '${_members.length}',
                  onTap: () => _open(Routes.roomMembersOf(room.id)),
                ),
                if (moderates && room.kind == RoomKind.private)
                  _Row(
                    id: '$_id.invites',
                    icon: Icons.vpn_key_outlined,
                    label: 'Invite codes',
                    value: _invites == null ? null : '$_invites active',
                    onTap: () => _open(Routes.roomInvitesOf(room.id)),
                  ),
                if (moderates)
                  _Row(
                    id: '$_id.removed',
                    icon: Icons.person_off_outlined,
                    label: 'Removed users',
                    // One page is read; a full page means there may be more.
                    value: removed == null
                        ? null
                        : removed >= ChatLimits.removalsPage
                        ? '$removed+'
                        : '$removed',
                    onTap: () => _open(Routes.removedUsersOf(room.id)),
                  ),
              ],
            ),
          if (!direct) ...[
            const SizedBox(height: SolarisSpacing.s4),
            _Group(
              children: [
                _Row(
                  id: '$_id.leave',
                  icon: Icons.logout,
                  label: _leaving ? 'Leaving…' : 'Leave room',
                  danger: true,
                  onTap: _leaving ? null : () => _leave(room),
                ),
                // Rooms are reported, never blocked; not by their owner (design E3, E7).
                if (!owner)
                  _Row(
                    id: '$_id.report',
                    icon: Icons.flag_outlined,
                    label: 'Report room',
                    chevron: false,
                    onTap: () => showReportSheet(
                      context,
                      ReportTarget.room(
                        id: room.id,
                        subtitle: roomName(name: room.name),
                      ),
                    ),
                  ),
              ],
            ),
          ],
        ],
      ),
    );
  }
}

class _Header extends StatelessWidget {
  const _Header({required this.room, required this.members});

  final RoomDetails room;
  final int members;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final theme = Theme.of(context).textTheme;
    final name = roomName(name: room.name);
    final meta = switch (room.kind) {
      RoomKind.public =>
        'Public · $members / ${ChatLimits.roomMembers} members',
      RoomKind.private =>
        'Private · $members / ${ChatLimits.roomMembers} members',
      RoomKind.direct => 'Private conversation',
    };
    final role = switch (room.role) {
      RoomRole.owner when room.kind != RoomKind.direct => 'You own this room',
      RoomRole.moderator => "You're a room moderator",
      _ => null,
    };
    final description = room.description;
    return Column(
      children: [
        ChatAvatar(name: name, size: SolarisSize.avatarL),
        const SizedBox(height: SolarisSpacing.s3),
        Text(name, style: theme.headlineSmall, textAlign: TextAlign.center),
        const SizedBox(height: SolarisSpacing.s1),
        Row(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            Icon(
              room.kind == RoomKind.public ? Icons.public : Icons.lock_outline,
              size: SolarisSpacing.s4,
              color: palette.textSecondary,
            ),
            const SizedBox(width: SolarisSpacing.s1),
            Text(
              meta,
              style: theme.bodyMedium?.copyWith(color: palette.textSecondary),
            ),
          ],
        ),
        if (description != null && description.isNotEmpty) ...[
          const SizedBox(height: SolarisSpacing.s3),
          Text(
            description,
            style: theme.bodyMedium,
            textAlign: TextAlign.center,
          ),
        ],
        if (role != null) ...[
          const SizedBox(height: SolarisSpacing.s3),
          Text(
            role,
            style: theme.labelLarge?.copyWith(color: palette.textSecondary),
          ),
        ],
      ],
    );
  }
}

/// Rows on one rounded surface, as the design groups them.
class _Group extends StatelessWidget {
  const _Group({required this.children});

  final List<Widget> children;

  @override
  Widget build(BuildContext context) => Material(
    color: context.palette.surface1,
    borderRadius: BorderRadius.circular(SolarisRadius.l),
    clipBehavior: Clip.antiAlias,
    child: Column(children: children),
  );
}

class _Row extends StatelessWidget {
  const _Row({
    required this.id,
    required this.icon,
    required this.label,
    required this.onTap,
    this.value,
    this.danger = false,
    this.chevron = true,
  });

  final String id;
  final IconData icon;
  final String label;
  final String? value;
  final bool danger;

  /// A row that opens a sheet rather than a screen has no chevron.
  final bool chevron;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final color = danger ? palette.dangerText : null;
    return TestId(
      id,
      child: ListTile(
        leading: Icon(icon, color: color),
        title: Text(label, style: TextStyle(color: color)),
        trailing: danger || !chevron
            ? null
            : Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  if (value != null)
                    Text(
                      value!,
                      style: TextStyle(color: palette.textSecondary),
                    ),
                  Icon(Icons.chevron_right, color: palette.textTertiary),
                ],
              ),
        onTap: onTap,
      ),
    );
  }
}

/// The owner's form for the name and the description (FR-11.6), with the same rules as
/// "New room" (M-CHAT-04).
class _EditRoomSheet extends StatefulWidget {
  const _EditRoomSheet({required this.room});

  final RoomDetails room;

  @override
  State<_EditRoomSheet> createState() => _EditRoomSheetState();
}

class _EditRoomSheetState extends State<_EditRoomSheet> {
  static const _id = ScreenIds.roomInfo;

  late final _name = TextEditingController(text: widget.room.name ?? '');
  late final _description = TextEditingController(
    text: widget.room.description ?? '',
  );
  String? _nameError;
  String? _error;
  bool _saving = false;

  @override
  void dispose() {
    _name.dispose();
    _description.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    final name = _name.text.trim();
    final length = name.characters.length;
    if (length < ChatLimits.roomNameMin || length > ChatLimits.roomNameMax) {
      setState(
        () => _nameError =
            'A room name has ${ChatLimits.roomNameMin} to ${ChatLimits.roomNameMax} characters.',
      );
      return;
    }
    final description = _description.text.trim();
    final api = AppScope.of(context).api;
    setState(() {
      _saving = true;
      _nameError = null;
      _error = null;
    });
    try {
      final saved = await api.chat.editRoom(
        room: widget.room.id,
        body: EditRoomRequest(
          name: name,
          description: description.isEmpty ? null : description,
        ),
      );
      if (mounted) Navigator.of(context).pop(saved);
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      setState(() {
        _saving = false;
        if (failure.status == 422) {
          final reason = failure.message.endsWith('.')
              ? failure.message.substring(0, failure.message.length - 1)
              : failure.message;
          _nameError = "This name can't be used: $reason.";
        } else {
          _error = errorText(error);
        }
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final theme = Theme.of(context).textTheme;
    return SafeArea(
      child: Padding(
        padding: EdgeInsets.fromLTRB(
          SolarisSpacing.s4,
          0,
          SolarisSpacing.s4,
          SolarisSpacing.s4 + MediaQuery.viewInsetsOf(context).bottom,
        ),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text('Edit room', style: theme.titleLarge),
            const SizedBox(height: SolarisSpacing.s4),
            TestId(
              '$_id.edit-name',
              child: TextField(
                controller: _name,
                maxLength: ChatLimits.roomNameMax,
                textInputAction: TextInputAction.next,
                onChanged: (_) => setState(() => _nameError = null),
                decoration: InputDecoration(
                  labelText: 'Name',
                  errorText: _nameError,
                  errorMaxLines: 3,
                ),
              ),
            ),
            const SizedBox(height: SolarisSpacing.s2),
            TestId(
              '$_id.edit-description',
              child: TextField(
                controller: _description,
                maxLength: ChatLimits.roomDescriptionMax,
                minLines: 2,
                maxLines: 4,
                decoration: const InputDecoration(
                  labelText: 'Description (optional)',
                ),
              ),
            ),
            if (_error != null) ...[
              const SizedBox(height: SolarisSpacing.s2),
              Text(
                _error!,
                style: theme.bodyMedium?.copyWith(color: palette.dangerText),
              ),
            ],
            const SizedBox(height: SolarisSpacing.s4),
            TestId(
              '$_id.save',
              child: FilledButton(
                onPressed: _saving ? null : _save,
                child: Text(_saving ? 'Saving…' : 'Save'),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
