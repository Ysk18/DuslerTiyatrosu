import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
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
import '../screenings/new_plan_sheet.dart';
import '../screenings/room_plan_card.dart';
import 'data.dart';
import 'room_sheets.dart';
import 'widgets.dart';

/// History comes in pages of this many messages.
const _pageSize = 50;

/// Why I can no longer write here.
enum _Ended { removed, left, closed }

/// A message of mine on its way, or one that did not get there.
class _Pending {
  _Pending(this.key, this.text, this.spoiler, this.replyTo);

  final String key;
  final String text;
  final SpoilerFilm? spoiler;

  /// The message this one answers (BG-CHAT-11).
  final api.MessageView? replyTo;
  var failed = false;
}

/// M-CHAT-10 · Room (FR-11.8–FR-11.15) and M-CHAT-09 · Private conversation (FR-11.12): the
/// timeline with day separators, names and 24-hour times, older pages while scrolling up,
/// spoilers veiled until revealed, links and Movie Night / Film Event cards; the composer with
/// the spoiler tag and the New… menu; long-press for Copy, Delete (mine, or as owner or room
/// moderator), spoiler marks, Report and Block. A room I cannot see is not found. The kind of the
/// room picks the screen: a conversation shows the other person and the match score.
class RoomScreen extends StatefulWidget {
  const RoomScreen({super.key, required this.roomId});

  final String roomId;

  @override
  State<RoomScreen> createState() => _RoomScreenState();
}

class _RoomScreenState extends State<RoomScreen> with LiveUpdates {
  final _text = TextEditingController();
  final _scroll = ScrollController();
  final _composerFocus = FocusNode();

  /// The message I am answering (BG-CHAT-11), quoted over the composer.
  api.MessageView? _replying;

  api.RoomDetails? _room;
  List<api.MessageView> _messages = [];
  List<api.MemberView>? _members;
  final _pending = <_Pending>[];
  final _known = <String>{};

  /// What came while the room was loading: applied, or read again, once it has loaded (#383).
  final _early = <LiveFrame>[];
  var _earlyResync = false;
  final _revealed = <String>{};

  /// Blocked members' messages opened with Show (SR-16).
  final _shownBlocked = <String>{};
  final _films = <int, String>{};
  final _asked = <int>{};
  String? _me;
  Object? _error;
  var _missing = false;
  var _loadingOlder = false;
  var _allLoaded = false;
  _Ended? _ended;
  String? _refusal;
  SpoilerFilm? _spoiler;
  String? _firstNew;
  String? _matchLine;
  var _sent = 0;

  /// Messages from others that came in while the connection was down (the back-online banner).
  var _caughtUp = 0;

  String get _base => widget.roomId;
  bool get _direct => _room?.kind == api.RoomKind.direct;
  String get _id => _direct ? ScreenIds.conversation : ScreenIds.room;

  /// The other person of a conversation: the room names them (BG-CHAT-06); the members are
  /// the fallback while the server leaves `other` out.
  api.ChatUser? get _other {
    final named = _room?.other;
    if (named != null) return named;
    final me = _me;
    for (final member in _members ?? const <api.MemberView>[]) {
      if (member.user.id != me) return member.user;
    }
    return null;
  }

  var _matchAsked = false;

  @override
  void initState() {
    super.initState();
    _scroll.addListener(_scrolled);
  }

  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    if (_room == null && _error == null && !_missing) unawaited(_load());
  }

  @override
  void dispose() {
    _text.dispose();
    _scroll.dispose();
    _composerFocus.dispose();
    super.dispose();
  }

  Future<void> _load() async {
    final scope = AppScope.of(context);
    final chat = scope.api.chat;
    setState(() => _error = null);
    // Frames of a try that failed are older than the page asked for now.
    _early.clear();
    try {
      final me = scope.session.me ?? await scope.api.auth.me();
      final room = await chat.room(room: _base);
      final page = await chat.roomHistory(room: _base);
      if (!mounted) return;
      setState(() {
        _me = me.id;
        _room = room;
        _messages = page.reversed.toList();
        _known.addAll(page.map((message) => message.id));
        _allLoaded = page.length < _pageSize;
      });
      _askFilms(page);
      _early
        ..forEach(_apply)
        ..clear();
      if (_earlyResync) {
        _earlyResync = false;
        _catchUp(reconnected: false);
      }
      unawaited(_markRead());
      if (room.kind == api.RoomKind.direct && room.other != null) {
        unawaited(_loadMatch());
      }
      unawaited(_loadMembers());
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

  Future<void> _loadMembers() async {
    final scope = AppScope.of(context);
    try {
      final members = await scope.api.chat.members(room: _base);
      if (!mounted) return;
      setState(() => _members = members);
      if (_direct) unawaited(_loadMatch());
    } on Object {
      // The names and roles in the timeline still show; badges wait for the next visit.
    }
  }

  Future<void> _loadMatch() async {
    final other = _other;
    if (other == null || _matchAsked) return;
    _matchAsked = true;
    try {
      final twin = await AppScope.of(context).api.matches
          .twinDetail(userId: other.id);
      if (mounted) setState(() => _matchLine = '${twin.matchPercent}% match');
    } on Object {
      // Without the score the header still names the person and links their cinema.
    }
  }

  Future<void> _markRead() async {
    try {
      await AppScope.of(context).api.chat.markRoomRead(room: _base);
    } on Object {
      // The counter stays until the next read; nothing to show.
    }
  }

  /// Loads the titles of the films that spoilers are about, once each.
  void _askFilms(Iterable<api.MessageView> messages) {
    final catalog = AppScope.of(context).api.catalog;
    for (final message in messages) {
      final film = message.spoiler?.film;
      if (film == null || !_asked.add(film)) continue;
      unawaited(
        catalog
            .film(id: film)
            .then((page) {
              if (mounted) setState(() => _films[film] = page.film.title);
            })
            .catchError((Object _) {}),
      );
    }
  }

  void _scrolled() {
    final position = _scroll.position;
    if (position.pixels >= position.maxScrollExtent - 200) {
      unawaited(_loadOlder());
    }
  }

  Future<void> _loadOlder() async {
    if (_loadingOlder || _allLoaded || _messages.isEmpty) return;
    setState(() => _loadingOlder = true);
    try {
      final page = await AppScope.of(context).api.chat
          .roomHistory(room: _base, before: _messages.first.id);
      if (!mounted) return;
      final fresh = page.where((message) => _known.add(message.id)).toList();
      setState(() {
        _messages = [...fresh.reversed, ..._messages];
        _allLoaded = page.length < _pageSize;
      });
      _askFilms(fresh);
    } on Object {
      // Scrolling up again tries again.
    } finally {
      if (mounted) setState(() => _loadingOlder = false);
    }
  }

  // ── Live ──

  @override
  void onLiveFrame(LiveFrame frame) {
    final data = frame.object;
    if (data == null || data['room'] != widget.roomId) return;
    if (_room == null) {
      // After a failed load, Try again reads everything anew.
      if (_error == null && !_missing) _early.add(frame);
      return;
    }
    _apply(frame);
    if (frame.type == 'chat.message' &&
        api.MessageView.fromJson(data).author?.id != _me) {
      unawaited(_markRead());
    }
  }

  /// What a frame of this room changes here; a message is marked read by the caller.
  void _apply(LiveFrame frame) {
    final data = frame.object;
    if (data == null) return;
    switch (frame.type) {
      case 'chat.message':
        _add(api.MessageView.fromJson(data));
      case 'chat.message_deleted' || 'chat.message_removed':
        _change(data['id'], (message) => _deleted(message));
      case 'chat.spoiler_mark':
        final marked = data['marked'] == true;
        _change(data['id'], (message) => _withMark(message, marked));
      case 'chat.member_left':
        if (data['user'] == _me) {
          setState(() => _ended ??= _Ended.removed);
        } else {
          // The owner left: `owner` names who owns the room now (BG-CHAT-13, UI-163).
          final owner = data['owner'];
          setState(() {
            _members = [
              for (final member in _members ?? const <api.MemberView>[])
                if (member.user.id != data['user'])
                  member.user.id == owner
                      ? api.MemberView(
                          joinedAt: member.joinedAt,
                          role: api.RoomRole.owner,
                          user: member.user,
                        )
                      : member,
            ];
            final room = _room;
            if (owner == _me && room != null) {
              _room = withRole(room, api.RoomRole.owner);
            }
          });
        }
      case 'chat.room_closed':
        setState(() => _ended = _Ended.closed);
    }
  }

  @override
  void onLiveResync() {
    if (_room == null) {
      _earlyResync = true;
      return;
    }
    _catchUp(reconnected: true);
  }

  /// Reads the newest page again, for frames that may have been missed. After a reconnect what
  /// is new is marked with the "New messages" line and counted for "Back online" (UI-178); a
  /// first connection that opened while the room loaded is no such return.
  void _catchUp({required bool reconnected}) {
    unawaited(() async {
      try {
        final page = await AppScope.of(context).api.chat
            .roomHistory(room: _base);
        if (!mounted) return;
        final fresh = page.reversed
            .where((message) => !_known.contains(message.id))
            .toList();
        for (final message in fresh) {
          _add(message);
        }
        _askFilms(fresh);
        if (!reconnected) {
          if (fresh.isNotEmpty) unawaited(_markRead());
          return;
        }
        final firstNew = fresh
            .where((message) => message.author?.id != _me)
            .firstOrNull;
        if (firstNew != null) setState(() => _firstNew = firstNew.id);
        setState(
          () => _caughtUp = fresh
              .where((message) => message.author?.id != _me)
              .length,
        );
      } on Object {
        // The next resync tries again.
      }
    }());
  }

  void _add(api.MessageView message) {
    if (!_known.add(message.id)) return;
    // Before the newer ones: a message missed earlier may be read after a live one (#383).
    final at = DateTime.parse(message.createdAt);
    final before = _messages.lastIndexWhere(
      (other) => !DateTime.parse(other.createdAt).isAfter(at),
    );
    setState(
      () => _messages = [
        ..._messages.take(before + 1),
        message,
        ..._messages.skip(before + 1),
      ],
    );
    _askFilms([message]);
  }

  void _change(Object? id, api.MessageView Function(api.MessageView) update) {
    setState(() {
      _messages = [
        for (final message in _messages)
          message.id == id ? update(message) : message,
      ];
    });
  }

  static api.MessageView _deleted(api.MessageView message) => api.MessageView(
    author: message.author,
    createdAt: message.createdAt,
    id: message.id,
    kind: api.ItemKind.deleted,
    room: message.room,
    removed: message.removed,
    spoilerMarked: false,
  );

  static api.MessageView _withMark(api.MessageView message, bool marked) =>
      api.MessageView(
        author: message.author,
        body: message.body,
        card: message.card,
        createdAt: message.createdAt,
        id: message.id,
        kind: message.kind,
        room: message.room,
        removed: message.removed,
        replyTo: message.replyTo,
        spoiler: message.spoiler,
        spoilerMarked: marked,
      );

  // ── Sending ──

  void _send(String text) {
    final pending = _Pending('pending-${_sent++}', text, _spoiler, _replying);
    setState(() {
      _pending.add(pending);
      _refusal = null;
      _spoiler = null;
      _replying = null;
    });
    _text.clear();
    unawaited(_deliver(pending));
  }

  Future<void> _deliver(_Pending pending) async {
    setState(() => pending.failed = false);
    final spoiler = pending.spoiler;
    try {
      final message = await AppScope.of(context).api.chat.send(
        room: _base,
        body: api.NewMessage(
          text: pending.text,
          spoiler: spoiler == null ? null : api.Spoiler(film: spoiler.id),
          replyTo: pending.replyTo?.id,
        ),
      );
      if (!mounted) return;
      if (spoiler != null) _films[spoiler.id] = spoiler.title;
      setState(() => _pending.remove(pending));
      _add(message);
    } on Object catch (raw) {
      if (!mounted) return;
      final error = apiErrorOf(raw);
      if (error.isNetwork) {
        setState(() => pending.failed = true);
        return;
      }
      setState(() {
        _pending.remove(pending);
        if (error.status == 404) {
          _ended = _Ended.removed;
          return;
        }
        // Refused or too fast: the text goes back into the composer with the reason. A refused
        // reply ("You can't reply to this message.") goes back without its quote.
        final replyRefused = pending.replyTo != null && isReplyRefusal(error);
        _refusal = replyRefused
            ? error.message
            : error.status == 422
            ? refusalText(error)
            : errorText(error);
        _spoiler = spoiler;
        if (!replyRefused) _replying ??= pending.replyTo;
      });
      // Only into an empty composer: a draft typed since stays, as on the web.
      if (_text.text.isEmpty) {
        _text.value = TextEditingValue(
          text: pending.text,
          selection: TextSelection.collapsed(offset: pending.text.length),
        );
      }
    }
  }

  Future<void> _pickSpoiler() async {
    final film = await showSpoilerPicker(context, id: _id);
    if (film != null && mounted) setState(() => _spoiler = film);
  }

  void _newPlan() => unawaited(
    showNewPlanSheet(
      context,
      roomId: widget.roomId,
      direct: _direct,
      other: _direct ? _other?.username : null,
    ),
  );

  // ── Message actions ──

  bool get _moderator => _room != null && canModerate(_room!.role) && !_direct;

  Future<void> _actions(api.MessageView message) async {
    final author = message.author;
    final mine = author?.id == _me;
    final veiled = message.spoiler != null || (message.spoilerMarked ?? false);
    final entries = <MenuEntry>[
      if (message.kind == api.ItemKind.text)
        const MenuEntry('copy', Symbols.content_copy_rounded, 'Copy text'),
      if (message.kind == api.ItemKind.text && _ended == null)
        const MenuEntry('reply', Symbols.reply_rounded, 'Reply'),
      if (mine || _moderator)
        MenuEntry(
          'delete',
          Symbols.delete_rounded,
          mine ? 'Delete' : 'Delete message',
          danger: true,
        ),
      if (_moderator &&
          message.kind == api.ItemKind.text &&
          message.spoiler == null)
        (message.spoilerMarked ?? false)
            ? const MenuEntry(
                'unmark-spoiler',
                Symbols.visibility_rounded,
                'Remove spoiler mark',
              )
            : const MenuEntry(
                'mark-spoiler',
                Symbols.visibility_off_rounded,
                'Mark as spoiler',
              ),
      if (!mine && author != null) ...[
        const MenuEntry('report', Symbols.flag_rounded, 'Report message'),
        MenuEntry(
          'block',
          Symbols.block_rounded,
          'Block @${author.username}',
          danger: true,
        ),
      ],
    ];
    final choice = await showMessageMenu(
      context,
      id: _id,
      author: mine ? 'You' : author?.username,
      quote: veiled && !_revealed.contains(message.id) ? null : message.body,
      entries: entries,
    );
    if (!mounted || choice == null) return;
    switch (choice) {
      case 'copy':
        await Clipboard.setData(ClipboardData(text: message.body ?? ''));
        if (mounted) showToast(context, 'Copied');
      case 'reply':
        setState(() => _replying = message);
        _composerFocus.requestFocus();
      case 'delete':
        await _delete(message);
      case 'mark-spoiler' || 'unmark-spoiler':
        await _mark(message, choice == 'mark-spoiler');
      case 'report':
        await _report(message);
      case 'block':
        await _block(author!);
    }
  }

  Future<void> _delete(api.MessageView message) async {
    final sure = await showConfirmation(
      context,
      id: '$_id.delete',
      title: 'Delete this message?',
      text: 'Everyone in the room will see "Message deleted".',
      confirmLabel: 'Delete',
      confirmIcon: Symbols.delete_rounded,
      destructive: true,
    );
    if (!sure || !mounted) return;
    try {
      await AppScope.of(context).api.chat
          .deleteMessage(room: _base, message: message.id);
      _change(message.id, _deleted);
    } on Object catch (raw) {
      if (!mounted) return;
      final error = apiErrorOf(raw);
      if (error.status == 404) {
        _change(message.id, _deleted);
      } else {
        showToast(context, errorText(error), kind: ToastKind.error);
      }
    }
  }

  Future<void> _mark(api.MessageView message, bool marked) async {
    final chat = AppScope.of(context).api.chat;
    try {
      if (marked) {
        await chat.markSpoiler(room: _base, message: message.id);
      } else {
        await chat.unmarkSpoiler(room: _base, message: message.id);
      }
      _change(message.id, (current) => _withMark(current, marked));
      if (mounted) {
        showToast(
          context,
          marked ? 'Marked as spoiler' : 'Spoiler mark removed',
        );
      }
    } on Object catch (raw) {
      if (mounted) {
        showToast(context, errorText(apiErrorOf(raw)), kind: ToastKind.error);
      }
    }
  }

  Future<void> _report(api.MessageView message) async {
    final author = message.author;
    final result = await showReportSheet(
      context,
      ReportTarget.message(
        id: message.id,
        subtitle: author == null ? null : 'Message by @${author.username}',
        author: author == null
            ? null
            : (id: author.id, username: author.username),
      ),
    );
    if (result == ReportResult.sentAndBlocked && author != null) {
      _blocked(author);
    }
    if (result == ReportResult.notFound) _change(message.id, _deleted);
  }

  Future<void> _block(api.ChatUser user) async {
    final result = await showBlockSheet(
      context,
      userId: user.id,
      username: user.username,
    );
    if (result == BlockResult.blocked) _blocked(user);
  }

  /// After a block the conversation is gone for both; in a room their messages leave my view.
  void _blocked(api.ChatUser user) {
    if (!mounted) return;
    if (_direct) {
      context.go(Paths.rooms);
      return;
    }
    setState(() {
      _messages = _messages
          .where((message) => message.author?.id != user.id)
          .toList();
    });
  }

  /// The mute entry of a ⋯ menu (BG-CHAT-12): "Mute room" / "Unmute room".
  MenuEntry _muteEntry(String what) => (_room?.muted ?? false)
      ? MenuEntry('unmute', Symbols.notifications_rounded, 'Unmute $what')
      : MenuEntry('mute', Symbols.notifications_off_rounded, 'Mute $what');

  /// Mutes or unmutes my counters of this room; the Rooms badge is read again.
  Future<void> _setMuted(bool muted) async {
    final scope = AppScope.of(context);
    try {
      await setRoomMuted(scope.api, _base, muted);
      final room = _room;
      if (!mounted || room == null) return;
      setState(() => _room = withMuted(room, muted));
      unawaited(scope.badges?.refresh());
      showToast(context, muted ? 'Counters muted' : 'Counters on');
    } on Object catch (raw) {
      if (mounted) {
        showToast(context, errorText(apiErrorOf(raw)), kind: ToastKind.error);
      }
    }
  }

  /// The room's ⋯ menu (M-CHAT-10.room-header): Room info, Mute room, Report room.
  Future<void> _roomMenu(api.RoomDetails room) async {
    final choice = await showMessageMenu(
      context,
      id: _id,
      entries: [
        const MenuEntry('info', Symbols.info_rounded, 'Room info'),
        _muteEntry('room'),
        const MenuEntry('report', Symbols.flag_rounded, 'Report room'),
      ],
    );
    if (!mounted || choice == null) return;
    switch (choice) {
      case 'info':
        unawaited(context.push(Paths.roomInfo(widget.roomId)));
      case 'mute' || 'unmute':
        await _setMuted(choice == 'mute');
      case 'report':
        await showReportSheet(
          context,
          ReportTarget.room(
            id: room.id,
            subtitle: roomName(name: room.name),
          ),
        );
    }
  }

  Future<void> _conversationMenu() async {
    final other = _other;
    if (other == null) return;
    final choice = await showMessageMenu(
      context,
      id: _id,
      entries: [
        const MenuEntry('cinema', Symbols.person_rounded, 'View cinema'),
        _muteEntry('conversation'),
        MenuEntry('report', Symbols.flag_rounded, 'Report @${other.username}'),
        MenuEntry(
          'block',
          Symbols.block_rounded,
          'Block @${other.username}',
          danger: true,
        ),
      ],
    );
    if (!mounted || choice == null) return;
    switch (choice) {
      case 'cinema':
        unawaited(context.push(Paths.cinema(other.username)));
      case 'mute' || 'unmute':
        await _setMuted(choice == 'mute');
      case 'report':
        final result = await showReportSheet(
          context,
          ReportTarget.user(id: other.id, username: other.username),
        );
        if (result == ReportResult.sentAndBlocked) _blocked(other);
      case 'block':
        await _block(other);
    }
  }

  // ── Building ──

  @override
  Widget build(BuildContext context) {
    if (_missing) return const RoomNotFound(screenId: ScreenIds.room);
    final room = _room;
    final error = _error;
    if (room == null) {
      return SolarisScaffold(
        id: ScreenIds.room,
        appBar: const SolarisAppBar(),
        body: error != null
            ? ErrorState(
                id: '${ScreenIds.room}.error',
                onRetry: () => unawaited(_load()),
              )
            : const RowsLoading(rows: 6),
      );
    }
    final id = _id;
    return SolarisScaffold(
      id: id,
      appBar: SolarisAppBar(
        id: id,
        titleWidget: _header(room),
        actions: [
          if (_direct)
            AppBarAction(
              id: '$id.more',
              icon: Symbols.more_vert_rounded,
              label: 'More',
              onPressed: () => unawaited(_conversationMenu()),
            )
          else
            AppBarAction(
              id: '$id.more',
              icon: Symbols.more_vert_rounded,
              label: 'More',
              onPressed: () => unawaited(_roomMenu(room)),
            ),
        ],
      ),
      scrollable: false,
      padding: EdgeInsets.zero,
      offlineText: "You're offline. New messages will load when you're back.",
      backOnlineText: switch (_caughtUp) {
        0 => null,
        1 => 'Back online, 1 new message',
        final n => 'Back online, $n new messages',
      },
      body: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Expanded(child: _timeline(room)),
          if (_refusal case final refusal?)
            Padding(
              padding: const EdgeInsets.fromLTRB(
                SolarisSpacing.s4,
                SolarisSpacing.s2,
                SolarisSpacing.s4,
                0,
              ),
              child: withTestId(
                '$id.refusal',
                Semantics(
                  liveRegion: true,
                  child: Row(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Icon(
                        Symbols.error_rounded,
                        size: 16,
                        color: context.colors.dangerText,
                      ),
                      const SizedBox(width: SolarisSpacing.s2),
                      Expanded(
                        child: Text(
                          refusal,
                          style: context.type.labelM.copyWith(
                            color: context.colors.dangerText,
                          ),
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ),
          if ((_ended == null ? _replying : null) case final replying?)
            ReplyBar(
              id: '$id.reply',
              author: replying.author?.username ?? 'someone',
              text: quoteText(replying),
              onCancel: () {
                setState(() => _replying = null);
                _composerFocus.requestFocus();
              },
            ),
          Composer(
            id: '$id.composer',
            controller: _text,
            focusNode: _composerFocus,
            onSend: _send,
            onAdd: _ended == null ? _newPlan : null,
            onSpoiler: () => unawaited(_pickSpoiler()),
            spoilerFilm: _spoiler?.title,
            onClearSpoiler: () => setState(() => _spoiler = null),
            maxLength: messageLimit,
            disabledReason: switch (_ended) {
              _Ended.removed => removedText,
              _Ended.left => leftText,
              _Ended.closed => closedText,
              null => null,
            },
          ),
        ],
      ),
    );
  }

  Widget _header(api.RoomDetails room) {
    final colors = context.colors;
    final type = context.type;
    final other = _direct ? _other : null;
    final name = _direct
        ? (other?.username ?? 'Conversation')
        : roomName(name: room.name);
    final line = Row(
      children: [
        if (_direct)
          Icon(
            Symbols.join_inner_rounded,
            size: 14,
            color: colors.textSecondary,
          )
        else
          KindIcon(kind: room.kind, size: 14),
        const SizedBox(width: SolarisSpacing.s1),
        Flexible(
          child: Text(
            _direct
                ? [?_matchLine, 'View cinema'].join(' · ')
                : roomMeta(room.kind, room.members),
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: type.labelM.copyWith(color: colors.textSecondary),
          ),
        ),
      ],
    );
    return Row(
      children: [
        RoomAvatar(
          kind: room.kind,
          name: name,
          other: other,
          size: SolarisSize.avatarM,
        ),
        const SizedBox(width: SolarisSpacing.s3),
        Expanded(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            mainAxisSize: MainAxisSize.min,
            children: [
              Row(
                children: [
                  Flexible(
                    child: withTestId(
                      '$_id.name',
                      Text(
                        name,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: type.titleM,
                      ),
                    ),
                  ),
                  if (other != null && other.verified) ...[
                    const SizedBox(width: SolarisSpacing.s1),
                    BlueTick(
                      id: '$_id.verified',
                      size: 16,
                      explainFor: other.username,
                    ),
                  ],
                ],
              ),
              if (_direct && other != null)
                UserLink(
                  id: '$_id.cinema',
                  username: other.username,
                  label: 'View ${other.username}’s cinema',
                  child: line,
                )
              else
                line,
            ],
          ),
        ),
      ],
    );
  }

  Widget _timeline(api.RoomDetails room) {
    final items = <Widget>[];
    final roles = {
      for (final member in _members ?? const <api.MemberView>[])
        member.user.id: member.role,
    };
    DateTime? previousDay;
    for (final (index, message) in _messages.indexed) {
      final time = localTime(message.createdAt);
      if (previousDay == null || !sameDay(previousDay, time)) {
        items.add(DayChip(text: dayLabel(time)));
      }
      if (message.id == _firstNew) items.add(const _NewMessagesRule());
      final before = index > 0 ? _messages[index - 1] : null;
      final after = index + 1 < _messages.length ? _messages[index + 1] : null;
      final startsRun =
          before == null ||
          before.author?.id != message.author?.id ||
          !sameDay(localTime(before.createdAt), time) ||
          message.id == _firstNew;
      final endsRun =
          after == null ||
          after.author?.id != message.author?.id ||
          !sameDay(localTime(after.createdAt), time);
      items.add(
        _message(message, roles, startsRun: startsRun, endsRun: endsRun),
      );
      previousDay = time;
    }
    if (_pending.isNotEmpty &&
        (previousDay == null || !sameDay(previousDay, DateTime.now()))) {
      items.add(DayChip(text: dayLabel(DateTime.now())));
    }
    for (final pending in _pending) {
      items.add(
        ChatBubble(
          id: '$_id.message.${pending.key}',
          kind: BubbleKind.mine,
          text: pending.text,
          state: pending.failed ? BubbleState.failed : BubbleState.sending,
          onRetry: () => unawaited(_deliver(pending)),
          onLongPress: pending.failed
              ? () => setState(() => _pending.remove(pending))
              : null,
        ),
      );
    }
    if (_ended != null) {
      items.add(
        ChatBubble(
          kind: BubbleKind.system,
          text: switch (_ended!) {
            _Ended.removed => 'You were removed from this room',
            _Ended.left => 'You left this room',
            _Ended.closed => 'This room was closed',
          },
        ),
      );
    }
    if (_messages.isEmpty && _pending.isEmpty && _ended == null) {
      return ListView(
        padding: const EdgeInsets.all(SolarisSpacing.s4),
        children: [
          const SizedBox(height: SolarisSpacing.s16),
          _empty(room),
        ],
      );
    }
    if (_loadingOlder) items.insert(0, const _LoadingOlder());
    final reversed = items.reversed.toList();
    return ListView.builder(
      controller: _scroll,
      reverse: true,
      keyboardDismissBehavior: ScrollViewKeyboardDismissBehavior.onDrag,
      padding: const EdgeInsets.fromLTRB(
        SolarisSpacing.s4,
        SolarisSpacing.s2,
        SolarisSpacing.s4,
        SolarisSpacing.s2,
      ),
      itemCount: reversed.length,
      itemBuilder: (context, index) => reversed[index],
    );
  }

  Widget _message(
    api.MessageView message,
    Map<String, api.RoomRole> roles, {
    required bool startsRun,
    required bool endsRun,
  }) {
    final author = message.author;
    final mine = author != null && author.id == _me;
    final role = author == null || _direct ? null : roles[author.id];
    final film = message.spoiler?.film;
    final card = message.card;
    final id = '$_id.message.${message.id}';
    final deleted = message.kind == api.ItemKind.deleted;
    if ((message.fromBlocked ?? false) &&
        !deleted &&
        !_shownBlocked.contains(message.id)) {
      return _blockedMessage(message, id);
    }
    return ChatBubble(
      key: ValueKey(message.id),
      id: id,
      kind: mine ? BubbleKind.mine : BubbleKind.theirs,
      text: message.body ?? '',
      authorName: author?.username,
      authorVerified: author?.verified ?? false,
      avatar: author == null
          ? null
          : ChatAvatar.of(author, size: SolarisSize.avatarS),
      role: role == null ? null : roleBadge(role),
      time: clockTime(localTime(message.createdAt)),
      showAuthor: startsRun,
      showAvatar: endsRun,
      deleted: deleted,
      deletedText: mine ? 'You deleted this message' : 'Message deleted',
      spoiler: message.spoiler != null || (message.spoilerMarked ?? false),
      spoilerFilm: film == null ? null : _films[film],
      revealed: _revealed.contains(message.id),
      onReveal: () => setState(() => _revealed.add(message.id)),
      onLongPress: deleted ? null : () => unawaited(_actions(message)),
      onAuthorTap: author == null
          ? null
          : () => unawaited(context.push(Paths.cinema(author.username))),
      card: card == null ? null : RoomPlanCard(id: id, card: card),
      quote: switch (message.replyTo) {
        final api.ReplyView reply => ReplyQuote(id: '$id.quote', reply: reply),
        null => null,
      },
      cardLine: card == null
          ? null
          : '${mine ? 'You' : author?.username ?? 'Someone'} created a '
                '${card.type == api.RoomCardKind.movieNight ? 'Movie Night' : 'Film Event'}',
    );
  }

  /// A blocked member's message, which only the people who run the room get (SR-16): one
  /// collapsed line until Show, with the message's actions on a long press.
  Widget _blockedMessage(api.MessageView message, String id) {
    final colors = context.colors;
    return withTestId(
      id,
      GestureDetector(
        key: ValueKey(message.id),
        behavior: HitTestBehavior.opaque,
        onLongPress: () => unawaited(_actions(message)),
        child: Padding(
          padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s1),
          child: withTestId(
            '$id.blocked',
            Row(
              children: [
                Icon(
                  Symbols.block_rounded,
                  size: 16,
                  color: colors.textTertiary,
                ),
                const SizedBox(width: SolarisSpacing.s2),
                Expanded(
                  child: Text(
                    'Message from a blocked user',
                    style: context.type.bodyM.copyWith(
                      color: colors.textTertiary,
                      fontStyle: FontStyle.italic,
                    ),
                  ),
                ),
                Button(
                  id: '$id.show-blocked',
                  label: 'Show',
                  variant: ButtonVariant.ghost,
                  dense: true,
                  onPressed: () =>
                      setState(() => _shownBlocked.add(message.id)),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }

  Widget _empty(api.RoomDetails room) {
    final id = '$_id.empty';
    if (_direct) {
      return EmptyState(
        id: id,
        icon: Symbols.waving_hand_rounded,
        title: 'No messages yet',
        text: 'Say hello.',
        card: false,
      );
    }
    if (room.kind == api.RoomKind.private && canModerate(room.role)) {
      return EmptyState(
        id: id,
        icon: Symbols.confirmation_number_rounded,
        title: "It's quiet in here",
        text: 'Invite people with a code. It works for 7 days.',
        actionLabel: 'Invite people',
        onAction: () =>
            unawaited(context.push(Paths.roomInvites(widget.roomId))),
        card: false,
      );
    }
    return EmptyState(
      id: id,
      icon: Symbols.forum_rounded,
      title: 'No messages yet',
      text: 'Say hello, or plan a Movie Night for the room.',
      actionLabel: 'Plan a Movie Night',
      onAction: () => unawaited(context.push(Paths.newNight(widget.roomId))),
      card: false,
    );
  }
}

/// "Loading older messages" at the top while a page loads.
class _LoadingOlder extends StatelessWidget {
  const _LoadingOlder();

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s2),
    child: Row(
      mainAxisAlignment: MainAxisAlignment.center,
      children: [
        SizedBox.square(
          dimension: 14,
          child: CircularProgressIndicator(
            strokeWidth: 2,
            color: context.colors.textSecondary,
          ),
        ),
        const SizedBox(width: SolarisSpacing.s2),
        Text(
          'Loading older messages',
          style: context.type.labelM.copyWith(
            color: context.colors.textSecondary,
          ),
        ),
      ],
    ),
  );
}

/// The "New messages" line before what arrived while I was away.
class _NewMessagesRule extends StatelessWidget {
  const _NewMessagesRule();

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return withTestId(
      'M-CHAT-10.new-messages',
      Padding(
        padding: const EdgeInsets.symmetric(vertical: SolarisSpacing.s2),
        child: Row(
          children: [
            Expanded(child: Divider(color: colors.accentText)),
            Padding(
              padding: const EdgeInsets.symmetric(
                horizontal: SolarisSpacing.s2,
              ),
              child: Text(
                'NEW MESSAGES',
                style: context.type.monoS.copyWith(color: colors.accentText),
              ),
            ),
            Expanded(child: Divider(color: colors.accentText)),
          ],
        ),
      ),
    );
  }
}

/// A Movie Night or Film Event announced in the room; Open goes to it.
