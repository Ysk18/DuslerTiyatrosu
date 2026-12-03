import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/features/diary/stats_screen.dart';

import '../../core/api/fake_http.dart';
import 'fake_diary_api.dart';

const _id = ScreenIds.stats;
final _today = DateTime(2026, 12, 2, 10);

final _full = yearStats(
  2026,
  films: 1234,
  viewings: 1300,
  minutes: 495,
  months: {1: 2, 11: 5},
  ratings: {4.5: 3, 1: 1},
  unrated: 2,
  genres: [('Drama', 5), ('Sci-Fi', 2)],
  directors: [('Agnès Varda', 3)],
);

Future<void> _pumpStats(
  WidgetTester tester,
  FakeDiaryApi api, {
  String? username,
  int? year,
  double textScale = 1,
}) => api.pump(
  tester,
  StatsScreen(username: username, year: year, today: () => _today),
  textScale: textScale,
);

Map<String, dynamic> _lastQuery(FakeDiaryApi api) =>
    api.queries[api.calls.lastIndexOf('GET /api/profiles/ada/stats')];

void main() {
  testWidgets("shows the owner's year in figures", (tester) async {
    final semantics = tester.ensureSemantics();
    final api = FakeDiaryApi({
      'GET /api/auth/me': (request) => me('ada'),
      'GET /api/profiles/ada/stats': (request) => _full,
    });
    await _pumpStats(tester, api);

    expect(byId(_id), findsOneWidget);
    expect(_lastQuery(api), {'year': 2026});
    expect(find.text('Your 2026 in film'), findsOneWidget);
    expect(find.text('1,234'), findsOneWidget);
    expect(find.text('1,300'), findsOneWidget);
    expect(find.text('8 h 15 min'), findsOneWidget);
    expect(find.bySemanticsLabel('January: 2 viewings'), findsOneWidget);
    expect(find.bySemanticsLabel('November: 5 viewings'), findsOneWidget);
    expect(find.bySemanticsLabel('4.5 stars: 3 films'), findsOneWidget);
    expect(find.bySemanticsLabel('1 star: 1 film'), findsOneWidget);
    expect(find.text('Not rated: 2 films'), findsOneWidget);
    await tester.scrollUntilVisible(find.text('Agnès Varda'), 200);
    expect(find.text('Drama'), findsOneWidget);
    expect(find.text('5 films'), findsOneWidget);
    expect(find.text('3 films'), findsOneWidget);
    semantics.dispose();
  });

  testWidgets('says when the time watched is a lower bound', (tester) async {
    final api = FakeDiaryApi({
      'GET /api/profiles/ada/stats': (request) => yearStats(
        2026,
        films: 1,
        viewings: 1,
        minutes: 60,
        withoutRuntime: 1,
        months: {3: 1},
      ),
      'GET /api/auth/me': (request) => me('deniz'),
    });
    await _pumpStats(tester, api, username: 'ada');

    expect(find.text('ada’s 2026 in film'), findsOneWidget);
    expect(find.text('at least 1 h'), findsOneWidget);
    expect(find.text('1 viewing has no known runtime.'), findsOneWidget);
    expect(find.text('None of these films has a rating yet.'), findsOneWidget);
    await tester.scrollUntilVisible(
      find.text('No directors known for these films.'),
      200,
    );
    expect(find.text('No genres known for these films.'), findsOneWidget);
  });

  testWidgets('moves between years and not past this one', (tester) async {
    final api = FakeDiaryApi({
      'GET /api/auth/me': (request) => me('ada'),
      'GET /api/profiles/ada/stats': (request) =>
          yearStats(request.queryParameters['year'] as int),
    });
    await _pumpStats(tester, api);

    IconButton next() => tester.widget<IconButton>(
      find.descendant(
        of: byId('$_id.next-year'),
        matching: find.byType(IconButton),
      ),
    );
    expect(next().onPressed, isNull);
    await tester.tap(byId('$_id.previous-year'));
    await tester.pumpAndSettle();
    expect(_lastQuery(api), {'year': 2025});
    expect(find.text('Your 2025 in film'), findsOneWidget);

    await tester.tap(byId('$_id.year'));
    await tester.pumpAndSettle();
    await tester.tap(byId('$_id.year-2020'));
    await tester.pumpAndSettle();
    expect(_lastQuery(api), {'year': 2020});

    await tester.tap(byId('$_id.next-year'));
    await tester.pumpAndSettle();
    expect(_lastQuery(api), {'year': 2021});
  });

  testWidgets('a year without films says so', (tester) async {
    final api = FakeDiaryApi({
      'GET /api/auth/me': (request) => me('ada'),
      'GET /api/profiles/ada/stats': (request) => yearStats(2026),
    });
    await _pumpStats(tester, api);

    expect(find.text('No films logged in 2026'), findsOneWidget);
    expect(
      find.text(
        'Log a film with a watch date in this year and it counts here.',
      ),
      findsOneWidget,
    );
  });

  testWidgets('hidden statistics read as private', (tester) async {
    final api = FakeDiaryApi({'GET /api/auth/me': (request) => me('deniz')});
    await _pumpStats(tester, api, username: 'ada');

    expect(find.text('ada keeps their statistics private.'), findsOneWidget);
  });

  testWidgets('offers Try again when the year does not load', (tester) async {
    var fail = true;
    final api = FakeDiaryApi({
      'GET /api/auth/me': (request) => me('ada'),
      'GET /api/profiles/ada/stats': (request) =>
          fail ? apiError(500, 'internal', 'Boom.') : _full,
    });
    await _pumpStats(tester, api, year: 2024);

    expect(
      find.text("Couldn't load this. Check your connection."),
      findsOneWidget,
    );
    expect(_lastQuery(api), {'year': 2024});
    fail = false;
    await tester.tap(byId('$_id.retry'));
    await tester.pumpAndSettle();
    expect(find.text('1,234'), findsOneWidget);
  });

  testWidgets('fits a small phone with large text', (tester) async {
    final api = FakeDiaryApi({
      'GET /api/auth/me': (request) => me('ada'),
      'GET /api/profiles/ada/stats': (request) => yearStats(
        2026,
        films: 123456,
        viewings: 234567,
        minutes: 9999999,
        months: {for (var m = 1; m <= 12; m++) m: 999},
        ratings: {for (var s = 1; s <= 10; s++) s / 2: 999},
        genres: [('Science Fiction and a very long genre name', 999)],
      ),
    });
    await _pumpStats(tester, api, textScale: 1.3);

    expect(tester.takeException(), isNull);
  });
}
