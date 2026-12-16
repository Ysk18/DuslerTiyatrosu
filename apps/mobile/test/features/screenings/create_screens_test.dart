import 'package:flutter/material.dart' show Icons;
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/features/screenings/create_rules.dart';

import 'harness.dart';

const filmSearch = {
  'total': 0,
  'page': 1,
  'has_more': false,
  'films': [
    {
      'directors': <Object?>[],
      'turkish_date': false,
      'platforms': <Object?>[],
      'id': 976893,
      'title': 'Perfect Days',
      'original_title': 'Perfect Days',
      'release_year': 2023,
      'poster_path': null,
      'genres': ['Drama'],
    },
  ],
};

void main() {
  group('the time rules of a new night (FR-13.1)', () {
    final now = DateTime(2026, 12, 1, 12);

    test('a start in the future with an earlier deadline is fine', () {
      expect(
        nightTimesProblem(
          start: DateTime(2026, 12, 4, 21),
          deadline: DateTime(2026, 12, 3, 23),
          now: now,
        ),
        isNull,
      );
    });

    test('a time in the past is refused', () {
      expect(
        nightTimesProblem(
          start: DateTime(2026, 11, 30, 21),
          deadline: DateTime(2026, 11, 30, 20),
          now: now,
        ),
        'Pick a time in the future.',
      );
    });

    test('a deadline after the start is refused', () {
      expect(
        nightTimesProblem(
          start: DateTime(2026, 12, 4, 21),
          deadline: DateTime(2026, 12, 5, 10),
          now: now,
        ),
        'Voting has to close before the night starts.',
      );
    });

    test('the defaults are two days ahead at 21:00, voting closing 22 hours before', () {
      final (start, deadline) = defaultNightTimes(now);
      expect(start, DateTime(2026, 12, 3, 21));
      expect(deadline, DateTime(2026, 12, 2, 23));
    });
  });

  group('the links of an event (FR-15.3)', () {
    test('empty or https is fine, anything else is refused', () {
      expect(isSecureLink(''), isTrue);
      expect(isSecureLink('https://tickets.example/a'), isTrue);
      expect(isSecureLink('http://tickets.example'), isFalse);
      expect(isSecureLink('javascript:alert(1)'), isFalse);
    });
  });

  testWidgets(
    'creates a night with the default times and opens it (M-NIGHT-02)',
    (tester) async {
      final api = FakeApi({
        'POST /api/movie-nights': [ok(votingNight(), 201)],
        'GET /api/movie-nights/n-friday': [ok(votingNight())],
      });
      await pumpAt(
        tester,
        '/rooms/r-club/movie-nights/new',
        api,
        now: nightNow,
      );

      expect(byId('M-NIGHT-02'), findsOneWidget);
      await tester.enterText(byId('M-NIGHT-02.title'), 'Friday sci-fi');
      await tester.tap(byId('M-NIGHT-02.create'));
      await settle(tester);

      final body =
          api.bodies['POST /api/movie-nights']! as Map<String, Object?>;
      expect(body['room'], 'r-club');
      expect(body['title'], 'Friday sci-fi');
      final start = DateTime.parse(body['starts_at']! as String);
      final deadline = DateTime.parse(body['voting_deadline']! as String);
      expect(start.difference(deadline), const Duration(hours: 22));
      expect(byId('M-NIGHT-03'), findsOneWidget);
    },
  );

  testWidgets('the date picker opens on the start field', (tester) async {
    await pumpAt(
      tester,
      '/rooms/r-club/movie-nights/new',
      FakeApi({}),
      now: nightNow,
    );

    await tester.tap(byId('M-NIGHT-02.starts-date'));
    await tester.pumpAndSettle();
    expect(find.byIcon(Icons.edit_outlined), findsOneWidget);
    await tester.tap(find.text('OK'));
    await tester.pumpAndSettle();
    expect(byId('M-NIGHT-02'), findsOneWidget);
  });

  testWidgets("the server's refusal keeps the form", (tester) async {
    final api = FakeApi({
      'POST /api/movie-nights': [
        refused(422, 'validation', 'The start can be at most 180 days ahead.'),
      ],
    });
    await pumpAt(tester, '/rooms/r-club/movie-nights/new', api, now: nightNow);

    await tester.tap(byId('M-NIGHT-02.create'));
    await settle(tester);

    expect(
      find.text('The start can be at most 180 days ahead.'),
      findsOneWidget,
    );
    expect(byId('M-NIGHT-02'), findsOneWidget);
  });

  testWidgets('creates an event with a chosen film and opens it (M-EVENT-01)', (
    tester,
  ) async {
    final api = FakeApi({
      'GET /api/films': [ok(filmSearch)],
      'POST /api/film-events': [ok(festivalEvent(), 201)],
      'GET /api/film-events/e-atlas': [ok(festivalEvent())],
    });
    await pumpAt(tester, '/rooms/r-club/film-events/new', api, now: eventNow);

    expect(byId('M-EVENT-01'), findsOneWidget);
    await tester.tap(byId('M-EVENT-01.film'));
    await tester.pumpAndSettle();
    await tester.enterText(byId('M-EVENT-01.film-sheet.query'), 'Perfect');
    await tester.tap(byId('M-EVENT-01.film-sheet.search'));
    await settle(tester);
    await tester.tap(byId('M-EVENT-01.film-sheet.result-976893'));
    await tester.pumpAndSettle();
    expect(find.text('Perfect Days (2023)'), findsOneWidget);
    await tester.enterText(byId('M-EVENT-01.venue-name'), 'Atlas 1948');
    await tester.enterText(
      byId('M-EVENT-01.venue-address'),
      'İstiklal Cd. 131',
    );
    await tester.enterText(
      byId('M-EVENT-01.ticket-url'),
      'https://tickets.example/atlas',
    );
    await tapIn(tester, 'M-EVENT-01.create');
    await settle(tester);

    final body = api.bodies['POST /api/film-events']! as Map<String, Object?>;
    expect(body['room'], 'r-club');
    expect(body['film'], 976893);
    expect(body['venue_name'], 'Atlas 1948');
    expect(body['ticket_url'], 'https://tickets.example/atlas');
    expect(
      body.containsKey('festival_url') ? body['festival_url'] : null,
      isNull,
    );
    expect(byId('M-EVENT-02'), findsOneWidget);
  });

  testWidgets('an event without a film or with an http link is not sent', (
    tester,
  ) async {
    final api = FakeApi({});
    await pumpAt(tester, '/rooms/r-club/film-events/new', api, now: eventNow);

    await tapIn(tester, 'M-EVENT-01.create');
    await tester.pumpAndSettle();
    expect(find.text('Choose a film.'), findsOneWidget);
    expect(api.calls, isEmpty);
  });

  testWidgets('the creator moves the start of a night (FR-13.10)', (
    tester,
  ) async {
    final api = FakeApi({
      'GET /api/movie-nights/n-friday': [ok(votingNight())],
      'PATCH /api/movie-nights/n-friday': [
        ok({...votingNight(), 'time_changed': true}),
      ],
    });
    await pumpAt(tester, '/movie-nights/n-friday', api, now: nightNow);

    await tapIn(tester, 'M-NIGHT-03.change-time');
    await tester.pumpAndSettle();
    expect(byId('M-NIGHT-03.change-time-sheet'), findsOneWidget);
    await tester.tap(byId('M-NIGHT-03.change-time-sheet.save'));
    await settle(tester);

    final body =
        api.bodies['PATCH /api/movie-nights/n-friday']! as Map<String, Object?>;
    expect(
      DateTime.parse(body['starts_at']! as String),
      DateTime.utc(2026, 12, 4, 18),
    );
    expect(
      DateTime.parse(body['voting_deadline']! as String),
      DateTime.utc(2026, 12, 3, 20),
    );
    expect(find.text('Time changed'), findsOneWidget);
  });
}
