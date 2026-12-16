import 'package:flutter_test/flutter_test.dart';

import 'harness.dart';

const lobbyOfAda = 'GET /api/profiles/ada';
const shelvesOfAda = 'GET /api/profiles/ada/shelves';
const listsOfAda = 'GET /api/profiles/ada/lists';
const myAccount = 'GET /api/auth/me';

final winters = {
  'id': 'l-1',
  'title': 'Winters',
  'description': null,
  'film_count': 1,
  'preview': [winterSleep],
};

Map<String, Object?> listDto(String id, String title) => {
  'total': 0,
  'owner': {'id': 'u-owner', 'username': 'owner', 'verified': false},
  'updated_at': '2026-11-01T10:00:00Z',
  'id': id,
  'username': 'ada',
  'title': title,
  'description': null,
  'films': <Object?>[],
  'has_more': false,
  'page': 1,
};

Map<String, Object?> searchAnswer(Map<String, Object?> film) => {
  'total': 0,
  'films': [
    {
      'directors': <Object?>[],
      ...film,
      'original_title': film['title'],
      'genres': <String>[],
    },
  ],
  'has_more': false,
  'page': 1,
};

/// Opens the cinema of ada as [viewer].
Future<FakeApi> open(
  WidgetTester tester,
  Map<String, List<ResponseBody Function()>> routes, {
  String viewer = 'ada',
}) async {
  final api = FakeApi({
    myAccount: [ok(me(viewer))],
    shelvesOfAda: [ok(shelves([]))],
    ...routes,
  });
  await pumpAt(tester, '/u/ada', api);
  return api;
}

void main() {
  testWidgets('a visitor gets no owner controls', (tester) async {
    await open(tester, {
      lobbyOfAda: [ok(lobby())],
      listsOfAda: [
        ok(listsPage([winters])),
      ],
    }, viewer: 'deniz');

    expect(byId('M-PROFILE-01.edit-favorites'), findsNothing);
    await tapIn(tester, 'M-PROFILE-01.tab-lists');
    expect(byId('M-PROFILE-01.new-list'), findsNothing);
  });

  testWidgets('a list opens its page (M-LISTS-04)', (tester) async {
    await open(tester, {
      lobbyOfAda: [ok(lobby())],
      listsOfAda: [
        ok(listsPage([winters])),
      ],
      'GET /api/lists/l-1': [ok(listDto('l-1', 'Winters'))],
    }, viewer: 'deniz');

    await tapIn(tester, 'M-PROFILE-01.tab-lists');
    await tapIn(tester, 'M-PROFILE-01.list-l-1');

    expect(byId('M-LISTS-04'), findsOneWidget);
  });

  testWidgets('the owner makes a new list and lands on it (M-LISTS-03)', (
    tester,
  ) async {
    final api = await open(tester, {
      lobbyOfAda: [ok(lobby())],
      listsOfAda: [ok(listsPage([]))],
      'POST /api/lists': [
        ok({'id': 'l-9'}, 201),
      ],
      'GET /api/lists/l-9': [ok(listDto('l-9', 'Noir'))],
    });

    await tapIn(tester, 'M-PROFILE-02.tab-lists');
    await tapIn(tester, 'M-PROFILE-02.new-list');
    expect(byId('M-LISTS-03'), findsOneWidget);
    await tester.enterText(byId('M-LISTS-03.title'), 'Noir');
    await tester.pump();
    await tester.tap(byId('M-LISTS-03.save'));
    await settle(tester);

    expect(api.bodies['POST /api/lists'], {'title': 'Noir'});
    expect(byId('M-LISTS-04'), findsOneWidget);
    expect(find.text('Noir'), findsWidgets);
  });

  testWidgets(
    'the owner orders, removes and adds favorites, then saves (M-PROFILE-05)',
    (tester) async {
      final api = await open(tester, {
        lobbyOfAda: [
          ok(lobby()),
          ok(lobby(favorites: [fallenLeaves, card(1, 'Persona', 1966)])),
        ],
        'GET /api/films': [ok(searchAnswer(card(1, 'Persona', 1966)))],
        'PUT /api/profiles/me/favorites': [noContent()],
      });

      await tapIn(tester, 'M-PROFILE-02.edit-favorites');
      expect(byId('M-PROFILE-05'), findsOneWidget);

      await tester.tap(byId('M-PROFILE-05.favorite-986280.up'));
      await tester.pumpAndSettle();
      await tester.tap(byId('M-PROFILE-05.favorite-265177.remove'));
      await tester.pumpAndSettle();
      await tester.tap(byId('M-PROFILE-05.add'));
      await tester.pumpAndSettle();
      await tester.enterText(byId('M-PROFILE-05.add-sheet.query'), 'persona');
      await tester.tap(byId('M-PROFILE-05.add-sheet.search'));
      await settle(tester);
      await tester.tap(byId('M-PROFILE-05.add-sheet.result-1'));
      await tester.pumpAndSettle();
      await tester.tap(byId('M-PROFILE-05.save'));
      await settle(tester);

      expect(api.bodies['PUT /api/profiles/me/favorites'], {
        'films': [986280, 1],
      });
      expect(byId('M-PROFILE-02'), findsOneWidget);
      expect(find.text('Your lobby is saved'), findsOneWidget);
      expect(find.text('Empty frame'), findsNWidgets(2));
    },
  );

  testWidgets('four favorites are full: no adding until one is removed', (
    tester,
  ) async {
    await open(tester, {
      lobbyOfAda: [
        ok(
          lobby(
            favorites: [
              winterSleep,
              fallenLeaves,
              card(1, 'Persona', 1966),
              card(2, 'Stalker', 1979),
            ],
          ),
        ),
      ],
    });

    await tapIn(tester, 'M-PROFILE-02.edit-favorites');

    expect(
      find.text('Your four are full. Remove one to add another.'),
      findsOneWidget,
    );
    expect(byId('M-PROFILE-05.add'), findsNothing);
    await tester.tap(byId('M-PROFILE-05.favorite-2.remove'));
    await tester.pumpAndSettle();
    expect(byId('M-PROFILE-05.add'), findsOneWidget);
  });

  testWidgets('a refused save keeps the picker and shows the reason', (
    tester,
  ) async {
    await open(tester, {
      lobbyOfAda: [ok(lobby())],
      'PUT /api/profiles/me/favorites': [
        refused(422, 'validation', 'A film can be a favorite only once.'),
      ],
    });

    await tapIn(tester, 'M-PROFILE-02.edit-favorites');
    await tester.tap(byId('M-PROFILE-05.save'));
    await settle(tester);

    expect(byId('M-PROFILE-05'), findsOneWidget);
    expect(find.text('A film can be a favorite only once.'), findsOneWidget);
  });
}
