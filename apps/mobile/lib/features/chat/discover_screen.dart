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
import 'widgets.dart';

/// Public rooms come in pages of this many (FR-11.2).
const _pageSize = 20;

/// The first page of `GET /api/rooms/public`: the API counts its pages from 0 (RR-002).
const _firstPage = 0;

/// M-CHAT-02 · Discover public rooms (FR-11.2): most members first, search over names and
/// descriptions, full rooms keep their place with a FULL tag. A row opens the preview sheet
/// (M-CHAT-03); a room I am already in opens directly.
class DiscoverRoomsScreen extends StatefulWidget {
  const DiscoverRoomsScreen({super.key});

  @override
  State<DiscoverRoomsScreen> createState() => _DiscoverRoomsScreenState();
}

class _DiscoverRoomsScreenState extends State<DiscoverRoomsScreen> {
  static const id = ScreenIds.discoverRooms;

  final _search = TextEditingController();
  List<api.PublicRoomView>? _rooms;
  Set<String> _mine = const {};
  Object? _error;
  var _page = _firstPage;
  var _more = false;
  var _loadingMore = false;
  var _query = '';

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_rooms == null && _error == null) unawaited(_load());
  }

  @override
  void dispose() {
    _search.dispose();
    super.dispose();
  }

  Future<void> _load() async {
    final chat = AppScope.of(context).api.chat;
    setState(() => _error = null);
    try {
      final query = _query;
      final results = await Future.wait([
        chat.publicRooms(
          search: query.isEmpty ? null : query,
          page: _firstPage,
        ),
        chat.myRooms().catchError((Object _) => <api.MyRoomView>[]),
      ]);
      if (!mounted) return;
      final rooms = results[0] as List<api.PublicRoomView>;
      setState(() {
        _rooms = rooms;
        _mine = {
          for (final room in results[1] as List<api.MyRoomView>) room.id,
        };
        _page = _firstPage;
        _more = rooms.length >= _pageSize;
      });
    } on Object catch (error) {
      if (mounted) setState(() => _error = error);
    }
  }

  Future<void> _loadMore() async {
    setState(() => _loadingMore = true);
    try {
      final next = await AppScope.of(context).api.chat
          .publicRooms(search: _query.isEmpty ? null : _query, page: _page + 1);
      if (!mounted) return;
      setState(() {
        _rooms = [...?_rooms, ...next];
        _page++;
        _more = next.length >= _pageSize;
      });
    } on Object {
      if (mounted) {
        showToast(context, "Couldn't load more rooms.", kind: ToastKind.error);
      }
    } finally {
      if (mounted) setState(() => _loadingMore = false);
    }
  }

  void _submit(String text) {
    _query = text.trim();
    setState(() => _rooms = null);
    unawaited(_load());
  }

  Future<void> _open(api.PublicRoomView room) async {
    if (_mine.contains(room.id)) {
      await context.push(Paths.room(room.id));
      return;
    }
    await showRoomPreview(context, room);
  }

  @override
  Widget build(BuildContext context) {
    final rooms = _rooms;
    final error = _error;
    return SolarisScaffold(
      id: id,
      appBar: const SolarisAppBar(id: id, title: 'Public rooms'),
      onRefresh: _load,
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          SolarisTextField(
            id: '$id.search',
            label: 'Search rooms',
            hint: 'Search rooms',
            kind: TextFieldKind.search,
            controller: _search,
            maxLength: 100,
            textInputAction: TextInputAction.search,
            onSubmitted: _submit,
            // Cleared: all rooms again, without the keyboard's search key.
            onChanged: (text) {
              if (text.isEmpty && _query.isNotEmpty) _submit('');
            },
          ),
          if (rooms != null && rooms.isEmpty)
            Padding(
              padding: const EdgeInsets.only(top: SolarisSpacing.s12),
              child: EmptyState(
                id: '$id.empty',
                icon: Symbols.search_off_rounded,
                title: 'No rooms found',
                text: _query.isEmpty
                    ? 'There are no public rooms yet. Start your own room.'
                    : 'No public rooms match "$_query". Try another word, or start your own room.',
                actionLabel: 'Create a room',
                onAction: () => unawaited(context.push(Paths.createRoom)),
                card: false,
              ),
            )
          else ...[
            const SectionLabel('Public rooms · most members first'),
            if (rooms != null) ...[
              for (final room in rooms)
                _PublicRoomRow(
                  room: room,
                  member: _mine.contains(room.id),
                  onTap: () => unawaited(_open(room)),
                ),
              if (_more)
                Padding(
                  padding: const EdgeInsets.only(top: SolarisSpacing.s4),
                  child: Button.secondary(
                    id: '$id.more',
                    label: 'Show more',
                    loading: _loadingMore,
                    onPressed: _loadingMore
                        ? null
                        : () => unawaited(_loadMore()),
                    expand: true,
                  ),
                ),
            ] else if (error != null)
              ErrorState(id: '$id.error', onRetry: () => unawaited(_load()))
            else
              const RowsLoading(),
          ],
        ],
      ),
    );
  }
}

class _PublicRoomRow extends StatelessWidget {
  const _PublicRoomRow({
    required this.room,
    required this.member,
    required this.onTap,
  });

  final api.PublicRoomView room;
  final bool member;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final full = room.members >= roomLimit;
    final owner = room.owner;
    return withTestId(
      'M-CHAT-02.room.${room.id}',
      Semantics(
        button: true,
        label: [
          room.name,
          '${room.members} of $roomLimit members',
          if (full) 'full',
          if (member) 'you are a member',
        ].join(', '),
        excludeSemantics: true,
        child: InkWell(
          onTap: onTap,
          child: Container(
            padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s3),
            decoration: BoxDecoration(
              border: Border(bottom: BorderSide(color: colors.outlineSubtle)),
            ),
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                RoomTile(name: room.name),
                const SizedBox(width: SolarisSpacing.s3),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        room.name,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: type.titleM,
                      ),
                      if (owner != null)
                        Row(
                          children: [
                            Flexible(
                              child: Text(
                                'by ${owner.username}',
                                maxLines: 1,
                                overflow: TextOverflow.ellipsis,
                                style: type.bodyM.copyWith(
                                  color: colors.textSecondary,
                                ),
                              ),
                            ),
                            if (owner.verified) ...[
                              const SizedBox(width: SolarisSpacing.s1),
                              const BlueTick(size: 14),
                            ],
                          ],
                        ),
                      if (room.description case final description?
                          when description.trim().isNotEmpty)
                        Text(
                          description,
                          maxLines: 2,
                          overflow: TextOverflow.ellipsis,
                          style: type.bodyM.copyWith(
                            color: colors.textSecondary,
                          ),
                        ),
                    ],
                  ),
                ),
                const SizedBox(width: SolarisSpacing.s2),
                Column(
                  crossAxisAlignment: CrossAxisAlignment.end,
                  children: [
                    Text(
                      '${room.members} / $roomLimit',
                      style: type.monoS.copyWith(color: colors.textSecondary),
                    ),
                    if (full) ...[
                      const SizedBox(height: SolarisSpacing.s1),
                      const _Tag('FULL'),
                    ] else if (member) ...[
                      const SizedBox(height: SolarisSpacing.s1),
                      const _Tag('JOINED'),
                    ],
                  ],
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

class _Tag extends StatelessWidget {
  const _Tag(this.text);

  final String text;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return Container(
      padding: const EdgeInsets.symmetric(
        horizontal: SolarisSpacing.s1 + 2,
        vertical: 2,
      ),
      decoration: BoxDecoration(
        border: Border.all(color: colors.outlineStrong),
        borderRadius: BorderRadius.circular(SolarisRadius.xs),
      ),
      child: Text(
        text,
        style: context.type.monoS.copyWith(color: colors.textSecondary),
      ),
    );
  }
}

/// M-CHAT-03 · Room preview as a sheet over Discover: name, owner, description and size, no
/// messages ("Only members can read the messages."), and Join room; a full room cannot be
/// joined. Joining opens the room with "You joined the room".
Future<void> showRoomPreview(BuildContext context, api.PublicRoomView room) =>
    showSolarisSheet<void>(
      context: context,
      builder: (sheet) => _PreviewSheet(room: room, host: context),
    );

class _PreviewSheet extends StatelessWidget {
  const _PreviewSheet({required this.room, required this.host});

  final api.PublicRoomView room;

  /// The screen under the sheet: it opens the room after joining.
  final BuildContext host;

  @override
  Widget build(BuildContext context) => SolarisBottomSheet(
    id: ScreenIds.roomPreview,
    content: RoomPreview(
      room: room,
      onJoined: () {
        Navigator.of(context).pop();
        if (host.mounted) joinedRoom(host, room.id);
      },
    ),
  );
}

/// After joining: the room opens in place of the screen that offered it, with a toast.
void joinedRoom(BuildContext context, String roomId) {
  showToast(context, 'You joined the room');
  context.pushReplacement(Paths.room(roomId));
}

/// The preview's content, in the sheet and on its own route.
class RoomPreview extends StatefulWidget {
  const RoomPreview({super.key, required this.room, required this.onJoined});

  final api.PublicRoomView room;
  final VoidCallback onJoined;

  @override
  State<RoomPreview> createState() => _RoomPreviewState();
}

class _RoomPreviewState extends State<RoomPreview> {
  static const id = ScreenIds.roomPreview;

  var _joining = false;
  String? _error;
  DateTime? _waitUntil;
  var _full = false;

  Future<void> _join() async {
    setState(() {
      _joining = true;
      _error = null;
    });
    try {
      await AppScope.of(context).api.chat.joinPublicRoom(room: widget.room.id);
      if (mounted) widget.onJoined();
    } on Object catch (raw) {
      if (!mounted) return;
      final error = apiErrorOf(raw);
      setState(() {
        if (error.status == 409) {
          _full = true;
        } else if (error.status == 404) {
          _error = "This room isn't available any more.";
        } else if (error.status == 429) {
          _waitUntil = DateTime.now().add(
            error.retryAfter ?? const Duration(minutes: 1),
          );
        } else {
          _error = errorText(error);
        }
      });
    } finally {
      if (mounted) setState(() => _joining = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    final type = context.type;
    final room = widget.room;
    final full = _full || room.members >= roomLimit;
    final owner = room.owner;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      mainAxisSize: MainAxisSize.min,
      children: [
        Row(
          children: [
            RoomTile(name: room.name, size: 64),
            const SizedBox(width: SolarisSpacing.s4),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Semantics(
                    header: true,
                    child: DisplayText(
                      room.name,
                      style: type.displayS,
                      maxLines: 3,
                    ),
                  ),
                  if (owner != null)
                    Row(
                      children: [
                        Flexible(
                          child: Text(
                            'by ${owner.username}',
                            style: type.bodyM.copyWith(
                              color: colors.textSecondary,
                            ),
                          ),
                        ),
                        if (owner.verified) ...[
                          const SizedBox(width: SolarisSpacing.s1),
                          const BlueTick(size: 14),
                        ],
                      ],
                    ),
                ],
              ),
            ),
          ],
        ),
        if (room.description case final description?
            when description.trim().isNotEmpty) ...[
          const SizedBox(height: SolarisSpacing.s4),
          Text(description, style: type.bodyL),
        ],
        const SizedBox(height: SolarisSpacing.s4),
        Align(
          alignment: AlignmentDirectional.centerStart,
          child: Container(
            padding: const EdgeInsets.symmetric(
              horizontal: SolarisSpacing.s3,
              vertical: SolarisSpacing.s1 + 2,
            ),
            decoration: BoxDecoration(
              color: colors.surface2,
              borderRadius: BorderRadius.circular(SolarisRadius.full),
            ),
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                Icon(
                  Symbols.public_rounded,
                  size: 16,
                  color: colors.textSecondary,
                ),
                const SizedBox(width: SolarisSpacing.s2),
                Text(
                  '${room.members} / $roomLimit MEMBERS',
                  style: type.monoS.copyWith(color: colors.textPrimary),
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: SolarisSpacing.s3),
        Row(
          children: [
            Icon(Symbols.lock_rounded, size: 16, color: colors.textTertiary),
            const SizedBox(width: SolarisSpacing.s2),
            Expanded(
              child: Text(
                'Only members can read the messages.',
                style: type.labelM.copyWith(color: colors.textSecondary),
              ),
            ),
          ],
        ),
        const SizedBox(height: SolarisSpacing.s4),
        if (_error case final error?) ...[
          withTestId(
            '$id.error',
            Text(error, style: type.bodyM.copyWith(color: colors.dangerText)),
          ),
          const SizedBox(height: SolarisSpacing.s3),
        ],
        if (full)
          Button(
            label: 'Join room',
            onPressed: null,
            disabledReason: roomFull,
            expand: true,
          )
        else
          Button(
            id: '$id.join',
            label: 'Join room',
            loading: _joining,
            loadingLabel: 'Joining',
            rateLimitedUntil: _waitUntil,
            onPressed: _joining ? null : () => unawaited(_join()),
            expand: true,
          ),
      ],
    );
  }
}

/// M-CHAT-03 on its own route (`/rooms/:id/preview`, a shared link): the public room from
/// [room] when Discover passed it; a room I am in opens directly; anything else is not found
/// (there is no call that reads one public room by id).
class RoomPreviewScreen extends StatefulWidget {
  const RoomPreviewScreen({super.key, required this.roomId, this.room});

  final String roomId;
  final api.PublicRoomView? room;

  @override
  State<RoomPreviewScreen> createState() => _RoomPreviewScreenState();
}

class _RoomPreviewScreenState extends State<RoomPreviewScreen> {
  var _missing = false;

  /// The server's preview of an open public room I am not in (BG-CHAT-09).
  api.PublicRoomView? _preview;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (widget.room == null && !_missing) unawaited(_check());
  }

  /// A member goes to the room; anyone else gets the server's preview of an open public room
  /// (`GET /api/rooms/{id}/preview`, BG-CHAT-09, UI-032). A private, closed or unknown room
  /// (a `404`, also the contract placeholder) is Not found, never why.
  Future<void> _check() async {
    final chat = AppScope.of(context).api.chat;
    try {
      await chat.room(room: widget.roomId);
      if (mounted) context.replace(Paths.room(widget.roomId));
      return;
    } on Object {
      // Not a member: the preview says whether it is an open public room.
    }
    try {
      final preview = await chat.roomPreview(room: widget.roomId);
      if (mounted) setState(() => _preview = preview);
    } on Object {
      if (mounted) setState(() => _missing = true);
    }
  }

  @override
  Widget build(BuildContext context) {
    final room = widget.room ?? _preview;
    if (room == null) {
      return _missing
          ? const RoomNotFound(screenId: ScreenIds.roomPreview)
          : const SolarisScaffold(
              id: ScreenIds.roomPreview,
              appBar: SolarisAppBar(),
              body: RowsLoading(),
            );
    }
    return SolarisScaffold(
      id: ScreenIds.roomPreview,
      appBar: const SolarisAppBar(id: ScreenIds.roomPreview, title: 'Room'),
      body: RoomPreview(
        room: room,
        onJoined: () => joinedRoom(context, room.id),
      ),
    );
  }
}
