import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:share_plus/share_plus.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import 'chat_data.dart';
import 'parts.dart';

/// M-CHAT-05: a private room's active invite codes, for the owner and room moderators
/// (FR-11.3). A code is valid for 7 days; Copy and Share send a prepared message, Revoke ends a
/// code early. A room has at most 10 active codes.
class InvitesScreen extends StatefulWidget {
  const InvitesScreen({super.key, required this.id});

  final String id;

  @override
  State<InvitesScreen> createState() => _InvitesScreenState();
}

class _InvitesScreenState extends State<InvitesScreen> {
  static const _id = ScreenIds.invites;

  LoadStatus _status = LoadStatus.loading;
  RoomDetails? _room;
  final _invites = <Invite>[];
  bool _creating = false;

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
        invites as List<Invite>,
      ] = await Future.wait<Object>([
        api.chat.room(room: widget.id),
        api.chat.invites(room: widget.id),
      ]);
      if (!mounted) return;
      setState(() {
        _room = room;
        _invites
          ..clear()
          ..addAll(invites)
          ..sort(_newestFirst);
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

  /// Codes are valid for the same time, so the one that ends last is the newest.
  static int _newestFirst(Invite a, Invite b) =>
      b.expiresAt.compareTo(a.expiresAt);

  Future<void> _create() async {
    if (_creating) return;
    final api = AppScope.of(context).api;
    setState(() => _creating = true);
    try {
      final invite = await api.chat.createInvite(room: widget.id);
      if (!mounted) return;
      setState(() {
        _invites
          ..add(invite)
          ..sort(_newestFirst);
      });
    } on DioException catch (error) {
      // 409: ten codes are active; 429: twenty codes today. The API says which.
      if (mounted) showToast(context, errorText(error));
    } finally {
      if (mounted) setState(() => _creating = false);
    }
  }

  Future<void> _copy(Invite invite) async {
    final message = inviteMessage(_roomName, invite.code);
    try {
      await Clipboard.setData(ClipboardData(text: message));
      if (mounted) showToast(context, 'Code copied');
    } on PlatformException {
      if (mounted) {
        showToast(
          context,
          "Couldn't copy. The code is ${showInviteCode(invite.code)}.",
        );
      }
    }
  }

  /// The system share sheet with the prepared message (M-CHAT-05.system-share-sheet). On an iPad
  /// the sheet points at [button].
  Future<void> _share(Invite invite, BuildContext button) async {
    final box = button.findRenderObject() as RenderBox?;
    final origin = box == null
        ? null
        : box.localToGlobal(Offset.zero) & box.size;
    try {
      await SharePlus.instance.share(
        ShareParams(
          text: inviteMessage(_roomName, invite.code),
          sharePositionOrigin: origin,
        ),
      );
    } on PlatformException {
      if (mounted) {
        showToast(
          context,
          "Couldn't open sharing. The code is ${showInviteCode(invite.code)}.",
        );
      }
    }
  }

  Future<void> _revoke(Invite invite) async {
    final confirmed = await confirmSheet(
      context,
      screenId: '$_id.revoke-confirmation',
      title: 'Revoke this code?',
      text: "People who haven't joined yet can't use it.",
      confirm: 'Revoke',
    );
    if (!confirmed || !mounted) return;
    final api = AppScope.of(context).api;
    try {
      await api.chat.revokeInvite(room: widget.id, code: invite.code);
      if (!mounted) return;
      setState(() => _invites.removeWhere((i) => i.code == invite.code));
    } on DioException catch (error) {
      if (mounted) showToast(context, errorText(error));
    }
  }

  String get _roomName => roomName(name: _room?.name);

  @override
  Widget build(BuildContext context) => LoadStates(
    screenId: _id,
    title: 'Invite codes',
    status: _status,
    retry: _load,
    ready: (context) => _screen(),
  );

  Widget _screen() {
    final palette = context.palette;
    final theme = Theme.of(context).textTheme;
    final full = _invites.length >= ChatLimits.activeInvites;
    return Scaffold(
      appBar: AppBar(title: const Text('Invite codes')),
      body: _invites.isEmpty
          ? Center(
              child: SingleChildScrollView(
                child: ChatEmpty(
                  screenId: _id,
                  icon: Icons.vpn_key_outlined,
                  title: 'No active codes',
                  text:
                      'Make a code and send it to the people you want in '
                      '$_roomName. It works for 7 days.',
                  action: _creating ? 'Making a code…' : 'New code',
                  actionIcon: Icons.add,
                  onAction: _creating ? null : _create,
                ),
              ),
            )
          : ListView(
              padding: const EdgeInsets.all(SolarisSpacing.s4),
              children: [
                Text(
                  'Anyone with an active code can join $_roomName. Codes last '
                  '7 days.',
                  style: theme.bodyMedium?.copyWith(
                    color: palette.textSecondary,
                  ),
                ),
                const SizedBox(height: SolarisSpacing.s4),
                for (final invite in _invites) ...[
                  _CodeCard(
                    id: '$_id.code.${invite.code.toLowerCase()}',
                    invite: invite,
                    onCopy: () => _copy(invite),
                    onShare: (button) => _share(invite, button),
                    onRevoke: () => _revoke(invite),
                  ),
                  const SizedBox(height: SolarisSpacing.s3),
                ],
                Align(
                  alignment: Alignment.centerLeft,
                  child: TestId(
                    '$_id.new-code',
                    child: TextButton.icon(
                      onPressed: _creating || full ? null : _create,
                      icon: const Icon(Icons.add),
                      label: Text(_creating ? 'Making a code…' : 'New code'),
                    ),
                  ),
                ),
                if (full)
                  Text(
                    'A room has at most ${ChatLimits.activeInvites} active '
                    'codes. Revoke one first.',
                    style: theme.bodySmall?.copyWith(
                      color: palette.textSecondary,
                    ),
                  ),
              ],
            ),
    );
  }
}

class _CodeCard extends StatelessWidget {
  const _CodeCard({
    required this.id,
    required this.invite,
    required this.onCopy,
    required this.onShare,
    required this.onRevoke,
  });

  final String id;
  final Invite invite;
  final VoidCallback onCopy;
  final void Function(BuildContext button) onShare;
  final VoidCallback onRevoke;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final theme = Theme.of(context).textTheme;
    return TestId(
      id,
      child: Material(
        color: palette.surface1,
        borderRadius: BorderRadius.circular(SolarisRadius.l),
        child: Padding(
          padding: const EdgeInsets.all(SolarisSpacing.s4),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Text(
                'ACTIVE CODE',
                style: theme.labelMedium?.copyWith(color: palette.textTertiary),
              ),
              const SizedBox(height: SolarisSpacing.s1),
              Text(
                showInviteCode(invite.code),
                style: SolarisText.monoS.copyWith(
                  fontSize: theme.headlineMedium?.fontSize,
                  letterSpacing: SolarisSpacing.s1,
                  color: palette.textPrimary,
                ),
              ),
              const SizedBox(height: SolarisSpacing.s1),
              Row(
                children: [
                  Icon(
                    Icons.schedule,
                    size: SolarisSpacing.s4,
                    color: palette.textSecondary,
                  ),
                  const SizedBox(width: SolarisSpacing.s1),
                  Text(
                    validFor(invite.expiresAt, DateTime.now()),
                    style: theme.bodySmall?.copyWith(
                      color: palette.textSecondary,
                    ),
                  ),
                ],
              ),
              const SizedBox(height: SolarisSpacing.s4),
              Row(
                children: [
                  Expanded(
                    child: TestId(
                      '$id.copy',
                      child: OutlinedButton.icon(
                        onPressed: onCopy,
                        icon: const Icon(Icons.content_copy),
                        label: const Text('Copy'),
                      ),
                    ),
                  ),
                  const SizedBox(width: SolarisSpacing.s2),
                  Expanded(
                    child: TestId(
                      '$id.share',
                      child: Builder(
                        builder: (button) => FilledButton.icon(
                          onPressed: () => onShare(button),
                          icon: const Icon(Icons.share),
                          label: const Text('Share'),
                        ),
                      ),
                    ),
                  ),
                ],
              ),
              const SizedBox(height: SolarisSpacing.s2),
              Align(
                alignment: Alignment.centerLeft,
                child: TestId(
                  '$id.revoke',
                  child: TextButton.icon(
                    style: TextButton.styleFrom(
                      foregroundColor: palette.dangerText,
                    ),
                    onPressed: onRevoke,
                    icon: const Icon(Icons.link_off),
                    label: const Text('Revoke code'),
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
