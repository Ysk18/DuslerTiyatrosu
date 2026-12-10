import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import '../catalog/parts.dart' show LoadFailed;
import '../system/not_found_screen.dart';
import 'chat_data.dart';
import 'composer.dart';
import 'parts.dart';

enum _Status { loading, ok, notFound, error }

/// A message the server has not accepted yet: Sending, or Not sent with Retry.
class _Pending {
  _Pending(this.draft);

  final Draft draft;
  bool failed = false;
}

/// M-CHAT-10 (a room) and M-CHAT-09 (a private conversation): the timeline, newest at the
/// bottom, pages of 50 while scrolling up, and the composer (FR-11.8–FR-11.11, FR-11.13,
/// FR-11.15). Opening it marks the room read (FR-11.14).
class RoomScreen extends StatefulWidget {
  const RoomScreen({super.key, required this.id});

  /// The room id from the address.
  final String id;

  @override
  State<RoomScreen> createState() => _RoomScreenState();
}

class _RoomScreenState extends State<RoomScreen> {
  final _composer = GlobalKey<ComposerState>();

  _Status _status = _Status.loading;
  RoomDetails? _room;
  String? _me;

  /// The other person of a private conversation (M-CHAT-09 header).
  ChatUser? _other;

  /// Newest first, as the API pages them and the reversed list shows them.
  final _messages = <MessageView>[];

  /// Newest first, shown below every message.
  final _pending = <_Pending>[];
  bool _more = false;
  bool _loadingOlder = false;
  bool _olderFailed = false;
  bool _removed = false;
  String? _refusal;

  /// The titles of spoiler films, fetched once per film.
  final _titles = <int, String?>{};

  String get _id =>
      _room?.kind == RoomKind.direct ? ScreenIds.conversation : ScreenIds.room;

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_status == _Status.loading && _room == null) _load();
  }

  SolarisApi get _api => AppScope.of(context).api;

  Future<void> _load() async {
    final api = _api;
    setState(() => _status = _Status.loading);
    try {
      final (room, me, page) = await (
        api.chat.room(room: widget.id),
        api.auth.me(),
        api.chat.roomHistory(room: widget.id),
      ).wait;
      // A private conversation is named after the other person, who is its other member.
      final other = room.kind == RoomKind.direct
          ? (await api.chat.members(room: widget.id))
                .map((m) => m.user)
                .where((u) => u.id != me.id)
                .firstOrNull
          : null;
      if (!mounted) return;
      setState(() {
        _room = room;
        _me = me.id;
        _other = other;
        _messages
          ..clear()
          ..addAll(page);
        _more = page.length == ChatLimits.historyPage;
        _status = _Status.ok;
      });
      _fetchTitles(page);
      unawaited(_markRead());
    } on DioException catch (error) {
      if (!mounted) return;
      setState(
        () => _status = ApiError.from(error).status == 404
            ? _Status.notFound
            : _Status.error,
      );
    } on ParallelWaitError<
      (RoomDetails?, Me?, List<MessageView>?),
      (AsyncError?, AsyncError?, AsyncError?)
    > catch (failure) {
      if (!mounted) return;
      final errors = [failure.errors.$1, failure.errors.$2, failure.errors.$3];
      final notFound = errors.any(
        (e) =>
            e?.error is DioException &&
            ApiError.from(e!.error as DioException).status == 404,
      );
      setState(() => _status = notFound ? _Status.notFound : _Status.error);
    }
  }

  Future<void> _markRead() async {
    try {
      await _api.chat.markRoomRead(room: widget.id);
    } on DioException {
      // The counter stays until the next visit; nothing to tell the user.
    }
  }

  /// Opens room info or invite codes, then reads the room again: its name, members or the
  /// viewer's role may have changed there.
  Future<void> _openInfo(String location) async {
    await context.push(location);
    if (!mounted) return;
    try {
      final room = await _api.chat.room(room: widget.id);
      if (mounted) setState(() => _room = room);
    } on DioException {
      // The room as it was stays.
    }
  }

  Future<void> _loadOlder() async {
    if (_loadingOlder || !_more || _messages.isEmpty) return;
    final api = _api;
    setState(() {
      _loadingOlder = true;
      _olderFailed = false;
    });
    try {
      final page = await api.chat.roomHistory(
        room: widget.id,
        before: _messages.last.id,
      );
      if (!mounted) return;
      setState(() {
        final known = {for (final m in _messages) m.id};
        _messages.addAll(page.where((m) => !known.contains(m.id)));
        _more = page.length == ChatLimits.historyPage;
      });
      _fetchTitles(page);
    } on DioException {
      if (mounted) setState(() => _olderFailed = true);
    } finally {
      if (mounted) setState(() => _loadingOlder = false);
    }
  }

  void _fetchTitles(Iterable<MessageView> messages) {
    for (final film in messages.map((m) => m.spoiler?.film).nonNulls.toSet()) {
      if (_titles.containsKey(film)) continue;
      _titles[film] = null;
      _api.catalog
          .film(id: film)
          .then((page) {
            if (mounted) setState(() => _titles[film] = page.film.title);
          })
          .catchError((Object _) {
            // Without the title the veil says only "Spoiler"; try again next time.
            _titles.remove(film);
          });
    }
  }

  void _send(Draft draft) {
    final pending = _Pending(draft);
    setState(() {
      _refusal = null;
      _pending.insert(0, pending);
    });
    _deliver(pending);
  }

  Future<void> _deliver(_Pending pending) async {
    final draft = pending.draft;
    final api = _api;
    try {
      final sent = await api.chat.send(
        room: widget.id,
        body: NewMessage(
          text: draft.text,
          spoiler: draft.spoiler ? Spoiler(film: draft.film?.id) : null,
        ),
      );
      if (!mounted) return;
      setState(() {
        _pending.remove(pending);
        if (!_messages.any((m) => m.id == sent.id)) _messages.insert(0, sent);
      });
      _fetchTitles([sent]);
    } on DioException catch (error) {
      if (!mounted) return;
      final failure = ApiError.from(error);
      if (failure.status == 404) {
        // Removed while inside (M-CHAT-10.removed-while-inside).
        setState(() {
          _pending.remove(pending);
          _removed = true;
        });
      } else if (failure.isNetwork || (failure.status ?? 0) >= 500) {
        setState(() => pending.failed = true);
      } else {
        // A refusal: the text goes back to the composer (copy.md, M-CHAT-10 Refusal).
        setState(() {
          _pending.remove(pending);
          _refusal = failure.status == 422
              ? "This message can't be sent: ${_withoutDot(failure.message)}. Your text is still here."
              : errorText(error);
        });
        _composer.currentState?.restore(draft);
      }
    }
  }

  void _retry(_Pending pending) {
    setState(() => pending.failed = false);
    _deliver(pending);
  }

  static String _withoutDot(String text) =>
      text.endsWith('.') ? text.substring(0, text.length - 1) : text;

  bool _canDelete(MessageView message) {
    if (message.kind != ItemKind.text) return false;
    final role = _room?.role;
    return message.author?.id == _me ||
        role == RoomRole.owner ||
        role == RoomRole.moderator;
  }

  Future<void> _actions(MessageView message) async {
    final id = _id;
    final canDelete = _canDelete(message);
    final text = message.body;
    if (text == null && !canDelete) return;
    final action = await showModalBottomSheet<String>(
      context: context,
      showDragHandle: true,
      builder: (context) => SafeArea(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            if (text != null)
              TestId(
                '$id.copy',
                child: ListTile(
                  leading: const Icon(Icons.content_copy),
                  title: const Text('Copy text'),
                  onTap: () => Navigator.of(context).pop('copy'),
                ),
              ),
            if (canDelete)
              TestId(
                '$id.delete',
                child: ListTile(
                  leading: Icon(
                    Icons.delete_outline,
                    color: context.palette.dangerText,
                  ),
                  title: Text(
                    message.author?.id == _me ? 'Delete' : 'Delete message',
                    style: TextStyle(color: context.palette.dangerText),
                  ),
                  onTap: () => Navigator.of(context).pop('delete'),
                ),
              ),
          ],
        ),
      ),
    );
    if (!mounted) return;
    if (action == 'copy' && text != null) {
      await Clipboard.setData(ClipboardData(text: text));
    } else if (action == 'delete') {
      await _delete(message);
    }
  }

  Future<void> _delete(MessageView message) async {
    final confirmed = await confirmSheet(
      context,
      screenId: '$_id.delete-confirmation',
      title: 'Delete this message?',
      text: 'Everyone in the room will see "Message deleted".',
      confirm: 'Delete',
    );
    if (!confirmed || !mounted) return;
    try {
      await _api.chat.deleteMessage(room: widget.id, message: message.id);
      if (!mounted) return;
      setState(() {
        final index = _messages.indexWhere((m) => m.id == message.id);
        if (index >= 0) {
          _messages[index] = MessageView(
            id: message.id,
            room: message.room,
            kind: ItemKind.deleted,
            createdAt: message.createdAt,
            author: message.author,
          );
        }
      });
    } on DioException {
      if (mounted) {
        showToast(context, "Couldn't delete the message. Try again.");
      }
    }
  }

  @override
  Widget build(BuildContext context) => switch (_status) {
    _Status.notFound => const NotFoundScreen(),
    _Status.loading => TestId(
      ScreenIds.room,
      child: Scaffold(
        appBar: AppBar(),
        body: const Center(child: CircularProgressIndicator()),
      ),
    ),
    _Status.error => TestId(
      ScreenIds.room,
      child: Scaffold(
        appBar: AppBar(),
        body: LoadFailed(screenId: ScreenIds.room, retry: _load),
      ),
    ),
    _Status.ok => TestId(_id, child: _screen(_room!)),
  };

  /// M-NIGHT-01: the New… menu; each entry opens its create screen for this room. A private
  /// conversation offers only a Movie Night: screenings refuses a Film Event there.
  Future<void> _newPlan() async {
    final direct = _room?.kind == RoomKind.direct;
    const id = 'M-NIGHT-01';
    final path = await showModalBottomSheet<String>(
      context: context,
      showDragHandle: true,
      builder: (context) => SafeArea(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            TestId(
              '$id.movie-night',
              child: ListTile(
                leading: const Icon(Icons.live_tv_outlined),
                title: const Text('Movie Night'),
                subtitle: const Text('Vote on a film to watch together online'),
                onTap: () => Navigator.of(context).pop('movie-nights'),
              ),
            ),
            if (!direct)
              TestId(
                '$id.film-event',
                child: ListTile(
                  leading: const Icon(Icons.event_outlined),
                  title: const Text('Film Event'),
                  subtitle: const Text('Meet at a screening in person'),
                  onTap: () => Navigator.of(context).pop('film-events'),
                ),
              ),
          ],
        ),
      ),
    );
    if (path == null || !mounted) return;
    unawaited(
      context.push('/rooms/${Uri.encodeComponent(widget.id)}/$path/new'),
    );
  }

  Widget _screen(RoomDetails room) {
    final id = _id;
    return Scaffold(
      appBar: AppBar(
        titleSpacing: 0,
        title: _Header(room: room, other: _other),
        actions: [
          // M-NIGHT-01: plan a Movie Night or a Film Event in this room.
          if (!_removed)
            TestId(
              'M-NIGHT-01',
              child: IconButton(
                icon: const Icon(Icons.add_circle_outline),
                tooltip: 'New…',
                onPressed: _newPlan,
              ),
            ),
          if (room.kind != RoomKind.direct)
            TestId(
              '$id.info',
              child: IconButton(
                icon: const Icon(Icons.info_outline),
                tooltip: 'Room info',
                onPressed: () => _openInfo(Routes.roomInfoOf(room.id)),
              ),
            ),
        ],
      ),
      body: Column(
        children: [
          Expanded(child: _timeline(id)),
          if (_removed)
            _Locked(id: id)
          else
            Composer(
              key: _composer,
              screenId: id,
              onSend: _send,
              refusal: _refusal,
              onEdited: () => setState(() => _refusal = null),
            ),
        ],
      ),
    );
  }

  Widget _timeline(String id) {
    final room = _room!;
    if (_messages.isEmpty &&
        _pending.isEmpty &&
        room.kind == RoomKind.private &&
        room.role != RoomRole.member) {
      // M-CHAT-04.new-room-invite-prompt: who can make codes is asked to invite people.
      return Center(
        child: SingleChildScrollView(
          child: ChatEmpty(
            screenId: ScreenIds.room,
            icon: Icons.confirmation_number_outlined,
            title: "It's quiet in here",
            text: 'Invite people with a code. It works for 7 days.',
            action: 'Invite people',
            actionIcon: Icons.vpn_key_outlined,
            onAction: () => _openInfo(Routes.roomInvitesOf(room.id)),
          ),
        ),
      );
    }
    if (_messages.isEmpty && _pending.isEmpty) {
      // M-CHAT-10.room-with-no-messages: the composer stays ready.
      return const Center(
        child: SingleChildScrollView(
          child: ChatEmpty(
            screenId: ScreenIds.room,
            icon: Icons.forum_outlined,
            title: 'No messages yet',
            text: 'Say hello, or plan a Movie Night for the room.',
          ),
        ),
      );
    }
    final rows = _rows(id);
    return ListView.builder(
      reverse: true,
      padding: const EdgeInsets.symmetric(
        horizontal: SolarisSpacing.s3,
        vertical: SolarisSpacing.s2,
      ),
      itemCount: rows.length + (_more ? 1 : 0),
      itemBuilder: (context, index) {
        if (index == rows.length) {
          return _OlderMessages(
            id: id,
            loading: _loadingOlder,
            failed: _olderFailed,
            load: _loadOlder,
          );
        }
        return rows[index];
      },
    );
  }

  /// The timeline's rows, newest first: pending messages, then messages with a date divider
  /// above each day's first message.
  List<Widget> _rows(String id) {
    final rows = <Widget>[
      for (final pending in _pending)
        _PendingBubble(id: id, pending: pending, retry: () => _retry(pending)),
    ];
    final now = DateTime.now();
    for (var i = 0; i < _messages.length; i++) {
      final message = _messages[i];
      final day = _day(message);
      rows.add(
        _Item(
          id: id,
          message: message,
          mine: message.author != null && message.author!.id == _me,
          filmTitle: _titles[message.spoiler?.film],
          onLongPress: () => _actions(message),
        ),
      );
      final older = i + 1 < _messages.length ? _messages[i + 1] : null;
      if (older == null && _more) continue;
      if (older == null || _day(older) != day) {
        rows.add(_DateDivider(text: dayLabel(day, now)));
      }
    }
    return rows;
  }

  static DateTime _day(MessageView message) {
    final at = DateTime.parse(message.createdAt).toLocal();
    return DateTime(at.year, at.month, at.day);
  }
}

const _weekdays = ['MON', 'TUE', 'WED', 'THU', 'FRI', 'SAT', 'SUN'];
const _months = [
  'JAN', 'FEB', 'MAR', 'APR', 'MAY', 'JUN', //
  'JUL', 'AUG', 'SEP', 'OCT', 'NOV', 'DEC',
];

/// The divider text of [day]: `TODAY`, `YESTERDAY`, `MON 9 NOV`, or `MON 9 NOV 2025` for
/// another year (design, M-CHAT-10).
String dayLabel(DateTime day, DateTime now) {
  final today = DateTime(now.year, now.month, now.day);
  final difference = today.difference(DateTime(day.year, day.month, day.day));
  if (difference.inHours.abs() < 12) return 'TODAY';
  if ((difference.inHours - 24).abs() < 12) return 'YESTERDAY';
  final label =
      '${_weekdays[day.weekday - 1]} ${day.day} ${_months[day.month - 1]}';
  return day.year == now.year ? label : '$label ${day.year}';
}

/// `20:31` in the phone's time zone.
String timeLabel(String createdAt) {
  final at = DateTime.parse(createdAt).toLocal();
  String two(int n) => n.toString().padLeft(2, '0');
  return '${two(at.hour)}:${two(at.minute)}';
}

class _Header extends StatelessWidget {
  const _Header({required this.room, required this.other});

  final RoomDetails room;
  final ChatUser? other;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final theme = Theme.of(context).textTheme;
    final name = roomName(name: room.name, other: other);
    final direct = room.kind == RoomKind.direct;
    final meta = switch (room.kind) {
      RoomKind.public => 'Public · ${room.members}/${ChatLimits.roomMembers}',
      RoomKind.private => 'Private · ${room.members}/${ChatLimits.roomMembers}',
      RoomKind.direct => 'Private conversation',
    };
    return Row(
      children: [
        ChatAvatar(name: name, person: direct, size: SolarisSize.avatarS),
        const SizedBox(width: SolarisSpacing.s3),
        Expanded(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              other != null
                  ? ChatUserName(user: other!, style: theme.titleMedium)
                  : Text(
                      name,
                      style: theme.titleMedium,
                      overflow: TextOverflow.ellipsis,
                    ),
              Text(
                meta,
                style: theme.bodySmall?.copyWith(color: palette.textSecondary),
              ),
            ],
          ),
        ),
      ],
    );
  }
}

class _DateDivider extends StatelessWidget {
  const _DateDivider({required this.text});

  final String text;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s3),
    child: Center(
      child: Text(
        text,
        style: SolarisText.monoS.copyWith(color: context.palette.textSecondary),
      ),
    ),
  );
}

class _OlderMessages extends StatefulWidget {
  const _OlderMessages({
    required this.id,
    required this.loading,
    required this.failed,
    required this.load,
  });

  final String id;
  final bool loading;
  final bool failed;
  final VoidCallback load;

  @override
  State<_OlderMessages> createState() => _OlderMessagesState();
}

/// The top of the timeline: built when the user scrolls up to it, so it loads the next page.
class _OlderMessagesState extends State<_OlderMessages> {
  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted && !widget.failed) widget.load();
    });
  }

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    if (widget.failed) {
      return Center(
        child: TestId(
          '${widget.id}.load-older',
          child: TextButton(
            onPressed: widget.load,
            child: const Text("Couldn't load older messages. Try again."),
          ),
        ),
      );
    }
    return Padding(
      padding: const EdgeInsets.all(SolarisSpacing.s3),
      child: Row(
        mainAxisAlignment: MainAxisAlignment.center,
        children: [
          const SizedBox.square(
            dimension: SolarisSpacing.s4,
            child: CircularProgressIndicator(strokeWidth: 2),
          ),
          const SizedBox(width: SolarisSpacing.s2),
          Text(
            'Loading older messages',
            style: Theme.of(context).textTheme.bodySmall
                ?.copyWith(color: palette.textSecondary),
          ),
        ],
      ),
    );
  }
}

/// A message, a deleted slot or a Movie Night / Film Event card.
class _Item extends StatelessWidget {
  const _Item({
    required this.id,
    required this.message,
    required this.mine,
    required this.filmTitle,
    required this.onLongPress,
  });

  final String id;
  final MessageView message;
  final bool mine;
  final String? filmTitle;
  final VoidCallback onLongPress;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final theme = Theme.of(context).textTheme;
    if (message.kind == ItemKind.card) {
      final event = message.card?.type == RoomCardKind.filmEvent;
      final card = message.card;
      // A card opens its Movie Night or Film Event (FR-11.15).
      return TestId(
        '$id.message.${message.id}',
        child: Card(
          child: ListTile(
            leading: Icon(
              event ? Icons.event_outlined : Icons.live_tv_outlined,
            ),
            title: Text(event ? 'Film Event' : 'Movie Night'),
            subtitle: Text(timeLabel(message.createdAt)),
            trailing: card == null ? null : const Icon(Icons.chevron_right),
            onTap: card == null
                ? null
                : () => context.push(
                    event
                        ? '/film-events/${Uri.encodeComponent(card.id)}'
                        : '/movie-nights/${Uri.encodeComponent(card.id)}',
                  ),
          ),
        ),
      );
    }
    final author = message.author;
    final Widget content = switch (message.kind) {
      ItemKind.deleted => Text(
        mine ? 'You deleted this message' : 'Message deleted',
        style: theme.bodyMedium?.copyWith(
          color: palette.textSecondary,
          fontStyle: FontStyle.italic,
        ),
      ),
      _ when message.spoiler != null => _SpoilerText(
        text: message.body ?? '',
        film: filmTitle,
      ),
      _ => Text(message.body ?? '', style: theme.bodyLarge),
    };
    return TestId(
      '$id.message.${message.id}',
      child: Align(
        alignment: mine ? Alignment.centerRight : Alignment.centerLeft,
        child: ConstrainedBox(
          constraints: BoxConstraints(
            maxWidth: MediaQuery.sizeOf(context).width * 0.8,
          ),
          child: GestureDetector(
            onLongPress: onLongPress,
            child: Container(
              margin: const EdgeInsets.symmetric(vertical: SolarisSpacing.s1),
              padding: const EdgeInsets.symmetric(
                horizontal: SolarisSpacing.s3,
                vertical: SolarisSpacing.s2,
              ),
              decoration: BoxDecoration(
                color: mine ? palette.accentContainer : palette.surface2,
                borderRadius: BorderRadius.circular(SolarisRadius.l),
              ),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  if (!mine)
                    author == null
                        ? Text('Deleted account', style: theme.labelMedium)
                        : ChatUserName(
                            user: author,
                            style: theme.labelMedium?.copyWith(
                              color: palette.textPrimary,
                            ),
                          ),
                  content,
                  const SizedBox(height: SolarisSpacing.s1),
                  Text(
                    [
                      timeLabel(message.createdAt),
                      if (message.removed ?? false) 'Removed by moderation',
                    ].join(' · '),
                    style: theme.bodySmall?.copyWith(
                      color: palette.textSecondary,
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// A spoiler under its veil until the reader taps it; only the reader sees it revealed. Screen
/// readers hear only "Spoiler: {film}" until then (design, M-CHAT-10.tagged-ready-to-send).
class _SpoilerText extends StatefulWidget {
  const _SpoilerText({required this.text, required this.film});

  final String text;
  final String? film;

  @override
  State<_SpoilerText> createState() => _SpoilerTextState();
}

class _SpoilerTextState extends State<_SpoilerText> {
  bool _revealed = false;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final theme = Theme.of(context).textTheme;
    final label = widget.film == null ? 'Spoiler' : 'Spoiler: ${widget.film}';
    if (_revealed) {
      return Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            label,
            style: theme.labelSmall?.copyWith(color: palette.spoilerText),
          ),
          Text(widget.text, style: theme.bodyLarge),
        ],
      );
    }
    return Semantics(
      button: true,
      label: '$label. Double tap to show.',
      excludeSemantics: true,
      child: InkWell(
        onTap: () => setState(() => _revealed = true),
        child: Container(
          padding: const EdgeInsets.symmetric(
            horizontal: SolarisSpacing.s2,
            vertical: SolarisSpacing.s1,
          ),
          decoration: BoxDecoration(
            color: palette.spoilerVeil,
            borderRadius: BorderRadius.circular(SolarisRadius.s),
          ),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              Icon(
                Icons.visibility_off_outlined,
                size: SolarisSpacing.s4,
                color: palette.spoilerText,
              ),
              const SizedBox(width: SolarisSpacing.s1),
              Flexible(
                child: Text(
                  '$label · Tap to show',
                  style: theme.bodyMedium?.copyWith(color: palette.spoilerText),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

/// My message before the server accepted it: Sending…, or Not sent with Retry (48 dp).
class _PendingBubble extends StatelessWidget {
  const _PendingBubble({
    required this.id,
    required this.pending,
    required this.retry,
  });

  final String id;
  final _Pending pending;
  final VoidCallback retry;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final theme = Theme.of(context).textTheme;
    final failed = pending.failed;
    return Align(
      alignment: Alignment.centerRight,
      child: Opacity(
        opacity: failed ? 1 : 0.7,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.end,
          children: [
            Container(
              constraints: BoxConstraints(
                maxWidth: MediaQuery.sizeOf(context).width * 0.8,
              ),
              margin: const EdgeInsets.only(top: SolarisSpacing.s1),
              padding: const EdgeInsets.symmetric(
                horizontal: SolarisSpacing.s3,
                vertical: SolarisSpacing.s2,
              ),
              decoration: BoxDecoration(
                color: failed
                    ? palette.dangerContainer
                    : palette.accentContainer,
                border: failed ? Border.all(color: palette.dangerText) : null,
                borderRadius: BorderRadius.circular(SolarisRadius.l),
              ),
              child: Text(pending.draft.text, style: theme.bodyLarge),
            ),
            if (failed)
              TestId(
                '$id.retry',
                child: TextButton.icon(
                  style: TextButton.styleFrom(
                    foregroundColor: palette.dangerText,
                    minimumSize: const Size.square(SolarisSize.touchMin),
                  ),
                  icon: const Icon(Icons.refresh),
                  label: const Text('Not sent. Retry'),
                  onPressed: retry,
                ),
              )
            else
              Padding(
                padding: const EdgeInsets.only(top: SolarisSpacing.s1),
                child: Text(
                  'Sending…',
                  style: theme.bodySmall?.copyWith(
                    color: palette.textSecondary,
                  ),
                ),
              ),
          ],
        ),
      ),
    );
  }
}

/// The composer's place after a removal (M-CHAT-10.removed-while-inside).
class _Locked extends StatelessWidget {
  const _Locked({required this.id});

  final String id;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    return TestId(
      '$id.removed',
      child: Material(
        color: palette.surface1,
        child: SafeArea(
          top: false,
          child: Padding(
            padding: const EdgeInsets.all(SolarisSpacing.s4),
            child: Row(
              children: [
                Icon(Icons.person_off_outlined, color: palette.textSecondary),
                const SizedBox(width: SolarisSpacing.s3),
                Expanded(
                  child: Text(
                    "You were removed from this room. You can't send messages here any more.",
                    style: Theme.of(context).textTheme.bodyMedium
                        ?.copyWith(color: palette.textSecondary),
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}
