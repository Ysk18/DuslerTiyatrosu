import 'dart:async';

import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../design/design.dart';
import '../../theme/solaris_theme.dart';
import 'data.dart';

const _descriptionLimit = 300;
const _unverified = 'Only verified accounts can create public rooms.';

/// M-CHAT-04 · Create room (FR-11.1, FR-03.6): name, description and who can join. Private
/// works for everyone; Public stays visible for an account that is not verified, with the reason
/// and "Get verified". The new room opens with its invite prompt.
class CreateRoomScreen extends StatefulWidget {
  const CreateRoomScreen({super.key});

  @override
  State<CreateRoomScreen> createState() => _CreateRoomScreenState();
}

class _CreateRoomScreenState extends State<CreateRoomScreen> {
  static const id = ScreenIds.createRoom;

  final _name = TextEditingController();
  final _description = TextEditingController();
  var _kind = api.RoomKind.private;

  /// Null while it is not known: nobody is told that their account is not verified then.
  bool? _verified;
  var _asked = false;
  var _creating = false;
  String? _nameError;
  String? _descriptionError;
  String? _error;
  DateTime? _waitUntil;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (!_asked) {
      _asked = true;
      unawaited(_checkVerified());
    }
  }

  @override
  void dispose() {
    _name.dispose();
    _description.dispose();
    super.dispose();
  }

  /// The error, when the answer did not come.
  Future<Object?> _checkVerified() async {
    try {
      final mine = await AppScope.of(context).api.verification.myStatus();
      final verified =
          mine.application?.status == api.VerificationStatus.approved;
      if (mounted) setState(() => _verified = verified);
      return null;
    } on Object catch (error) {
      return error;
    }
  }

  Future<void> _choose(api.RoomKind kind) async {
    if (kind == api.RoomKind.public && _verified == null) {
      final failure = await _checkVerified();
      if (!mounted) return;
      if (failure != null) {
        setState(() => _error = errorText(apiErrorOf(failure)));
        return;
      }
    }
    if (kind == api.RoomKind.public && _verified != true) {
      setState(() => _error = _unverified);
      return;
    }
    setState(() {
      _kind = kind;
      _error = null;
    });
  }

  Future<void> _create() async {
    final name = _name.text.trim();
    if (name.isEmpty) {
      setState(() => _nameError = 'Give the room a name.');
      return;
    }
    if (_kind == api.RoomKind.public && _verified != true) {
      setState(() => _error = _unverified);
      return;
    }
    setState(() {
      _creating = true;
      _nameError = null;
      _descriptionError = null;
      _error = null;
    });
    final description = _description.text.trim();
    try {
      final room = await AppScope.of(context).api.chat.createRoom(
        body: api.NewRoom(
          kind: _kind,
          name: name,
          description: description.isEmpty ? null : description,
        ),
      );
      if (mounted) context.pushReplacement(Paths.room(room.id));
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
          } else if (refused.description) {
            _descriptionError = refused.text;
          } else {
            _error = refused.text;
          }
        } else if (error.status == 403) {
          _error = _unverified;
        } else if (error.status == 429) {
          _waitUntil = DateTime.now().add(
            error.retryAfter ?? const Duration(minutes: 1),
          );
        } else {
          _error = errorText(error);
        }
      });
    } finally {
      if (mounted) setState(() => _creating = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final verified = _verified != false;
    return DiscardGuard(
      id: id,
      // Typed text to lose (UI-184); not while the room is being created.
      dirty:
          !_creating &&
          (_name.text.trim().isNotEmpty || _description.text.trim().isNotEmpty),
      fallback: Paths.rooms,
      child: SolarisScaffold(
        id: id,
        appBar: const SolarisAppBar(id: id, title: 'New room'),
        bottomAction: Button(
          id: '$id.create',
          label: 'Create room',
          loading: _creating,
          loadingLabel: 'Creating',
          rateLimitedUntil: _waitUntil,
          onPressed: _creating ? null : () => unawaited(_create()),
          expand: true,
        ),
        body: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text('ROOMS', style: type.monoS.copyWith(color: colors.accentText)),
            Semantics(
              header: true,
              child: DisplayText('Create a room', style: type.displayM),
            ),
            const SizedBox(height: SolarisSpacing.s4),
            SolarisTextField(
              id: '$id.name',
              label: 'Room name',
              controller: _name,
              maxLength: roomNameLimit,
              errorText: _nameError,
              textCapitalization: TextCapitalization.words,
              textInputAction: TextInputAction.next,
              onChanged: (_) => setState(() {}),
            ),
            const SizedBox(height: SolarisSpacing.s3),
            SolarisTextField(
              id: '$id.description',
              label: 'Description (optional)',
              controller: _description,
              kind: TextFieldKind.multiline,
              maxLength: _descriptionLimit,
              errorText: _descriptionError,
              minLines: 2,
              maxLines: 4,
              textCapitalization: TextCapitalization.sentences,
              onChanged: (_) => setState(() {}),
            ),
            const SizedBox(height: SolarisSpacing.s4),
            Text(
              'Who can join',
              style: type.labelL.copyWith(color: colors.textSecondary),
            ),
            const SizedBox(height: SolarisSpacing.s2),
            _KindCard(
              id: '$id.public',
              icon: Symbols.public_rounded,
              title: 'Public',
              text: verified ? 'Anyone can find and join it.' : _unverified,
              selected: _kind == api.RoomKind.public,
              enabled: verified,
              onTap: () => unawaited(_choose(api.RoomKind.public)),
              extra: verified
                  ? null
                  : AppLink(
                      id: '$id.get-verified',
                      path: Paths.verified,
                      label: 'Get verified',
                      child: Padding(
                        padding: const EdgeInsets.symmetric(
                          vertical: SolarisSpacing.s3,
                        ),
                        child: Row(
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            const BlueTick(size: 18),
                            const SizedBox(width: SolarisSpacing.s1 + 2),
                            Text(
                              'Get verified',
                              style: type.labelL.copyWith(
                                color: colors.accentText,
                              ),
                            ),
                          ],
                        ),
                      ),
                    ),
            ),
            const SizedBox(height: SolarisSpacing.s3),
            _KindCard(
              id: '$id.private',
              icon: Symbols.lock_rounded,
              title: 'Private',
              text: 'People join with an invite code.',
              selected: _kind == api.RoomKind.private,
              enabled: true,
              onTap: () => unawaited(_choose(api.RoomKind.private)),
            ),
            const SizedBox(height: SolarisSpacing.s3),
            Row(
              children: [
                Icon(
                  Symbols.info_rounded,
                  size: 16,
                  color: colors.textTertiary,
                ),
                const SizedBox(width: SolarisSpacing.s2),
                Text(
                  'Rooms hold up to $roomLimit members.',
                  style: type.labelM.copyWith(color: colors.textSecondary),
                ),
              ],
            ),
            if (_error case final error?) ...[
              const SizedBox(height: SolarisSpacing.s3),
              withTestId(
                '$id.error',
                Semantics(
                  liveRegion: true,
                  child: Text(
                    error,
                    style: type.bodyM.copyWith(color: colors.dangerText),
                  ),
                ),
              ),
            ],
          ],
        ),
      ),
    );
  }
}

/// One choice of "Who can join": a radio card. A choice that is not open to me stays visible,
/// dimmed, with its reason.
class _KindCard extends StatelessWidget {
  const _KindCard({
    required this.id,
    required this.icon,
    required this.title,
    required this.text,
    required this.selected,
    required this.enabled,
    required this.onTap,
    this.extra,
  });

  final String id;
  final IconData icon;
  final String title;
  final String text;
  final bool selected;
  final bool enabled;
  final VoidCallback onTap;
  final Widget? extra;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final dim = enabled ? colors.textPrimary : colors.textSecondary;
    return withTestId(
      id,
      Semantics(
        inMutuallyExclusiveGroup: true,
        checked: selected,
        enabled: enabled,
        button: true,
        label: '$title. $text',
        child: Material(
          color: selected ? colors.accentContainer : colors.surface1,
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(SolarisRadius.l),
            side: BorderSide(
              color: selected ? colors.accentText : colors.outlineSubtle,
            ),
          ),
          child: InkWell(
            borderRadius: BorderRadius.circular(SolarisRadius.l),
            onTap: onTap,
            child: Padding(
              padding: const EdgeInsets.all(SolarisSpacing.s4),
              child: ExcludeSemantics(
                excluding: extra == null,
                child: Row(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Icon(
                      selected
                          ? Symbols.radio_button_checked_rounded
                          : Symbols.radio_button_unchecked_rounded,
                      color: selected ? colors.accentText : colors.textTertiary,
                    ),
                    const SizedBox(width: SolarisSpacing.s3),
                    Expanded(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Row(
                            children: [
                              Icon(icon, size: 18, color: dim),
                              const SizedBox(width: SolarisSpacing.s1 + 2),
                              Text(
                                title,
                                style: type.titleM.copyWith(color: dim),
                              ),
                            ],
                          ),
                          const SizedBox(height: SolarisSpacing.s1),
                          Text(
                            text,
                            style: type.bodyM.copyWith(
                              color: colors.textSecondary,
                            ),
                          ),
                          ?extra,
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}
