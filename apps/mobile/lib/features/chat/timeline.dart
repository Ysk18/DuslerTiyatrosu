import '../../api/generated/solaris_api.dart' as api;
import '../../core/live/live_connection.dart';
import 'data.dart';

/// What a live frame, or something this reader just did, changes in the loaded messages. A reply
/// carries a copy of the message it quotes, so every rule here changes the message and its
/// quotes: the server does the same when it reads the history (`ReplyView::new`).
typedef Timeline = List<api.MessageView>;

/// [message] with the wire fields [set] instead of its own.
api.MessageView _with(api.MessageView message, Map<String, Object?> set) =>
    api.MessageView.fromJson({...message.toJson(), ...set});

api.ReplyView _emptyQuote(String id, api.ReplyState state) =>
    api.ReplyView(id: id, state: state);

Timeline _changed(
  Timeline messages,
  Object? id, {
  required api.MessageView Function(api.MessageView) message,
  required api.ReplyView Function(api.ReplyView) quote,
}) => [
  for (final item in messages)
    if (item.replyTo case final reply? when reply.id == id)
      _with(item.id == id ? message(item) : item, {
        'reply_to': quote(reply).toJson(),
      })
    else
      item.id == id ? message(item) : item,
];

/// Order in the room: by time, then by id, as the server pages them.
int compareMessages(api.MessageView a, api.MessageView b) {
  final time = DateTime.parse(a.createdAt)
      .compareTo(DateTime.parse(b.createdAt));
  return time != 0 ? time : a.id.compareTo(b.id);
}

/// [messages] and [more] once each and oldest first; [more] is the newer reading.
Timeline mergeMessages(Timeline messages, Iterable<api.MessageView> more) {
  final byId = {for (final message in messages) message.id: message};
  for (final message in more) {
    byId[message.id] = message;
  }
  return byId.values.toList()..sort(compareMessages);
}

/// A message was deleted by its author or a room moderator, or [removed] by moderation.
Timeline withoutMessage(
  Timeline messages,
  Object? id, {
  bool removed = false,
}) => _changed(
  messages,
  id,
  message: (message) => api.MessageView(
    author: message.author,
    createdAt: message.createdAt,
    fromBlocked: message.fromBlocked,
    id: message.id,
    kind: api.ItemKind.deleted,
    room: message.room,
    removed: message.removed,
    spoilerMarked: false,
  ),
  quote: (quote) => _emptyQuote(
    quote.id,
    removed ? api.ReplyState.unavailable : api.ReplyState.deleted,
  ),
);

/// A room moderator put a spoiler mark on a message, or took it off (FR-11.17).
Timeline withSpoilerMark(Timeline messages, Object? id, bool marked) {
  final original = messages.where((message) => message.id == id).firstOrNull;
  return _changed(
    messages,
    id,
    message: (message) => _with(message, {'spoiler_marked': marked}),
    quote: (quote) {
      if (quote.state != api.ReplyState.text) return quote;
      // Without the original its words are not known: the quote stays covered.
      final covered =
          marked || original?.body == null || original?.spoiler != null;
      return api.ReplyView(
        id: quote.id,
        state: quote.state,
        author: quote.author,
        spoiler: covered,
        preview: covered
            ? null
            : quoteText(_with(original!, {'spoiler_marked': false})),
      );
    },
  );
}

/// [messages] after [frame]; frames about members and the room change nothing here.
Timeline applyFrame(Timeline messages, LiveFrame frame) {
  final data = frame.object;
  if (data == null) return messages;
  return switch (frame.type) {
    // One already here may have changed since the frame was sent.
    'chat.message' =>
      messages.any((message) => message.id == data['id'])
          ? messages
          : mergeMessages(messages, [api.MessageView.fromJson(data)]),
    'chat.message_deleted' => withoutMessage(messages, data['id']),
    'chat.message_removed' => withoutMessage(
      messages,
      data['id'],
      removed: true,
    ),
    'chat.spoiler_mark' => withSpoilerMark(
      messages,
      data['id'],
      data['marked'] == true,
    ),
    _ => messages,
  };
}

/// I just blocked [user]: their messages go, and so do their words in the replies (FR-02.6).
/// Who runs the room ([staff]) keeps the messages, collapsed (SR-16).
Timeline withoutBlocked(Timeline messages, String user, {required bool staff}) {
  final theirIds = {
    for (final message in messages)
      if (message.author?.id == user) message.id,
  };
  return [
    for (final message in messages)
      if (message.author?.id == user)
        ...staff
            ? [
                _with(message, {'from_blocked': true}),
              ]
            : const []
      else if (message.replyTo case final quote?
          when !staff &&
              (quote.author?.id == user || theirIds.contains(quote.id)))
        _with(message, {
          'reply_to': _emptyQuote(
            quote.id,
            api.ReplyState.unavailable,
          ).toJson(),
        })
      else
        message,
  ];
}
