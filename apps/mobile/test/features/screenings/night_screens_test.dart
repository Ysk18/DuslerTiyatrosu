import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/design/design.dart'
    show Button, ButtonVariant, SolarisAppBar;

import '../../support/app.dart';
import '../../support/safety.dart';
import 'fixtures.dart';

void main() {
  final nightPath = '/api/movie-nights/$nightId';

  group('M-NIGHT-03 · Movie Night', () {
    testWidgets('the programme, the people and the candidates with my votes', (
      tester,
    ) async {
      await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': night(
          candidates: [
            candidate(fallenLeaves, myVote: true),
            candidate(perfectDays, source: 'added', addedBy: deniz),
          ],
        ),
      });

      expect(byId(ScreenIds.movieNight), findsOneWidget);
      expect(findText('Friday Kaurismäki?'), findsOneWidget);
      expect(find.text('Movie Night · Slow Cinema Club'), findsOneWidget);
      expect(byId('M-NIGHT-03.programme'), findsOneWidget);
      expect(find.text('3 participants'), findsOneWidget);
      expect(
        byId('M-NIGHT-03.candidate-${fallenLeaves['id']}'),
        findsOneWidget,
      );
      expect(find.text('Picked for this group'), findsOneWidget);
      expect(find.text('Added by @deniz'), findsOneWidget);
      expect(find.text('2 OF 10'), findsOneWidget);
      expect(
        labelled('Fallen Leaves: you voted yes. Change vote'),
        findsOneWidget,
      );
      expect(labelled('Perfect Days: not voted. Change vote'), findsOneWidget);
      expect(byId('M-NIGHT-03.leave'), findsOneWidget);
      expect(byId('M-NIGHT-03.vote'), findsOneWidget);
      expect(byId('M-NIGHT-03.add-film'), findsOneWidget);
    });

    testWidgets('Join for someone not taking part, then Leave', (tester) async {
      final app = await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': Seq([night(mine: me(participant: false)), night()]),
        'PUT $nightPath/participation': noContent(),
      });

      expect(byId('M-NIGHT-03.vote'), findsNothing);
      await tapId(tester, 'M-NIGHT-03.join');

      expect(sentTo(app, 'PUT', '$nightPath/participation'), hasLength(1));
      expect(byId('M-NIGHT-03.leave'), findsOneWidget);
    });

    testWidgets('the last one leaving is told the night will be cancelled', (
      tester,
    ) async {
      final app = await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': Seq([
          night(participants: [ece]),
          night(
            participants: [],
            state: 'cancelled',
            cancelled: 'no_participants',
            mine: me(participant: false),
          ),
        ]),
        'DELETE $nightPath/participation': noContent(),
      });

      await tapId(tester, 'M-NIGHT-03.leave');
      expect(byId('M-NIGHT-03.leave-dialog'), findsOneWidget);
      expect(
        find.text(
          "You're the last participant, so the Movie Night will be cancelled.",
        ),
        findsOneWidget,
      );
      expect(find.text('Leave and cancel'), findsOneWidget);
      await tapId(tester, 'M-NIGHT-03.leave-dialog.confirm');

      expect(sentTo(app, 'DELETE', '$nightPath/participation'), hasLength(1));
      expect(byId('M-NIGHT-03.cancelled'), findsOneWidget);
    });

    testWidgets('Add a film: a film already on the list cannot be added', (
      tester,
    ) async {
      final app = await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': night(),
        'GET /api/films': {
          'films': [
            {
              'id': fallenLeaves['id'],
              'title': 'Fallen Leaves',
              'original_title': 'Kuolleet lehdet',
              'genres': ['Drama'],
              'poster_path': null,
              'release_year': 2023,
              'directors': <Object?>[],
            },
            {
              'id': 2,
              'title': 'Leaves of Grass',
              'original_title': 'Leaves of Grass',
              'genres': ['Comedy'],
              'poster_path': null,
              'release_year': 2009,
              'directors': <Object?>[],
            },
          ],
          'page': 1,
          'has_more': false,
          'total': 1,
        },
        'POST $nightPath/candidates': noContent(),
      });

      await tapId(tester, 'M-NIGHT-03.add-film');
      expect(byId('M-NIGHT-03.add-sheet'), findsOneWidget);
      await tester.enterText(byId('M-NIGHT-03.add-sheet.query'), 'leaves');
      await tapId(tester, 'M-NIGHT-03.add-sheet.search');

      expect(find.text('Already a candidate'), findsOneWidget);
      await tapId(tester, 'M-NIGHT-03.add-sheet.add-${fallenLeaves['id']}');
      expect(sentTo(app, 'POST', '$nightPath/candidates'), isEmpty);
      await tapId(tester, 'M-NIGHT-03.add-sheet.add-2');
      expect(
        TestApp.body(sentTo(app, 'POST', '$nightPath/candidates').single),
        {'film': 2},
      );
    });

    testWidgets('a full list: Add a film says why it is off', (tester) async {
      await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': night(
          candidates: [
            for (var i = 0; i < 10; i++) candidate(film(100 + i, 'Film $i')),
          ],
        ),
      });

      await tester.scrollUntilVisible(
        byId('M-NIGHT-03.add-film'),
        200,
        scrollable: find.byType(Scrollable).first,
      );
      expect(
        find.text('The list is full (10 films). Votes decide from here.'),
        findsOneWidget,
      );
    });

    testWidgets('the creator cancels the night after confirming', (
      tester,
    ) async {
      final app = await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': night(mine: me(canManage: true, canReport: false)),
        'POST $nightPath/cancel': night(
          state: 'cancelled',
          cancelled: 'creator',
        ),
      });

      expect(byId('M-NIGHT-03.more'), findsNothing);
      await tapId(tester, 'M-NIGHT-03.cancel');
      expect(byId('M-NIGHT-03.cancel-dialog'), findsOneWidget);
      await tapId(tester, 'M-NIGHT-03.cancel-dialog.confirm');

      expect(sentTo(app, 'POST', '$nightPath/cancel'), hasLength(1));
      expect(byId('M-NIGHT-03.cancelled'), findsOneWidget);
      expect(find.text('Cancelled by deniz'), findsOneWidget);
    });

    testWidgets('a member who does not manage it can report it', (
      tester,
    ) async {
      await openAt(tester, Paths.night(nightId), {'GET $nightPath': night()});

      expect(byId('M-NIGHT-03.more'), findsOneWidget);
      expect(byId('M-NIGHT-03.cancel'), findsNothing);
    });

    testWidgets('a night I cannot see is not found', (tester) async {
      await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': apiError(404, 'not_found'),
      });

      expect(byId('M-NIGHT-03.not-found'), findsOneWidget);
    });

    testWidgets('signed out, a night link goes to Welcome', (tester) async {
      final app = await TestApp.pump(
        tester,
        handler: screeningsApi({'GET $nightPath': night()}),
      );
      await app.go(tester, Paths.night(nightId));

      expect(byId(ScreenIds.welcome), findsOneWidget);
      expect(app.to(nightPath), isEmpty);
    });

    testWidgets('a long title without spaces fits the phone', (tester) async {
      tester.view.physicalSize = const Size(360, 740);
      tester.view.devicePixelRatio = 1;
      addTearDown(tester.view.reset);
      await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': night(
          title: 'Averyveryverylongnightnamewithoutanyspacesatall',
        ),
      });

      expect(tester.takeException(), isNull);
      expect(
        findText('Averyveryverylongnightnamewithoutanyspacesatall'),
        findsOneWidget,
      );
    });
  });

  group('M-NIGHT-04 · Swipe voting', () {
    testWidgets('opens at the first film without my vote and votes', (
      tester,
    ) async {
      final app = await openAt(tester, Paths.nightVote(nightId), {
        'GET $nightPath': night(
          candidates: [
            candidate(fallenLeaves, myVote: true),
            candidate(perfectDays, source: 'added', addedBy: deniz),
          ],
        ),
        'PUT $nightPath/votes/${perfectDays['id']}': noContent(),
      });

      expect(byId(ScreenIds.swipeVoting), findsOneWidget);
      expect(find.text('CANDIDATE 2 OF 2'), findsOneWidget);
      expect(find.textContaining('1 of 3 voted'), findsOneWidget);
      await tapId(tester, 'M-NIGHT-04.card.yes');

      expect(
        TestApp.body(
          sentTo(app, 'PUT', '$nightPath/votes/${perfectDays['id']}').single,
        ),
        {'yes': true},
      );
      expect(byId('M-NIGHT-04.done'), findsOneWidget);
      expect(findText('You voted on every film'), findsOneWidget);
    });

    testWidgets('the app bar names the night (RR-085)', (tester) async {
      await openAt(tester, Paths.nightVote(nightId), {
        'GET $nightPath': night(),
      });
      expect(
        find.descendant(
          of: find.byType(SolarisAppBar),
          matching: findText('Friday Kaurismäki?'),
        ),
        findsOneWidget,
      );
    });

    testWidgets('Back returns to the night', (tester) async {
      await openAt(tester, Paths.nightVote(nightId), {
        'GET $nightPath': night(),
        'PUT $nightPath/votes/${fallenLeaves['id']}': noContent(),
      });

      expect(find.text('CANDIDATE 1 OF 3'), findsOneWidget);
      await tapId(tester, 'M-NIGHT-04.card.no');
      expect(find.text('CANDIDATE 2 OF 3'), findsOneWidget);
      await tapId(tester, 'M-NIGHT-04.back');
      expect(byId(ScreenIds.movieNight), findsOneWidget);
    });

    testWidgets('someone not taking part sees the night, not the cards', (
      tester,
    ) async {
      await openAt(tester, Paths.nightVote(nightId), {
        'GET $nightPath': night(mine: me(participant: false)),
      });

      expect(byId(ScreenIds.movieNight), findsOneWidget);
      expect(byId('M-NIGHT-04.card'), findsNothing);
    });
  });

  group('M-NIGHT-05, M-NIGHT-06, M-NIGHT-07 · result, countdown, live', () {
    final scheduled = night(
      state: 'scheduled',
      winner: fallenLeaves,
      deadline: inHours(-2),
      startsAt: inHours(21.5),
    );

    testWidgets('the winner and where to watch it', (tester) async {
      await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': scheduled,
        'GET /api/films/${fallenLeaves['id']}': filmPage(fallenLeaves),
      });

      expect(byId(ScreenIds.nightResult), findsOneWidget);
      expect(findText('Fallen Leaves'), findsOneWidget);
      expect(byId('M-NIGHT-05.platform-mubi'), findsOneWidget);
      expect(find.text('Add to calendar'), findsNothing);
      await tapId(tester, 'M-NIGHT-05.countdown');
      expect(byId(ScreenIds.nightCountdown), findsOneWidget);
      expect(byId('M-NIGHT-06.countdown'), findsOneWidget);
      // The night's title, not the label again (RR-085).
      expect(
        find.descendant(
          of: find.byType(SolarisAppBar),
          matching: findText('Friday Kaurismäki?'),
        ),
        findsOneWidget,
      );
    });

    testWidgets('someone who did not join is told why there is no Join', (
      tester,
    ) async {
      await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': night(
          state: 'scheduled',
          winner: fallenLeaves,
          deadline: inHours(-2),
          startsAt: inHours(21.5),
          mine: me(participant: false),
        ),
      });

      expect(byId('M-NIGHT-05.not-joined'), findsOneWidget);
      expect(byId('M-NIGHT-03.join'), findsNothing);
    });

    testWidgets('nobody said yes: the creator picks the film', (tester) async {
      final app = await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': Seq([
          night(
            state: 'awaiting_pick',
            deadline: inHours(-1),
            mine: me(canPick: true),
          ),
          scheduled,
        ]),
        'POST $nightPath/pick': noContent(),
        'GET /api/films/${fallenLeaves['id']}': filmPage(fallenLeaves),
        'GET /api/notifications': {
          'items': [
            {
              'id': 'n-pick',
              'kind': 'night_pick_needed',
              'text': 'Pick the film for your Movie Night',
              'actor': null,
              'parts': [
                {'text': 'Pick the film for your Movie Night', 'strong': false},
              ],
              'target_kind': 'night',
              'target_id': nightId,
              'room': roomId,
              'count': 1,
              'read': false,
              'time': inHours(-1),
            },
            {
              'id': 'n-other',
              'kind': 'night_pick_needed',
              'text': 'Pick the film for your Movie Night',
              'actor': null,
              'parts': [
                {'text': 'Pick the film for your Movie Night', 'strong': false},
              ],
              'target_kind': 'night',
              'target_id': 'another-night',
              'room': roomId,
              'count': 1,
              'read': false,
              'time': inHours(-1),
            },
          ],
          'page': 1,
          'has_more': false,
          'unread': 2,
        },
        'POST /api/notifications/n-pick/read': noContent(),
      });

      expect(byId(ScreenIds.nightResult), findsOneWidget);
      expect(findText('Pick the film'), findsOneWidget);
      await tapId(tester, 'M-NIGHT-05.pick-${perfectDays['id']}');
      expect(find.text('Pick Perfect Days'), findsOneWidget);
      await tapId(tester, 'M-NIGHT-05.pick-confirm');

      expect(TestApp.body(sentTo(app, 'POST', '$nightPath/pick').single), {
        'film': perfectDays['id'],
      });
      // The "Pick the film" notice is done with (RR-089).
      expect(
        sentTo(app, 'POST', '/api/notifications/n-pick/read'),
        hasLength(1),
      );
      expect(sentTo(app, 'POST', '/api/notifications/n-other/read'), isEmpty);
    });

    testWidgets('others wait for the creator', (tester) async {
      await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': night(state: 'awaiting_pick', deadline: inHours(-1)),
      });

      expect(
        find.text('Nobody said yes. deniz picks the film.'),
        findsOneWidget,
      );
      expect(byId('M-NIGHT-05.pick-confirm'), findsNothing);
    });

    testWidgets('a live night points to the room chat', (tester) async {
      await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': night(
          state: 'live',
          winner: fallenLeaves,
          startsAt: inHours(-0.2),
          endsAt: inHours(1.2),
        ),
        'GET /api/films/${fallenLeaves['id']}': filmPage(fallenLeaves),
      });

      expect(byId(ScreenIds.liveNight), findsOneWidget);
      expect(find.text('NOW PLAYING'), findsOneWidget);
      expect(byId('M-NIGHT-07.room'), findsOneWidget);
    });

    testWidgets('a live night for someone who did not join (RR-082)', (
      tester,
    ) async {
      await openAt(tester, Paths.night(nightId), {
        'GET $nightPath': night(
          state: 'live',
          winner: fallenLeaves,
          deadline: inHours(-2),
          startsAt: inHours(-0.2),
          endsAt: inHours(1.2),
          mine: me(participant: false),
        ),
        'GET /api/films/${fallenLeaves['id']}': filmPage(fallenLeaves),
      });

      expect(byId(ScreenIds.liveNight), findsOneWidget);
      expect(byId('M-NIGHT-07.not-joined'), findsOneWidget);
      expect(find.text("You didn't join this Movie Night"), findsOneWidget);
      final room = tester.widget<Button>(
        find.byWidgetPredicate((w) => w is Button && w.id == 'M-NIGHT-07.room'),
      );
      expect(room.variant, ButtonVariant.secondary);
      expect(room.label, 'Open the room');
    });
  });
}

/// A widget that gives screen readers [label].
Finder labelled(String label) => find.byWidgetPredicate(
  (widget) => widget is Semantics && widget.properties.label == label,
);
