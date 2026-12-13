import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:go_router/go_router.dart';

import '../../api/generated/solaris_api.dart';
import '../../app/app_scope.dart';
import '../../app/live_updates.dart';
import '../../app/routes.dart';
import '../../app/screen_ids.dart';
import '../../core/api/api_error.dart';
import '../../core/live/live_connection.dart';
import '../../core/test_id.dart';
import '../../theme/solaris_theme.dart';
import '../../theme/tokens.g.dart';
import '../catalog/parts.dart' show LoadFailed;
import '../safety/block_sheet.dart';
import '../safety/report_sheet.dart';
import '../safety/safety_menu.dart';
import '../system/not_found_screen.dart';
import 'chat_data.dart';
import 'composer.dart';
import 'parts.dart';

enum _Status { loading, ok, notFound, error }

/// A message the server has not accepted yet: Sending, or Not sent with Retry.
/// Why the composer is gone (texts as on the web, copy.md M-CHAT-10).
enum _Ended {
  /// A send answered 404 (M-CHAT-10.removed-while-inside).
  removed,

  /// `chat.member_left` named the viewer: they left on another device or were removed.
  left,

  /// `chat.room_closed`.
  closed,
}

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

class _RoomScreenState extends State<RoomScreen> with LiveUpdates {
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
  _Ended? _ended;
  String? _refusal;

  /// Frames that came while the history was loading; they are applied after it.
  final _early = <LiveFrame>[];

  /// Messages the live frames deleted or removed. Every page read later is corrected with them,
  /// so a slower answer cannot bring one back.
  final _deleted = <String>{};
  final _gone = <String>{};

  /// The connection was open once: losing it now shows "Reconnecting…".
  bool _wasLive = false;
  ValueListenable<LiveState>? _liveState;

  /// "Back online, 12 new messages", for 3 s after a reconnect.
  String? _backOnline;
  Timer? _backOnlineTimer;

  /// New messages from others while the reader is scrolled up (the Jump button).
  int _unseen = 0;
  final _scroll = ScrollController();
  Timer? _readSoon;

  /// The titles of spoiler films, fetched once per film.
  final _titles = <int, String?>{};

  String get _id =>
      _room?.kind == RoomKind.direct ? ScreenIds.conversation : ScreenIds.room;

  @override
  void initState() {
    super.initState();
    _scroll.addListener(_scrolled);
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_status == _Status.loading && _room == null) _load();
    final state = AppScope.of(context).live?.state;
    if (state != _liveState) {
      _liveState?.removeListener(_liveChanged);
      _liveState = state?..addListener(_liveChanged);
    }
  }

  @override
  void dispose() {
    _liveState?.removeListener(_liveChanged);
    _backOnlineTimer?.cancel();
    _readSoon?.cancel();
    _scroll.dispose();
    super.dispose();
  }

  void _liveChanged() {
    if (mounted) setState(() {});
  }

  /// "Reconnecting…" while a connection that was open is trying again; not in the background
  /// (`idle`) and not after a newer connection replaced it.
  bool get _reconnecting {
    final state = _liveState?.value;
    return _wasLive &&
        (state == LiveState.waiting || state == LiveState.connecting);
  }

  bool get _atBottom => !_scroll.hasClients || _scroll.offset <= _nearBottom;
  static const _nearBottom = 80.0;

  void _scrolled() {
    if (_unseen > 0 && _atBottom) setState(() => _unseen = 0);
  }

  void _jump() {
    setState(() => _unseen = 0);
    unawaited(
      _scroll.animateTo(
        0,
        duration: const Duration(milliseconds: 300),
        curve: Curves.easeOut,
      ),
    );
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
      final early = [..._early];
      _early.clear();
      early.forEach(_apply);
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

  @override
  void onLiveFrame(LiveFrame frame) {
    switch (_status) {
      case _Status.ok:
        _apply(frame);
      case _Status.loading:
        _early.add(frame);
      case _Status.error || _Status.notFound:
        break;
    }
  }

  @override
  void onLiveResync() {
    final first = !_wasLive;
    _wasLive = true;
    switch (_status) {
      case _Status.ok:
        // The first opening comes with the page just read; later ones fetch what was missed.
        if (!first) unawaited(_catchUp());
      case _Status.error:
        unawaited(_load());
      case _Status.loading || _Status.notFound:
        break;
    }
  }

  /// One frame for the open room (`crates/chat/src/service/frames.rs`).
  void _apply(LiveFrame frame) {
    final data = frame.object;
    if (data == null || data['room'] != widget.id || _ended != null) return;
    switch (frame.type) {
      case 'chat.message':
        final MessageView message;
        try {
          message = MessageView.fromJson(data);
        } on Object {
          return;
        }
        _received(message);
      case 'chat.message_deleted':
        final id = data['id'];
        if (id is! String) return;
        _deleted.add(id);
        setState(() => _correct(_messages));
      case 'chat.message_removed':
        final id = data['id'];
        if (id is! String) return;
        _gone.add(id);
        setState(() => _correct(_messages));
      case 'chat.spoiler_mark':
        final id = data['id'];
        final marked = data['marked'];
        if (id is! String || marked is! bool) return;
        setState(() {
          for (var i = 0; i < _messages.length; i++) {
            if (_messages[i].id == id) {
              _messages[i] = _withMark(_messages[i], marked);
            }
          }
        });
      case 'chat.member_left':
        if (data['user'] == _me) {
          setState(() {
            _ended = _Ended.left;
            _pending.clear();
          });
        } else {
          unawaited(_refreshRoom());
        }
      case 'chat.room_closed':
        setState(() {
          _ended = _Ended.closed;
          _pending.clear();
        });
    }
  }

  void _received(MessageView message) {
    if (_messages.any((m) => m.id == message.id) ||
        _gone.contains(message.id)) {
      return;
    }
    final mine = message.author?.id == _me;
    setState(() {
      if (mine) {
        // Sent from this screen: the frame can come before the send's answer. The bubble that
        // waits for it gives way, so the message shows once.
        // The oldest matching one: newest come first in the list.
        final waiting = _pending.lastIndexWhere(
          (p) => !p.failed && p.draft.text == message.body,
        );
        if (waiting >= 0) _pending.removeAt(waiting);
      } else if (!_atBottom) {
        _unseen += 1;
      }
      _messages.insert(0, message);
      _correct(_messages);
      _sortNewestFirst();
    });
    _fetchTitles([message]);
    if (!mine) _markReadSoon();
  }

  /// Applies the deletions and removals the frames announced to [messages].
  void _correct(List<MessageView> messages) {
    messages.removeWhere((m) => _gone.contains(m.id));
    for (var i = 0; i < messages.length; i++) {
      final m = messages[i];
      if (_deleted.contains(m.id) && m.kind != ItemKind.deleted) {
        messages[i] = _asDeleted(m);
      }
    }
  }

  static MessageView _asDeleted(MessageView message) => MessageView(
    id: message.id,
    room: message.room,
    kind: ItemKind.deleted,
    createdAt: message.createdAt,
    author: message.author,
  );

  /// [message] with a room moderator's spoiler mark set or removed (FR-11.17). A mark hides it
  /// without a film; only a mark goes, since a message its author tagged cannot be marked.
  static MessageView _withMark(MessageView message, bool marked) {
    if (message.kind != ItemKind.text) return message;
    if (!marked && message.spoilerMarked != true) return message;
    return MessageView(
      id: message.id,
      room: message.room,
      kind: message.kind,
      createdAt: message.createdAt,
      author: message.author,
      body: message.body,
      removed: message.removed,
      spoiler: marked ? const Spoiler() : null,
      spoilerMarked: marked ? true : null,
    );
  }

  void _sortNewestFirst() => _messages.sort((a, b) {
    final at = b.createdAt.compareTo(a.createdAt);
    return at != 0 ? at : b.id.compareTo(a.id);
  });

  /// After a reconnect: the newest page, merged in. Without any message in common the gap is
  /// too big to fill, so the page replaces the timeline.
  Future<void> _catchUp() async {
    final List<MessageView> page;
    try {
      page = await _api.chat.roomHistory(room: widget.id);
    } on DioException {
      return;
    }
    if (!mounted || _status != _Status.ok) return;
    final known = {for (final m in _messages) m.id};
    final fresh = page.where((m) => !known.contains(m.id)).toList();
    final count = fresh.where((m) => m.author?.id != _me).length;
    setState(() {
      if (page.length == ChatLimits.historyPage &&
          fresh.length == page.length) {
        _messages
          ..clear()
          ..addAll(page);
        _more = true;
      } else {
        final byId = {for (final m in page) m.id: m};
        for (var i = 0; i < _messages.length; i++) {
          final newer = byId[_messages[i].id];
          if (newer != null) _messages[i] = newer;
        }
        _messages.addAll(fresh);
        _sortNewestFirst();
      }
      _correct(_messages);
      _backOnline = switch (count) {
        0 => 'Back online',
        1 => 'Back online, 1 new message',
        _ => 'Back online, $count new messages',
      };
    });
    _backOnlineTimer?.cancel();
    _backOnlineTimer = Timer(const Duration(seconds: 3), () {
      if (mounted) setState(() => _backOnline = null);
    });
    _fetchTitles(fresh);
    if (count > 0) _markReadSoon();
    unawaited(_refreshRoom());
  }

  /// The header's member count after someone left, and the viewer's role after a change.
  Future<void> _refreshRoom() async {
    try {
      final room = await _api.chat.room(room: widget.id);
      if (mounted) setState(() => _room = room);
    } on DioException {
      // The header as it was stays.
    }
  }

  /// Messages arriving while the room is open are read: the counter does not grow while the
  /// user watches. At most one call every half second.
  void _markReadSoon() {
    if (_readSoon != null) return;
    _readSoon = Timer(const Duration(milliseconds: 500), () {
      _readSoon = null;
      if (mounted) unawaited(_markRead());
    });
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
        _correct(_messages);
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
          _ended ??= _Ended.removed;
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

  /// "Mark as spoiler" or "Remove spoiler mark" (FR-11.17): for the owner and room moderators, on
  /// someone else's text message its author did not tag. Never in a private conversation.
  _Mark? _markAction(MessageView message) {
    final room = _room;
    if (room == null || room.kind == RoomKind.direct) return null;
    if (room.role != RoomRole.owner && room.role != RoomRole.moderator) {
      return null;
    }
    final author = message.author;
    if (message.kind != ItemKind.text || author == null || author.id == _me) {
      return null;
    }
    if (message.spoilerMarked == true) return _Mark.unmark;
    return message.spoiler == null ? _Mark.mark : null;
  }

  Future<void> _setMark(MessageView message, {required bool marked}) async {
    try {
      if (marked) {
        await _api.chat.markSpoiler(room: widget.id, message: message.id);
      } else {
        await _api.chat.unmarkSpoiler(room: widget.id, message: message.id);
      }
      if (!mounted) return;
      setState(() {
        final index = _messages.indexWhere((m) => m.id == message.id);
        if (index >= 0) _messages[index] = _withMark(_messages[index], marked);
      });
    } on DioException {
      if (mounted) {
        showToast(
          context,
          marked
              ? "Couldn't mark the message as a spoiler. Try again."
              : "Couldn't remove the spoiler mark. Try again.",
        );
      }
    }
  }

  /// Report and Block, on someone else's text message (FR-02.11; never a card or a deleted one).
  ChatUser? _reportable(MessageView message) {
    final author = message.author;
    if (author == null || author.id == _me) return null;
    return message.kind == ItemKind.text ? author : null;
  }

  /// After a block (here or "Also block" after a report): the author's messages leave at once,
  /// and a private conversation with them is gone for both (FR-02.6).
  void _blocked(String userId) {
    if (!mounted) return;
    if (_room?.kind == RoomKind.direct) {
      context.go(Routes.rooms);
      return;
    }
    setState(() => _messages.removeWhere((m) => m.author?.id == userId));
  }

  Future<void> _report(MessageView message, ChatUser author) async {
    final room = _room;
    final result = await showReportSheet(
      context,
      ReportTarget.message(
        id: message.id,
        subtitle: room == null || room.kind == RoomKind.direct
            ? null
            : 'In ${roomName(name: room.name)}',
        author: (id: author.id, username: author.username),
      ),
    );
    if (result == ReportResult.sentAndBlocked) _blocked(author.id);
  }

  Future<void> _block(ChatUser author) async {
    final result = await showBlockSheet(
      context,
      userId: author.id,
      username: author.username,
    );
    if (result == BlockResult.blocked) _blocked(author.id);
  }

  Future<void> _actions(MessageView message) async {
    final id = _id;
    final canDelete = _canDelete(message);
    final author = _reportable(message);
    final mark = _markAction(message);
    final text = message.body;
    if (text == null && !canDelete && author == null) return;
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
            if (mark != null)
              TestId(
                mark == _Mark.mark ? '$id.mark-spoiler' : '$id.unmark-spoiler',
                child: ListTile(
                  leading: Icon(
                    mark == _Mark.mark
                        ? Icons.visibility_off_outlined
                        : Icons.visibility_outlined,
                  ),
                  title: Text(
                    mark == _Mark.mark
                        ? 'Mark as spoiler'
                        : 'Remove spoiler mark',
                  ),
                  onTap: () => Navigator.of(context).pop(mark.name),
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
            if (author != null) ...[
              TestId(
                '$id.report',
                child: ListTile(
                  leading: const Icon(Icons.flag_outlined),
                  title: const Text('Report message'),
                  onTap: () => Navigator.of(context).pop('report'),
                ),
              ),
              TestId(
                '$id.block',
                child: ListTile(
                  leading: Icon(Icons.block, color: context.palette.dangerText),
                  title: Text(
                    'Block @${author.username}',
                    style: TextStyle(color: context.palette.dangerText),
                  ),
                  onTap: () => Navigator.of(context).pop('block'),
                ),
              ),
            ],
          ],
        ),
      ),
    );
    if (!mounted) return;
    if (action == 'copy' && text != null) {
      await Clipboard.setData(ClipboardData(text: text));
    } else if (action == _Mark.mark.name || action == _Mark.unmark.name) {
      await _setMark(message, marked: action == _Mark.mark.name);
    } else if (action == 'delete') {
      await _delete(message);
    } else if (action == 'report' && author != null) {
      await _report(message, author);
    } else if (action == 'block' && author != null) {
      await _block(author);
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

  /// M-NIGHT-01: the New… sheet (`.room-menu`); each entry opens its create screen for this
  /// room. A private conversation offers only a Movie Night (`.private-conversation-menu`):
  /// screenings refuses a Film Event there.
  Future<void> _newPlan() async {
    final direct = _room?.kind == RoomKind.direct;
    const id = ScreenIds.newPlan;
    final text = Theme.of(context).textTheme;
    final path = await showModalBottomSheet<String>(
      context: context,
      showDragHandle: true,
      builder: (context) => TestId(
        id,
        child: SafeArea(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Padding(
                padding: const EdgeInsets.symmetric(
                  horizontal: SolarisSpacing.s4,
                ),
                child: Text('New…', style: text.titleLarge),
              ),
              TestId(
                '$id.movie-night',
                child: ListTile(
                  leading: const Icon(Icons.live_tv_outlined),
                  title: const Text('New Movie Night'),
                  subtitle: Text(
                    direct
                        ? 'Just you and ${_other?.username ?? 'them'}'
                        : 'Vote on a film, then watch together online',
                  ),
                  onTap: () => Navigator.of(context).pop('movie-nights'),
                ),
              ),
              if (direct)
                Padding(
                  padding: const EdgeInsets.fromLTRB(
                    SolarisSpacing.s4,
                    0,
                    SolarisSpacing.s4,
                    SolarisSpacing.s4,
                  ),
                  child: Text(
                    'Film Events can be created in rooms.',
                    style: text.bodyMedium,
                  ),
                )
              else
                TestId(
                  '$id.film-event',
                  child: ListTile(
                    leading: const Icon(Icons.confirmation_number_outlined),
                    title: const Text('New Film Event'),
                    subtitle: const Text('Meet at a real screening'),
                    onTap: () => Navigator.of(context).pop('film-events'),
                  ),
                ),
            ],
          ),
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
          // New… opens M-NIGHT-01 to plan a Movie Night or a Film Event here; not once the
          // room has ended for the viewer.
          if (_ended == null)
            TestId(
              '$id.new',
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
          // M-CHAT-09's ⋯: report or block the other person (design E2).
          if (_other case final other? when room.kind == RoomKind.direct)
            SafetyMenuButton(
              id: '$id.more',
              target: ReportTarget.user(id: other.id, username: other.username),
              onBlocked: () => _blocked(other.id),
            ),
        ],
      ),
      body: Column(
        children: [
          if (_reconnecting)
            _Connection(id: id, text: 'Reconnecting…', busy: true)
          else if (_backOnline case final text?)
            _Connection(id: id, text: text, online: true),
          Expanded(
            child: Stack(
              children: [
                Positioned.fill(child: _timeline(id)),
                if (_unseen > 0)
                  Positioned(
                    right: SolarisSpacing.s3,
                    bottom: SolarisSpacing.s3,
                    child: TestId(
                      '$id.jump',
                      child: FloatingActionButton.extended(
                        heroTag: null,
                        onPressed: _jump,
                        icon: const Icon(Icons.arrow_downward),
                        label: Text('$_unseen new'),
                        tooltip: 'Jump to latest, $_unseen new',
                      ),
                    ),
                  ),
              ],
            ),
          ),
          if (_ended case final ended?)
            _Locked(id: id, ended: ended)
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
      controller: _scroll,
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
        id: '$id.message.${message.id}',
        text: message.body ?? '',
        film: filmTitle,
        marked: message.spoilerMarked == true,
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
/// readers hear only "Spoiler: {film}" until then (design, M-CHAT-10.tagged-ready-to-send). A
/// room moderator's mark hides it the same way, as "Marked as spoiler" (FR-11.17).
class _SpoilerText extends StatefulWidget {
  const _SpoilerText({
    required this.id,
    required this.text,
    required this.film,
    required this.marked,
  });

  /// The message's test id: the veil is `<id>.show-spoiler`, the shown text `<id>.text`.
  final String id;

  final String text;
  final String? film;
  final bool marked;

  @override
  State<_SpoilerText> createState() => _SpoilerTextState();
}

class _SpoilerTextState extends State<_SpoilerText> {
  bool _revealed = false;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final theme = Theme.of(context).textTheme;
    final label = widget.marked
        ? 'Marked as spoiler'
        : widget.film == null
        ? 'Spoiler'
        : 'Spoiler: ${widget.film}';
    if (_revealed) {
      return Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            label,
            style: theme.labelSmall?.copyWith(color: palette.spoilerText),
          ),
          TestId(
            '${widget.id}.text',
            child: Text(widget.text, style: theme.bodyLarge),
          ),
        ],
      );
    }
    return TestId(
      '${widget.id}.show-spoiler',
      child: Semantics(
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
                    style: theme.bodyMedium?.copyWith(
                      color: palette.spoilerText,
                    ),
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
  const _Locked({required this.id, required this.ended});

  final String id;
  final _Ended ended;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final (element, icon, text) = switch (ended) {
      _Ended.removed => (
        'removed',
        Icons.person_off_outlined,
        "You were removed from this room. You can't send messages here any more.",
      ),
      _Ended.left => (
        'left',
        Icons.logout,
        "You're no longer a member of this room.",
      ),
      _Ended.closed => ('closed', Icons.lock_outline, 'This room was closed.'),
    };
    return TestId(
      '$id.$element',
      child: Material(
        color: palette.surface1,
        child: SafeArea(
          top: false,
          child: Padding(
            padding: const EdgeInsets.all(SolarisSpacing.s4),
            child: Row(
              children: [
                Icon(icon, color: palette.textSecondary),
                const SizedBox(width: SolarisSpacing.s3),
                Expanded(
                  child: Text(
                    text,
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

/// The connection line above the timeline (M-CHAT-10.reconnecting, .back-online-12-new):
/// screen readers hear it as it changes.
class _Connection extends StatelessWidget {
  const _Connection({
    required this.id,
    required this.text,
    this.busy = false,
    this.online = false,
  });

  final String id;
  final String text;
  final bool busy;
  final bool online;

  @override
  Widget build(BuildContext context) {
    final palette = context.palette;
    final theme = Theme.of(context).textTheme;
    final color = online ? palette.successText : palette.textSecondary;
    return TestId(
      '$id.connection',
      child: Semantics(
        liveRegion: true,
        child: Material(
          color: online ? palette.successContainer : palette.surface2,
          child: Padding(
            padding: const EdgeInsets.symmetric(
              horizontal: SolarisSpacing.s4,
              vertical: SolarisSpacing.s2,
            ),
            child: Row(
              children: [
                if (busy)
                  SizedBox.square(
                    dimension: SolarisSpacing.s4,
                    child: CircularProgressIndicator(
                      strokeWidth: 2,
                      color: color,
                    ),
                  )
                else
                  Icon(
                    Icons.check_circle_outline,
                    size: SolarisSpacing.s4,
                    color: color,
                  ),
                const SizedBox(width: SolarisSpacing.s2),
                Expanded(
                  child: Text(
                    text,
                    style: theme.bodySmall?.copyWith(color: color),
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

/// A room moderator's action on a message's spoiler mark (FR-11.17).
enum _Mark { mark, unmark }
