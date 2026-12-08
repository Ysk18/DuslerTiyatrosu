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
