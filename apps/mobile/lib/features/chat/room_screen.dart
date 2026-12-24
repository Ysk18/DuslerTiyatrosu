import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:go_router/go_router.dart';
import 'package:material_symbols_icons/symbols.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../app/app_scope.dart';
import '../../app/connection.dart';
import '../../app/live_updates.dart';
import '../../app/notification_center.dart';
import '../../app/paths.dart';
import '../../app/screen_ids.dart';
import '../../core/live/live_connection.dart';
import '../../design/design.dart';
import '../../safety/safety.dart';
import '../../theme/solaris_theme.dart';
import '../screenings/new_plan_sheet.dart';
import '../screenings/room_plan_card.dart';
import 'data.dart';
import 'on_return.dart';
import 'room_sheets.dart';
import 'timeline.dart';
import 'widgets.dart';

/// History comes in pages of this many messages.
const _pageSize = 50;

/// This close to the newest message counts as reading the end.
const _endSlack = 48.0;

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
  var state = BubbleState.sending;

  /// Why the server refused it, under the bubble.
  String? reason;

  /// No answer came, so the server may have it.
  var unsure = false;

  /// Written offline: it goes when the connection is back (M-CHAT-10.offline).
  var waiting = false;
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

class _RoomScreenState extends State<RoomScreen>
    with LiveUpdates, OnReconnect, OnReturn {
  late final _text = TextEditingController()..addListener(_typed);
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

  /// What changed the timeline since it was loaded. An answer that was on its way meanwhile may
  /// be older, so what came after its request is applied to it again.
  final _log = <LiveFrame>[];

  /// The newest reading of the room: the answer of an older one is dropped.
  var _reading = 0;
  Timer? _refresh;
  bool _refreshMessages = false;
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

  /// While I read further up: the last item of the timeline when I left the end. What is newer
  /// grows below it, so the page does not move under my eyes; `null` at the end.
  String? _leftAt;
  var _jumping = false;

  /// I was removed, said the notice; the room's own frame does not tell it from leaving.
  var _removedNotice = false;
  var _sendingWaiting = false;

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
    _refresh?.cancel();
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
        unawaited(_reread());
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
    final atEnd = position.pixels <= position.minScrollExtent + _endSlack;
    if (_jumping || atEnd == (_leftAt == null)) return;
    if (atEnd) {
      // All in one list again: the end is at offset 0 there.
      setState(() => _leftAt = null);
      position.correctPixels(position.pixels - position.minScrollExtent);
    } else {
      setState(() => _leftAt = _pending.lastOrNull?.key ?? _messages.last.id);
    }
  }

  /// To the newest message.
  void _toEnd() {
    if (_leftAt != null) setState(() => _leftAt = null);
    if (!_scroll.hasClients) return;
    _jumping = true;
    _scroll.jumpTo(0);
    _jumping = false;
  }

  Future<void> _loadOlder() async {
    if (_loadingOlder || _allLoaded || _messages.isEmpty) return;
    setState(() => _loadingOlder = true);
    final from = _log.length;
    final reading = _reading;
    try {
      final page = await AppScope.of(context).api.chat
          .roomHistory(room: _base, before: _messages.first.id);
      // The room is being read again (a block?): this page may show what is hidden now.
      if (!mounted || reading != _reading) return;
      _known.addAll(page.map((message) => message.id));
      setState(() {
        _messages = _log
            .skip(from)
            .where((frame) => frame.type != 'chat.message')
            .fold(mergeMessages(_messages, page), applyFrame);
        _allLoaded = page.length < _pageSize;
      });
      _askFilms(page);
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
    if (NotificationUpdate.of(frame)
        case NotificationArrived(:final notification)
        when notification.kind == api.NotificationKind.removedFromRoom &&
            notification.targetId == widget.roomId) {
      _removedNotice = true;
      if (_ended == _Ended.left) setState(() => _ended = _Ended.removed);
      return;
    }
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
        final message = api.MessageView.fromJson(data);
        _add(message);
        // Written by somebody who joined after the members were read.
        final author = message.author?.id;
        if (author != null &&
            _members != null &&
            !_members!.any((member) => member.user.id == author)) {
          _refreshSoon();
        }
      case 'chat.message_deleted' ||
          'chat.message_removed' ||
          'chat.spoiler_mark':
        _change(frame);
      case 'chat.member_left':
        if (data['user'] == _me) {
          if (_direct) {
            _lost();
          } else {
            setState(
              () => _ended ??= _removedNotice ? _Ended.removed : _Ended.left,
            );
          }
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
          // Who joined before was never told, so the new count comes from the server.
          _refreshSoon();
        }
      case 'chat.room_closed':
        if (_direct) {
          _lost();
        } else {
          setState(() => _ended = _Ended.closed);
        }
      case 'chat.room_changed':
        // Somebody joined, a role changed, or the room got a new name or description (#466),
        // or a block hides messages (SEC-CHAT-16): the frame does not say which, so the
        // messages are read again too.
        _refreshSoon(messages: true);
    }
  }

  @override
  void onLiveResync() {
    if (_room == null) {
      _earlyResync = true;
      return;
    }
    unawaited(_reread(reconnected: true));
    unawaited(_sendWaiting());
  }

  @override
  void onReconnect() {
    if (_room != null) {
      unawaited(_sendWaiting());
    } else if (_error != null) {
      unawaited(_load());
    }
  }

  /// No frame says that a member blocked me, and a frame may be missed: coming back to the room
  /// reads it again.
  @override
  void onReturn() {
    if (_room != null && _ended == null) unawaited(_reread());
  }

  /// The room answers Not found. A group room was left or lost; a private conversation is simply
  /// gone, the same as when it is opened again, whatever the reason (a block is never told,
  /// FR-02.6).
  void _lost() {
    setState(() {
      if (_direct) {
        _reading++;
        _room = null;
        _messages = [];
        _missing = true;
      } else {
        _ended ??= _Ended.removed;
      }
    });
  }

  /// Reads the details and the members again soon, and with [messages] the timeline too; calls
  /// close together read once.
  void _refreshSoon({bool messages = false}) {
    _refreshMessages |= messages;
    _refresh?.cancel();
    _refresh = Timer(const Duration(milliseconds: 100), () {
      final withMessages = _refreshMessages;
      _refreshMessages = false;
      if (!mounted || _room == null) return;
      unawaited(_readRoom());
      if (withMessages) unawaited(_reread());
    });
  }

  /// Reads the details and the members again. Another role also changes what I may read.
  Future<void> _readRoom() async {
    unawaited(_loadMembers());
    try {
      final room = await AppScope.of(context).api.chat.room(room: _base);
      final before = _room;
      if (!mounted || before == null) return;
      setState(() => _room = room);
      if (room.role != before.role) unawaited(_reread());
    } on Object catch (error) {
      if (mounted && _room != null && isNotFound(error)) _lost();
    }
  }

  /// Reads the room, its members and the loaded part of the timeline again. What the server no
  /// longer sends goes: after a block neither side keeps the other's messages (SEC-CHAT-08).
  /// After a reconnect what is new is marked with the "New messages" line and counted for "Back
  /// online" (UI-178); a first connection that opened while the room loaded is no such return.
  /// False when the answer did not come or is an old one.
  Future<bool> _reread({bool reconnected = false}) async {
    final reading = ++_reading;
    final from = _log.length;
    final oldest = _messages.firstOrNull;
    final chat = AppScope.of(context).api.chat;
    unawaited(_loadMembers());
    try {
      final room = await chat.room(room: _base);
      var page = await chat.roomHistory(room: _base);
      final read = [...page];
      while (page.length >= _pageSize &&
          oldest != null &&
          compareMessages(page.last, oldest) > 0) {
        page = await chat.roomHistory(room: _base, before: page.last.id);
        read.addAll(page);
      }
      if (!mounted || reading != _reading || _room == null) return false;
      final kept = oldest == null
          ? read
          : read.where((m) => compareMessages(m, oldest) >= 0).toList();
      final fresh = mergeMessages(
        const [],
        kept,
      ).where((message) => !_known.contains(message.id)).toList();
      _known.addAll(kept.map((message) => message.id));
      setState(() {
        _room = room;
        // Older pages that came meanwhile are as new as this answer.
        final older = oldest == null
            ? const <api.MessageView>[]
            : _messages.where((m) => compareMessages(m, oldest) < 0).toList();
        _messages = _log
            .skip(from)
            .fold(mergeMessages(older, kept), applyFrame);
        _allLoaded = page.length < _pageSize && kept.length == read.length;
        fresh.forEach(_arrived);
        _checkReply();
        final others = fresh
            .where((message) => message.author?.id != _me)
            .toList();
        if (reconnected) {
          _firstNew = others.firstOrNull?.id ?? _firstNew;
          _caughtUp = others.length;
        }
      });
      _askFilms(kept);
      if (fresh.isNotEmpty) unawaited(_markRead());
      return true;
    } on Object catch (error) {
      // Any other failure: the next resync tries again.
      if (mounted && reading == _reading && _room != null) {
        if (isNotFound(error)) _lost();
      }
      return false;
    }
  }

  void _add(api.MessageView message) {
    if (!_known.add(message.id)) return;
    _log.add(LiveFrame('chat.message', message.toJson()));
    setState(() {
      _messages = mergeMessages(_messages, [message]);
      _arrived(message);
    });
    _askFilms([message]);
  }

  /// A change of the timeline: a frame, or what I just did here.
  void _change(LiveFrame frame) {
    _log.add(frame);
    setState(() {
      _messages = applyFrame(_messages, frame);
      _checkReply();
    });
  }

  void _markDeleted(String id) =>
      _change(LiveFrame('chat.message_deleted', {'room': _base, 'id': id}));

  /// The message I am answering, as it is now; one that is gone is answered no longer.
  void _checkReply() {
    final id = _replying?.id;
    if (id == null) return;
    final now = _messages.where((message) => message.id == id).firstOrNull;
    _replying = now?.kind == api.ItemKind.text ? now : null;
  }

  /// [pending] is [message] now, also as the place where I left the end.
  void _landed(_Pending pending, api.MessageView message) {
    _pending.remove(pending);
    if (_leftAt == pending.key) _leftAt = message.id;
  }

  /// [message] is in the room now: one of mine without an answer was this one.
  void _arrived(api.MessageView message) {
    if (message.author?.id != _me || message.kind != api.ItemKind.text) return;
    final same = _pending
        .where((pending) => pending.unsure && pending.text == message.body)
        .firstOrNull;
    if (same != null) _landed(same, message);
  }

  // ── Sending ──

  /// A refusal goes with the text it is about.
  void _typed() {
    if (_refusal != null && _text.text.isEmpty) setState(() => _refusal = null);
  }

  void _send(String text) {
    final pending = _Pending('pending-${_sent++}', text, _spoiler, _replying);
    setState(() {
      _pending.add(pending);
      _refusal = null;
      _spoiler = null;
      _replying = null;
    });
    _text.clear();
    // I go to what I just wrote, wherever I was reading.
    _toEnd();
    unawaited(_deliver(pending));
  }

  Future<void> _deliver(_Pending pending) async {
    setState(() {
      pending
        ..state = BubbleState.sending
        ..reason = null
        ..waiting = false;
    });
    final spoiler = pending.spoiler;
    if (pending.unsure) {
      // The server may have it from the last try: look before sending it again.
      final looked = await _reread();
      if (!mounted || !_pending.contains(pending)) return;
      if (!looked) {
        setState(() => pending.state = BubbleState.failed);
        return;
      }
    }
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
      setState(() => _landed(pending, message));
      _add(message);
    } on Object catch (raw) {
      if (!mounted) return;
      final error = apiErrorOf(raw);
      final status = error.status;
      if (error.isNetwork || (status != null && status >= 500)) {
        final notSent =
            raw is DioException &&
            (raw.type == DioExceptionType.connectionError ||
                raw.type == DioExceptionType.connectionTimeout);
        final offline =
            AppScope.of(context).connection?.value == ConnectionStatus.offline;
        setState(() {
          pending.unsure = pending.unsure || !notSent;
          if (notSent && offline) {
            pending.waiting = true;
          } else {
            pending.state = BubbleState.failed;
          }
        });
        return;
      }
      if (status == 404) {
        setState(() => _pending.remove(pending));
        _lost();
        return;
      }
      if (_text.text.isNotEmpty || _spoiler != null || _replying != null) {
        // The composer has the next message already: this one stays where it is.
        setState(() {
          pending
            ..state = BubbleState.refused
            ..reason = status == 422 ? refusalText(error) : errorText(error);
        });
        return;
      }
      setState(() {
        _pending.remove(pending);
        // Refused or too fast: the text goes back into the composer with the reason. A refused
        // reply ("You can't reply to this message.") goes back without its quote.
        final replyRefused = pending.replyTo != null && isReplyRefusal(error);
        _refusal = replyRefused
            ? error.message
            : error.status == 422
            ? refusalText(error)
            : errorText(error);
        _spoiler = spoiler;
        if (!replyRefused) _replying = pending.replyTo;
        _checkReply();
      });
      _text.value = TextEditingValue(
        text: pending.text,
        selection: TextSelection.collapsed(offset: pending.text.length),
      );
    }
  }

  /// What I wrote offline goes now, in order.
  Future<void> _sendWaiting() async {
    if (_sendingWaiting) return;
    _sendingWaiting = true;
    for (final pending in [..._pending]) {
      if (mounted && pending.waiting) await _deliver(pending);
    }
    _sendingWaiting = false;
  }

  /// Copy or delete one of mine that did not get there.
  Future<void> _pendingActions(_Pending pending) async {
    final choice = await showMessageMenu(
      context,
      id: _id,
      author: 'You',
      quote: pending.text,
      entries: const [
        MenuEntry('copy', Symbols.content_copy_rounded, 'Copy text'),
        MenuEntry('delete', Symbols.delete_rounded, 'Delete', danger: true),
      ],
    );
    if (!mounted) return;
    if (choice == 'copy') {
      await Clipboard.setData(ClipboardData(text: pending.text));
      if (mounted) showToast(context, 'Copied');
    }
    if (choice == 'delete' && mounted) setState(() => _pending.remove(pending));
  }

  Future<void> _pickSpoiler() async {
    final talked = <int>{
      for (final message in _messages.reversed) ?message.spoiler?.film,
    };
    final film = await showSpoilerPicker(
      context,
      id: _id,
      talkedAbout: [
        for (final id in talked)
          if (_films[id] case final title?) (id: id, title: title),
      ],
    );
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
      // A card goes only when its Movie Night or Film Event is cancelled.
      if ((mine || _moderator) && message.kind == api.ItemKind.text)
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
    if (entries.isEmpty) return;
    final hidden =
        (veiled && !_revealed.contains(message.id)) ||
        ((message.fromBlocked ?? false) && !_shownBlocked.contains(message.id));
    final choice = await showMessageMenu(
      context,
      id: _id,
      author: mine ? 'You' : author?.username,
      quote: hidden ? null : message.body,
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
      _markDeleted(message.id);
    } on Object catch (raw) {
      if (!mounted) return;
      final error = apiErrorOf(raw);
      if (error.status == 404) {
        _markDeleted(message.id);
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
      _change(
        LiveFrame('chat.spoiler_mark', {
          'room': _base,
          'id': message.id,
          'marked': marked,
        }),
      );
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
    if (result == ReportResult.notFound) _markDeleted(message.id);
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
      _messages = withoutBlocked(_messages, user.id, staff: _moderator);
      _checkReply();
    });
    // Then the server says what I may read.
    unawaited(_reread());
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
    // Each with a key, so an item keeps its state when others come before or after it.
    final items = <(String, Widget)>[];
    final roles = {
      for (final member in _members ?? const <api.MemberView>[])
        member.user.id: member.role,
    };
    DateTime? previousDay;
    for (final (index, message) in _messages.indexed) {
      final time = localTime(message.createdAt);
      if (previousDay == null || !sameDay(previousDay, time)) {
        items.add((
          'day-${time.year}-${time.month}-${time.day}',
          DayChip(text: dayLabel(time)),
        ));
      }
      if (message.id == _firstNew) {
        items.add(('new', const _NewMessagesRule()));
      }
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
      items.add((
        message.id,
        _message(message, roles, startsRun: startsRun, endsRun: endsRun),
      ));
      previousDay = time;
    }
    if (_pending.isNotEmpty &&
        (previousDay == null || !sameDay(previousDay, DateTime.now()))) {
      items.add(('day-pending', DayChip(text: dayLabel(DateTime.now()))));
    }
    for (final pending in _pending) {
      final unsent =
          pending.waiting ||
          pending.state == BubbleState.failed ||
          pending.state == BubbleState.refused;
      items.add((
        pending.key,
        ChatBubble(
          id: '$_id.message.${pending.key}',
          kind: BubbleKind.mine,
          text: pending.text,
          state: pending.state,
          refusedReason: pending.reason,
          onRetry: () => unawaited(_deliver(pending)),
          onLongPress: unsent
              ? () => unawaited(_pendingActions(pending))
              : null,
        ),
      ));
    }
    if (_ended != null) {
      items.add((
        'ended',
        ChatBubble(
          kind: BubbleKind.system,
          text: switch (_ended!) {
            _Ended.removed => 'You were removed from this room',
            _Ended.left => leftText,
            _Ended.closed => 'This room was closed',
          },
        ),
      ));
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
    if (_loadingOlder) items.insert(0, ('older', const _LoadingOlder()));
    final left = items.indexWhere((item) => item.$1 == _leftAt);
    final split = left < 0 ? items.length : left + 1;
    final newer = items.sublist(split);
    final newCount = left < 0
        ? 0
        : _messages
              .skip(_messages.indexWhere((m) => m.id == _leftAt) + 1)
              .where((message) => message.author?.id != _me)
              .length;
    const side = EdgeInsets.symmetric(horizontal: SolarisSpacing.s4);
    return Stack(
      children: [
        CustomScrollView(
          controller: _scroll,
          reverse: true,
          keyboardDismissBehavior: ScrollViewKeyboardDismissBehavior.onDrag,
          center: _older,
          slivers: [
            if (newer.isNotEmpty)
              SliverPadding(
                padding: side.copyWith(bottom: SolarisSpacing.s2),
                sliver: _items(newer),
              ),
            SliverPadding(
              key: _older,
              padding: side.copyWith(
                top: SolarisSpacing.s2,
                bottom: SolarisSpacing.s2,
              ),
              sliver: _items(items.sublist(0, split).reversed.toList()),
            ),
          ],
        ),
        if (_leftAt != null)
          Positioned(
            right: SolarisSpacing.s3,
            bottom: SolarisSpacing.s2,
            child: _JumpToLatest(count: newCount, onTap: _toEnd),
          ),
      ],
    );
  }

  static const _older = ValueKey('older-messages');

  Widget _items(List<(String, Widget)> items) {
    final index = {for (final (at, item) in items.indexed) item.$1: at};
    return SliverList.builder(
      itemCount: items.length,
      findChildIndexCallback: (key) => index[(key as ValueKey<String>).value],
      itemBuilder: (context, at) =>
          KeyedSubtree(key: ValueKey(items[at].$1), child: items[at].$2),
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

/// "12 new", down to the newest message while I read further up (M-CHAT-10.back-online-12-new).
class _JumpToLatest extends StatelessWidget {
  const _JumpToLatest({required this.count, required this.onTap});

  final int count;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final colors = context.colors;
    return withTestId(
      '${ScreenIds.room}.jump-to-latest',
      Semantics(
        button: true,
        label: count == 0 ? 'Jump to latest' : 'Jump to latest, $count new',
        excludeSemantics: true,
        onTap: onTap,
        child: DecoratedBox(
          decoration: const BoxDecoration(
            borderRadius: BorderRadius.all(Radius.circular(SolarisRadius.full)),
            boxShadow: SolarisElevation.level2,
          ),
          child: Material(
            color: colors.surface3,
            borderRadius: BorderRadius.circular(SolarisRadius.full),
            clipBehavior: Clip.antiAlias,
            child: InkWell(
              onTap: onTap,
              child: ConstrainedBox(
                constraints: const BoxConstraints(
                  minHeight: SolarisSize.touchMin,
                  minWidth: SolarisSize.touchMin,
                ),
                child: Padding(
                  padding: const EdgeInsets.symmetric(
                    horizontal: SolarisSpacing.s3,
                  ),
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      const Icon(Symbols.arrow_downward_rounded, size: 20),
                      if (count > 0) ...[
                        const SizedBox(width: SolarisSpacing.s1),
                        Text('$count new', style: context.type.labelM),
                      ],
                    ],
                  ),
                ),
              ),
            ),
          ),
        ),
      ),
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
