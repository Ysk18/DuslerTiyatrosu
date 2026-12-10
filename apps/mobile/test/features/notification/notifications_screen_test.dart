import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/routes.dart';

import 'notification_kit.dart';

const id = 'M-NOTIF-01';
Finder row(String notice) => byId('$id.row.$notice');

/// Twenty notices, `p0`… newest first, so a second page exists.
List<Map<String, Object?>> fullPage(String prefix) => [
  for (var i = 0; i < 20; i += 1)
    notice(
      '$prefix$i',
      read: true,
      time: now.subtract(Duration(days: 9, minutes: i)),
    ),
];

void main() {
  group('M-NOTIF-01 notification center', () {
    testWidgets(
      'rows grouped under Today, This week and Earlier, newest first',
      (tester) async {
        final rig = await pumpNotifications(tester, {
          'GET /api/notifications': [
            ok(
              page([
                notice(
                  'a',
                  text: 'Match request from mert',
                  actor: person('mert', verified: true),
                  time: now.subtract(const Duration(hours: 1)),
                ),
                notice(
                  'b',
                  kind: 'room_moderator',
                  text: 'You are now a moderator of a room',
                  read: true,
                  time: now.subtract(const Duration(days: 2)),
                ),
                notice(
                  'c',
                  kind: 'content_removed',
                  text: 'Your review was removed because it broke the community rules.',
                  read: true,
                  time: now.subtract(const Duration(days: 30)),
                ),
              ], unread: 1),
            ),
          ],
        }, location: Routes.notifications);
        await tester.pumpAndSettle();

        expect(byId(id), findsOneWidget);
        expect(find.text('TODAY'), findsOneWidget);
        expect(find.text('THIS WEEK'), findsOneWidget);
        expect(find.text('EARLIER'), findsOneWidget);
        expect(
          tester.getTopLeft(row('a')).dy < tester.getTopLeft(row('b')).dy &&
              tester.getTopLeft(row('b')).dy < tester.getTopLeft(row('c')).dy,
          isTrue,
        );
        expect(
          find.text('ME'),
          findsOneWidget,
          reason: "the person's initials",
        );
        expect(
          find.byIcon(Icons.verified),
          findsOneWidget,
          reason: 'the blue tick',
        );
        expect(
          find.bySemanticsLabel(
            'Match request from mert, verified, unread, 14:00',
          ),
          findsOneWidget,
        );
        expect(byId('$id.mark-all-read'), findsOneWidget);
        expect(rig.requests, contains('GET /api/notifications?page=1'));
        await finish(tester, rig);
      },
    );

    testWidgets("an empty list says you're all caught up", (tester) async {
      final rig = await pumpNotifications(tester, {
        'GET /api/notifications': [ok(page([]))],
      }, location: Routes.notifications);
      await tester.pumpAndSettle();

      expect(byId('$id.all-caught-up'), findsOneWidget);
      expect(find.text("You're all caught up"), findsOneWidget);
      expect(byId('$id.mark-all-read'), findsNothing);
      await finish(tester, rig);
    });

    testWidgets('a failed load says so, and Try again loads it', (
      tester,
    ) async {
      final rig = await pumpNotifications(tester, {
        'GET /api/notifications': [
          refused(503, 'unavailable', 'Try again later.'),
          ok(page([notice('a')], unread: 1)),
        ],
      }, location: Routes.notifications);
      await tester.pumpAndSettle();

      expect(find.text("Couldn't load your notifications."), findsOneWidget);
      await tester.tap(byId('$id.try-again'));
      await tester.pumpAndSettle();
      expect(row('a'), findsOneWidget);
      await finish(tester, rig);
    });

    testWidgets('a full page that says no more ends the list', (tester) async {
      final rig = await pumpNotifications(tester, {
        'GET /api/notifications': [ok(page(fullPage('p')))],
      }, location: Routes.notifications);
      await tester.pumpAndSettle();

      await tester.scrollUntilVisible(row('p19'), 300);
      await tester.pumpAndSettle();
      expect(byId('$id.loading-more'), findsNothing);
      expect(rig.requests, isNot(contains('GET /api/notifications?page=2')));
      await finish(tester, rig);
    });

    testWidgets('the next 20 load near the end, without repeating a row', (
      tester,
    ) async {
      final first = fullPage('p');
      final rig = await pumpNotifications(tester, {
        'GET /api/notifications': [
          ok(page(first, hasMore: true)),
          // `p19` moved up meanwhile, so it is on page 2 again.
          ok(
            page(number: 2, [
              first.last,
              notice(
                'q0',
                read: true,
                time: now.subtract(const Duration(days: 20)),
              ),
            ]),
          ),
        ],
      }, location: Routes.notifications);
      await tester.pumpAndSettle();

      await tester.scrollUntilVisible(row('q0'), 300);
      await tester.pumpAndSettle();
      expect(rig.requests, contains('GET /api/notifications?page=2'));
      expect(row('p19'), findsOneWidget);
      expect(
        byId('$id.loading-more'),
        findsNothing,
        reason: 'page 2 says no more follow',
      );
      await finish(tester, rig);
    });

    testWidgets('opening a row marks it read and opens its target', (
      tester,
    ) async {
      var unread = 2;
      final rig = await pumpNotifications(tester, {
        'GET /api/notifications/unread': [
          () => ok({'unread': unread})(),
        ],
        'GET /api/notifications': [
          ok(
            page([
              notice('a', kind: 'direct_message', targetId: 'room-1'),
              notice('b'),
            ], unread: 2),
          ),
        ],
        'POST /api/notifications/a/read': [
          () {
            unread = 1;
            return noContent()();
          },
        ],
      }, location: Routes.notifications);
      await tester.pumpAndSettle();
      expect(rig.center.unread, 2);

      await tester.tap(row('a'));
      await tester.pumpAndSettle();
      expect(find.text('Room room-1'), findsOneWidget);
      expect(rig.requests, contains('POST /api/notifications/a/read'));
      expect(rig.center.unread, 1);
      await finish(tester, rig);
    });

    testWidgets(
      'a read frame that comes before the answer is not counted again',
      (tester) async {
        var unread = 2;
        late final NotificationRig rig;
        rig = await pumpNotifications(tester, {
          'GET /api/notifications/unread': [
            () => ok({'unread': unread})(),
          ],
          'GET /api/notifications': [
            ok(page([notice('a'), notice('b')], unread: 2)),
          ],
          'POST /api/notifications/a/read': [
            () {
              // The server pushes the read to this device too, before it answers.
              unread = 1;
              rig.sockets.last.say(
                jsonEncode({
                  'type': 'notification.read',
                  'data': {'id': 'a', 'unread': 1},
                }),
              );
              return noContent()();
            },
          ],
        }, location: Routes.notifications);
        await tester.pumpAndSettle();
        expect(rig.center.unread, 2);

        await tester.tap(row('a'));
        await tester.pumpAndSettle();
        expect(rig.requests, contains('POST /api/notifications/a/read'));
        expect(rig.center.unread, 1);
        await finish(tester, rig);
      },
    );

    testWidgets('a row with nothing to open only becomes read', (tester) async {
      final rig = await pumpNotifications(tester, {
        'GET /api/notifications': [
          ok(
            page([
              notice(
                'a',
                kind: 'removed_from_room',
                text: 'You were removed from a room',
              ),
            ]),
          ),
        ],
        'POST /api/notifications/a/read': [noContent()],
      }, location: Routes.notifications);
      await tester.pumpAndSettle();

      await tester.tap(row('a'));
      await tester.pumpAndSettle();
      expect(byId(id), findsOneWidget);
      expect(find.bySemanticsLabel(RegExp('unread')), findsNothing);
      expect(rig.requests, contains('POST /api/notifications/a/read'));
      await finish(tester, rig);
    });

    testWidgets('a notice that is gone disappears when opened', (tester) async {
      final rig = await pumpNotifications(tester, {
        'GET /api/notifications': [
          ok(page([notice('a', kind: 'removed_from_room'), notice('b')])),
        ],
        'POST /api/notifications/a/read': [
          refused(404, 'not_found', 'Not found.'),
        ],
      }, location: Routes.notifications);
      await tester.pumpAndSettle();

      await tester.tap(row('a'));
      await tester.pumpAndSettle();
      expect(row('a'), findsNothing);
      expect(row('b'), findsOneWidget);
      await finish(tester, rig);
    });

    testWidgets('Mark all as read reads every row and zeroes the bell', (
      tester,
    ) async {
      final rig = await pumpNotifications(tester, {
        'GET /api/notifications/unread': [
          ok({'unread': 2}),
        ],
        'GET /api/notifications': [
          ok(page([notice('a'), notice('b')], unread: 2)),
        ],
        'POST /api/notifications/read-all': [noContent()],
      }, location: Routes.notifications);
      await tester.pumpAndSettle();

      await tester.tap(byId('$id.mark-all-read'));
      await tester.pumpAndSettle();
      expect(rig.requests, contains('POST /api/notifications/read-all'));
      expect(rig.center.unread, 0);
      expect(find.bySemanticsLabel(RegExp('unread')), findsNothing);
      expect(byId('$id.mark-all-read'), findsNothing);
      await finish(tester, rig);
    });

    testWidgets(
      'a refused Mark all as read keeps the rows and shows the reason',
      (tester) async {
        final rig = await pumpNotifications(tester, {
          'GET /api/notifications': [
            ok(page([notice('a')], unread: 1)),
          ],
          'POST /api/notifications/read-all': [
            refused(503, 'unavailable', 'Try again later.'),
          ],
        }, location: Routes.notifications);
        await tester.pumpAndSettle();

        await tester.tap(byId('$id.mark-all-read'));
        await tester.pumpAndSettle();
        expect(find.text('Try again later.'), findsOneWidget);
        expect(find.bySemanticsLabel(RegExp('unread')), findsOneWidget);
        await finish(tester, rig);
      },
    );

    testWidgets(
      'live: arrivals go to the top, reads on another device follow, no banner',
      (tester) async {
        final rig = await pumpNotifications(tester, {
          'GET /api/notifications': [
            ok(page([notice('a'), notice('b')], unread: 2)),
          ],
        }, location: Routes.notifications);
        await tester.pumpAndSettle();

        await rig.say(tester, 'notification.created', {
          'notification': notice('c', text: 'Match request from deniz'),
          'unread': 3,
        });
        await tester.pumpAndSettle();
        expect(
          tester.getTopLeft(row('c')).dy < tester.getTopLeft(row('a')).dy,
          isTrue,
        );
        expect(
          byId('M-NOTIF-02'),
          findsNothing,
          reason: 'the list shows it already',
        );
        expect(rig.center.unread, 3);

        await rig.say(tester, 'notification.read', {'id': 'a', 'unread': 2});
        await tester.pumpAndSettle();
        expect(
          find.bySemanticsLabel(RegExp('^Notice a, unread')),
          findsNothing,
        );
        expect(rig.center.unread, 2);

        await rig.say(tester, 'notification.read', {'id': null, 'unread': 0});
        await tester.pumpAndSettle();
        expect(find.bySemanticsLabel(RegExp('unread')), findsNothing);
        await finish(tester, rig);
      },
    );

    testWidgets('live: a notice deleted on the server leaves the list', (
      tester,
    ) async {
      final rig = await pumpNotifications(tester, {
        'GET /api/notifications': [
          ok(page([notice('a'), notice('b'), notice('c')], unread: 3)),
        ],
      }, location: Routes.notifications);
      await tester.pumpAndSettle();

      await rig.say(tester, 'notification.deleted', {
        'ids': ['a', 'c'],
        'unread': 1,
      });
      await tester.pumpAndSettle();

      expect(row('a'), findsNothing);
      expect(row('c'), findsNothing);
      expect(row('b'), findsOneWidget);
      expect(rig.center.unread, 1);
      await finish(tester, rig);
    });

    testWidgets(
      'after a reconnect the newest rows are read again and the rest stay',
      (tester) async {
        final rig = await pumpNotifications(tester, {
          'GET /api/notifications': [
            ok(page([notice('a'), notice('b')])),
            ok(page([notice('c'), notice('a')])),
          ],
        }, location: Routes.notifications);
        await tester.pumpAndSettle();

        rig.sockets.last.end(1006);
        await tester.pump(const Duration(seconds: 6));
        await tester.pumpAndSettle();
        expect(rig.sockets, hasLength(2));
        for (final notice in ['c', 'a', 'b']) {
          expect(row(notice), findsOneWidget, reason: notice);
        }
        await finish(tester, rig);
      },
    );
  });

  group('the bell', () {
    testWidgets('shows the unread counter and opens the center', (
      tester,
    ) async {
      final rig = await pumpNotifications(tester, {
        'GET /api/notifications/unread': [
          ok({'unread': 4}),
        ],
        'GET /api/notifications': [
          ok(page([notice('a')], unread: 4)),
        ],
      });
      await tester.pumpAndSettle();

      expect(find.text('4'), findsOneWidget);
      expect(find.byTooltip('Notifications, 4 unread'), findsOneWidget);
      await tester.tap(byId('M-HOME-01.bell'));
      await tester.pumpAndSettle();
      expect(byId(id), findsOneWidget);
      await finish(tester, rig);
    });

    testWidgets('no badge without unread notifications; 99+ above 99', (
      tester,
    ) async {
      final rig = await pumpNotifications(tester, {});
      await tester.pumpAndSettle();
      expect(find.byTooltip('Notifications'), findsOneWidget);

      await rig.say(tester, 'notification.created', {
        'notification': notice('a'),
        'unread': 120,
      });
      expect(find.text('99+'), findsOneWidget);
      await finish(tester, rig);
    });

    testWidgets('signing out clears the counter', (tester) async {
      final rig = await pumpNotifications(tester, {
        'GET /api/notifications/unread': [
          ok({'unread': 4}),
        ],
      });
      await tester.pumpAndSettle();
      expect(rig.center.unread, 4);

      await rig.session.signOut();
      await tester.pump();
      expect(rig.center.unread, isNull);
      await finish(tester, rig);
    });
  });

  group('M-NOTIF-02 in-app banner', () {
    testWidgets(
      'an arrival slides down with its text, and the bell counts it',
      (tester) async {
        final rig = await pumpNotifications(tester, {
          'GET /api/notifications/unread': [
            ok({'unread': 4}),
          ],
        });
        await tester.pumpAndSettle();

        await rig.say(tester, 'notification.created', {
          'notification': notice(
            'a',
            text: 'Match request from mert',
            actor: person('mert'),
          ),
          'unread': 5,
        });
        await tester.pumpAndSettle();
        expect(byId('M-NOTIF-02'), findsOneWidget);
        expect(find.text('Match request from mert'), findsOneWidget);
        expect(find.text('Now · tap to open'), findsOneWidget);
        expect(find.text('5'), findsOneWidget);
        await finish(tester, rig);
      },
    );

    testWidgets('tapping it opens the target and marks it read', (
      tester,
    ) async {
      var unread = 0;
      final rig = await pumpNotifications(tester, {
        'GET /api/notifications/unread': [
          () => ok({'unread': unread})(),
        ],
        'POST /api/notifications/a/read': [noContent()],
      });
      await tester.pumpAndSettle();

      unread = 1;
      await rig.say(tester, 'notification.created', {
        'notification': notice(
          'a',
          kind: 'match_approved',
          text: 'mert accepted your match request',
        ),
        'unread': 1,
      });
      await tester.pumpAndSettle();
      unread = 0;
      await tester.tap(byId('M-NOTIF-02'));
      await tester.pumpAndSettle();
      expect(find.text('Film twins'), findsOneWidget);
      expect(byId('M-NOTIF-02'), findsNothing);
      expect(rig.requests, contains('POST /api/notifications/a/read'));
      expect(rig.center.unread, 0);
      await finish(tester, rig);
    });

    testWidgets('swiping it up dismisses it and keeps it unread', (
      tester,
    ) async {
      final rig = await pumpNotifications(tester, {});
      await tester.pumpAndSettle();

      await rig.say(tester, 'notification.created', {
        'notification': notice('a'),
        'unread': 1,
      });
      await tester.pumpAndSettle();
      await tester.fling(byId('M-NOTIF-02'), const Offset(0, -200), 1000);
      await tester.pumpAndSettle();
      expect(byId('M-NOTIF-02'), findsNothing);
      expect(rig.requests.where((r) => r.startsWith('POST')), isEmpty);
      expect(rig.center.unread, 1);
      await finish(tester, rig);
    });

    testWidgets('it hides by itself after 5 s; a newer one replaces it', (
      tester,
    ) async {
      final rig = await pumpNotifications(tester, {});
      await tester.pumpAndSettle();

      await rig.say(tester, 'notification.created', {
        'notification': notice('a', text: 'First'),
        'unread': 1,
      });
      await tester.pump(const Duration(seconds: 3));
      await rig.say(tester, 'notification.updated', {
        'notification': notice(
          'a',
          text: '2 new messages from selin',
          kind: 'direct_message',
        ),
        'unread': 1,
      });
      await tester.pumpAndSettle();
      expect(find.text('First'), findsNothing);
      expect(find.text('2 new messages from selin'), findsOneWidget);

      await tester.pump(const Duration(seconds: 4));
      await tester.pumpAndSettle();
      expect(
        byId('M-NOTIF-02'),
        findsOneWidget,
        reason: 'the newer one has its own 5 s',
      );
      await tester.pump(const Duration(seconds: 1));
      await tester.pumpAndSettle();
      expect(byId('M-NOTIF-02'), findsNothing);
      expect(rig.center.unread, 1, reason: 'hiding does not read it');
      await finish(tester, rig);
    });
  });

  testWidgets('fits a 360 × 800 phone at text scale 1.3, banner included', (
    tester,
  ) async {
    tester.view.physicalSize = const Size(360, 800);
    tester.view.devicePixelRatio = 1;
    tester.platformDispatcher.textScaleFactorTestValue = 1.3;
    addTearDown(tester.view.reset);
    addTearDown(tester.platformDispatcher.clearTextScaleFactorTestValue);
    final long =
        'Your review was removed because it broke the community rules. ${'Spam. ' * 20}';
    final rig = await pumpNotifications(tester, {
      'GET /api/notifications/unread': [
        ok({'unread': 120}),
      ],
      'GET /api/notifications': [
        ok(
          page([
            notice('a', kind: 'content_removed', text: long),
            notice(
              'b',
              text: 'Match request from a_rather_long_username_here',
              actor: person('a_rather_long_username_here', verified: true),
            ),
          ], unread: 120),
        ),
      ],
    }, location: Routes.notifications);
    await tester.pumpAndSettle();
    await rig.say(tester, 'notification.created', {
      'notification': notice(
        'c',
        text: long,
        actor: person('mert', verified: true),
      ),
      'unread': 121,
    });
    await tester.pumpAndSettle();

    expect(byId('M-NOTIF-02'), findsNothing, reason: 'not over the center');
    expect(tester.takeException(), isNull);
    await finish(tester, rig);
  });

  testWidgets('the banner fits a 360 × 800 phone at text scale 1.3', (
    tester,
  ) async {
    tester.view.physicalSize = const Size(360, 800);
    tester.view.devicePixelRatio = 1;
    tester.platformDispatcher.textScaleFactorTestValue = 1.3;
    addTearDown(tester.view.reset);
    addTearDown(tester.platformDispatcher.clearTextScaleFactorTestValue);
    final rig = await pumpNotifications(tester, {});
    await tester.pumpAndSettle();

    await rig.say(tester, 'notification.created', {
      'notification': notice(
        'c',
        text: 'Your review was removed. ${'Spam. ' * 30}',
        actor: person('a_rather_long_username_here', verified: true),
      ),
      'unread': 1,
    });
    await tester.pumpAndSettle();

    expect(byId('M-NOTIF-02'), findsOneWidget);
    expect(tester.takeException(), isNull);
    await finish(tester, rig);
  });
}
