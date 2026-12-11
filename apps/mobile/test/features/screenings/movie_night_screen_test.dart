import 'package:flutter/material.dart' show Icons, Offset;
import 'package:flutter_test/flutter_test.dart';

import 'package:solaris/features/screenings/screenings_parts.dart' show when;

import 'harness.dart';

const night = 'GET /api/movie-nights/n-friday';

Future<FakeApi> open(
  WidgetTester tester,
  Map<String, List<ResponseBody Function()>> routes,
) async {
  final api = FakeApi(routes);
  await pumpAt(tester, '/movie-nights/n-friday', api, now: nightNow);
  return api;
}

void main() {
  testWidgets('a night the viewer may not see is not available', (
    tester,
  ) async {
    await open(tester, {});

    expect(find.text('This Movie Night is not available.'), findsOneWidget);
  });

  testWidgets(
    'while voting it shows the night, its people and the candidates (M-NIGHT-03)',
    (tester) async {
      await open(tester, {
        night: [ok(votingNight())],
      });

      expect(byId('M-NIGHT-03'), findsOneWidget);
      expect(find.text('Friday sci-fi'), findsOneWidget);
      expect(find.text('1 of 3 voted · voting closes in 2 h'), findsOneWidget);
      expect(find.text('3 participants'), findsOneWidget);
      expect(find.byIcon(Icons.verified), findsOneWidget);
      expect(find.textContaining('Added by deniz'), findsOneWidget);
      expect(find.textContaining('Suggested for the group'), findsOneWidget);
      expect(byId('M-NIGHT-03.vote'), findsOneWidget);
    },
  );

  testWidgets(
    'swipe voting sends each vote and ends with the summary (M-NIGHT-04)',
    (tester) async {
      final api = await open(tester, {
        night: [ok(votingNight())],
        'PUT /api/movie-nights/n-friday/votes/265177': [noContent()],
        'PUT /api/movie-nights/n-friday/votes/986280': [noContent()],
      });

      await tester.tap(byId('M-NIGHT-03.vote'));
      await tester.pumpAndSettle();
      expect(byId('M-NIGHT-04'), findsOneWidget);
      expect(find.text('CANDIDATE 1 OF 2'), findsOneWidget);
      expect(
        find.text('1 of 3 voted · nobody sees who voted what'),
        findsOneWidget,
      );

      await tester.fling(byId('M-NIGHT-04.card'), const Offset(600, 0), 1500);
      await settle(tester);
      expect(api.bodies['PUT /api/movie-nights/n-friday/votes/265177'], {
        'yes': true,
      });
      expect(find.text('CANDIDATE 2 OF 2'), findsOneWidget);

      await tester.tap(byId('M-NIGHT-04.card.no'));
      await settle(tester);
      expect(api.bodies['PUT /api/movie-nights/n-friday/votes/986280'], {
        'yes': false,
      });
      expect(find.text('You voted on every film'), findsOneWidget);
    },
  );

  testWidgets(
    'a member who is not a participant joins; only participants vote',
    (tester) async {
      final api = await open(tester, {
        night: [
          ok(votingNight(participant: false, canManage: false)),
          ok(votingNight()),
        ],
        'PUT /api/movie-nights/n-friday/participation': [noContent()],
      });

      expect(byId('M-NIGHT-03.vote'), findsNothing);
      expect(byId('M-NIGHT-03.cancel'), findsNothing);
      await tester.tap(byId('M-NIGHT-03.join'));
      await tester.pumpAndSettle();

      expect(
        api.calls,
        contains('PUT /api/movie-nights/n-friday/participation'),
      );
      expect(byId('M-NIGHT-03.leave'), findsOneWidget);
    },
  );

  testWidgets('the last participant is told that leaving cancels the night', (
    tester,
  ) async {
    final api = await open(tester, {
      night: [ok(votingNight(participants: 1))],
      'DELETE /api/movie-nights/n-friday/participation': [noContent()],
    });

    await tapIn(tester, 'M-NIGHT-03.leave');
    await tester.pumpAndSettle();
    expect(
      find.text("You're the last one, so it will be cancelled."),
      findsOneWidget,
    );
    await tester.tap(byId('M-NIGHT-03.leave-dialog.confirm'));
    await tester.pumpAndSettle();

    expect(
      api.calls,
      contains('DELETE /api/movie-nights/n-friday/participation'),
    );
  });

  testWidgets('the creator cancels after confirming', (tester) async {
    final api = await open(tester, {
      night: [ok(votingNight())],
      'POST /api/movie-nights/n-friday/cancel': [
        ok(votingNight(state: 'cancelled', cancelled: 'creator')),
      ],
    });

    await tapIn(tester, 'M-NIGHT-03.cancel');
    await tester.pumpAndSettle();
    expect(find.text('Participants will be told.'), findsOneWidget);
    await tester.tap(byId('M-NIGHT-03.cancel-dialog.confirm'));
    await tester.pumpAndSettle();

    expect(api.calls, contains('POST /api/movie-nights/n-friday/cancel'));
    expect(find.text('Cancelled by its creator.'), findsOneWidget);
  });

  testWidgets('nobody said yes: the creator picks a candidate (M-NIGHT-05)', (
    tester,
  ) async {
    final api = await open(tester, {
      night: [
        ok(votingNight(state: 'awaiting_pick', canPick: true)),
        ok(votingNight(state: 'scheduled', winner: fallenLeaves)),
      ],
      'POST /api/movie-nights/n-friday/pick': [noContent()],
      'GET /api/films/986280': [ok(fallenLeavesPage)],
    });

    expect(find.text('Nobody said yes. ada picks the film.'), findsOneWidget);
    await tester.tap(byId('M-NIGHT-05.pick-986280'));
    await tester.pumpAndSettle();
    await tester.tap(byId('M-NIGHT-05.pick-confirm'));
    await tester.pumpAndSettle();

    expect(api.bodies['POST /api/movie-nights/n-friday/pick'], {
      'film': 986280,
    });
    expect(byId('M-NIGHT-05'), findsOneWidget);
  });

  testWidgets(
    'a decided night shows the winner, the countdown and where to watch',
    (tester) async {
      await open(tester, {
        night: [ok(votingNight(state: 'scheduled', winner: fallenLeaves))],
        'GET /api/films/986280': [ok(fallenLeavesPage)],
      });

      expect(byId('M-NIGHT-05'), findsOneWidget);
      expect(find.text('Fallen Leaves'), findsWidgets);
      expect(find.text('Starts in 1 d'), findsOneWidget);
      expect(byId('M-NIGHT-05.platform-netflix'), findsOneWidget);
    },
  );

  testWidgets('a live night says so', (tester) async {
    await open(tester, {
      night: [ok(votingNight(state: 'live', winner: fallenLeaves))],
      'GET /api/films/986280': [ok(fallenLeavesPage)],
    });

    expect(find.text('Now playing'), findsOneWidget);
  });

  testWidgets(
    'a member reports it from the ⋯ menu; who manages it has no menu (FR-02.8)',
    (tester) async {
      await open(tester, {
        night: [
          ok(votingNight(canManage: false, canReport: true)),
          ok(votingNight()),
        ],
      });

      await tester.tap(byId('M-NIGHT-03.more'));
      await tester.pumpAndSettle();
      expect(find.text('Report Movie Night'), findsOneWidget);
      expect(
        byId('M-NIGHT-03.more.block'),
        findsNothing,
        reason: 'Report only',
      );
      await tester.tap(byId('M-NIGHT-03.more.report'));
      await tester.pumpAndSettle();
      expect(byId('M-SAFETY-02'), findsOneWidget);
    },
  );

  testWidgets('the creator or a room moderator sees no Report', (tester) async {
    await open(tester, {
      night: [ok(votingNight())],
    });

    expect(byId('M-NIGHT-03.more'), findsNothing);
  });

  testWidgets(
    'the creator sees no Report once the night is live and can no longer be changed',
    (tester) async {
      // #211 review: `can_manage` is false on a live night, but it is still the creator's own.
      await open(tester, {
        night: [
          ok(
            votingNight(state: 'live', winner: fallenLeaves, canManage: false),
          ),
        ],
      });

      expect(byId('M-NIGHT-05'), findsOneWidget);
      expect(byId('M-NIGHT-03.more'), findsNothing);
    },
  );

  testWidgets(
    'the report of an untitled night says which night it is by its start',
    (tester) async {
      // #211 review: "Movie Night" alone does not tell the moderators which one.
      await open(tester, {
        night: [
          ok(votingNight(title: null, canManage: false, canReport: true)),
        ],
      });

      await tester.tap(byId('M-NIGHT-03.more'));
      await tester.pumpAndSettle();
      await tester.tap(byId('M-NIGHT-03.more.report'));
      await tester.pumpAndSettle();

      final start = when(DateTime.parse('2026-12-04T18:00:00Z'));
      expect(find.text('Movie Night, $start'), findsOneWidget);
    },
  );

  testWidgets(
    'reloads when the room says this night changed (J3), not for another night',
    (tester) async {
      final live = await FakeLive.start();
      final api = FakeApi({
        night: [
          ok(votingNight()),
          ok(votingNight()),
          ok(votingNight(state: 'scheduled', winner: fallenLeaves)),
        ],
      });
      int loads() => api.calls.where((call) => call == night).length;

      await pumpAt(
        tester,
        '/movie-nights/n-friday',
        api,
        now: nightNow,
        live: live.connection,
      );
      // A connection that opens reloads what may have been missed while it was closed.
      await settle(tester);
      expect(loads(), 2);

      live.say('screenings.night_updated', 'n-other');
      live.say('screenings.event_updated', 'n-friday');
      await settle(tester);
      expect(loads(), 2);

      live.say('screenings.night_updated', 'n-friday');
      await settle(tester);
      expect(byId('M-NIGHT-05'), findsOneWidget);
      await live.close(tester);
    },
  );
}
