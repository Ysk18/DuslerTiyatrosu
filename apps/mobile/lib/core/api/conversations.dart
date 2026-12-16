import '../../api/generated/solaris_api.dart' as api;

/// Opens (or starts) the private conversation with [userId] and answers its room id (UI-028).
///
/// The server answers `200` for a new and for an existing conversation (`created` tells them
/// apart, BG-CHAT-02). Every screen with a Message button (twins, members, a cinema) goes
/// through this one helper.
Future<String> openConversation(api.SolarisApi client, String userId) async {
  final opened = await client.chat.openConversation(
    body: api.OpenConversationRequest(userId: userId),
  );
  return opened.room;
}
