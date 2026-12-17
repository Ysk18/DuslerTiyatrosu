import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:solaris/app/paths.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/features/screenings/data.dart';

import '../../support/app.dart';
import '../../support/safety.dart';
import 'fixtures.dart';

void main() {
  group('M-NIGHT-02 · Create Movie Night', () {
    testWidgets('names the room and starts with the default times', (
      tester,
    ) async {
      await openAt(tester, Paths.newNight(roomId), {});

      expect(byId(ScreenIds.createNight), findsOneWidget);
      expect(find.text('Slow Cinema Club'), findsOneWidget);
      final start = defaultStart(DateTime.now());
      expect(
        find.descendant(
          of: byId('M-NIGHT-02.starts'),
          matching: find.text(dayLabel(start)),
        ),
        findsOneWidget,
      );
      expect(
        find.descendant(
          of: byId('M-NIGHT-02.deadline-time'),
          matching: find.text('23:00'),
        ),
        findsOneWidget,
      );
      expect(find.textContaining('Your time zone:'), findsNWidgets(2));
      expect(byId('M-NIGHT-02.programme'), findsOneWidget);
    });

    testWidgets('leaving with a typed title asks first (UI-184)', (
      tester,
    ) async {
      // Pushed over another screen, as from the room.
      await openAt(tester, Paths.rooms, {});
      await pushTo(tester, Paths.newNight(roomId));
      await tester.enterText(byId('M-NIGHT-02.title'), 'Noir Friday');
      await tester.pump();
      await tester.binding.handlePopRoute();
      await tester.pumpAndSettle();
      expect(byId('M-NIGHT-02.discard'), findsOneWidget);
      await tapId(tester, 'M-NIGHT-02.discard.keep-editing');
      expect(byId(ScreenIds.createNight), findsOneWidget);
      expect(find.text('Noir Friday'), findsOneWidget);
    });

    testWidgets('Create sends the night and opens it', (tester) async {
      final app = await openAt(tester, Paths.newNight(roomId), {
        'POST /api/movie-nights': json(201, night()),
        'GET /api/movie-nights/$nightId': night(),
      });

      await tester.enterText(
        byId('M-NIGHT-02.title'),
        '  Friday Kaurismäki?  ',
      );
      await tapId(tester, 'M-NIGHT-02.create');

      final body = TestApp.body(
        sentTo(app, 'POST', '/api/movie-nights').single,
      );
      expect(body['room'], roomId);
      expect(body['title'], 'Friday Kaurismäki?');
      final start = DateTime.parse(body['starts_at']! as String);
      final deadline = DateTime.parse(body['voting_deadline']! as String);
      expect(deadline.isBefore(start), isTrue);
      expect(byId(ScreenIds.movieNight), findsOneWidget);
    });

    testWidgets('a refused deadline says so under the deadline', (
      tester,
    ) async {
      await openAt(tester, Paths.newNight(roomId), {
        'POST /api/movie-nights': apiError(
          422,
          'validation',
          'The voting deadline must be before the start.',
        ),
      });

      await tapId(tester, 'M-NIGHT-02.create');

      expect(byId('M-NIGHT-02.deadline-error'), findsOneWidget);
      expect(
        find.text('Voting has to close before the night starts.'),
        findsOneWidget,
      );
    });

    testWidgets('for two it names the other person', (tester) async {
      await openAt(tester, Paths.newNight(roomId), {
        'GET /api/rooms/$roomId': room(kind: 'direct'),
        'GET /api/rooms/$roomId/members': [
          {'user': ece, 'role': 'member', 'joined_at': '2026-09-02T10:00:00Z'},
          {
            'user': deniz,
            'role': 'member',
            'joined_at': '2026-09-02T10:00:00Z',
          },
        ],
      });

      expect(find.text('With deniz'), findsOneWidget);
      expect(
        find.text('Only you and deniz can see and join this Movie Night.'),
        findsOneWidget,
      );
    });

    testWidgets('a room I cannot see is not found, never a form', (
      tester,
    ) async {
      await openAt(tester, Paths.newNight(roomId), {
        'GET /api/rooms/$roomId': apiError(404, 'not_found'),
      });

      expect(byId('M-NIGHT-02.not-found'), findsOneWidget);
      expect(byId('M-NIGHT-02.create'), findsNothing);
    });
  });

  group('M-EVENT-01 · Create Film Event', () {
    Map<String, Object?> search() => {
      'GET /api/films': {
        'films': [
          {
            'id': 1001,
            'title': 'About Dry Grasses',
            'original_title': 'Kuru Otlar Üstüne',
            'genres': ['Drama'],
            'poster_path': null,
            'release_year': 2023,
            'directors': <Object?>[],
          },
        ],
        'page': 1,
        'has_more': false,
        'total': 1,
      },
    };

    Future<void> chooseFilm(WidgetTester tester) async {
      await tapId(tester, 'M-EVENT-01.film');
      await tester.enterText(byId('M-EVENT-01.film-sheet.query'), 'dry');
      await tapId(tester, 'M-EVENT-01.film-sheet.search');
      await tapId(tester, 'M-EVENT-01.film-sheet.result-1001');
    }

    testWidgets('choose a film, fill the screening and create it', (
      tester,
    ) async {
      final app = await openAt(tester, Paths.newEvent(roomId), {
        ...search(),
        'POST /api/film-events': json(201, event()),
        'GET /api/film-events/$eventId': event(),
      });

      expect(byId(ScreenIds.createEvent), findsOneWidget);
      await chooseFilm(tester);
      expect(find.text('About Dry Grasses 2023'), findsOneWidget);
      await tester.enterText(byId('M-EVENT-01.venue-name'), 'Kadıköy Sineması');
      await tester.enterText(
        byId('M-EVENT-01.venue-address'),
        'Bahariye Cd. 23, Kadıköy',
      );
      await tester.enterText(
        byId('M-EVENT-01.ticket-url'),
        'https://tickets.example/dry-grasses',
      );
      await tapId(tester, 'M-EVENT-01.create');

      final body = TestApp.body(sentTo(app, 'POST', '/api/film-events').single);
      expect(body['room'], roomId);
      expect(body['film'], 1001);
      expect(body['venue_name'], 'Kadıköy Sineması');
      expect(body['ticket_url'], 'https://tickets.example/dry-grasses');
      expect(body['festival_url'], isNull);
      expect(byId(ScreenIds.filmEvent), findsOneWidget);
    });

    testWidgets('leaving a started event asks first; fields go on with Next', (
      tester,
    ) async {
      // Pushed over another screen, as from the room.
      await openAt(tester, Paths.rooms, {});
      await pushTo(tester, Paths.newEvent(roomId));
      // The keyboard's action moves on through the one-line fields (UI-189).
      for (final field in [
        'venue-name',
        'venue-address',
        'ticket-url',
        'festival-url',
      ]) {
        final input = tester.widget<TextField>(
          find.descendant(
            of: byId('M-EVENT-01.$field'),
            matching: find.byType(TextField),
          ),
        );
        expect(input.textInputAction, TextInputAction.next, reason: field);
      }
      await tester.enterText(byId('M-EVENT-01.venue-name'), 'Kadıköy');
      await tester.pump();
      await tester.binding.handlePopRoute();
      await tester.pumpAndSettle();
      expect(byId('M-EVENT-01.discard'), findsOneWidget);
    });

    testWidgets('an http:// link is refused next to the field', (tester) async {
      final app = await openAt(tester, Paths.newEvent(roomId), search());

      await chooseFilm(tester);
      await tester.enterText(byId('M-EVENT-01.venue-name'), 'Kadıköy Sineması');
      await tester.enterText(byId('M-EVENT-01.venue-address'), 'Bahariye 23');
      await tester.enterText(
        byId('M-EVENT-01.ticket-url'),
        'http://kadikoysinemasi.example/tickets',
      );
      await tapId(tester, 'M-EVENT-01.create');

      expect(find.text('Use a secure https:// link.'), findsOneWidget);
      expect(sentTo(app, 'POST', '/api/film-events'), isEmpty);
    });

    testWidgets('without a film it asks for one', (tester) async {
      final app = await openAt(tester, Paths.newEvent(roomId), {});

      await tapId(tester, 'M-EVENT-01.create');

      expect(find.text('Choose a film.'), findsOneWidget);
      expect(sentTo(app, 'POST', '/api/film-events'), isEmpty);
    });

    testWidgets('a private conversation has no Film Events', (tester) async {
      await openAt(tester, Paths.newEvent(roomId), {
        'GET /api/rooms/$roomId': room(kind: 'direct'),
      });

      expect(find.text('Film Events can be created in rooms.'), findsOneWidget);
      expect(byId('M-EVENT-01.create'), findsNothing);
    });

    testWidgets('a room I cannot see is not found', (tester) async {
      await openAt(tester, Paths.newEvent(roomId), {
        'GET /api/rooms/$roomId': apiError(404, 'not_found'),
      });

      expect(byId('M-EVENT-01.not-found'), findsOneWidget);
    });
  });

  group('the form rules', () {
    test('the deadline must close before the start, both in the future', () {
      final now = DateTime(2026, 12, 16, 12);
      final start = DateTime(2026, 12, 18, 21);
      expect(
        nightTimeProblems(start: start, deadline: start, now: now).deadline,
        'Voting has to close before the night starts.',
      );
      expect(
        nightTimeProblems(
          start: DateTime(2026, 12, 15),
          deadline: null,
          now: now,
        ).start,
        'Pick a time in the future.',
      );
      expect(
        nightTimeProblems(
          start: DateTime(2027, 7, 1),
          deadline: null,
          now: now,
        ).start,
        'Pick a start within the next 180 days.',
      );
      expect(defaultDeadline(start), DateTime(2026, 12, 17, 23));
    });

    test('links must be https; an event needs a film and a venue', () {
      final problems = eventProblems(
        hasFilm: false,
        start: DateTime(2027, 1, 1, 20),
        now: DateTime(2026, 12, 16),
        venueName: ' ',
        venueAddress: 'x',
        ticket: 'http://tickets.example',
        festival: '',
      );
      expect(problems[EventField.film], 'Choose a film.');
      expect(problems[EventField.venueName], 'Enter the venue name.');
      expect(problems[EventField.ticket], 'Use a secure https:// link.');
      expect(problems.containsKey(EventField.festival), isFalse);
    });
  });
}

/// Pushes [location] over the current screen, as a tap in the app does.
Future<void> pushTo(WidgetTester tester, String location) async {
  final context = tester.element(find.byType(Scaffold).first);
  unawaited(GoRouter.of(context).push(location));
  await tester.pumpAndSettle();
}
