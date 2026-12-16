import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/screen_ids.dart';
import 'package:solaris/features/diary/log_film_screen.dart';

import '../../core/api/fake_http.dart';
import 'fake_diary_api.dart';

const _id = ScreenIds.logFilm;
final _today = DateTime(2026, 12, 2, 23, 30);

/// Opens the log screen from a button, as the app does, and keeps what it answered.
class _Host extends StatefulWidget {
  const _Host({this.film});

  final FilmCardDto? film;

  @override
  State<_Host> createState() => _HostState();
}

class _HostState extends State<_Host> {
  Object? result = 'open';

  @override
  Widget build(BuildContext context) => Scaffold(
    body: Center(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Text('result: $result'),
          TextButton(
            onPressed: () async {
              final answer = await Navigator.of(context).push<bool>(
                MaterialPageRoute(
                  builder: (_) =>
                      LogFilmScreen(film: widget.film, today: () => _today),
                ),
              );
              setState(() => result = answer);
            },
            child: const Text('open'),
          ),
        ],
      ),
    ),
  );
}

Future<void> _open(
  WidgetTester tester,
  FakeDiaryApi api, {
  FilmCardDto? film,
}) async {
  await api.pump(tester, _Host(film: film));
  await tester.tap(find.text('open'));
  await tester.pumpAndSettle();
}

Future<void> _pick(WidgetTester tester, String query, int filmId) async {
  await tester.enterText(byId('$_id.search'), query);
  await tester.pump(const Duration(milliseconds: 300));
  await tester.pumpAndSettle();
  await tester.tap(byId('$_id.result-$filmId'));
  await tester.pumpAndSettle();
}

Map<String, FakeRoute> _routes({FakeRoute? log, FakeRoute? review}) => {
  'GET /api/films': (request) => filmPage([
    film(603, 'The Matrix', 1999),
    film(604, 'The Matrix Reloaded', 2003),
  ]),
  'POST /api/diary': log ?? (request) => {'id': 'e1'},
  'PUT /api/diary/e1/review': review ?? (request) => null,
};

Future<void> _save(WidgetTester tester) async {
  await tester.ensureVisible(byId('$_id.save'));
  await tester.tap(byId('$_id.save'));
  await tester.pumpAndSettle();
}

void main() {
  testWidgets('finds a film, rates it half a star at a time and logs it', (
    tester,
  ) async {
    final api = FakeDiaryApi(_routes());
    await _open(tester, api);
    expect(byId(_id), findsOneWidget);

    await _pick(tester, 'matrix', 603);
    expect(api.queries[api.calls.indexOf('GET /api/films')]['q'], 'matrix');
    expect(find.text('The Matrix · 1999'), findsOneWidget);

    await tester.tap(byId('$_id.rating.stars-3-5'));
    await tester.tap(byId('$_id.rewatch'));
    await tester.pumpAndSettle();
    await _save(tester);

    expect(jsonDecode(api.bodies['POST /api/diary']! as String), {
      'film_id': 603,
      'watched_on': '2026-12-02',
      'rating': 3.5,
      'rewatch': true,
    });
    expect(api.calls, isNot(contains('PUT /api/diary/e1/review')));
    expect(find.text('result: true'), findsOneWidget);
  });

  testWidgets('asks for a film before saving', (tester) async {
    final api = FakeDiaryApi(_routes());
    await _open(tester, api);
    await _save(tester);

    expect(find.text('Choose the film you watched.'), findsOneWidget);
    expect(byId('$_id.error'), findsOneWidget);
    expect(api.calls, isNot(contains('POST /api/diary')));
  });

  testWidgets('a film given by the caller needs no search', (tester) async {
    final api = FakeDiaryApi(_routes());
    await _open(
      tester,
      api,
      film: FilmCardDto.fromJson(film(603, 'The Matrix', 1999)),
    );

    expect(byId('$_id.search'), findsNothing);
    expect(find.text('The Matrix · 1999'), findsOneWidget);
    await _save(tester);
    expect(jsonDecode(api.bodies['POST /api/diary']! as String), {
      'film_id': 603,
      'watched_on': '2026-12-02',
      'rewatch': false,
    });
  });

  group('a film logged before is a rewatch (UC-08.1 A2)', () {
    Map<String, FakeRoute> history({required bool logged}) => {
      ..._routes(),
      'GET /api/profiles/me/films/603': (request) => {
        'on_watchlist': false,
        'logged': logged,
      },
    };

    Map<String, Object?> logBody(FakeDiaryApi api) =>
        jsonDecode(api.bodies['POST /api/diary']! as String)
            as Map<String, Object?>;

    bool rewatchOn(WidgetTester tester) => tester
        .widget<SwitchListTile>(
          find.descendant(
            of: byId('$_id.rewatch'),
            matching: find.byType(SwitchListTile),
          ),
        )
        .value;

    testWidgets('a picked film from the diary starts with rewatch on', (
      tester,
    ) async {
      final api = FakeDiaryApi(history(logged: true));
      await _open(tester, api);
      await _pick(tester, 'matrix', 603);

      expect(api.calls, contains('GET /api/profiles/me/films/603'));
      expect(rewatchOn(tester), isTrue);
      await _save(tester);
      expect(logBody(api)['rewatch'], true);
    });

    testWidgets('a film given by the caller starts with rewatch on', (
      tester,
    ) async {
      final api = FakeDiaryApi(history(logged: true));
      await _open(
        tester,
        api,
        film: FilmCardDto.fromJson(film(603, 'The Matrix', 1999)),
      );

      expect(rewatchOn(tester), isTrue);
    });

    testWidgets('a first viewing starts with rewatch off', (tester) async {
      final api = FakeDiaryApi(history(logged: false));
      await _open(tester, api);
      await _pick(tester, 'matrix', 603);

      expect(rewatchOn(tester), isFalse);
      await _save(tester);
      expect(logBody(api)['rewatch'], false);
    });

    testWidgets('the user can still turn rewatch off', (tester) async {
      final api = FakeDiaryApi(history(logged: true));
      await _open(tester, api);
      await _pick(tester, 'matrix', 603);
      await tester.tap(byId('$_id.rewatch'));
      await tester.pumpAndSettle();

      expect(rewatchOn(tester), isFalse);
      await _save(tester);
      expect(logBody(api)['rewatch'], false);
    });

    testWidgets('without an answer the log still works', (tester) async {
      final api = FakeDiaryApi(_routes());
      await _open(tester, api);
      await _pick(tester, 'matrix', 603);

      expect(rewatchOn(tester), isFalse);
      await _save(tester);
      expect(find.text('result: true'), findsOneWidget);
    });
  });

  testWidgets('a rating can be cleared again', (tester) async {
    final api = FakeDiaryApi(_routes());
    await _open(tester, api);
    await _pick(tester, 'matrix', 603);
    await tester.tap(byId('$_id.rating.stars-2'));
    await tester.pumpAndSettle();
    await tester.tap(byId('$_id.rating.clear'));
    await tester.pumpAndSettle();
    await _save(tester);

    final body = jsonDecode(api.bodies['POST /api/diary']! as String) as Map;
    expect(body.containsKey('rating'), isFalse);
  });

  testWidgets('saves the review with its spoiler mark after the log', (
    tester,
  ) async {
    final api = FakeDiaryApi(_routes());
    await _open(tester, api);
    await _pick(tester, 'matrix', 603);
    await tester.enterText(byId('$_id.review'), 'Red pill, every time.');
    await tester.ensureVisible(byId('$_id.spoiler'));
    await tester.tap(byId('$_id.spoiler'));
    await tester.pumpAndSettle();
    await _save(tester);

    expect(
      api.calls,
      containsAllInOrder(['POST /api/diary', 'PUT /api/diary/e1/review']),
    );
    expect(jsonDecode(api.bodies['PUT /api/diary/e1/review']! as String), {
      'text': 'Red pill, every time.',
      'spoiler': true,
    });
    expect(find.text('result: true'), findsOneWidget);
  });

  testWidgets('keeps the log after a failed save, and Try again sends it', (
    tester,
  ) async {
    var fail = true;
    final api = FakeDiaryApi(
      _routes(
        log: (request) =>
            fail ? apiError(500, 'internal', 'Boom.') : {'id': 'e1'},
      ),
    );
    await _open(tester, api);
    await _pick(tester, 'matrix', 603);
    await tester.tap(byId('$_id.rating.stars-4'));
    await _save(tester);

    expect(
      find.text("Couldn't save. Your log is still here. Try again."),
      findsOneWidget,
    );
    expect(byId(_id), findsOneWidget);

    fail = false;
    await _save(tester);
    expect(find.text('result: true'), findsOneWidget);
  });

  testWidgets('shows the API reason for a refused log', (tester) async {
    final api = FakeDiaryApi(
      _routes(
        log: (request) =>
            apiError(422, 'validation', 'The watch date is in the future.'),
      ),
    );
    await _open(tester, api);
    await _pick(tester, 'matrix', 603);
    await _save(tester);

    expect(find.text('The watch date is in the future.'), findsOneWidget);
  });

  testWidgets('an answer it cannot read still lets Save try again', (
    tester,
  ) async {
    // A body without an id makes the generated client throw a TypeError, not an Exception.
    final api = FakeDiaryApi(_routes(log: (request) => <String, Object?>{}));
    await _open(tester, api);
    await _pick(tester, 'matrix', 603);
    await _save(tester);

    expect(
      find.text("Couldn't save. Your log is still here. Try again."),
      findsOneWidget,
    );
    final save = tester.widget<ButtonStyleButton>(
      find.descendant(
        of: byId('$_id.save'),
        matching: find.bySubtype<ButtonStyleButton>(),
      ),
    );
    expect(save.onPressed, isNotNull);
  });

  testWidgets('a refused review keeps the text and does not log twice', (
    tester,
  ) async {
    var refuse = true;
    final api = FakeDiaryApi(
      _routes(
        review: (request) => refuse
            ? apiError(
                422,
                'validation',
                'It contains a link to a blocked site.',
              )
            : null,
      ),
    );
    await _open(tester, api);
    await _pick(tester, 'matrix', 603);
    await tester.enterText(byId('$_id.review'), 'see bad.example');
    await _save(tester);

    expect(
      find.text(
        "This review can't be saved yet: It contains a link to a blocked "
        'site. Your text is still here.',
      ),
      findsOneWidget,
    );
    expect(find.text('see bad.example'), findsOneWidget);

    refuse = false;
    await _save(tester);
    expect(api.calls.where((call) => call == 'POST /api/diary'), hasLength(1));
    expect(find.text('result: true'), findsOneWidget);
  });

  testWidgets('counts review characters and refuses more than 5000', (
    tester,
  ) async {
    final api = FakeDiaryApi(_routes());
    await _open(tester, api);
    await _pick(tester, 'matrix', 603);
    await tester.enterText(byId('$_id.review'), 'a' * 5001);
    await tester.pumpAndSettle();

    expect(find.text('5001 / 5000'), findsOneWidget);
    await _save(tester);
    expect(api.calls, isNot(contains('POST /api/diary')));
    expect(find.text('Reviews can be up to 5,000 characters.'), findsOneWidget);
  });

  testWidgets('the date picker offers no day after today', (tester) async {
    final api = FakeDiaryApi(_routes());
    await _open(tester, api);
    expect(find.text('2 Dec 2026'), findsOneWidget);

    await tester.tap(byId('$_id.date'));
    await tester.pumpAndSettle();
    final picker = tester.widget<CalendarDatePicker>(
      find.byType(CalendarDatePicker),
    );
    expect(picker.lastDate, DateTime(2026, 12, 2));
  });

  testWidgets('Close leaves without logging', (tester) async {
    final api = FakeDiaryApi(_routes());
    await _open(tester, api);
    await tester.tap(byId('$_id.close'));
    await tester.pumpAndSettle();

    expect(find.text('result: null'), findsOneWidget);
    expect(api.calls, isEmpty);
  });

  testWidgets('fits a small phone with large text', (tester) async {
    final api = FakeDiaryApi(_routes());
    await api.pump(tester, LogFilmScreen(today: () => _today), textScale: 1.3);
    await _pick(tester, 'matrix', 603);
    await tester.enterText(byId('$_id.review'), 'Long text ' * 40);
    await tester.pumpAndSettle();

    expect(tester.takeException(), isNull);
  });

  group('UI-184: leaving with unsaved input asks first', () {
    testWidgets('system Back with a rating asks, and Keep editing keeps it', (
      tester,
    ) async {
      final api = FakeDiaryApi(_routes());
      await _open(tester, api);
      await _pick(tester, 'matrix', 603);
      await tester.binding.handlePopRoute();
      await tester.pumpAndSettle();

      expect(byId('$_id.discard-dialog'), findsOneWidget);
      expect(find.text('Leave without saving?'), findsOneWidget);
      await tester.tap(byId('$_id.discard-dialog.keep'));
      await tester.pumpAndSettle();
      expect(byId(_id), findsOneWidget);
      expect(find.text('The Matrix · 1999'), findsOneWidget);

      await tester.binding.handlePopRoute();
      await tester.pumpAndSettle();
      await tester.tap(byId('$_id.discard-dialog.discard'));
      await tester.pumpAndSettle();
      expect(find.text('result: null'), findsOneWidget);
      expect(api.calls, isNot(contains('POST /api/diary')));
    });

    testWidgets('a typed review asks on Close too', (tester) async {
      final api = FakeDiaryApi(_routes());
      await _open(tester, api);
      await tester.enterText(byId('$_id.review'), 'Half a thought');
      await tester.pump();
      await tester.tap(byId('$_id.close'));
      await tester.pumpAndSettle();

      expect(byId('$_id.discard-dialog'), findsOneWidget);
    });

    testWidgets('an untouched log closes on system Back at once', (
      tester,
    ) async {
      final api = FakeDiaryApi(_routes());
      await _open(tester, api);
      await tester.binding.handlePopRoute();
      await tester.pumpAndSettle();

      expect(byId('$_id.discard-dialog'), findsNothing);
      expect(find.text('result: null'), findsOneWidget);
    });

    testWidgets('a logged viewing with a refused review asks to discard it', (
      tester,
    ) async {
      final api = FakeDiaryApi(
        _routes(
          review: (request) => apiError(
            422,
            'validation',
            'It contains a link to a blocked site.',
          ),
        ),
      );
      await _open(tester, api);
      await _pick(tester, 'matrix', 603);
      await tester.enterText(byId('$_id.review'), 'see bad.example');
      await _save(tester);
      await tester.binding.handlePopRoute();
      await tester.pumpAndSettle();

      expect(find.text('Discard this review?'), findsOneWidget);
      await tester.tap(byId('$_id.discard-dialog.discard'));
      await tester.pumpAndSettle();
      // The viewing itself is logged: the caller still hears so.
      expect(find.text('result: true'), findsOneWidget);
    });
  });
}
