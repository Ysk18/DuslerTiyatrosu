import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/features/social/data.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/design/design.dart';
import 'package:solaris/features/social/notifications_screen.dart'
    show leadingOf;

import '../../support/app.dart';
import '../../support/photo.dart';
import 'fixtures.dart';

const _id = ScreenIds.notifications;

final _rows = [
  notice(
    id: 'n-match',
    kind: 'match_requested',
    text: 'Match request from mert',
    actor: user(mert, 'mert'),
    targetId: mert,
  ),
  notice(
    id: 'n-room',
    kind: 'room_moderator',
    text: "You're now a room moderator",
    targetKind: 'room',
    targetId: 'room-1',
    room: 'room-1',
    ago: const Duration(hours: 3),
  ),
  notice(
    id: 'n-removed',
    kind: 'content_removed',
    text: 'Your review was removed because it broke the community rules.',
    targetKind: 'review',
    read: true,
    ago: const Duration(days: 20),
  ),
];

NotificationView _view(Map<String, Object?> json) =>
    NotificationView.fromJson(json);

void main() {
  group('where a notification opens (UI-031)', () {
    test('every kind with a target has a path', () {
      expect(
        targetOf(_view(notice(id: 'a', kind: 'match_requested', text: 't'))),
        Paths.twins('requests'),
      );
      expect(
        targetOf(_view(notice(id: 'a', kind: 'match_approved', text: 't'))),
        Paths.twins('matches'),
      );
      expect(
        targetOf(
          _view(
            notice(
              id: 'a',
              kind: 'direct_message',
              text: 't',
              targetKind: 'conversation',
              targetId: 'r-1',
              room: 'r-1',
            ),
          ),
        ),
        Paths.room('r-1'),
      );
      expect(
        targetOf(
          _view(
            notice(
              id: 'a',
              kind: 'vote_reminder',
              text: 't',
              targetKind: 'movie_night',
              targetId: 'night-1',
            ),
          ),
        ),
        Paths.night('night-1'),
      );
      expect(
        targetOf(
          _view(
            notice(
              id: 'a',
              kind: 'event_reminder',
              text: 't',
              targetKind: 'film_event',
              targetId: 'ev-1',
            ),
          ),
        ),
        Paths.event('ev-1'),
      );
      expect(
        targetOf(
          _view(notice(id: 'a', kind: 'verification_revoked', text: 't')),
        ),
        Paths.verified,
      );
      expect(
        targetOf(
          _view(
            notice(id: 'a', kind: 'release_reminder', text: 't', film: 27205),
          ),
        ),
        Paths.film(27205),
      );
      expect(
        targetOf(_view(notice(id: 'a', kind: 'content_removed', text: 't'))),
        isNull,
      );
      // BG-CHAT-13: the new owner's notice opens the room.
      expect(
        targetOf(
          _view(
            notice(
              id: 'a',
              kind: 'room_owner',
              text: 'You are now the owner of a room',
              targetKind: 'room',
              targetId: 'r-2',
              room: 'r-2',
            ),
          ),
        ),
        Paths.room('r-2'),
      );
    });

    test('relative times', () {
      final now = DateTime(2026, 12, 16, 12);
      expect(
        relativeTime(now.subtract(const Duration(seconds: 20)), now),
        'now',
      );
      expect(
        relativeTime(now.subtract(const Duration(minutes: 5)), now),
        '5 min',
      );
      expect(relativeTime(now.subtract(const Duration(hours: 2)), now), '2 h');
      expect(
        relativeTime(now.subtract(const Duration(days: 1)), now),
        'Yesterday',
      );
      expect(relativeTime(DateTime(2026, 11, 3, 9), now), '3 Nov');
    });
  });

  group('M-NOTIF-01 notification center', () {
    testWidgets('signed out, it goes to Welcome', (tester) async {
      final app = await TestApp.pump(
        tester,
        handler: (request) => apiError(401, 'unauthorized'),
      );
      await app.go(tester, Paths.notifications);
      expect(byId(ScreenIds.welcome), findsOneWidget);
    });

    testWidgets('rows by day, Mark all as read', (tester) async {
      final app = await openSocial(
        tester,
        Paths.notifications,
        (_) => {
          'GET /api/notifications': page(_rows, unread: 2),
          'GET /api/notifications/unread': {'unread': 2},
          'POST /api/notifications/read-all': noContent(),
        },
        notifications: true,
      );
      expect(byId(_id), findsOneWidget);
      expect(byId('$_id.row.n-match'), findsOneWidget);
      expect(byId('$_id.row.n-room'), findsOneWidget);
      expect(findText('Today'), findsOneWidget);
      expect(findText('Earlier'), findsOneWidget);
      // Inside the screen's 16 dp gutter (RR-088).
      final width =
          tester.view.physicalSize.width / tester.view.devicePixelRatio;
      expect(
        tester.getRect(byId('$_id.mark-all-read')).right,
        lessThanOrEqualTo(width - 16),
      );
      await tapOn(tester, byId('$_id.mark-all-read'));
      expect(app.to('/api/notifications/read-all'), hasLength(1));
      expect(byId('$_id.mark-all-read'), findsNothing);
    });

    testWidgets('a row opens its target and is marked read', (tester) async {
      final app = await openSocial(
        tester,
        Paths.notifications,
        (_) => {
          'GET /api/notifications': page(_rows, unread: 2),
          'POST /api/notifications/n-match/read': noContent(),
          ...twinsAnswers(),
        },
      );
      await tapOn(tester, byId('$_id.row.n-match'));
      expect(app.to('/api/notifications/n-match/read'), hasLength(1));
      expect(byId(ScreenIds.twins), findsOneWidget);
    });

    testWidgets('a gone notification is dropped from the list', (tester) async {
      await openSocial(
        tester,
        Paths.notifications,
        (_) => {
          'GET /api/notifications': page(_rows, unread: 2),
          'POST /api/notifications/n-room/read': apiError(404, 'not_found'),
        },
        notifications: true,
      );
      await tapOn(tester, byId('$_id.row.n-room'));
      expect(byId('$_id.row.n-room'), findsNothing);
    });

    testWidgets('nothing: all caught up', (tester) async {
      await openSocial(
        tester,
        Paths.notifications,
        (_) => {'GET /api/notifications': page([])},
      );
      expect(byId('$_id.all-caught-up'), findsOneWidget);
      expect(findText("You're all caught up"), findsOneWidget);
    });

    testWidgets('more pages load at the end', (tester) async {
      await openSocial(
        tester,
        Paths.notifications,
        (request) => {
          'GET /api/notifications': '${request.queryParameters['page']}' == '2'
              ? page([_rows[2]], page: 2)
              : page(_rows.take(2).toList(), more: true),
        },
      );
      await tester.scrollUntilVisible(byId('$_id.row.n-removed'), 300);
      expect(byId('$_id.row.n-removed'), findsOneWidget);
    });

    testWidgets('a long text without spaces stays in its row', (tester) async {
      await openSocial(
        tester,
        Paths.notifications,
        (_) => {
          'GET /api/notifications': page([
            notice(id: 'n-long', kind: 'report_reviewed', text: 'm' * 60),
          ]),
        },
      );
      expect(tester.takeException(), isNull);
      expect(byId('$_id.row.n-long'), findsOneWidget);
    });
  });

  group('backend gaps: parts, posters and the actor type', () {
    /// The spans of the row's text, by their words.
    Map<String, TextStyle?> spans(WidgetTester tester, String rowId) {
      final found = <String, TextStyle?>{};
      for (final rich in tester.widgetList<RichText>(
        find.descendant(of: byId(rowId), matching: find.byType(RichText)),
      )) {
        rich.text.visitChildren((span) {
          if (span is TextSpan && span.text != null && span.text!.isNotEmpty) {
            found[span.text!] = span.style;
          }
          return true;
        });
      }
      return found;
    }

    int weight(TextStyle? style) =>
        (style?.fontWeight ?? FontWeight.w400).value;

    testWidgets(
      "the server's parts set the bold run, the subject plain (BG-SOC-07, "
      'M-NOTIF-01.every-row-type)',
      (tester) async {
        await openSocial(
          tester,
          Paths.notifications,
          (_) => {
            'GET /api/notifications': page([
              notice(
                id: 'n-night',
                kind: 'night_created',
                text: 'New Movie Night in Kadıköy Film Club',
                targetKind: 'movie_night',
                room: 'room-1',
                parts: [
                  {'text': 'New Movie Night', 'strong': true},
                  {'text': ' in Kadıköy Film Club', 'strong': false},
                ],
              ),
            ]),
          },
        );
        final found = spans(tester, '$_id.row.n-night');
        expect(
          found.keys,
          containsAll(['New Movie Night', ' in Kadıköy Film Club']),
        );
        expect(
          weight(found['New Movie Night']),
          greaterThan(weight(found[' in Kadıköy Film Club'])),
        );
        expect(
          find.bySemanticsLabel(
            RegExp(r'^Unread\. New Movie Night in Kadıköy Film Club\. '),
          ),
          findsOneWidget,
        );
      },
    );

    testWidgets(
      'one plain run (the contract placeholder) keeps the guessed key part',
      (tester) async {
        await openSocial(
          tester,
          Paths.notifications,
          (_) => {
            'GET /api/notifications': page([
              notice(
                id: 'n-gone',
                kind: 'content_removed',
                text: 'Your review was removed. It broke the community rules.',
                targetKind: 'review',
              ),
            ]),
          },
        );
        final found = spans(tester, '$_id.row.n-gone');
        expect(
          weight(found['Your review was removed.']),
          greaterThan(weight(found[' It broke the community rules.'])),
        );
      },
    );

    test('a film notice leads with its poster (BG-SOC-08)', () {
      final leading = leadingOf(
        _view(
          notice(
            id: 'p',
            kind: 'night_live',
            text: 'Starting now: Past Lives',
            targetKind: 'movie_night',
            film: 666277,
            poster: '/past-lives.jpg',
          ),
        ),
      );
      expect(
        leading,
        isA<NotifPoster>().having(
          (poster) => poster.url,
          'url',
          contains('/past-lives.jpg'),
        ),
      );
      // Without a poster: the kind's icon, as before.
      expect(
        leadingOf(
          _view(
            notice(
              id: 'q',
              kind: 'night_live',
              text: 'The Movie Night is starting',
              targetKind: 'movie_night',
            ),
          ),
        ),
        isA<NotifIcon>(),
      );
    });

    // #485: a person's notice leads with their photo when the reader may see it.
    testWidgets('a row shows the actor\'s photo, else the initials', (
      tester,
    ) async {
      final app = await openSocial(
        tester,
        Paths.notifications,
        (_) => {
          'GET /api/notifications': page([
            notice(
              id: 'n-mert',
              kind: 'match_requested',
              text: 'Match request from mert',
              actor: {...user(mert, 'mert'), 'photo_version': 'v1'},
              targetId: mert,
            ),
            notice(
              id: 'n-deniz',
              kind: 'match_approved',
              text: 'deniz accepted your match request',
              actor: user(deniz, 'deniz'),
              targetId: deniz,
            ),
          ]),
          'GET /api/profiles/mert/photo': photoAnswer(),
        },
      );
      await tester.pumpAndSettle();
      Finder imageIn(String row) => find.descendant(
        of: byId('$_id.row.$row'),
        matching: find.byType(Image),
      );
      final asked = app.to('/api/profiles/mert/photo');
      expect(asked, isNotEmpty);
      expect(asked.first.queryParameters['v'], 'v1');
      expect(imageIn('n-mert'), findsOneWidget);
      expect(imageIn('n-deniz'), findsNothing);
      expect(app.to('/api/profiles/deniz/photo'), isEmpty);
    });

    testWidgets("a verified actor's tick names the account type (BG-SOC-09)", (
      tester,
    ) async {
      await openSocial(
        tester,
        Paths.notifications,
        (_) => {
          'GET /api/notifications': page([
            notice(
              id: 'n-club',
              kind: 'match_approved',
              text: 'kadikoyfilmclub accepted your match request',
              actor: {
                ...user(club, 'kadikoyfilmclub', verified: true),
                'account_type': 'film_club',
              },
              parts: [
                {'text': 'kadikoyfilmclub', 'strong': true},
                {'text': ' accepted your match request', 'strong': false},
              ],
            ),
          ]),
        },
      );
      expect(
        find.descendant(
          of: byId('$_id.row.n-club'),
          matching: find.byType(BlueTick),
        ),
        findsOneWidget,
      );
      expect(
        find.bySemanticsLabel(RegExp('Verified film club')),
        findsOneWidget,
      );
    });
  });
}
