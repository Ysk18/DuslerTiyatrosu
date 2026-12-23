/// Shared rules and words of the chat screens (M-CHAT-01 to M-CHAT-10): limits, dates, names,
/// error texts and the calls that need more than the generated client.
library;

import 'package:dio/dio.dart';

import '../../api/generated/solaris_api.dart' as api;
import '../../core/api/api_error.dart';
import '../../design/user_chip.dart' show initialsOf;

/// A room holds at most this many members (FR-11.1).
const roomLimit = 100;

/// A message holds at most this many characters (FR-11.8).
const messageLimit = 2000;

/// An invite code has this many characters (shown as `XXXX-XXXX`).
const codeLength = 8;

const roomFull = 'This room is full (100 / 100).';
const invalidCode =
    'Invalid invite code. Check it with the person who sent it.';
const removedText =
    "You were removed from this room. You can't send messages here any more.";
const leftText = "You're no longer a member of this room.";
const closedText = 'This room was closed.';

/// The error an API call failed with, network failures included.
ApiError apiErrorOf(Object error) => error is DioException
    ? ApiError.from(error)
    : const ApiError(
        status: 0,
        code: 'unknown',
        message: 'Something went wrong. Try again.',
      );

bool isNotFound(Object error) =>
    error is DioException && error.response?.statusCode == 404;

/// The name a room or a conversation shows: the other person for a conversation.
String roomName({String? name, api.ChatUser? other}) =>
    other?.username ?? name ?? 'Conversation';

/// Two letters for a room tile ("SC" for Slow Cinema Club, "RT" for reel_talk_99): the app's
/// one rule, [initialsOf] (UI-196); "?" for a blank name.
String initials(String name) {
  final letters = initialsOf(name.trim());
  return letters.isEmpty ? '?' : letters;
}

/// "Private · 3 / 100": a room's kind and size, as its header shows it.
String roomMeta(api.RoomKind kind, int members) =>
    '${kind == api.RoomKind.public ? 'Public' : 'Private'} · $members / $roomLimit';

/// The role badge of a member in this room ("OWNER", "ROOM MOD").
String? roleBadge(api.RoomRole role) => switch (role) {
  api.RoomRole.owner => 'OWNER',
  api.RoomRole.moderator => 'ROOM MOD',
  api.RoomRole.member => null,
};

bool canModerate(api.RoomRole role) => role != api.RoomRole.member;

const _months = [
  'Jan',
  'Feb',
  'Mar',
  'Apr',
  'May',
  'Jun',
  'Jul',
  'Aug',
  'Sep',
  'Oct',
  'Nov',
  'Dec',
];
const _weekdays = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];

DateTime localTime(String iso) => DateTime.parse(iso).toLocal();

String _two(int value) => value.toString().padLeft(2, '0');

/// "22:02", 24-hour local time.
String clockTime(DateTime time) => '${_two(time.hour)}:${_two(time.minute)}';

DateTime _day(DateTime time) => DateTime(time.year, time.month, time.day);

/// "Today", "Yesterday" or "Sat 14 Nov": the separator between days of messages.
String dayLabel(DateTime time, {DateTime? now}) {
  final today = _day(now ?? DateTime.now());
  final days = today.difference(_day(time)).inDays;
  if (days == 0) return 'Today';
  if (days == 1) return 'Yesterday';
  return '${_weekdays[time.weekday - 1]} ${time.day} ${_months[time.month - 1]}';
}

bool sameDay(DateTime a, DateTime b) => _day(a) == _day(b);

/// "3 Nov".
String shortDate(DateTime time) => '${time.day} ${_months[time.month - 1]}';

/// "3 Nov", with the year when it is not this year ("3 Nov 2025").
String datedShort(DateTime time, {DateTime? now}) =>
    time.year == (now ?? DateTime.now()).year
    ? shortDate(time)
    : '${shortDate(time)} ${time.year}';

/// The time of a room's last message in the list (frames M-CHAT-01): "21:02" today,
/// "Yesterday", the day within the week ("Mon"), else "3 Nov" (BG-CHAT-10).
String listTime(DateTime time, {DateTime? now}) {
  final days = _day(now ?? DateTime.now()).difference(_day(time)).inDays;
  if (days == 0) return clockTime(time);
  if (days == 1) return 'Yesterday';
  if (days > 1 && days < 7) return _weekdays[time.weekday - 1];
  return datedShort(time, now: now);
}

/// Mutes or unmutes the caller's counters of a room (BG-CHAT-12): its unread count stays out of
/// every total; live messages still arrive.
Future<void> setRoomMuted(api.SolarisApi client, String room, bool muted) =>
    muted
    ? client.chat.muteRoom(room: room)
    : client.chat.unmuteRoom(room: room);

/// The start of a message as a quote shows it (BG-CHAT-11): "Spoiler" for a spoiler, else one
/// line of at most 140 characters.
String quoteText(api.MessageView message) {
  if (message.spoiler != null || (message.spoilerMarked ?? false)) {
    return 'Spoiler';
  }
  final flat = (message.body ?? '').replaceAll(RegExp(r'\s+'), ' ').trim();
  return flat.length > 140 ? '${flat.substring(0, 140)}…' : flat;
}

/// Whether the server refused a reply as such ("You can't reply to this message."): one text
/// for every case, so it says nothing about a message I cannot see.
bool isReplyRefusal(ApiError error) =>
    error.status == 422 && error.message.toLowerCase().contains('reply');

/// [room] with my mute switch set to [muted].
api.RoomDetails withMuted(api.RoomDetails room, bool muted) =>
    _copy(room, muted: muted);

/// [room] with my role set to [role] (I became the owner, BG-CHAT-13).
api.RoomDetails withRole(api.RoomDetails room, api.RoomRole role) =>
    _copy(room, role: role);

api.RoomDetails _copy(
  api.RoomDetails room, {
  bool? muted,
  api.RoomRole? role,
}) => api.RoomDetails(
  description: room.description,
  id: room.id,
  kind: room.kind,
  members: room.members,
  muted: muted ?? room.muted,
  name: room.name,
  other: room.other,
  role: role ?? room.role,
  successor: room.successor,
);

/// "Since 2 Sep" under a member (BG-CHAT-04); null when the date cannot be read.
String? sinceText(String joinedAt, {DateTime? now}) {
  final time = DateTime.tryParse(joinedAt)?.toLocal();
  return time == null ? null : 'Since ${datedShort(time, now: now)}';
}

/// "Removed by deniz · 4 Nov", "by you", "by mert (deleted)" once the remover's account is gone,
/// only "Removed 4 Nov" while the remover is not known (BG-CHAT-07, M-CHAT-08.removed-users).
String removedByText(api.RemovalView removal, String? me, {DateTime? now}) {
  final time = DateTime.tryParse(removal.removedAt)?.toLocal();
  final when = time == null ? null : datedShort(time, now: now);
  final by = removal.removedBy;
  final String? who = by != null
      ? (by.id == me ? 'you' : by.username)
      : removal.removedByName == null
      ? null
      : '${removal.removedByName} (deleted)';
  if (who == null) return when == null ? 'Removed' : 'Removed $when';
  return when == null ? 'Removed by $who' : 'Removed by $who · $when';
}

/// Whole days an invite code is still valid (at least 1 while it is valid).
int daysLeft(String expiresAt, {DateTime? now}) {
  final left = DateTime.parse(expiresAt).difference(now ?? DateTime.now());
  if (left.isNegative) return 0;
  return (left.inMinutes / (24 * 60)).ceil();
}

/// "K7QM-2X9P": a code as people read it.
String showCode(String code) => code.length == codeLength
    ? '${code.substring(0, 4)}-${code.substring(4)}'
    : code;

/// The letters and digits of a typed or pasted code, upper case, at most 8.
String cleanCode(String text) {
  final clean = text.toUpperCase().replaceAll(RegExp('[^A-Z0-9]'), '');
  return clean.length > codeLength ? clean.substring(0, codeLength) : clean;
}

/// The content filter's reason in the words of copy.md ("use a secure https:// link").
String refusalReason(String message) {
  if (RegExp('https', caseSensitive: false).hasMatch(message)) {
    return 'use a secure https:// link';
  }
  if (RegExp('blocked site', caseSensitive: false).hasMatch(message)) {
    return 'this site is blocked';
  }
  if (RegExp('not allowed', caseSensitive: false).hasMatch(message)) {
    return 'it contains a word that is not allowed';
  }
  final trimmed = message.endsWith('.')
      ? message.substring(0, message.length - 1)
      : message;
  return trimmed.isEmpty
      ? trimmed
      : trimmed[0].toLowerCase() + trimmed.substring(1);
}

/// What the composer says when the server refused a message.
String refusalText(ApiError error) {
  if (error.message.contains('characters')) {
    return 'Messages can be up to 2,000 characters.';
  }
  return "This message can't be sent: ${refusalReason(error.message)}. Your text is still here.";
}

/// The room name's length, as the server checks it.
const roomNameLimit = 50;

/// Where a room's refused text (`422`) is shown. The server checks the name and the description
/// together and does not say which one it refused, so the name is blamed only when it is the
/// only one it can be: no description, a refused link that only one of them has, or a message
/// about its length.
({bool name, bool description, String text}) refusedRoomText(
  ApiError error, {
  required String name,
  required String description,
}) {
  final reason = refusalReason(error.message);
  final link = RegExp(
    r'https?://|www\.|\.[a-z]{2,}(/|\b)',
    caseSensitive: false,
  );
  final aboutLink = RegExp(
    'https|site',
    caseSensitive: false,
  ).hasMatch(error.message);
  if (description.isEmpty ||
      error.message.contains('room name') ||
      (aboutLink && !link.hasMatch(description))) {
    return (
      name: true,
      description: false,
      text: "This name can't be used: $reason.",
    );
  }
  if (error.message.contains('room description') ||
      (aboutLink && !link.hasMatch(name))) {
    return (
      name: false,
      description: true,
      text: "This description can't be used: $reason.",
    );
  }
  return (
    name: false,
    description: false,
    text: "This name or description can't be used: $reason.",
  );
}

/// "Something went wrong" texts for the chat calls, by status.
String errorText(ApiError error) {
  if (error.isNetwork) return "You're offline. Try again when you're back.";
  if (error.status == 429) {
    return 'Too many tries. Wait a moment and try again.';
  }
  return error.message;
}
