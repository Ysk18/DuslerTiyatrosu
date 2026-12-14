import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/features/screenings/ticket_cards.dart';

import 'harness.dart';

const tickets = 'GET /api/film-events/tickets';

/// [festivalEvent] as another event: `id`, starting at `startsAt`.
Map<String, Object?> eventAt(String id, String startsAt) => {
  ...festivalEvent(),
  'id': id,
  'starts_at': startsAt,
};

Future<FakeApi> open(
  WidgetTester tester,
  Map<String, List<ResponseBody Function()>> routes,
) async {
  final api = FakeApi(routes);
  await pumpAt(tester, '/', api, now: eventNow, home: const TicketCards());
  return api;
}

void main() {
  testWidgets(
    'shows the ticket cards, soonest first, until the end of the event day (C-TICKET-CARD)',
    (tester) async {
      await open(tester, {
        tickets: [
          ok([
            eventAt('e-atlas', '2026-12-12T17:30:00Z'),
            eventAt('e-tonight', '2026-12-01T19:00:00Z'),
            eventAt('e-yesterday', '2026-11-30T19:00:00Z'),
          ]),
        ],
      });

      expect(find.text('Tickets'), findsOneWidget);
      final tonight = byId('C-TICKET-CARD.e-tonight');
      final later = byId('C-TICKET-CARD.e-atlas');
      expect(tonight, findsOneWidget);
      expect(later, findsOneWidget);
      expect(byId('C-TICKET-CARD.e-yesterday'), findsNothing);
      expect(
        tester.getTopLeft(tonight).dy,
        lessThan(tester.getTopLeft(later).dy),
        reason: 'soonest first',
      );
      expect(
        find.descendant(of: tonight, matching: find.text('Today')),
        findsOneWidget,
      );
      expect(
        find.descendant(of: later, matching: find.text('Today')),
        findsNothing,
      );
      expect(
        find.descendant(
          of: later,
          matching: find.text('Atlas 1948, İstiklal Cd. 131, Beyoğlu'),
        ),
        findsOneWidget,
      );
      expect(byId('C-TICKET-CARD.e-atlas.ticket-link'), findsOneWidget);
    },
  );

  testWidgets('a card opens its Film Event', (tester) async {
    await open(tester, {
      tickets: [
        ok([festivalEvent()]),
      ],
      'GET /api/film-events/e-atlas': [ok(festivalEvent())],
    });

    await tester.tap(byId('C-TICKET-CARD.e-atlas'));
    await settle(tester);

    expect(byId('M-EVENT-02'), findsOneWidget);
  });

  testWidgets('shows nothing without tickets or when they cannot be read', (
    tester,
  ) async {
    await open(tester, {
      tickets: [ok(<Object>[])],
    });
    expect(find.text('Tickets'), findsNothing);

    await open(tester, {
      tickets: [refused(500, 'internal', 'internal server error')],
    });
    expect(find.text('Tickets'), findsNothing);
  });
}
