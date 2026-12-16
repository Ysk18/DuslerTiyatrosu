import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'harness.dart';

const listOne = 'GET /api/lists/l-1';
const myAccount = 'GET /api/auth/me';

Map<String, Object?> winters({
  List<Object?>? films,
  bool more = false,
  String title = 'Winters',
  String? description = 'Snow on screen.',
}) => {
  'id': 'l-1',
  'username': 'ada',
  'title': title,
  'description': description,
  'films': films ?? [winterSleep, fallenLeaves],
  'has_more': more,
  'page': 1,
};

/// Opens list l-1 as [viewer].
Future<FakeApi> openList(
  WidgetTester tester,
  Map<String, List<ResponseBody Function()>> routes, {
  String viewer = 'ada',
}) async {
  final api = FakeApi({
    myAccount: [ok(me(viewer))],
    ...routes,
  });
  await pumpAt(tester, '/lists/l-1', api);
  return api;
}

void main() {
  testWidgets(
    'a visitor sees the list, numbered, without owner controls (M-LISTS-04)',
    (tester) async {
      await openList(tester, {
        listOne: [ok(winters())],
      }, viewer: 'deniz');

      expect(byId('M-LISTS-04'), findsOneWidget);
      expect(find.text('Winters'), findsWidgets);
      expect(find.text('A list by ada'), findsOneWidget);
      expect(find.text('Snow on screen.'), findsOneWidget);
      expect(byId('M-LISTS-04.film-265177'), findsOneWidget);
      expect(find.text('1'), findsOneWidget);
      expect(find.text('2'), findsOneWidget);
      expect(byId('M-LISTS-04.add-films'), findsNothing);
      expect(byId('M-LISTS-04.film-265177.remove'), findsNothing);

      await expectOpensFilm(tester, find.text('Winter Sleep · 2014'), 265177);
    },
  );

  testWidgets(
    "someone else's list has a ⋯ with Share list and Report list (M-LISTS-04.list-menu-report)",
    (tester) async {
      await openList(tester, {
        listOne: [ok(winters())],
      }, viewer: 'deniz');

      await tester.tap(byId('M-LISTS-04.more'));
      await tester.pumpAndSettle();
      expect(find.text('Share list'), findsOneWidget);
      expect(find.text('Report list'), findsOneWidget);
      // The design gives a list no Block entry.
      expect(byId('M-LISTS-04.more.block'), findsNothing);

      await tester.tap(byId('M-LISTS-04.more.report'));
      await tester.pumpAndSettle();
      expect(byId('M-SAFETY-02'), findsOneWidget);
      expect(find.text('Winters by @ada'), findsOneWidget);
    },
  );

  testWidgets('no ⋯ on my own list', (tester) async {
    await openList(tester, {
      listOne: [ok(winters())],
    });

    expect(byId('M-LISTS-04.edit'), findsOneWidget);
    expect(byId('M-LISTS-04.more'), findsNothing);
  });

  testWidgets('a hidden or removed list is not found', (tester) async {
    await openList(tester, {});

    expect(byId('M-SYSTEM-01'), findsOneWidget);
  });

  testWidgets('an empty list says so', (tester) async {
    await openList(tester, {
      listOne: [ok(winters(films: []))],
    });

    expect(find.text('This list is empty'), findsOneWidget);
  });

  testWidgets('the owner adds a film found by search', (tester) async {
    final api = await openList(tester, {
      listOne: [
        ok(winters(films: [winterSleep])),
        ok(winters()),
      ],
      'GET /api/films': [
        ok({
          'films': [
            {
              ...fallenLeaves,
              'original_title': 'Kuolleet lehdet',
              'genres': <String>[],
            },
          ],
          'has_more': false,
          'page': 1,
        }),
      ],
      'POST /api/lists/l-1/films': [noContent()],
    });

    await tapIn(tester, 'M-LISTS-04.add-films');
    await tester.enterText(byId('M-LISTS-04.add-sheet.query'), 'fallen');
    await tester.tap(byId('M-LISTS-04.add-sheet.search'));
    await settle(tester);
    expect(api.requests, contains('GET /api/films?q=fallen'));
    await tester.tap(byId('M-LISTS-04.add-sheet.result-986280'));
    await settle(tester);

    expect(api.bodies['POST /api/lists/l-1/films'], {'film_id': 986280});
    expect(find.text('Added to Winters'), findsOneWidget);
    expect(byId('M-LISTS-04.film-986280'), findsOneWidget);
  });

  testWidgets('a refused add shows the reason', (tester) async {
    await openList(tester, {
      listOne: [ok(winters())],
      'GET /api/films': [
        ok({
          'films': [
            {
              ...winterSleep,
              'original_title': 'Kış Uykusu',
              'genres': <String>[],
            },
          ],
          'has_more': false,
          'page': 1,
        }),
      ],
      'POST /api/lists/l-1/films': [
        refused(409, 'conflict', 'This film is already on the list.'),
      ],
    });

    await tapIn(tester, 'M-LISTS-04.add-films');
    await tester.enterText(byId('M-LISTS-04.add-sheet.query'), 'winter');
    await tester.tap(byId('M-LISTS-04.add-sheet.search'));
    await settle(tester);
    await tester.tap(byId('M-LISTS-04.add-sheet.result-265177'));
    await settle(tester);

    expect(find.text('This film is already on the list.'), findsOneWidget);
  });

  testWidgets('the owner moves a film down and the new order is saved', (
    tester,
  ) async {
    final api = await openList(tester, {
      listOne: [
        ok(winters()),
        ok(winters(films: [fallenLeaves, winterSleep])),
      ],
      'PUT /api/lists/l-1/order': [noContent()],
    });

    expect(byId('M-LISTS-04.film-265177.up'), findsOneWidget);
    await tapIn(tester, 'M-LISTS-04.film-265177.down');

    expect(api.bodies['PUT /api/lists/l-1/order'], {
      'films': [986280, 265177],
    });
    expect(find.text('Order saved'), findsOneWidget);
  });

  testWidgets('a move after Load more keeps every loaded page', (tester) async {
    final mustang = card(336050, 'Mustang', 2015);
    final api = await openList(tester, {
      listOne: [
        ok(winters(more: true)),
        ok({
          ...winters(films: [mustang]),
          'page': 2,
        }),
      ],
      'PUT /api/lists/l-1/order': [noContent()],
    });

    await tapIn(tester, 'M-LISTS-04.load-more');
    expect(byId('M-LISTS-04.film-336050'), findsOneWidget);
    await tapIn(tester, 'M-LISTS-04.film-336050.up');

    expect(api.bodies['PUT /api/lists/l-1/order'], {
      'films': [265177, 336050, 986280],
    });
    expect(find.text('Order saved'), findsOneWidget);
    expect(
      api.requests.where((request) => request.startsWith(listOne)),
      hasLength(2),
    );
    expect(byId('M-LISTS-04.load-more'), findsNothing);
    expect(byId('M-LISTS-04.film-336050.up'), findsOneWidget);
    final tops = [
      265177,
      336050,
      986280,
    ].map((id) => tester.getTopLeft(byId('M-LISTS-04.film-$id')).dy).toList();
    expect(tops, orderedEquals([...tops]..sort()));
  });

  testWidgets('with more films to load the order cannot be changed', (
    tester,
  ) async {
    await openList(tester, {
      listOne: [ok(winters(more: true))],
    });

    expect(find.text('Load every film to change the order.'), findsOneWidget);
    expect(byId('M-LISTS-04.film-265177.down'), findsNothing);
    expect(byId('M-LISTS-04.film-265177.remove'), findsOneWidget);
    expect(byId('M-LISTS-04.load-more'), findsOneWidget);
  });

  testWidgets('the owner removes a film', (tester) async {
    final api = await openList(tester, {
      listOne: [
        ok(winters()),
        ok(winters(films: [fallenLeaves])),
      ],
      'DELETE /api/lists/l-1/films/265177': [noContent()],
    });

    await tapIn(tester, 'M-LISTS-04.film-265177.remove');

    expect(api.requests, contains('DELETE /api/lists/l-1/films/265177'));
    expect(find.text('Removed from Winters'), findsOneWidget);
    expect(byId('M-LISTS-04.film-265177'), findsNothing);
  });

  testWidgets('the owner renames the list and clears its description', (
    tester,
  ) async {
    final api = await openList(tester, {
      listOne: [
        ok(winters()),
        ok(winters(title: 'Winter films', description: null)),
      ],
      'PUT /api/lists/l-1': [noContent()],
    });

    await tapIn(tester, 'M-LISTS-04.edit');
    expect(byId('M-LISTS-03'), findsOneWidget);
    await tester.enterText(byId('M-LISTS-03.title'), 'Winter films');
    await tester.enterText(byId('M-LISTS-03.description'), '  ');
    await tester.tap(byId('M-LISTS-03.save'));
    await settle(tester);

    expect(api.bodies['PUT /api/lists/l-1'], {'title': 'Winter films'});
    expect(find.text('List saved'), findsOneWidget);
    expect(find.text('Winter films'), findsWidgets);
  });

  testWidgets('a refused name keeps the texts and shows the reason', (
    tester,
  ) async {
    await openList(tester, {
      listOne: [ok(winters())],
      'PUT /api/lists/l-1': [
        refused(422, 'validation', 'This title can’t be used.'),
      ],
    });

    await tapIn(tester, 'M-LISTS-04.edit');
    await tester.enterText(byId('M-LISTS-03.title'), 'badword');
    await tester.tap(byId('M-LISTS-03.save'));
    await settle(tester);

    expect(find.text('This title can’t be used.'), findsOneWidget);
    expect(byId('M-LISTS-03'), findsOneWidget);
    expect(find.text('badword'), findsOneWidget);
  });

  testWidgets('the owner deletes the list after confirming', (tester) async {
    final api = await openList(tester, {
      listOne: [ok(winters())],
      'DELETE /api/lists/l-1': [noContent()],
      'GET /api/profiles/ada': [ok(lobby())],
      'GET /api/profiles/ada/shelves': [ok(shelves([]))],
    });

    await tapIn(tester, 'M-LISTS-04.delete');
    expect(
      find.text(
        '“Winters” and its order will be gone. The films stay in your diary and watchlist.',
      ),
      findsOneWidget,
    );
    await tester.tap(byId('M-LISTS-04.delete-dialog.confirm'));
    await settle(tester);

    expect(api.requests, contains('DELETE /api/lists/l-1'));
    expect(byId('M-LISTS-04'), findsNothing);
  });

  testWidgets('the list fits a 360 × 800 phone at text scale 1.3', (
    tester,
  ) async {
    tester.view.physicalSize = const Size(360, 800);
    tester.view.devicePixelRatio = 1;
    tester.platformDispatcher.textScaleFactorTestValue = 1.3;
    addTearDown(tester.view.reset);
    addTearDown(tester.platformDispatcher.clearTextScaleFactorTestValue);
    final long = card(
      1,
      'The Assassination of Jesse James by the Coward',
      2007,
    );

    await openList(tester, {
      listOne: [
        ok(
          winters(
            title: 'A very long list title about westerns and outlaws',
            description: 'Words. ' * 60,
            films: [long, card(2, 'Another very long film title indeed', 2001)],
          ),
        ),
      ],
    });

    expect(tester.takeException(), isNull);
    await tester.scrollUntilVisible(
      byId('M-LISTS-04.film-2.remove'),
      200,
      scrollable: find.byType(Scrollable).first,
    );
    expect(tester.takeException(), isNull);
    expect(byId('M-LISTS-04.film-1.remove'), findsOneWidget);
  });
}
