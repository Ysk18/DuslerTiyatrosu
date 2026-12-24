import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';

import '../../support/app.dart';
import '../../support/safety.dart';
import 'fixtures.dart';

/// #451: the Movie Night buttons that lead to the room or to the night keep a way back. When the
/// screen is already below, the button goes back to it; otherwise it is pushed, so Back returns
/// here. None of them leaves a screen alone on the stack (no Back, system back closes the app).
void main() {
  final nightPath = '/api/movie-nights/$nightId';
  final voted = night(candidates: [candidate(fallenLeaves, myVote: true)]);
  final scheduled = night(
    state: 'scheduled',
    winner: fallenLeaves,
    deadline: inHours(-2),
    startsAt: inHours(21.5),
  );
  Map<String, Object?> live({bool participant = true}) => night(
    state: 'live',
    winner: fallenLeaves,
    deadline: inHours(-2),
    startsAt: inHours(-0.2),
    endsAt: inHours(1.2),
    mine: me(participant: participant),
  );

  GoRouter routerOf(WidgetTester tester) =>
      GoRouter.of(tester.element(find.byType(Scaffold).last));

  /// Pushes [locations] in turn, as taps on the app's links do.
  Future<void> push(WidgetTester tester, List<String> locations) async {
    for (final location in locations) {
      unawaited(routerOf(tester).push<void>(location));
      await tester.pumpAndSettle();
    }
  }

  /// The locations on the stack, bottom first.
  List<String> stack(WidgetTester tester) =>
      routerOf(tester).routerDelegate.currentConfiguration.matches
          .map((m) => m.matchedLocation)
          .toList();

  /// Taps Back in the app bar of the screen on top.
  Future<void> back(WidgetTester tester) async {
    final navigator = tester.state<NavigatorState>(
      find.byType(Navigator).first,
    );
    expect(navigator.canPop(), isTrue, reason: 'the screen has a way back');
    navigator.pop();
    await tester.pumpAndSettle();
  }

  group('M-NIGHT-04 · all voted', () {
    testWidgets('Back to the room goes back to the room below', (tester) async {
      await openAt(tester, Paths.rooms, {'GET $nightPath': voted});
      await push(tester, [
        Paths.room(roomId),
        Paths.night(nightId),
        Paths.nightVote(nightId),
      ]);
      expect(byId('M-NIGHT-04.done'), findsOneWidget);

      await tapId(tester, 'M-NIGHT-04.room');

      expect(byId(ScreenIds.room), findsOneWidget);
      expect(stack(tester).last, Paths.room(roomId));
      expect(
        stack(tester).where((l) => l == Paths.room(roomId)),
        hasLength(1),
        reason: 'not a second copy of the room',
      );
      await back(tester);
      expect(byId(ScreenIds.rooms), findsOneWidget);
    });

    testWidgets('Back to the room opens the room above when it is not below', (
      tester,
    ) async {
      await openAt(tester, Paths.home, {'GET $nightPath': voted});
      await push(tester, [Paths.nightVote(nightId)]);

      await tapId(tester, 'M-NIGHT-04.room');

      expect(byId(ScreenIds.room), findsOneWidget);
      await back(tester);
      expect(byId('M-NIGHT-04.done'), findsOneWidget);
    });

    testWidgets('See the candidates goes back to the night below', (
      tester,
    ) async {
      await openAt(tester, Paths.rooms, {'GET $nightPath': voted});
      await push(tester, [Paths.night(nightId), Paths.nightVote(nightId)]);

      await tapId(tester, 'M-NIGHT-04.candidates');

      expect(byId(ScreenIds.movieNight), findsOneWidget);
      expect(stack(tester).last, Paths.night(nightId));
      await back(tester);
      expect(byId(ScreenIds.rooms), findsOneWidget);
    });

    testWidgets(
      'See the candidates opens the night above when it is not below',
      (tester) async {
        await openAt(tester, Paths.home, {'GET $nightPath': voted});
        await push(tester, [Paths.nightVote(nightId)]);

        await tapId(tester, 'M-NIGHT-04.candidates');

        expect(byId(ScreenIds.movieNight), findsOneWidget);
        await back(tester);
        expect(byId('M-NIGHT-04.done'), findsOneWidget);
      },
    );
  });

  group('M-NIGHT-05 · result', () {
    testWidgets('Open the room keeps a way back to the result', (tester) async {
      await openAt(tester, Paths.home, {
        'GET $nightPath': scheduled,
        'GET /api/films/${fallenLeaves['id']}': filmPage(fallenLeaves),
      });
      await push(tester, [Paths.night(nightId)]);
      expect(byId(ScreenIds.nightResult), findsOneWidget);

      await tapId(tester, 'M-NIGHT-05.room');

      expect(byId(ScreenIds.room), findsOneWidget);
      await back(tester);
      expect(byId(ScreenIds.nightResult), findsOneWidget);
    });

    testWidgets('Open the room goes back to the room below', (tester) async {
      await openAt(tester, Paths.rooms, {
        'GET $nightPath': scheduled,
        'GET /api/films/${fallenLeaves['id']}': filmPage(fallenLeaves),
      });
      await push(tester, [Paths.room(roomId), Paths.night(nightId)]);

      await tapId(tester, 'M-NIGHT-05.room');

      expect(byId(ScreenIds.room), findsOneWidget);
      expect(stack(tester).last, Paths.room(roomId));
      await back(tester);
      expect(byId(ScreenIds.rooms), findsOneWidget);
    });
  });

  group('M-NIGHT-07 · live', () {
    for (final participant in [true, false]) {
      testWidgets(
        '${participant ? 'Join the night' : 'Open the room'} keeps a way back',
        (tester) async {
          await openAt(tester, Paths.home, {
            'GET $nightPath': live(participant: participant),
            'GET /api/films/${fallenLeaves['id']}': filmPage(fallenLeaves),
          });
          await push(tester, [Paths.night(nightId)]);
          expect(byId(ScreenIds.liveNight), findsOneWidget);

          await tapId(tester, 'M-NIGHT-07.room');

          expect(byId(ScreenIds.room), findsOneWidget);
          await back(tester);
          expect(byId(ScreenIds.liveNight), findsOneWidget);
        },
      );
    }
  });
}
