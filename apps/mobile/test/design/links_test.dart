import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/design/design.dart';

import '../support/design.dart';

void main() {
  group('links push the target and are named for screen readers', () {
    testWidgets('FilmLink opens the film', (tester) async {
      await pumpWithRouter(
        tester,
        const FilmLink(
          filmId: 603,
          title: 'Past Lives',
          child: Text('Past Lives'),
        ),
      );
      expect(find.bySemanticsLabel('Open Past Lives'), findsOneWidget);
      await tester.tap(find.text('Past Lives'));
      await tester.pumpAndSettle();
      expect(find.text('pushed /film/603'), findsOneWidget);
    });

    testWidgets('PersonLink opens the person', (tester) async {
      await pumpWithRouter(
        tester,
        const PersonLink(
          personId: 7,
          name: 'Celine Song',
          child: Text('Celine Song'),
        ),
      );
      expect(find.bySemanticsLabel('Open Celine Song'), findsOneWidget);
      await tester.tap(find.text('Celine Song'));
      await tester.pumpAndSettle();
      expect(find.text('pushed /person/7'), findsOneWidget);
    });

    testWidgets("UserLink opens the user's cinema", (tester) async {
      await pumpWithRouter(
        tester,
        const UserLink(username: 'deniz', child: Text('Deniz')),
      );
      expect(find.bySemanticsLabel("Open @deniz's cinema"), findsOneWidget);
      await tester.tap(find.text('Deniz'));
      await tester.pumpAndSettle();
      expect(find.text('pushed /u/deniz'), findsOneWidget);
    });

    testWidgets('a back press returns from the pushed page', (tester) async {
      await pumpWithRouter(
        tester,
        const FilmLink(filmId: 1, title: 'Cure', child: Text('Cure')),
      );
      await tester.tap(find.text('Cure'));
      await tester.pumpAndSettle();
      await tester.binding.handlePopRoute();
      await tester.pumpAndSettle();
      expect(find.text('Cure'), findsOneWidget);
    });
  });

  group('C-POSTER-CARD', () {
    testWidgets('is always a link to the film, read as one phrase', (
      tester,
    ) async {
      await pumpWithRouter(
        tester,
        const PosterCard(
          id: 'M-HOME-01.for-you.603',
          filmId: 603,
          title: 'Past Lives',
          year: 2023,
          watched: true,
          myRating: 4.5,
        ),
      );
      expect(
        find.bySemanticsLabel('Past Lives, 2023, watched, rated 4.5'),
        findsOneWidget,
      );
      await tester.tap(byId('M-HOME-01.for-you.603'));
      await tester.pumpAndSettle();
      expect(find.text('pushed ${Paths.film(603)}'), findsOneWidget);
    });

    testWidgets('without a poster it shows the title on stripes', (
      tester,
    ) async {
      await pumpWithRouter(
        tester,
        const PosterCard(filmId: 1, title: 'Kırık Ayna', size: PosterSize.l),
      );
      expect(findText('Kırık Ayna'), findsWidgets);
    });

    testWidgets('long press runs the menu, not the link', (tester) async {
      var menus = 0;
      await pumpWithRouter(
        tester,
        PosterCard(
          id: 'C-POSTER-CARD.1',
          filmId: 1,
          title: 'Cure',
          onLongPress: () => menus++,
        ),
      );
      await tester.longPress(byId('C-POSTER-CARD.1'));
      await tester.pumpAndSettle();
      expect(menus, 1);
      expect(find.textContaining('pushed'), findsNothing);
    });
  });

  testWidgets('a ticket with an event opens the event', (tester) async {
    await pumpWithRouter(
      tester,
      const SizedBox(
        width: 360,
        child: TicketCard(
          id: 'C-TICKET-CARD.e1',
          eventId: 'e1',
          eyebrow: 'Film Event · Tomorrow',
          title: 'Kairo · 4K',
          venue: 'Kadıköy Sineması',
          weekday: 'Sun',
          day: '15',
          time: '21:00',
        ),
      ),
    );
    await tester.tap(byId('C-TICKET-CARD.e1'));
    await tester.pumpAndSettle();
    expect(find.text('pushed /film-events/e1'), findsOneWidget);
  });

  testWidgets('a user chip opens the cinema and says who it is', (
    tester,
  ) async {
    await pumpWithRouter(
      tester,
      const UserChip(
        username: 'kadikoyfilm',
        displayName: 'Kadıköy Film Club',
        verified: true,
        matchPercent: 81,
      ),
    );
    await tester.tap(find.text('Kadıköy Film Club'));
    await tester.pumpAndSettle();
    expect(find.text('pushed /u/kadikoyfilm'), findsOneWidget);
  });
}
