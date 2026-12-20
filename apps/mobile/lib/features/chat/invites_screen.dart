import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:material_symbols_icons/symbols.dart';
import 'package:share_plus/share_plus.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/screen_ids.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';
import 'widgets.dart';

/// M-CHAT-05 · Invite codes (FR-11.3, owner and room moderators): the active code as a ticket
/// with the days it has left, Copy and Share, Revoke code (asks first) and New code.
class InvitesScreen extends StatefulWidget {
  const InvitesScreen({super.key, required this.roomId});

  final String roomId;

  @override
  State<InvitesScreen> createState() => _InvitesScreenState();
}

class _InvitesScreenState extends State<InvitesScreen> {
  static const id = ScreenIds.invites;

  api.RoomDetails? _room;
  List<api.Invite>? _invites;

  /// Codes that no longer work (BG-CHAT-08); empty without an answer.
  List<api.EarlierInvite> _earlier = const [];
  Object? _error;
  var _missing = false;
  var _creating = false;
  String? _createError;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_invites == null && _error == null && !_missing) unawaited(_load());
  }

  Future<void> _load() async {
    final chat = AppScope.of(context).api.chat;
    setState(() => _error = null);
    try {
      final room = await chat.room(room: widget.roomId);
      final invites = await chat.invites(room: widget.roomId);
      if (!mounted) return;
      setState(() {
        _room = room;
        _invites = [...invites]
          ..sort((a, b) => b.expiresAt.compareTo(a.expiresAt));
      });
      unawaited(_loadEarlier());
    } on Object catch (error) {
      if (!mounted) return;
      setState(() {
        if (isNotFound(error) || apiErrorOf(error).status == 403) {
          _missing = true;
        } else {
          _error = error;
        }
      });
    }
  }

  /// The codes that no longer work; no answer (or the contract placeholder) leaves them out.
  Future<void> _loadEarlier() async {
    try {
      final earlier = await AppScope.of(context).api.chat
          .earlierInvites(room: widget.roomId);
      if (mounted) setState(() => _earlier = earlier);
    } on Object {
      // Without the list the screen shows the active codes only.
    }
  }

  Future<void> _create() async {
    setState(() {
      _creating = true;
      _createError = null;
    });
    try {
      final invite = await AppScope.of(context).api.chat
          .createInvite(room: widget.roomId);
      if (mounted) setState(() => _invites = [invite, ...?_invites]);
    } on Object catch (raw) {
      if (!mounted) return;
      final error = apiErrorOf(raw);
      setState(
        () => _createError = error.status == 409
            ? 'This room has as many active codes as it can. Revoke one first.'
            : errorText(error),
      );
    } finally {
      if (mounted) setState(() => _creating = false);
    }
  }

  Future<void> _copy(api.Invite invite) async {
    await Clipboard.setData(ClipboardData(text: invite.code));
    if (mounted) showToast(context, 'Code copied');
  }

  Future<void> _share(api.Invite invite) async {
    final room = roomName(name: _room?.name);
    final until = shortDate(localTime(invite.expiresAt));
    await SharePlus.instance.share(
      ShareParams(
        text:
            'Join $room on Solaris with code ${showCode(invite.code)}: Rooms → Join code. '
            'Valid until $until.',
      ),
    );
  }

  Future<void> _revoke(api.Invite invite) async {
    final sure = await showConfirmation(
      context,
      id: '$id.revoke',
      title: 'Revoke this code?',
      text: "People who haven't joined yet can't use it.",
      confirmLabel: 'Revoke',
      confirmIcon: Symbols.link_off_rounded,
    );
    if (!sure || !mounted) return;
    try {
      await AppScope.of(context).api.chat
          .revokeInvite(room: widget.roomId, code: invite.code);
      if (!mounted) return;
      setState(
        () => _invites = _invites
            ?.where((item) => item.code != invite.code)
            .toList(),
      );
      showToast(context, 'Code revoked');
      unawaited(_loadEarlier());
    } on Object catch (raw) {
      if (mounted) {
        showToast(context, errorText(apiErrorOf(raw)), kind: ToastKind.error);
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    if (_missing) return const RoomNotFound(screenId: id);
    final invites = _invites;
    final error = _error;
    final colors = context.colors;
    final type = context.type;
    return SolarisScaffold(
      id: id,
      appBar: const SolarisAppBar(id: id, title: 'Invite codes'),
      onRefresh: _load,
      body: invites == null
          ? error != null
                ? ErrorState(id: '$id.error', onRetry: () => unawaited(_load()))
                : const RowsLoading()
          : Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Text(
                  'Anyone with an active code can join ${roomName(name: _room?.name)}. '
                  'Codes last 7 days.',
                  style: type.bodyL.copyWith(color: colors.textSecondary),
                ),
                const SizedBox(height: SolarisSpacing.s4),
                if (invites.isEmpty)
                  EmptyState(
                    id: '$id.empty',
                    icon: Symbols.key_rounded,
                    title: 'No active code',
                    text: 'Create a code and send it to the people you want here.',
                  )
                else ...[
                  for (final (index, invite) in invites.indexed) ...[
                    if (index == 1) const SectionLabel('Other active codes'),
                    _CodeCard(
                      invite: invite,
                      primary: index == 0,
                      onCopy: () => unawaited(_copy(invite)),
                      onShare: () => unawaited(_share(invite)),
                      onRevoke: () => unawaited(_revoke(invite)),
                    ),
                    const SizedBox(height: SolarisSpacing.s3),
                  ],
                ],
                if (_createError case final message?)
                  Padding(
                    padding: const EdgeInsets.only(bottom: SolarisSpacing.s2),
                    child: withTestId(
                      '$id.error',
                      Text(
                        message,
                        style: type.bodyM.copyWith(color: colors.dangerText),
                      ),
                    ),
                  ),
                Align(
                  alignment: AlignmentDirectional.centerEnd,
                  child: Button.ghost(
                    id: '$id.new-code',
                    label: 'New code',
                    icon: Symbols.add_rounded,
                    loading: _creating,
                    onPressed: _creating ? null : () => unawaited(_create()),
                  ),
                ),
                if (_earlier.isNotEmpty) ...[
                  const SectionLabel('Earlier codes'),
                  for (final invite in _earlier) _EarlierCode(invite: invite),
                ],
              ],
            ),
    );
  }
}

/// One active code: the ticket with its days left, Copy and Share (the first code), Revoke.
class _CodeCard extends StatelessWidget {
  const _CodeCard({
    required this.invite,
    required this.primary,
    required this.onCopy,
    required this.onShare,
    required this.onRevoke,
  });

  final api.Invite invite;
  final bool primary;
  final VoidCallback onCopy;
  final VoidCallback onShare;
  final VoidCallback onRevoke;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final days = daysLeft(invite.expiresAt);
    final codeId = '${ScreenIds.invites}.code.${invite.code.toLowerCase()}';
    return withTestId(
      codeId,
      Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Container(
            decoration: BoxDecoration(
              color: colors.surface1,
              borderRadius: BorderRadius.circular(SolarisRadius.ticket),
            ),
            child: IntrinsicHeight(
              child: Row(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Expanded(
                    child: Padding(
                      padding: const EdgeInsets.all(SolarisSpacing.s4),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text(
                            'ACTIVE CODE',
                            style: type.monoS.copyWith(
                              color: colors.accentText,
                            ),
                          ),
                          const SizedBox(height: SolarisSpacing.s2),
                          FittedBox(
                            fit: BoxFit.scaleDown,
                            alignment: AlignmentDirectional.centerStart,
                            child: Text(
                              showCode(invite.code),
                              semanticsLabel: invite.code.split('').join(' '),
                              style: type.monoS.copyWith(
                                fontSize: type.displayM.fontSize,
                                height: 1.1,
                                letterSpacing: 4,
                                color: colors.textPrimary,
                              ),
                            ),
                          ),
                          const SizedBox(height: SolarisSpacing.s2),
                          Row(
                            children: [
                              Icon(
                                Symbols.schedule_rounded,
                                size: 16,
                                color: colors.textSecondary,
                              ),
                              const SizedBox(width: SolarisSpacing.s1),
                              Flexible(
                                child: Text(
                                  days == 1
                                      ? 'Valid for 1 more day'
                                      : 'Valid for $days more days',
                                  style: type.bodyM.copyWith(
                                    color: colors.textSecondary,
                                  ),
                                ),
                              ),
                            ],
                          ),
                        ],
                      ),
                    ),
                  ),
                  Container(
                    width: 72,
                    decoration: BoxDecoration(
                      border: Border(
                        left: BorderSide(color: colors.outlineStrong),
                      ),
                    ),
                    child: ExcludeSemantics(
                      child: Column(
                        mainAxisAlignment: MainAxisAlignment.center,
                        children: [
                          Text('$days', style: type.displayL),
                          Text(
                            days == 1 ? 'DAY' : 'DAYS',
                            style: type.monoS.copyWith(
                              color: colors.textSecondary,
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
          const SizedBox(height: SolarisSpacing.s3),
          Row(
            children: [
              Expanded(
                child: Button.secondary(
                  id: '$codeId.copy',
                  label: 'Copy',
                  icon: Symbols.content_copy_rounded,
                  onPressed: onCopy,
                  expand: true,
                ),
              ),
              if (primary) ...[
                const SizedBox(width: SolarisSpacing.s3),
                Expanded(
                  child: Button(
                    id: '$codeId.share',
                    label: 'Share',
                    icon: Symbols.share_rounded,
                    onPressed: onShare,
                    expand: true,
                  ),
                ),
              ],
            ],
          ),
          Align(
            alignment: AlignmentDirectional.centerStart,
            child: withTestId(
              '$codeId.revoke',
              TextButton.icon(
                onPressed: onRevoke,
                style: TextButton.styleFrom(
                  foregroundColor: colors.dangerText,
                  minimumSize: const Size(48, 48),
                ),
                icon: const Icon(Symbols.link_off_rounded, size: 18),
                label: const Text('Revoke code'),
              ),
            ),
          ),
        ],
      ),
    );
  }
}

/// A code that no longer works, struck through: "Revoked 10 Nov" / "Expired 3 Nov"
/// (BG-CHAT-08, frame M-CHAT-05).
class _EarlierCode extends StatelessWidget {
  const _EarlierCode({required this.invite});

  final api.EarlierInvite invite;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final ended = DateTime.tryParse(invite.endedAt)?.toLocal();
    final how = invite.ended == api.InviteEnd.revoked ? 'Revoked' : 'Expired';
    final when = ended == null ? how : '$how ${datedShort(ended)}';
    return withTestId(
      '${ScreenIds.invites}.earlier.${invite.code.toLowerCase()}',
      Semantics(
        label: 'Code ${invite.code.split('').join(' ')}, $when',
        excludeSemantics: true,
        child: Container(
          constraints: const BoxConstraints(minHeight: 52),
          decoration: BoxDecoration(
            border: Border(bottom: BorderSide(color: colors.outlineSubtle)),
          ),
          child: Row(
            children: [
              Expanded(
                child: Text(
                  showCode(invite.code),
                  style: type.monoS.copyWith(
                    fontSize: type.labelL.fontSize,
                    letterSpacing: 2,
                    color: colors.textTertiary,
                    decoration: TextDecoration.lineThrough,
                    decorationColor: colors.textTertiary,
                  ),
                ),
              ),
              Text(
                when,
                style: type.bodyM.copyWith(color: colors.textSecondary),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
