import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart' as api;
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/design/design.dart' show Button;
import 'package:solaris/features/screenings/cards.dart';
import 'package:solaris/features/screenings/new_plan_sheet.dart';

import '../../support/app.dart';
import '../../support/design.dart' show pumpWithRouter;
import '../../support/safety.dart';
import 'fixtures.dart';

void main() {
  final eventPath = '/api/film-events/$eventId';

  group('M-EVENT-02 · Film Event', () {
    testWidgets('the film, date, venue, links, note and who is going', (
      tester,
    ) async {
      await openAt(tester, Paths.event(eventId), {'GET $eventPath': event()});

      expect(byId(ScreenIds.filmEvent), findsOneWidget);
      expect(findText('About Dry Grasses'), findsOneWidget);
      expect(find.text('Kadıköy Sineması'), findsOneWidget);
      expect(byId('M-EVENT-02.ticket-link'), findsOneWidget);
      expect(byId('M-EVENT-02.festival-link'), findsOneWidget);
      expect(
        find.text('Q&A with the translator after the film.'),
        findsOneWidget,
      );
      expect(find.text('deniz and selin are going'), findsOneWidget);
      expect(find.text('Add to calendar'), findsNothing);
      expect(byId('M-EVENT-02.going'), findsOneWidget);
    });

    testWidgets('Going, I have a ticket, then Leave', (tester) async {
      final app = await openAt(tester, Paths.event(eventId), {
        'GET $eventPath': Seq([
          event(),
          event(mine: attendance(going: true), going: [ece, deniz, selin]),
          event(
            mine: attendance(going: true, ticket: true),
            going: [ece, deniz, selin],
          ),
          event(),
        ]),
        'PUT $eventPath/participation': noContent(),
        'PUT $eventPath/ticket': noContent(),
        'DELETE $eventPath/participation': noContent(),
      });

      await tapId(tester, 'M-EVENT-02.going');
      expect(byId('M-EVENT-02.ticket'), findsOneWidget);
      expect(byId('M-EVENT-02.not-going'), findsOneWidget);
      await tapId(tester, 'M-EVENT-02.ticket');
      expect(find.text('Ticket card added to Home'), findsOneWidget);
      await tapId(tester, 'M-EVENT-02.not-going');

      expect(sentTo(app, 'PUT', '$eventPath/participation'), hasLength(1));
      expect(sentTo(app, 'PUT', '$eventPath/ticket'), hasLength(1));
      expect(sentTo(app, 'DELETE', '$eventPath/participation'), hasLength(1));
      expect(byId('M-EVENT-02.going'), findsOneWidget);
    });

    testWidgets('the creator cancels after confirming', (tester) async {
      final app = await openAt(tester, Paths.event(eventId), {
        'GET $eventPath': event(
          mine: attendance(going: true, canManage: true, canReport: false),
        ),
        'POST $eventPath/cancel': event(cancelled: 'creator'),
      });

      await tapId(tester, 'M-EVENT-02.cancel');
      expect(byId('M-EVENT-02.cancel-dialog'), findsOneWidget);
      await tapId(tester, 'M-EVENT-02.cancel-dialog.confirm');

      expect(sentTo(app, 'POST', '$eventPath/cancel'), hasLength(1));
      expect(byId('M-EVENT-02.cancelled'), findsOneWidget);
      expect(find.text('This event was cancelled.'), findsOneWidget);
      expect(byId('M-EVENT-02.going'), findsNothing);
    });

    testWidgets(
      'a room moderator edits the time with the texts read-only (#440, SR-24)',
      (tester) async {
        final app = await openAt(tester, Paths.event(eventId), {
          'GET $eventPath': event(
            mine: attendance(going: true, canManage: true),
          ),
          'PATCH $eventPath': event(),
        });

        await tapId(tester, 'M-EVENT-02.edit');
        const sheet = 'M-EVENT-02.edit-sheet';
        expect(byId('$sheet.creator-only'), findsOneWidget);
        expect(
          find.text(
            'Only the creator can change the venue, the links and the note.',
          ),
          findsOneWidget,
        );
        for (final field in [
          'venue-name',
          'venue-address',
          'ticket-url',
          'festival-url',
          'note',
        ]) {
          expect(
            readOnlyIn('$sheet.$field'),
            isTrue,
            reason: '$field is read-only',
          );
        }
        await tapId(tester, '$sheet.save');

        final body = TestApp.body(sentTo(app, 'PATCH', eventPath).single);
        expect(body['venue_name'], 'Kadıköy Sineması');
      },
    );

    testWidgets('the creator edits every field', (tester) async {
      await openAt(tester, Paths.event(eventId), {
        'GET $eventPath': event(
          mine: attendance(
            going: true,
            canManage: true,
            canEditTexts: true,
            canReport: false,
          ),
        ),
      });

      await tapId(tester, 'M-EVENT-02.edit');
      const sheet = 'M-EVENT-02.edit-sheet';
      expect(byId('$sheet.creator-only'), findsNothing);
      expect(readOnlyIn('$sheet.venue-name'), isFalse);
    });

    testWidgets('the one who cancelled reads "You cancelled it." (RR-084)', (
      tester,
    ) async {
      final mine = {
        'id': '0193a5d2-0000-7000-8000-000000000001',
        'username': 'ece',
        'verified': false,
      };
      await openAt(tester, Paths.event(eventId), {
        'GET $eventPath': {
          ...event(cancelled: 'creator'),
          'created_by': mine,
          'created_by_name': 'ece',
        },
      });
      expect(find.text('You cancelled it.'), findsOneWidget);
    });

    testWidgets('an event that started cannot be joined', (tester) async {
      await openAt(tester, Paths.event(eventId), {
        'GET $eventPath': event(startsAt: inHours(-1)),
      });

      expect(find.text('This event has started.'), findsWidgets);
    });

    testWidgets('an event I cannot see is not found', (tester) async {
      await openAt(tester, Paths.event(eventId), {
        'GET $eventPath': apiError(404, 'not_found'),
      });

      expect(byId('M-EVENT-02.not-found'), findsOneWidget);
    });

    testWidgets('a long venue without spaces fits the phone', (tester) async {
      tester.view.physicalSize = const Size(360, 740);
      tester.view.devicePixelRatio = 1;
      addTearDown(tester.view.reset);
      await openAt(tester, Paths.event(eventId), {
        'GET $eventPath': event(
          venueName: 'Kadıköysinemasıhallonewithaverylongnamewithoutspaces',
        ),
      });

      expect(tester.takeException(), isNull);
    });
  });

  group('M-NIGHT-01, M-NIGHT-08, M-EVENT-03 · the room\'s pieces', () {
    testWidgets('the New… sheet offers both in a room, a night for two', (
      tester,
    ) async {
      await openAt(tester, Paths.home, {});
      final context = screenContext(tester);

      unawaited(showNewPlanSheet(context, roomId: roomId, direct: false));
      await tester.pumpAndSettle();
      expect(byId(ScreenIds.newPlan), findsOneWidget);
      expect(byId('M-NIGHT-01.new-movie-night'), findsOneWidget);
      expect(byId('M-NIGHT-01.new-film-event'), findsOneWidget);
      await tapId(tester, 'M-NIGHT-01.new-movie-night');
      expect(byId(ScreenIds.createNight), findsOneWidget);
    });

    testWidgets('in a private conversation only a Movie Night', (tester) async {
      await openAt(tester, Paths.home, {});

      unawaited(
        showNewPlanSheet(screenContext(tester), roomId: roomId, direct: true),
      );
      await tester.pumpAndSettle();
      expect(byId('M-NIGHT-01.new-movie-night'), findsOneWidget);
      expect(byId('M-NIGHT-01.new-film-event'), findsNothing);
    });

    testWidgets('the night card: Vote for a participant, Join otherwise', (
      tester,
    ) async {
      var joined = 0;
      await pumpWithRouter(
        tester,
        SingleChildScrollView(
          child: Column(
            children: [
              MovieNightCard(
                night: api.MovieNight.fromJson(night()),
                onJoin: () async => joined++,
              ),
              MovieNightCard(
                night: api.MovieNight.fromJson(
                  night(id: 'n-2', mine: me(participant: false)),
                ),
                onJoin: () async => joined++,
              ),
            ],
          ),
        ),
      );

      expect(byId('M-NIGHT-08.$nightId'), findsOneWidget);
      expect(byId('M-NIGHT-08.$nightId.vote'), findsOneWidget);
      await tapId(tester, 'M-NIGHT-08.n-2.join');
      expect(joined, 1);
    });

    testWidgets('the event card: Going, then the ticket; cancelled says who', (
      tester,
    ) async {
      var going = 0;
      await pumpWithRouter(
        tester,
        SingleChildScrollView(
          child: Column(
            children: [
              FilmEventCard(
                event: api.FilmEvent.fromJson(event()),
                onGoing: () async => going++,
              ),
              FilmEventCard(
                event: api.FilmEvent.fromJson(
                  event(id: 'e-2', cancelled: 'creator'),
                ),
                onGoing: () async => going++,
              ),
            ],
          ),
        ),
      );

      await tapId(tester, 'M-EVENT-03.$eventId.going');
      expect(going, 1);
      expect(find.text('Cancelled by deniz'), findsOneWidget);
      expect(byId('M-EVENT-03.e-2.going'), findsNothing);
    });

    testWidgets(
      'the event card when I am going: I have a ticket and Leave (RR-025)',
      (tester) async {
        final calls = <String>[];
        await pumpWithRouter(
          tester,
          SingleChildScrollView(
            child: FilmEventCard(
              event: api.FilmEvent.fromJson(
                event(mine: attendance(going: true)),
              ),
              onLeave: () async => calls.add('leave'),
              onTicket: (ticket) async => calls.add('ticket $ticket'),
            ),
          ),
        );

        expect(find.text("FILM EVENT · YOU'RE GOING"), findsOneWidget);
        expect(byId('M-EVENT-03.$eventId.going'), findsNothing);
        await tapId(tester, 'M-EVENT-03.$eventId.ticket');
        await tapId(tester, 'M-EVENT-03.$eventId.leave');
        expect(calls, ['ticket true', 'leave']);
      },
    );

    testWidgets(
      'a decided night tells someone who did not join that joining closed (RR-025)',
      (tester) async {
        await pumpWithRouter(
          tester,
          SingleChildScrollView(
            child: MovieNightCard(
              night: api.MovieNight.fromJson(
                night(
                  state: 'scheduled',
                  deadline: inHours(-2),
                  startsAt: inHours(20),
                  winner: fallenLeaves,
                  mine: me(participant: false),
                ),
              ),
            ),
          ),
        );

        expect(
          find.textContaining('Joining closed with the vote on'),
          findsOneWidget,
        );
        final join = tester.widget<Button>(
          find.byWidgetPredicate(
            (w) => w is Button && w.id == 'M-NIGHT-08.$nightId.join',
          ),
        );
        expect(join.onPressed, isNull);
      },
    );
  });
}

/// Whether the text field with the test id [id] is read-only.
bool readOnlyIn(String id) => find
    .descendant(of: byId(id), matching: find.byType(EditableText))
    .evaluate()
    .map((element) => (element.widget as EditableText).readOnly)
    .single;
