import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:solaris/api/generated/solaris_api.dart';
import 'package:solaris/app/app_scope.dart';
import 'package:solaris/core/session/session_controller.dart';
import 'package:solaris/core/session/token_store.dart';
import 'package:solaris/features/profile/add_to_list_sheet.dart';
import 'package:solaris/theme/solaris_theme.dart';

import '../../core/api/fake_http.dart';
import 'harness.dart';

const _id = 'M-LISTS-01';
const _myLists = 'GET /api/profiles/ada/lists';

Map<String, Object?> _summary(
  String id,
  String title, {
  int count = 3,
  List<Object?> preview = const [],
}) => {
  'id': id,
  'title': title,
  'description': null,
  'film_count': count,
  'preview': preview,
};

Map<String, Object?> _page(List<Object?> lists, {bool more = false}) => {
  'lists': lists,
  'page': 1,
  'has_more': more,
};

/// A screen with Add to list for Winter Sleep (265177), as ada, over [routes].
Future<FakeApi> _open(
  WidgetTester tester,
  Map<String, List<ResponseBody Function()>> routes,
) async {
  final api = FakeApi({
    'GET /api/auth/me': [ok(me('ada'))],
    ...routes,
  });
  final dio = Dio(BaseOptions(baseUrl: 'http://solaris.test'))
    ..httpClientAdapter = FakeAdapter(api.answer);
  await tester.pumpWidget(
    AppScope(
      session: SessionController(MemoryTokenStore()),
      api: SolarisApi(dio),
      child: MaterialApp(
        theme: SolarisTheme.dark(),
        home: const Scaffold(
          body: Center(child: AddToListButton(filmId: 265177)),
        ),
      ),
    ),
  );
  await tester.tap(byId(AddToListButton.id));
  await settle(tester);
  return api;
}

Future<void> _tap(WidgetTester tester, String id) async {
  await tester.tap(byId(id));
  await settle(tester);
}

bool? _ticked(WidgetTester tester, String listId) => tester
    .widget<CheckboxListTile>(
      find.descendant(
        of: byId('$_id.list-$listId'),
        matching: find.byType(CheckboxListTile),
      ),
    )
    .value;

void main() {
  testWidgets('lists my lists with a checkbox each (M-LISTS-01)', (
    tester,
  ) async {
    final api = await _open(tester, {
      _myLists: [
        ok(
          _page([
            _summary('l-1', 'Winters', count: 18, preview: [winterSleep]),
            _summary('l-2', 'Rainy Sunday', count: 1),
          ]),
        ),
      ],
    });

    expect(byId(_id), findsOneWidget);
    expect(find.text('ADD TO LIST'), findsOneWidget);
    expect(find.text('Winters'), findsOneWidget);
    expect(find.text('18 films'), findsOneWidget);
    expect(find.text('1 film'), findsOneWidget);
    // Winter Sleep is among Winters' first films: that list holds it.
    expect(_ticked(tester, 'l-1'), isTrue);
    expect(_ticked(tester, 'l-2'), isFalse);
    expect(api.requests, contains('$_myLists?page=1'));
  });

  testWidgets('a tick adds the film at once and says so', (tester) async {
    final api = await _open(tester, {
      _myLists: [
        ok(_page([_summary('l-2', 'Rainy Sunday', count: 1)])),
      ],
      'POST /api/lists/l-2/films': [noContent()],
    });

    await _tap(tester, '$_id.list-l-2');

    expect(api.requests, contains('POST /api/lists/l-2/films'));
    expect(api.bodies['POST /api/lists/l-2/films'], {'film_id': 265177});
    expect(_ticked(tester, 'l-2'), isTrue);
    expect(find.text('2 films'), findsOneWidget);
    expect(find.text('Added to Rainy Sunday'), findsOneWidget);
  });

  testWidgets('an untick removes the film', (tester) async {
    final api = await _open(tester, {
      _myLists: [
        ok(
          _page([
            _summary('l-1', 'Winters', count: 18, preview: [winterSleep]),
          ]),
        ),
      ],
      'DELETE /api/lists/l-1/films/265177': [noContent()],
    });

    await _tap(tester, '$_id.list-l-1');

    expect(api.requests, contains('DELETE /api/lists/l-1/films/265177'));
    expect(_ticked(tester, 'l-1'), isFalse);
    expect(find.text('17 films'), findsOneWidget);
    expect(find.text('Removed from Winters'), findsOneWidget);
  });

  testWidgets('a film already on the list gets ticked, not an error', (
    tester,
  ) async {
    await _open(tester, {
      _myLists: [
        ok(_page([_summary('l-2', 'Rainy Sunday', count: 9)])),
      ],
      'POST /api/lists/l-2/films': [
        refused(409, 'conflict', 'This film is already on the list.'),
      ],
    });

    await _tap(tester, '$_id.list-l-2');

    expect(_ticked(tester, 'l-2'), isTrue);
    expect(find.text('9 films'), findsOneWidget);
    expect(find.text('Already on Rainy Sunday'), findsOneWidget);
    expect(byId('$_id.error'), findsNothing);
  });

  testWidgets('a refused add shows the reason and stays unticked', (
    tester,
  ) async {
    await _open(tester, {
      _myLists: [
        ok(_page([_summary('l-2', 'Rainy Sunday', count: 500)])),
      ],
      'POST /api/lists/l-2/films': [
        refused(422, 'validation', 'A list holds at most 500 films.'),
      ],
    });

    await _tap(tester, '$_id.list-l-2');

    expect(_ticked(tester, 'l-2'), isFalse);
    expect(find.text('A list holds at most 500 films.'), findsOneWidget);
  });

  testWidgets(
    'New list makes the list and adds the film straight away (.new-list-inline)',
    (tester) async {
      final api = await _open(tester, {
        _myLists: [
          ok(_page([_summary('l-2', 'Rainy Sunday')])),
        ],
        'POST /api/lists': [
          ok({'id': 'l-9'}, 201),
        ],
        'POST /api/lists/l-9/films': [noContent()],
      });

      await _tap(tester, '$_id.new-list');
      final create = find.descendant(
        of: byId('$_id.create'),
        matching: find.byType(FilledButton),
      );
      expect(tester.widget<FilledButton>(create).onPressed, isNull);
      await tester.enterText(byId('$_id.new-list-title'), '  Slow Sundays ');
      await tester.pump();
      await _tap(tester, '$_id.create');

      expect(api.bodies['POST /api/lists'], {'title': 'Slow Sundays'});
      expect(api.bodies['POST /api/lists/l-9/films'], {'film_id': 265177});
      expect(find.text('Slow Sundays'), findsOneWidget);
      expect(_ticked(tester, 'l-9'), isTrue);
      expect(find.text('Added to Slow Sundays'), findsOneWidget);
      expect(byId('$_id.new-list'), findsOneWidget);
    },
  );

  testWidgets('without lists the sheet explains them and offers New list', (
    tester,
  ) async {
    await _open(tester, {
      _myLists: [ok(_page([]))],
    });

    expect(
      find.text(
        'Group films your way: a marathon plan, a rainy-day stack, a list for a friend.',
      ),
      findsOneWidget,
    );
    expect(byId('$_id.new-list'), findsOneWidget);
  });

  testWidgets('more lists load on request', (tester) async {
    final api = await _open(tester, {
      _myLists: [
        ok(_page([_summary('l-1', 'Winters')], more: true)),
        ok({
          'lists': [_summary('l-2', 'Rainy Sunday')],
          'page': 2,
          'has_more': false,
        }),
      ],
    });

    await _tap(tester, '$_id.load-more');

    expect(api.requests, contains('$_myLists?page=2'));
    expect(find.text('Rainy Sunday'), findsOneWidget);
    expect(byId('$_id.load-more'), findsNothing);
  });

  testWidgets('lists that fail to load offer Try again', (tester) async {
    await _open(tester, {
      _myLists: [
        refused(500, 'internal', 'Something broke.'),
        ok(_page([_summary('l-1', 'Winters')])),
      ],
    });

    await _tap(tester, '$_id.try-again');

    expect(find.text('Winters'), findsOneWidget);
  });

  testWidgets('Done closes the sheet', (tester) async {
    await _open(tester, {
      _myLists: [ok(_page([]))],
    });

    await _tap(tester, '$_id.done');

    expect(byId(_id), findsNothing);
  });
}
