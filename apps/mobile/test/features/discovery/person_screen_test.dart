import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';

import '../../support/app.dart';
import 'fixtures.dart';

void main() {
  testWidgets('M-PERSON-01 shows the person, the bio and the films by role', (
    tester,
  ) async {
    await openAt(
      tester,
      Paths.person(525),
      (r) => {'GET /api/people/525': personPage()},
    );
    expect(byId(ScreenIds.person), findsOneWidget);
    expect(byId('M-PERSON-01.name'), findsOneWidget);
    expect(findText('Christopher Nolan'), findsOneWidget);
    expect(find.textContaining('Born 30 Jul 1970'), findsOneWidget);
    expect(byId('M-PERSON-01.directed.27205'), findsOneWidget);
    expect(byId('M-PERSON-01.directed.157336'), findsOneWidget);
    await tester.scrollUntilVisible(
      byId('M-PERSON-01.attribution'),
      300,
      scrollable: vertical,
    );
    expect(byId('M-PERSON-01.acted.27205'), findsOneWidget);
  });

  testWidgets('a film row opens the film page', (tester) async {
    await openAt(
      tester,
      Paths.person(525),
      (r) => {
        'GET /api/people/525': personPage(),
        'GET /api/films/157336': filmPage(id: 157336, title: 'Interstellar'),
      },
    );
    await tester.tap(byId('M-PERSON-01.directed.157336'));
    await tester.pumpAndSettle();
    expect(byId(ScreenIds.film), findsOneWidget);
  });

  testWidgets('without a biography it says so', (tester) async {
    await openAt(
      tester,
      Paths.person(525),
      (r) => {'GET /api/people/525': personPage(biography: '')},
    );
    expect(find.text('No biography yet.'), findsOneWidget);
  });

  testWidgets('an unknown person shows Nothing here', (tester) async {
    await openAt(tester, Paths.person(525), (r) => {});
    expect(byId(ScreenIds.notFound), findsOneWidget);
  });

  group('backend gaps contract', () {
    testWidgets(
      'known for comes first, watched marks and "You\'ve watched 1 of 2 films" (BG-CAT-06, BG-PROF-09)',
      (tester) async {
        final app = await openAt(
          tester,
          Paths.person(525),
          (r) => {
            'GET /api/people/525': {
              ...personPage(),
              'known_for_department': 'Acting',
            },
            'GET /api/profiles/me/films': {
              'films': [
                {
                  'film_id': 27205,
                  'rating': 4.5,
                  'on_watchlist': false,
                  'viewings': 1,
                  'watched': true,
                },
                {
                  'film_id': 157336,
                  'rating': null,
                  'on_watchlist': true,
                  'viewings': 0,
                  'watched': false,
                },
              ],
            },
          },
        );
        // Known for Acting: Actor before Director.
        final actor = tester.getTopLeft(find.text('ACTOR')).dx;
        final director = tester.getTopLeft(find.text('DIRECTOR')).dx;
        expect(actor, lessThan(director));

        expect(
          app.to('/api/profiles/me/films').single.queryParameters['ids'],
          '27205,157336',
        );
        expect(byId('M-PERSON-01.watched-count'), findsOneWidget);
        expect(find.text("You've watched 1 of 2 films"), findsOneWidget);
        expect(byId('M-PERSON-01.directed.27205.watched'), findsOneWidget);
        expect(byId('M-PERSON-01.directed.157336.watched'), findsNothing);
      },
    );

    testWidgets('without watched films there is no count line', (tester) async {
      await openAt(
        tester,
        Paths.person(525),
        (r) => {'GET /api/people/525': personPage()},
      );
      expect(byId('M-PERSON-01.watched-count'), findsNothing);
      expect(find.text('DIRECTOR'), findsOneWidget);
    });
  });
}
