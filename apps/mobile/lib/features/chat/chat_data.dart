import 'package:dio/dio.dart';
import 'package:flutter/widgets.dart' show StringCharacters;

import '../../api/generated/solaris_api.dart';
import '../../core/api/api_error.dart';

/// Limits of the chat backend (`crates/chat/src/domain.rs`), so forms stop where the API does.
abstract final class ChatLimits {
  static const messageMax = 2000;

  /// The message counter shows from here on, so the limit never comes as a surprise.
  static const counterFrom = 1800;
  static const roomNameMin = 3;
  static const roomNameMax = 50;
  static const roomDescriptionMax = 300;
  static const roomMembers = 100;
  static const searchMax = 100;
  static const publicRoomsPage = 20;
  static const historyPage = 50;
  static const inviteCodeLength = 8;
  static const removalsPage = 50;

  /// Active invite codes a room may have at once.
  static const activeInvites = 10;
}

/// What a room is, as the list and the header say it.
String kindLabel(RoomKind kind) => switch (kind) {
  RoomKind.public => 'Public room',
  RoomKind.private => 'Private room',
  RoomKind.direct => 'Private conversation',
};

/// A room's name, or the other user's for a private conversation.
String roomName({String? name, ChatUser? other}) =>
    name ?? other?.username ?? 'Private conversation';

/// Up to two letters for an avatar: `Moda Night Owls` → `MN`, `selin` → `SE`.
String initialsOf(String name) {
  final words = name.trim().split(RegExp(r'\s+')).where((w) => w.isNotEmpty);
  final letters = words.length >= 2
      ? words.take(2).map((w) => w.characters.first).join()
      : name.trim().characters.take(2).toString();
  return letters.toUpperCase();
}

/// `1234` → `1,234`.
String grouped(int n) =>
    n.toString().replaceAllMapped(RegExp(r'\B(?=(\d{3})+(?!\d))'), (_) => ',');

/// The text for a failed call in a form: the API's message, or how long to wait.
String errorText(Object error) {
  if (error is! DioException) return "Couldn't save. Try again.";
  final failure = ApiError.from(error);
  if (failure.status == 429) {
    final header = error.response?.headers.value('retry-after');
    final seconds = int.tryParse(header ?? '') ?? 60;
    final minutes = seconds ~/ 60;
    final rest = (seconds % 60).toString().padLeft(2, '0');
    return 'Too many tries. Try again in $minutes:$rest.';
  }
  return failure.message;
}

/// The text when joining a room fails: full room (copy.md, M-CHAT-03) or else.
String joinErrorText(Object error) {
  if (error is DioException) {
    final failure = ApiError.from(error);
    if (failure.status == 409 && failure.message == 'room is full') {
      return 'This room is full (100 / 100).';
    }
  }
  return errorText(error);
}

/// `K7q2 m9xa` → `K7Q2M9XA`: spaces and the dash go, letters become capitals, at most 8.
String normalizeInviteCode(String input) {
  final code = input.replaceAll(RegExp(r'[\s-]'), '').toUpperCase();
  return code.length > ChatLimits.inviteCodeLength
      ? code.substring(0, ChatLimits.inviteCodeLength)
      : code;
}

/// `K7Q2M9XA` → `K7Q2-M9XA`, as the design shows codes (two groups of four).
String showInviteCode(String code) =>
    code.length > 4 ? '${code.substring(0, 4)}-${code.substring(4)}' : code;

/// Whether [text] holds something shaped like an invite code, for the clipboard suggestion.
String? inviteCodeIn(String? text) {
  final match = RegExp(
    r'\b([A-HJ-NP-Za-hj-np-z2-9]{4})-?([A-HJ-NP-Za-hj-np-z2-9]{4})\b',
  ).firstMatch(text ?? '');
  return match == null ? null : '${match[1]}${match[2]}'.toUpperCase();
}

/// The role as the member list labels it; plain members have no label.
String? roleLabel(RoomRole role) => switch (role) {
  RoomRole.owner => 'Owner',
  RoomRole.moderator => 'Room moderator',
  RoomRole.member => null,
};

/// Whether [viewer] may remove a member with [target]'s role (FR-11.5): the owner removes anyone
/// else, a room moderator removes members only.
bool canRemove(RoomRole viewer, RoomRole target) => switch (viewer) {
  RoomRole.owner => target != RoomRole.owner,
  RoomRole.moderator => target == RoomRole.member,
  RoomRole.member => false,
};

/// What leaving does, for "Leave {room}?" (copy.md, M-CHAT-07). [members] come longest-standing
/// first, as the API lists them; the next owner follows the backend's rule (`next_owner`): the
/// longest-standing room moderator, else the longest-standing member. The backend decides.
String leaveText(RoomRole role, List<MemberView> members, String me) {
  final others = members.where((m) => m.user.id != me).toList();
  if (others.isEmpty) return 'The room will be closed.';
  if (role != RoomRole.owner) return "You'll stop getting its messages.";
  final moderator = others
      .where((m) => m.role == RoomRole.moderator)
      .firstOrNull;
  if (moderator != null) {
    return '${moderator.user.username} will become the owner, as the longest-standing room '
        'moderator.';
  }
  return '${others.first.user.username} will become the owner, as the longest-standing member.';
}

/// The message an invite code is shared with (the answer to #56 question 10, as on the web).
String inviteMessage(String room, String code) =>
    'Join "$room" on Solaris: open Rooms, choose Join with code and enter '
    '${showInviteCode(code)}.';

/// "Valid for 7 more days" … "Valid for less than a day" for a code that ends at [expiresAt].
String validFor(String expiresAt, DateTime now) {
  final end = DateTime.tryParse(expiresAt);
  if (end == null) return '';
  final left = end.difference(now);
  if (left.inHours < 24) return 'Valid for less than a day';
  final days = left.inDays;
  return days == 1 ? 'Valid for 1 more day' : 'Valid for $days more days';
}
