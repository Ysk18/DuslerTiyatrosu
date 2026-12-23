import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart' as api;
import 'package:solaris/app/live_updates.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/design/design.dart' show PosterImage;
import 'package:solaris/features/screenings/cards.dart';
import 'package:solaris/features/screenings/data.dart';
import 'package:solaris/features/screenings/event_screen.dart';
import 'package:solaris/features/screenings/night_screen.dart';

import '../../support/app.dart';
import '../../support/design.dart' show pumpWithRouter;
import '../../support/safety.dart' show tapId;
import 'fixtures.dart';

/// The UI audit's findings on Movie Nights and Film Events (MCB-001, 012, 016, 033 to 035,
/// 043).
void main() {
  const nightPath = '/api/movie-nights/$nightId';
  const eventPath = '/api/film-events/$eventId';
  final managed = me(canManage: true);

  Future<void> resync(WidgetTester tester, Type screen) async {
    (tester.state(find.byType(screen)) as LiveUpdates).onLiveResync();
    await tester.pumpAndSettle();
  }

  Map<String, Object?> chosen({Map<String, Object?>? mine}) => night(
    state: 'scheduled',
    winner: fallenLeaves,
    deadline: inHours(-2),
    startsAt: inHours(20),
    mine: mine,
  );

  group('MCB-001 a night is managed until it is live', () {
    testWidgets('with a chosen film: change its times, then cancel it', (
      tester,
    ) async {
      final app = await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': chosen(mine: managed),
        'PATCH $nightPath': chosen(mine: managed),
        'POST $nightPath/cancel': night(
          state: 'cancelled',
          cancelled: 'creator',
        ),
      });
      expect(byId(ScreenIds.nightResult), findsOne);
      await tapId(tester, 'M-NIGHT-05.change-time');
      expect(byId('M-NIGHT-05.change-time-sheet'), findsOne);
      expect(byId('M-NIGHT-05.change-time-sheet.deadline'), findsNothing);
      await tapId(tester, 'M-NIGHT-05.change-time-sheet.save');
      expect(sentTo(app, 'PATCH', nightPath), hasLength(1));

      await tapId(tester, 'M-NIGHT-05.cancel');
      await tapId(tester, 'M-NIGHT-05.cancel-dialog.confirm');
      expect(byId('M-NIGHT-03.cancelled'), findsOne);
    });

    testWidgets('while the creator picks; nobody else, and never when live', (
      tester,
    ) async {
      var answer = night(
        state: 'awaiting_pick',
        deadline: inHours(-1),
        mine: me(canManage: true, canPick: true),
      );
      await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': (RequestOptions _) => json(200, answer),
      });
      expect(byId('M-NIGHT-05.cancel'), findsOne);
      answer = night(
        state: 'awaiting_pick',
        deadline: inHours(-1),
        mine: managed,
      );
      await resync(tester, NightScreen);
      expect(byId('M-NIGHT-05.waiting'), findsOne);
      expect(byId('M-NIGHT-05.cancel'), findsOne);
      answer = chosen();
      await resync(tester, NightScreen);
      expect(byId('M-NIGHT-05.cancel'), findsNothing);
      answer = night(
        state: 'live',
        winner: fallenLeaves,
        startsAt: inHours(-1),
        deadline: inHours(-3),
        mine: managed,
      );
      await resync(tester, NightScreen);
      expect(byId('M-NIGHT-05.cancel'), findsNothing);
    });
  });

  group('MCB-012 gone while it is open', () {
    testWidgets('a night: Nothing here; a failed refresh is said', (
      tester,
    ) async {
      ResponseBody Function() answer = () =>
          json(200, night(mine: me(participant: false)));
      await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': (RequestOptions _) => answer(),
        'PUT $nightPath/participation': (RequestOptions _) =>
            apiError(404, 'not_found'),
      });
      answer = () => apiError(500, 'internal');
      await tapId(tester, 'M-NIGHT-03.join');
      expect(find.text('Something went wrong. Try again.'), findsOne);
      expect(byId('M-NIGHT-03.join'), findsOne);
      answer = () => apiError(404, 'not_found');
      await tapId(tester, 'M-NIGHT-03.join');
      expect(byId('M-NIGHT-03.not-found'), findsOne);
    });

    testWidgets('an event: Nothing here; a failed refresh is said', (
      tester,
    ) async {
      ResponseBody Function() answer = () => json(200, event());
      await openAt(tester, Paths.event(eventId), {
        'GET $eventPath': (RequestOptions _) => answer(),
        'PUT $eventPath/participation': (RequestOptions _) =>
            apiError(404, 'not_found'),
      });
      answer = () => apiError(500, 'internal');
      await tapId(tester, 'M-EVENT-02.going');
      expect(find.text('Something went wrong. Try again.'), findsOne);
      answer = () => apiError(404, 'not_found');
      await tapId(tester, 'M-EVENT-02.going');
      expect(byId('M-EVENT-02.not-found'), findsOne);
    });
  });

  testWidgets('MCB-016 the vote goes to the film on the card, and new films '
      'get their turn', (tester) async {
    var answer = night();
    final app = await openAt(tester, Paths.nightVote(nightId), {
      'GET $nightPath': (RequestOptions _) => json(200, answer),
      for (final film in [fallenLeaves, perfectDays, winterSleep])
        'PUT $nightPath/votes/${film['id']}': (RequestOptions _) => noContent(),
    });
    expect(find.text('CANDIDATE 1 OF 3'), findsOne);
    // Someone joined: the suggestions before it changed.
    answer = night(
      candidates: [candidate(perfectDays), candidate(fallenLeaves)],
    );
    await resync(tester, NightScreen);
    expect(find.text('CANDIDATE 2 OF 2'), findsOne);
    await tapId(tester, 'M-NIGHT-04.card.yes');
    expect(
      app.to('$nightPath/votes/${fallenLeaves['id']}'),
      hasLength(1),
      reason: 'the film that was on the card',
    );
    answer = night(
      candidates: [
        candidate(perfectDays, myVote: false),
        candidate(fallenLeaves, myVote: true),
      ],
    );
    await tapId(tester, 'M-NIGHT-04.card.no');
    expect(byId('M-NIGHT-04.done'), findsOne);

    answer = night(
      candidates: [
        candidate(perfectDays, myVote: false),
        candidate(fallenLeaves, myVote: true),
        candidate(winterSleep),
      ],
    );
    await resync(tester, NightScreen);
    expect(byId('M-NIGHT-04.done'), findsNothing);
    expect(find.text('CANDIDATE 3 OF 3'), findsOne);
  });

  testWidgets('MCB-016 a film that comes while a vote is sent keeps its turn', (
    tester,
  ) async {
    final slow = Completer<ResponseBody>();
    var answer = night(candidates: [candidate(fallenLeaves)]);
    await openAt(tester, Paths.nightVote(nightId), {
      'GET $nightPath': (RequestOptions _) => json(200, answer),
      'PUT $nightPath/votes/${fallenLeaves['id']}': (RequestOptions _) =>
          slow.future,
    });
    await tester.tap(byId('M-NIGHT-04.card.yes'));
    await tester.pump();
    answer = night(candidates: [candidate(perfectDays)]);
    (tester.state(find.byType(NightScreen)) as LiveUpdates).onLiveResync();
    await tester.pumpAndSettle();
    slow.complete(noContent());
    await tester.pumpAndSettle();
    expect(byId('M-NIGHT-04.done'), findsNothing);
    expect(find.text('CANDIDATE 1 OF 1'), findsOne);
  });

  testWidgets('MCB-033 the voting card: Leave after asking, and Change votes '
      'once every film has one', (tester) async {
    var left = 0;
    MovieNightCard card(bool? vote) => MovieNightCard(
      night: api.MovieNight.fromJson(
        night(candidates: [candidate(fallenLeaves, myVote: vote)]),
      ),
      onLeave: () async => left++,
    );
    const id = 'M-NIGHT-08.$nightId';
    await pumpWithRouter(tester, card(null));
    expect(find.text('Vote'), findsOne);
    await tapId(tester, '$id.leave');
    expect(left, 0);
    await tapId(tester, '$id.leave-dialog.confirm');
    expect(left, 1);

    await pumpWithRouter(tester, card(true));
    expect(find.text('Change votes'), findsOne);
    expect(find.text('Vote'), findsNothing);
  });

  group('M-EVENT-02', () {
    testWidgets('MCB-034 a refused link stands at its own field', (
      tester,
    ) async {
      await openAt(tester, Paths.event(eventId), {
        'GET $eventPath': {
          // The creator: only they may change the texts (#440, SR-24).
          ...event(mine: attendance(canManage: true, canEditTexts: true)),
          'festival_url': null,
        },
        'PUT $eventPath': (RequestOptions _) =>
            apiError(422, 'validation', 'Links must use https.'),
        'PATCH $eventPath': (RequestOptions _) =>
            apiError(422, 'validation', 'Links must use https.'),
      });
      const sheet = 'M-EVENT-02.edit-sheet';
      await tapId(tester, 'M-EVENT-02.edit');
      await tester.enterText(byId('$sheet.note'), 'See http://a.example');
      await tester.pumpAndSettle();
      await tapId(tester, '$sheet.save');
      Finder said(String field) => find.descendant(
        of: byId('$sheet.$field'),
        matching: find.text('Use a secure https:// link.'),
      );
      expect(said('note'), findsOne);
      expect(find.text('Use a secure https:// link.'), findsOne);
    });

    testWidgets('MCB-035 Going closes when the event starts', (tester) async {
      await openAt(tester, Paths.event(eventId), {
        'GET $eventPath': event(
          startsAt: DateTime.now()
              .toUtc()
              .add(const Duration(seconds: 2))
              .toIso8601String(),
        ),
      });
      expect(find.text('This event has started.'), findsNothing);
      await tester.runAsync(
        () => Future<void>.delayed(const Duration(milliseconds: 2100)),
      );
      await tester.pump(const Duration(seconds: 31));
      expect(find.text('This event has started.'), findsOne);
    });

    testWidgets('MCB-043 the notice says what changed', (tester) async {
      final start = inDays(5);
      var answer = event(startsAt: start);
      await openAt(tester, Paths.event(eventId), {
        'GET $eventPath': (RequestOptions _) => json(200, answer),
      });
      answer = event(startsAt: start, changed: true, venueName: 'Rexx');
      await resync(tester, EventScreen);
      expect(find.text('Venue changed just now.'), findsOne);
      answer = event(startsAt: inDays(6), changed: true, venueName: 'Rexx');
      await resync(tester, EventScreen);
      expect(
        find.textContaining(
          RegExp(r'^Time changed to .+ · Venue changed just now\.$'),
        ),
        findsOne,
      );
    });
  });

  test('MOB-034 a time further away than a week has its date', () {
    final near = DateTime.now().add(const Duration(days: 2));
    final far = DateTime.now().add(const Duration(days: 30));
    expect(weekdayTime(near), '${weekday(near)} ${clock(near)}');
    expect(weekdayTime(far), dayTime(far));
    expect(stubTime(near), clock(near));
    expect(stubTime(far), '${month(far)} ${clock(far)}');
  });

  test('MOB-045 a time zone without a name says it is one', () {
    expect(timeZoneText('+03', const Duration(hours: 3)), 'UTC+3');
    expect(
      timeZoneText('-0330', const Duration(hours: -3, minutes: -30)),
      'UTC-3:30',
    );
    expect(timeZoneText('CET', const Duration(hours: 1)), 'CET');
  });

  testWidgets('MOB-035 the winner stands between open curtains, to both edges '
      'of the screen', (tester) async {
    await openAt(tester, Paths.night(nightId), {'GET $nightPath': chosen()});
    final width = tester.view.physicalSize.width / tester.view.devicePixelRatio;
    final cloths = find.descendant(
      of: byId('M-NIGHT-05.winner'),
      matching: find.byWidgetPredicate(
        (w) =>
            w is CustomPaint &&
            w.painter.runtimeType.toString() == '_CurtainPainter',
      ),
    );
    expect(cloths, findsExactly(2));
    expect(tester.getRect(cloths.first).left, 0);
    expect(tester.getRect(cloths.last).right, width);
    expect(tester.getSize(find.byType(PosterImage).first).width, 200);
  });
}
