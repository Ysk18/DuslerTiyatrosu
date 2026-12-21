import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/notification_center.dart';
import 'package:solaris/core/live/live_connection.dart';

Map<String, Object?> _notice(String id, {String kind = 'match_requested'}) => {
  'actor': null,
  'count': 1,
  'id': id,
  'kind': kind,
  'read': false,
  'room': null,
  'target_id': '0193b000-0000-7000-8000-000000000001',
  'target_kind': 'user',
  'text': 'Notice $id',
  'parts': [
    {'text': 'Notice $id', 'strong': false},
  ],
  'time': DateTime.utc(2026, 12, 4, 12).toIso8601String(),
};

void main() {
  group('notification frames (moved with the NotificationCenter)', () {
    test('created and updated carry the notice and the counter', () {
      for (final type in ['notification.created', 'notification.updated']) {
        final update = NotificationUpdate.of(
          LiveFrame(type, {'notification': _notice('a'), 'unread': 3}),
        );
        expect(update, isA<NotificationArrived>(), reason: type);
        expect((update! as NotificationArrived).notification.id, 'a');
        expect(update.unread, 3);
      }
    });

    test('read carries one id, or none for all', () {
      final one = NotificationUpdate.of(
        const LiveFrame('notification.read', {'id': 'a', 'unread': 2}),
      );
      expect((one! as NotificationsRead).id, 'a');
      expect(one.unread, 2);
      final all = NotificationUpdate.of(
        const LiveFrame('notification.read', {'id': null, 'unread': 0}),
      );
      expect((all! as NotificationsRead).id, isNull);
    });

    test('deleted carries the ids that went', () {
      final update = NotificationUpdate.of(
        const LiveFrame('notification.deleted', {
          'ids': ['a', 'b'],
          'unread': 1,
        }),
      );
      expect((update! as NotificationsDeleted).ids, ['a', 'b']);
      expect(update.unread, 1);
    });

    test("other areas' frames and unknown shapes are ignored", () {
      expect(
        NotificationUpdate.of(const LiveFrame('chat.message', {'unread': 1})),
        isNull,
      );
      expect(
        NotificationUpdate.of(
          LiveFrame('notification.created', {
            'notification': _notice('a', kind: 'a_kind_from_a_newer_server'),
            'unread': 1,
          }),
        ),
        isNull,
      );
    });
  });
}
