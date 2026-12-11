import 'package:flutter/material.dart' show Icons;
import 'package:flutter_test/flutter_test.dart';

import 'harness.dart';

const event = 'GET /api/film-events/e-atlas';

Future<FakeApi> open(
  WidgetTester tester,
  Map<String, List<ResponseBody Function()>> routes, {
  DateTime? now,
}) async {
  final api = FakeApi(routes);
  await pumpAt(tester, '/film-events/e-atlas', api, now: now ?? eventNow);
  return api;
}

void main() {
  testWidgets('an event the viewer may not see is not available', (
    tester,
  ) async {
    await open(tester, {});

    expect(find.text('This Film Event is not available.'), findsOneWidget);
  });

  testWidgets(
    'shows the film, the venue, the links and who is going (M-EVENT-02)',
    (tester) async {
      await open(tester, {
        event: [ok(festivalEvent())],
      });

      expect(byId('M-EVENT-02'), findsOneWidget);
      expect(find.text('Winter Sleep'), findsWidgets);
      expect(find.text('Atlas 1948'), findsOneWidget);
      expect(find.text('İstiklal Cd. 131, Beyoğlu'), findsOneWidget);
      expect(find.text('Meet at the entrance.'), findsOneWidget);
      expect(find.text('3 going'), findsOneWidget);
      expect(find.byIcon(Icons.verified), findsOneWidget);
      expect(byId('M-EVENT-02.ticket-link'), findsOneWidget);
      expect(byId('M-EVENT-02.festival-link'), findsOneWidget);
      expect(byId('M-EVENT-02.ticket'), findsOneWidget);
    },
  );

  testWidgets('a member says they are going, then marks a ticket', (
    tester,
  ) async {
    final api = await open(tester, {
      event: [
        ok(festivalEvent(going: false, hasTicket: false, canManage: false)),
        ok(festivalEvent(hasTicket: false, canManage: false)),
        ok(festivalEvent(canManage: false)),
      ],
      'PUT /api/film-events/e-atlas/participation': [noContent()],
      'PUT /api/film-events/e-atlas/ticket': [noContent()],
    });

    expect(byId('M-EVENT-02.ticket'), findsNothing);
    await tapIn(tester, 'M-EVENT-02.going');
    await tester.pumpAndSettle();
    await tapIn(tester, 'M-EVENT-02.ticket');
    await tester.pumpAndSettle();

    expect(
      api.calls,
      containsAll([
        'PUT /api/film-events/e-atlas/participation',
        'PUT /api/film-events/e-atlas/ticket',
      ]),
    );
  });

  testWidgets('the creator cancels after confirming', (tester) async {
    final api = await open(tester, {
      event: [ok(festivalEvent())],
      'POST /api/film-events/e-atlas/cancel': [
        ok(festivalEvent(cancelled: 'creator')),
      ],
    });

    await tapIn(tester, 'M-EVENT-02.cancel');
    await tester.pumpAndSettle();
    expect(
      find.text('Participants will be told, and ticket cards are removed.'),
      findsOneWidget,
    );
    await tester.tap(byId('M-EVENT-02.cancel-dialog.confirm'));
    await tester.pumpAndSettle();

    expect(api.calls, contains('POST /api/film-events/e-atlas/cancel'));
    expect(find.text('This event was cancelled.'), findsOneWidget);
  });

  testWidgets('a started event can no longer be joined or changed', (
    tester,
  ) async {
    await open(tester, {
      event: [ok(festivalEvent(going: false, hasTicket: false))],
    }, now: DateTime.utc(2026, 12, 12, 18));

    expect(find.text('This event has started.'), findsOneWidget);
    expect(byId('M-EVENT-02.going'), findsNothing);
    expect(byId('M-EVENT-02.cancel'), findsNothing);
  });

  testWidgets(
    'a member reports it from the ⋯ menu; who manages it has no menu (FR-02.8)',
    (tester) async {
      await open(tester, {
        event: [
          ok(festivalEvent(canManage: false, canReport: true)),
          ok(festivalEvent()),
        ],
      });

      await tester.tap(byId('M-EVENT-02.more'));
      await tester.pumpAndSettle();
      expect(find.text('Report Film Event'), findsOneWidget);
      expect(
        byId('M-EVENT-02.more.block'),
        findsNothing,
        reason: 'Report only',
      );
      await tester.tap(byId('M-EVENT-02.more.report'));
      await tester.pumpAndSettle();
      expect(byId('M-SAFETY-02'), findsOneWidget);
    },
  );

  testWidgets('the creator or a room moderator sees no Report', (tester) async {
    await open(tester, {
      event: [ok(festivalEvent())],
    });

    expect(byId('M-EVENT-02.more'), findsNothing);
  });

  testWidgets('the creator sees no Report once the event is cancelled', (
    tester,
  ) async {
    // #211 review: `can_manage` is false on a cancelled event, but it is still the creator's own.
    await open(tester, {
      event: [ok(festivalEvent(cancelled: 'creator', canManage: false))],
    });

    expect(byId('M-EVENT-02.more'), findsNothing);
  });

  testWidgets(
    'reloads when the room says this event changed (J3), not for another event',
    (tester) async {
      final live = await FakeLive.start();
      final moved = {...festivalEvent(), 'venue_name': 'Kadıköy Sineması'};
      final api = FakeApi({
        event: [ok(festivalEvent()), ok(festivalEvent()), ok(moved)],
      });
      int loads() => api.calls.where((call) => call == event).length;

      await pumpAt(
        tester,
        '/film-events/e-atlas',
        api,
        now: eventNow,
        live: live.connection,
      );
      await settle(tester);
      expect(loads(), 2);

      live.say('screenings.event_updated', 'e-other');
      live.say('screenings.night_updated', 'e-atlas');
      await settle(tester);
      expect(loads(), 2);

      live.say('screenings.event_updated', 'e-atlas');
      await settle(tester);
      expect(find.text('Kadıköy Sineması'), findsOneWidget);
      await live.close(tester);
    },
  );
}
