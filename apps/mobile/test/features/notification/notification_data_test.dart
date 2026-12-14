import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/core/live/live_connection.dart';
import 'package:solaris/features/notification/notification_data.dart';

import 'notification_kit.dart';

NotificationView view(
  String id, {
  String kind = 'match_requested',
  bool read = false,
  DateTime? time,
  String targetId = 'target-1',
}) => NotificationView.fromJson(
  notice(id, kind: kind, read: read, time: time, targetId: targetId),
);

void main() {
  group('targetOf', () {
    test('match notices open the film twins, messages and moderator notices the room', () {
      expect(targetOf(view('a', kind: 'match_requested')), '/twins');
      expect(targetOf(view('a', kind: 'match_approved')), '/twins');
      expect(
        targetOf(view('a', kind: 'direct_message', targetId: 'room 1')),
        '/rooms/room%201',
      );
      expect(
        targetOf(view('a', kind: 'room_moderator', targetId: 'r')),
        '/rooms/r',
      );
    });

    test('removals and screenings notices have nothing to open', () {
      for (final kind in [
        'removed_from_room',
        'content_removed',
        'night_created',
        'vote_reminder',
        'event_reminder',
      ]) {
        expect(targetOf(view('a', kind: kind)), isNull, reason: kind);
      }
    });

    test('verification decisions open the verified account page', () {
      for (final kind in [
        'verification_approved',
        'verification_rejected',
        'verification_revoked',
      ]) {
        expect(
          targetOf(view('a', kind: kind)),
          '/settings/verified',
          reason: kind,
        );
      }
      expect(
        iconOf(NotificationKind.verificationApproved),
        Icons.verified_outlined,
      );
      expect(
        iconOf(NotificationKind.verificationRejected),
        Icons.gpp_bad_outlined,
      );
      expect(
        iconOf(NotificationKind.verificationRevoked),
        Icons.gpp_bad_outlined,
      );
    });

    test('a release reminder opens the film, and only with a film', () {
      final json = notice('a', kind: 'release_reminder', targetId: 'f');
      expect(
        targetOf(NotificationView.fromJson({...json, 'film': 27205})),
        '/film/27205',
      );
      expect(targetOf(NotificationView.fromJson(json)), isNull);
      expect(
        iconOf(NotificationKind.releaseReminder),
        Icons.local_movies_outlined,
      );
    });

    test('a reviewed report opens nothing, never the reported content', () {
      expect(
        targetOf(view('a', kind: 'report_reviewed', targetId: 'item-1')),
        isNull,
      );
      expect(iconOf(NotificationKind.reportReviewed), Icons.flag_outlined);
    });
  });

  group('groups and times', () {
    test('today, this week and earlier, in the phone time zone', () {
      expect(
        groupOf(now.subtract(const Duration(hours: 14)), now),
        NotificationGroup.today,
      );
      expect(
        groupOf(now.subtract(const Duration(hours: 16)), now),
        NotificationGroup.thisWeek,
      );
      expect(
        groupOf(now.subtract(const Duration(days: 6)), now),
        NotificationGroup.thisWeek,
      );
      expect(
        groupOf(now.subtract(const Duration(days: 8)), now),
        NotificationGroup.earlier,
      );
    });

    test(
      'the label is the time today, the weekday this week, the date before',
      () {
        expect(timeLabel(DateTime(2026, 12, 4, 9, 5), now), '09:05');
        expect(timeLabel(DateTime(2026, 12, 1, 20), now), 'Tue');
        expect(timeLabel(DateTime(2026, 11, 3, 20), now), '3 Nov');
      },
    );
  });

  group('list changes', () {
    test(
      'an arrival goes to the top once, also when a combined notice moves up',
      () {
        final items = [view('a'), view('b'), view('c')];
        expect(withArrived(items, view('d')).map((n) => n.id), [
          'd',
          'a',
          'b',
          'c',
        ]);
        expect(withArrived(items, view('c')).map((n) => n.id), ['c', 'a', 'b']);
      },
    );

    test('one row or every row becomes read', () {
      final items = [view('a'), view('b')];
      expect(withRead(items, 'b').map((n) => n.read), [false, true]);
      expect(withRead(items, null).map((n) => n.read), [true, true]);
    });

    test('the next page does not repeat a row that moved up meanwhile', () {
      final shown = [view('d'), view('a')];
      final next = [view('a'), view('e')];
      expect(appended(shown, next).map((n) => n.id), ['d', 'a', 'e']);
    });
  });

  group('frames', () {
    test('created and updated carry the notice and the counter', () {
      for (final type in ['notification.created', 'notification.updated']) {
        final update = NotificationUpdate.of(
          LiveFrame(type, {'notification': notice('a'), 'unread': 3}),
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
      expect(
        NotificationUpdate.of(
          const LiveFrame('notification.deleted', {'unread': 1}),
        ),
        isNull,
      );
    });

    test(
      'other areas\' frames and shapes this build does not know are ignored',
      () {
        expect(
          NotificationUpdate.of(const LiveFrame('chat.message', {'unread': 1})),
          isNull,
        );
        expect(
          NotificationUpdate.of(
            LiveFrame('notification.created', {
              'notification': notice('a', kind: 'a_kind_from_a_newer_server'),
              'unread': 1,
            }),
          ),
          isNull,
        );
        expect(
          NotificationUpdate.of(const LiveFrame('notification.read', 'x')),
          isNull,
        );
      },
    );
  });

  test('a screen reader hears the text, the tick, unread and the time', () {
    final n = NotificationView.fromJson(
      notice(
        'a',
        text: 'Match request from mert',
        actor: person('mert', verified: true),
      ),
    );
    expect(
      semanticsOf(n, now),
      'Match request from mert, verified, unread, 15:00',
    );
  });
}
